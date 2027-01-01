//! CSVcoder application state and behaviour.
//!
//! Invariants carried over from the core design: raw text is canonical,
//! highlights/filter key on record identity, a failed open never touches
//! the current document or its path, the dirty flag only clears after a
//! verified atomic save, and heavy work (parse of large files, checksum,
//! PDF, update check) runs on background threads with cancellation.

use crate::fonts::{install_fonts, FontAvailability, FontChoice};
use crate::theme::{highlight_colors, highlight_dot, palette, visuals, Palette};
use csvcoder_core::*;
use egui::{
    Align, Color32, Context, CornerRadius, FontFamily, FontId, Id, Key, Layout, Modifiers, OpenUrl,
    Pos2, Rect, RichText, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2, Window,
};
use std::collections::HashSet;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const ASYNC_PARSE_BYTES: usize = 5_000_000;
const RAW_HIGHLIGHT_MAX_BYTES: usize = 1_000_000;
const RAW_BANNER_BYTES: usize = 5_000_000;
const RAW_PREVIEW_BYTES: usize = 8_000_000;
const ROW_H: f32 = 28.0;
const HEADER_H: f32 = 34.0;
const GUTTER_W: f32 = 52.0;
const RELEASES_URL: &str = "https://github.com/Jaap79/CSVcoder/releases";
#[cfg(feature = "update-check")]
const VERSION_URL: &str = "https://raw.githubusercontent.com/Jaap79/CSVcoder/main/version.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Raw,
    Grid,
}

#[derive(Debug, Clone)]
pub enum PendingAction {
    New,
    PickOpen,
    OpenPath(PathBuf),
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    Info,
    Warning,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub text: String,
    pub kind: MessageKind,
    pub action: Option<MessageAction>,
}

#[derive(Debug, Clone, Copy)]
pub enum MessageAction {
    UseDelimiter(char),
    OpenRaw,
}

pub enum Dialog {
    None,
    Confirm(PendingAction),
    /// Saving would write U+FFFD over invalid source bytes (QA M3).
    ConfirmLossySave {
        path: PathBuf,
        adopt_path: bool,
        then: Option<PendingAction>,
    },
    /// Extreme field density / huge span table: ask before parsing
    /// instead of allocating blindly (QA M7).
    ConfirmLargeOpen {
        path: PathBuf,
        fields_est: usize,
        table_mb_est: usize,
    },
    ConfirmReplaceAll {
        count: usize,
    },
    Error {
        title: String,
        body: String,
    },
    Filter {
        column: usize,
        input: String,
        anchor: Pos2,
        /// (generation, input, count) so the live counter is not a
        /// full scan per frame (QA perf note).
        count_cache: (u64, String, usize),
    },
    CustomDelimiter {
        input: String,
    },
    ColumnRule {
        column: usize,
        input: String,
        color: HighlightColor,
        count_cache: (u64, String, usize),
    },
    HighlightAll {
        color: HighlightColor,
    },
    Checksum(ChecksumState),
    Update(UpdateState),
    Pdf {
        visible_only: bool,
        include_highlights: bool,
    },
    About,
    Shortcuts,
}

pub enum ChecksumState {
    Computing,
    Done {
        source: String,
        sums: Checksums,
        copied: Option<&'static str>,
    },
    Failed(String),
}

pub enum UpdateState {
    #[cfg_attr(not(feature = "update-check"), allow(dead_code))]
    Checking,
    Done {
        text: String,
        newer: bool,
    },
    Failed(String),
    #[cfg_attr(feature = "update-check", allow(dead_code))]
    Manual,
}

/// Every background job carries a generation id (QA B2). A completion
/// is installed only while its id is still the active job; cancelling
/// or superseding a job retires its id, so a late result can never
/// overwrite the current document or dialog.
pub enum JobMsg {
    ParsedOpen {
        id: u64,
        doc: Document,
        table: Table,
    },
    ParsedCurrent {
        id: u64,
        generation: u64,
        delimiter: char,
        table: Table,
    },
    Checksums {
        id: u64,
        source: String,
        sums: Checksums,
    },
    PdfDone {
        id: u64,
        path: PathBuf,
        pages: usize,
    },
    PdfFailed {
        id: u64,
        error: String,
    },
    #[cfg_attr(not(feature = "update-check"), allow(dead_code))]
    UpdateDone {
        id: u64,
        result: Result<String, String>,
    },
}

impl JobMsg {
    pub fn id(&self) -> u64 {
        match self {
            JobMsg::ParsedOpen { id, .. }
            | JobMsg::ParsedCurrent { id, .. }
            | JobMsg::Checksums { id, .. }
            | JobMsg::PdfDone { id, .. }
            | JobMsg::PdfFailed { id, .. }
            | JobMsg::UpdateDone { id, .. } => *id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    Open,
    Parse,
    Checksum,
    Update,
    Pdf,
}

/// (job id, cancel flag, progress) handed to a worker thread.
pub type JobHandles = (u64, Arc<AtomicBool>, Arc<Mutex<(usize, usize)>>);

pub struct RunningJob {
    pub id: u64,
    pub kind: JobKind,
    pub label: String,
    pub cancel: Arc<AtomicBool>,
    pub progress: Arc<Mutex<(usize, usize)>>,
}

#[derive(Debug, Clone)]
pub struct UndoEntry {
    pub range: Range<usize>,
    pub old_text: String,
    pub new_text: String,
    /// True when applying/reverting this entry can change the record
    /// structure (replace with delimiter/newline/quote involved), so
    /// grid highlights must be cleared rather than shifted (QA M2).
    pub structural: bool,
}

pub struct EditState {
    pub record_idx: usize,
    pub col: usize,
    pub buffer: String,
    pub multiline: bool,
    pub focus_done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchScope {
    Raw,
    Grid,
}

pub struct SearchState {
    pub open: bool,
    pub scope: SearchScope,
    pub query: String,
    pub replacement: String,
    pub replace_mode: bool,
    pub case_sensitive: bool,
    pub focus_query: bool,
    pub input_focused: bool,
    // Raw match cache
    pub raw_matches: Vec<Range<usize>>,
    pub raw_match_index: Option<usize>,
    pub cache_key: (u64, String, bool),
    // Grid match cache
    pub grid_count: usize,
    /// (generation, query, case, visible len, filter) — the filter is
    /// part of the key so a different filter with the same row count
    /// cannot reuse a stale count (QA perf note).
    pub grid_cache_key: (u64, String, bool, usize, Option<(usize, String)>),
}

impl Default for SearchState {
    fn default() -> Self {
        SearchState {
            open: false,
            scope: SearchScope::Grid,
            query: String::new(),
            replacement: String::new(),
            replace_mode: false,
            case_sensitive: false,
            focus_query: false,
            input_focused: false,
            raw_matches: Vec::new(),
            raw_match_index: None,
            cache_key: (u64::MAX, String::new(), false),
            grid_count: 0,
            grid_cache_key: (u64::MAX, String::new(), false, 0, None),
        }
    }
}

pub struct App {
    pub doc: Document,
    pub view: View,
    pub dark: bool,
    pub wrap: bool,
    pub font: FontChoice,
    pub font_availability: FontAvailability,
    pub filter: Option<Filter>,
    pub visible: Vec<usize>,
    pub visible_stale: bool,
    pub grid_hl: HighlightStore,
    pub raw_hl: RawHighlights,
    pub selection: Option<(usize, usize)>, // (visible row, column)
    pub col_widths: Vec<f32>,
    pub widths_stale: bool,
    pub scroll_offset: Vec2,
    pub scroll_to_selection: bool,
    pub editing: Option<EditState>,
    pub search: SearchState,
    pub message: Option<Message>,
    pub dialog: Dialog,
    pub dismissed_warnings: HashSet<&'static str>,
    pub job: Option<RunningJob>,
    pub next_job_id: u64,
    pub job_tx: Sender<JobMsg>,
    pub job_rx: Receiver<JobMsg>,
    pub undo_stack: Vec<UndoEntry>,
    pub redo_stack: Vec<UndoEntry>,
    pub raw_char_selection: Option<Range<usize>>,
    pub pending_raw_selection: Option<Range<usize>>,
    pub raw_cursor_cache: (u64, usize, usize, usize), // gen, char idx, line, col
    pub force_close: bool,
    pub title_cache: String,
    pub initial_path: Option<PathBuf>,
    pub started: bool,
    pub raw_preview: String,
    /// Document generation the preview was taken from (QA M5).
    pub raw_preview_generation: u64,
    /// (generation, ';' count) cache for the delimiter hint, so a
    /// 1-column file is not rescanned per frame (QA perf note).
    pub semicolon_cache: (u64, usize),
    pub grid_body_min: Pos2,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_path: Option<PathBuf>) -> App {
        let font_availability = install_fonts(&cc.egui_ctx);
        let mut dark = true;
        let mut wrap = false;
        let mut font = FontChoice::Consolas;
        let mut delimiter = ',';
        if let Some(storage) = cc.storage {
            if let Some(v) = storage.get_string("dark") {
                dark = v != "false";
            }
            if let Some(v) = storage.get_string("wrap") {
                wrap = v == "true";
            }
            if let Some(v) = storage.get_string("font") {
                font = FontChoice::from_name(&v);
            }
            if let Some(v) = storage.get_string("delimiter") {
                if let Ok(code) = v.parse::<u32>() {
                    if let Some(c) = char::from_u32(code) {
                        if validate_delimiter(c).is_ok() {
                            delimiter = c;
                        }
                    }
                }
            }
        }
        cc.egui_ctx.set_visuals(visuals(dark));
        let mut app = App::new_headless();
        app.dark = dark;
        app.wrap = wrap;
        app.font = font;
        app.font_availability = font_availability;
        app.doc = Document::new_empty(delimiter);
        app.initial_path = initial_path;
        app
    }

    /// Default state without a window (headless UI tests).
    pub fn new_headless() -> App {
        let (job_tx, job_rx) = std::sync::mpsc::channel();
        App {
            doc: Document::new_empty(','),
            view: View::Grid,
            dark: true,
            wrap: false,
            font: FontChoice::Consolas,
            font_availability: FontAvailability::default(),
            filter: None,
            visible: Vec::new(),
            visible_stale: true,
            grid_hl: HighlightStore::default(),
            raw_hl: RawHighlights::default(),
            selection: None,
            col_widths: Vec::new(),
            widths_stale: true,
            scroll_offset: Vec2::ZERO,
            scroll_to_selection: false,
            editing: None,
            search: SearchState::default(),
            message: None,
            dialog: Dialog::None,
            dismissed_warnings: HashSet::new(),
            job: None,
            next_job_id: 1,
            job_tx,
            job_rx,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            raw_char_selection: None,
            pending_raw_selection: None,
            raw_cursor_cache: (u64::MAX, 0, 1, 1),
            force_close: false,
            title_cache: String::new(),
            initial_path: None,
            started: true,
            raw_preview: String::new(),
            raw_preview_generation: u64::MAX,
            semicolon_cache: (u64::MAX, 0),
            grid_body_min: Pos2::ZERO,
        }
    }

    pub fn pal(&self) -> Palette {
        palette(self.dark)
    }

    pub fn data_font(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(self.font.name().into()))
    }

    pub fn info(&mut self, text: impl Into<String>) {
        self.message = Some(Message {
            text: text.into(),
            kind: MessageKind::Info,
            action: None,
        });
    }

    pub fn warn(&mut self, text: impl Into<String>) {
        self.message = Some(Message {
            text: text.into(),
            kind: MessageKind::Warning,
            action: None,
        });
    }

    fn error_dialog(&mut self, title: impl Into<String>, body: impl Into<String>) {
        self.dialog = Dialog::Error {
            title: title.into(),
            body: body.into(),
        };
    }

    // ---------- document lifecycle ----------

    fn reset_document_state(&mut self) {
        self.filter = None;
        self.grid_hl.clear();
        self.raw_hl.clear();
        self.selection = None;
        self.editing = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.visible_stale = true;
        self.widths_stale = true;
        self.scroll_offset = Vec2::ZERO;
        self.dismissed_warnings.clear();
        self.search.cache_key.0 = u64::MAX;
        self.search.grid_cache_key.0 = u64::MAX;
        self.raw_char_selection = None;
        // Preview belongs to the previous document (QA M5).
        self.raw_preview.clear();
        self.raw_preview_generation = u64::MAX;
    }

    /// Start a background job, retiring any previous one: its cancel
    /// flag is set and its id stops being active, so its completion
    /// will be ignored whenever it arrives (QA B2).
    pub fn start_job(&mut self, kind: JobKind, label: String, total: usize) -> JobHandles {
        if let Some(old) = &self.job {
            old.cancel.store(true, Ordering::Relaxed);
        }
        let id = self.next_job_id;
        self.next_job_id += 1;
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(Mutex::new((0usize, total)));
        self.job = Some(RunningJob {
            id,
            kind,
            label,
            cancel: cancel.clone(),
            progress: progress.clone(),
        });
        (id, cancel, progress)
    }

    /// Cancel the active job for real: flag set, id retired. Any late
    /// completion is ignored by poll_jobs, and workers check the flag
    /// before side effects (PDF write). Returns the cancelled kind.
    pub fn cancel_job(&mut self) -> Option<JobKind> {
        let job = self.job.take()?;
        job.cancel.store(true, Ordering::Relaxed);
        Some(job.kind)
    }

    fn cancel_job_silently(&mut self) {
        let _ = self.cancel_job();
    }

    pub fn request_action(&mut self, action: PendingAction) {
        if self.doc.dirty {
            self.dialog = Dialog::Confirm(action);
        } else {
            self.perform_action(action);
        }
    }

    pub fn perform_action(&mut self, action: PendingAction) {
        match action {
            PendingAction::New => {
                self.cancel_job_silently();
                let delimiter = self.doc.delimiter;
                self.doc = Document::new_empty(delimiter);
                self.reset_document_state();
                self.view = View::Raw;
                self.message = None;
            }
            PendingAction::PickOpen => {
                if let Some(path) = pick_open_file() {
                    self.open_path(path);
                }
                // Cancelling the picker changes nothing (original bug).
            }
            PendingAction::OpenPath(path) => self.open_path(path),
            PendingAction::Exit => {
                self.force_close = true;
            }
        }
    }

    pub fn open_path(&mut self, path: PathBuf) {
        self.open_path_confirmed(path, false);
    }

    fn open_path_confirmed(&mut self, path: PathBuf, confirmed_large: bool) {
        let bytes = match read_file_guarded(&path) {
            Ok(b) => b,
            Err(e) => {
                self.error_dialog(
                    format!("Couldn't open \"{}\"", file_name(&path)),
                    format!("{e}\n\nYour current document is unchanged."),
                );
                return;
            }
        };
        let mut doc = Document::from_bytes(&bytes, path.clone(), self.doc.delimiter);
        // Extreme field density asks first (QA M7); cancelling the
        // dialog leaves the current document completely untouched.
        if !confirmed_large {
            let load = estimate_parse_load(&doc.raw, doc.delimiter);
            if load.needs_confirmation(doc.raw.len()) {
                self.dialog = Dialog::ConfirmLargeOpen {
                    path,
                    fields_est: load.fields_est,
                    table_mb_est: load.table_bytes_est / 1_000_000,
                };
                return;
            }
        }
        if doc.raw.len() > ASYNC_PARSE_BYTES {
            // Parse on a background thread; the current document stays
            // visible and intact until the new one is ready. The job
            // id guards installation (QA B2): cancel, a newer open, or
            // edits to the current document in the meantime all stop
            // this result from being installed.
            let label = format!("Loading {}…", doc.display_name());
            let total = doc.raw.len();
            let (id, cancel, progress) = self.start_job(JobKind::Open, label, total);
            let tx = self.job_tx.clone();
            std::thread::spawn(move || {
                let prog = progress.clone();
                let parsed = doc.parse_cancellable(&cancel, &move |done| {
                    if let Ok(mut p) = prog.lock() {
                        p.0 = done;
                    }
                });
                if let Ok(table) = parsed {
                    if !cancel.load(Ordering::Relaxed) {
                        let _ = tx.send(JobMsg::ParsedOpen { id, doc, table });
                    }
                }
                // Cancelled: send nothing, previous document stays.
            });
        } else {
            doc.ensure_table();
            self.install_document(doc);
        }
    }

    fn install_document(&mut self, doc: Document) {
        // A synchronous open supersedes any pending background job;
        // its late completion must not install over this document.
        self.cancel_job_silently();
        self.doc = doc;
        self.reset_document_state();
        self.view = View::Grid;
        self.message = None;
        if self.doc.decode_report.invalid_sequences > 0 {
            self.warn(format!(
                "This file is not valid {}. {} invalid sequence(s) are shown as �. \
                 Saving writes � in their place and the original bytes are lost; \
                 Save As to a different name keeps this file untouched. \
                 An unchanged document is never rewritten.",
                self.doc.encoding.label(),
                self.doc.decode_report.invalid_sequences
            ));
        } else if self.doc.decode_report.contains_nul {
            self.warn("This file contains NUL characters. They are kept in the document.");
        }
        self.refresh_visible();
        if self.doc.table().is_some_and(|t| t.data_row_count() > 0) {
            self.selection = Some((0, 0));
        }
    }

    pub fn save(&mut self) -> bool {
        self.save_then(None)
    }

    /// Save, optionally continuing with `then` afterwards (used by
    /// the unsaved-changes dialog). Returns true only when the save
    /// completed synchronously; when a confirmation dialog opens,
    /// the dialog itself performs `then` after a confirmed save.
    pub fn save_then(&mut self, then: Option<PendingAction>) -> bool {
        match self.doc.path.clone() {
            Some(path) => {
                if !self.doc.dirty {
                    // Nothing to write. In particular an unchanged
                    // lossy document is never rewritten, so Ctrl+S
                    // cannot destroy invalid source bytes (QA M3).
                    self.info("No changes to save.");
                    return true;
                }
                self.save_to_guarded(path, false, then)
            }
            None => self.save_as_then(then),
        }
    }

    pub fn save_as(&mut self) -> bool {
        self.save_as_then(None)
    }

    fn save_as_then(&mut self, then: Option<PendingAction>) -> bool {
        let suggested = if self.doc.path.is_some() {
            self.doc.display_name()
        } else {
            "untitled.csv".to_owned()
        };
        match pick_save_file(&suggested, "csv") {
            Some(path) => self.save_to_guarded(path, true, then),
            None => false,
        }
    }

    /// Lossy-save guard (QA M3): when decoding replaced invalid
    /// bytes, any actual write asks first, because the saved file
    /// will contain U+FFFD where the source had other bytes.
    fn save_to_guarded(
        &mut self,
        path: PathBuf,
        adopt_path: bool,
        then: Option<PendingAction>,
    ) -> bool {
        if self.doc.save_is_lossy() {
            self.dialog = Dialog::ConfirmLossySave {
                path,
                adopt_path,
                then,
            };
            return false;
        }
        self.save_to(path, adopt_path)
    }

    /// Confirmed lossy save (dialog button; also headless tests).
    pub fn confirm_lossy_save(&mut self, path: PathBuf, adopt_path: bool) -> bool {
        self.save_to_inner(path, adopt_path, true)
    }

    fn save_to(&mut self, path: PathBuf, adopt_path: bool) -> bool {
        self.save_to_inner(path, adopt_path, false)
    }

    fn save_to_inner(&mut self, path: PathBuf, adopt_path: bool, lossy_confirmed: bool) -> bool {
        let result = if lossy_confirmed {
            self.doc.save_to_lossy_confirmed(&path)
        } else {
            self.doc.save_to(&path)
        };
        match result {
            Ok(()) => {
                if adopt_path {
                    self.doc.path = Some(path);
                }
                self.doc.dirty = false;
                self.info(format!("Saved {}.", self.doc.display_name()));
                true
            }
            Err(e) => {
                // Dirty flag stays set; original file was not truncated
                // (atomic write via temp file + rename).
                self.error_dialog(
                    format!("Couldn't save \"{}\"", file_name(&path)),
                    format!("{e}\n\nYour changes are still in the editor."),
                );
                false
            }
        }
    }

    // ---------- table / visible rows ----------

    /// Make sure the derived table is current, parsing synchronously for
    /// small documents and on a background thread for large ones.
    pub fn ensure_table_ready(&mut self) {
        if self.doc.table_is_current() || self.job.is_some() {
            return;
        }
        if self.doc.raw.len() <= ASYNC_PARSE_BYTES {
            self.doc.ensure_table();
            self.visible_stale = true;
        } else {
            let doc = self.doc.clone();
            let generation = doc.generation;
            let delimiter = doc.delimiter;
            let total = doc.raw.len();
            let (id, cancel, progress) =
                self.start_job(JobKind::Parse, "Parsing…".to_owned(), total);
            let tx = self.job_tx.clone();
            std::thread::spawn(move || {
                let prog = progress.clone();
                if let Ok(table) = doc.parse_cancellable(&cancel, &move |done| {
                    if let Ok(mut p) = prog.lock() {
                        p.0 = done;
                    }
                }) {
                    if !cancel.load(Ordering::Relaxed) {
                        let _ = tx.send(JobMsg::ParsedCurrent {
                            id,
                            generation,
                            delimiter,
                            table,
                        });
                    }
                }
            });
        }
    }

    pub fn refresh_visible(&mut self) {
        if !self.visible_stale {
            return;
        }
        self.visible_stale = false;
        match self.doc.table() {
            Some(table) => {
                self.visible = match &self.filter {
                    Some(f) => apply_filter(&self.doc.raw, table, f),
                    None => (1..table.records.len()).collect(),
                };
            }
            None => {
                self.visible.clear();
                self.visible_stale = true;
            }
        }
    }

    pub fn total_rows(&self) -> usize {
        self.doc.table().map(|t| t.data_row_count()).unwrap_or(0)
    }

    pub fn display_columns(&self) -> usize {
        self.doc
            .table()
            .map(|t| t.column_count.min(MAX_GRID_COLUMNS))
            .unwrap_or(0)
    }

    pub fn set_delimiter(&mut self, delimiter: char) {
        if delimiter == self.doc.delimiter {
            return;
        }
        let had_filter = self.filter.is_some();
        let had_hl = !self.grid_hl.is_empty();
        self.doc.set_delimiter(delimiter);
        self.editing = None;
        self.filter = None;
        self.grid_hl.clear();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.selection = None;
        self.visible_stale = true;
        self.widths_stale = true;
        self.ensure_table_ready();
        if had_filter || had_hl {
            self.info("Delimiter changed — filter and grid highlights cleared.");
        }
    }

    // ---------- editing / undo ----------

    pub fn commit_cell_edit(&mut self, record_idx: usize, col: usize, value: String) {
        let current = self
            .doc
            .table()
            .map(|t| t.value(&self.doc.raw, record_idx, col).to_owned())
            .unwrap_or_default();
        if current == value {
            return;
        }
        if let Some(splice) = self.doc.edit_cell(record_idx, col, &value) {
            self.push_undo(UndoEntry {
                range: splice.range_in_new,
                old_text: splice.old_text,
                new_text: splice.new_text,
                // Splice quotes as needed: record structure is stable.
                structural: false,
            });
            self.visible_stale = true;
            self.refresh_visible();
            // Keep the selection on the same record if still visible.
            if let Some(pos) = self.visible.iter().position(|&r| r == record_idx) {
                self.selection = Some((pos, col));
            }
        }
    }

    pub fn push_undo(&mut self, entry: UndoEntry) {
        self.undo_stack.push(entry);
        if self.undo_stack.len() > 100 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    /// True when `text` can change record structure under the current
    /// delimiter (delimiter, line break or quote involved).
    fn is_structural(&self, text: &str) -> bool {
        text.contains(self.doc.delimiter)
            || text.contains('\n')
            || text.contains('\r')
            || text.contains('"')
    }

    /// Grid highlights key on record index, so a structural raw
    /// change would silently shift them onto wrong records (QA M2).
    /// Honest strategy: clear them (and the selection) with a
    /// message, never shift silently. Returns highlights cleared.
    pub fn clear_grid_highlights_for_structure(&mut self) -> usize {
        let n = self.grid_hl.clear();
        self.selection = None;
        self.editing = None;
        n
    }

    /// The raw text was edited outside the grid undo system (typing
    /// in Raw). Grid undo entries hold byte ranges into the old text,
    /// so they are invalidated outright (QA B1: undo after a raw edit
    /// used to replace text at a stale offset). Grid highlights are
    /// cleared only when the edit was structural; `old_snapshot` is
    /// the pre-edit text when the caller has it, otherwise the edit
    /// is treated as structural. The user is told what was cleared.
    pub fn note_raw_edited(&mut self, old_snapshot: Option<&str>) {
        let had_undo = !self.undo_stack.is_empty() || !self.redo_stack.is_empty();
        self.undo_stack.clear();
        self.redo_stack.clear();
        let structural = match old_snapshot {
            Some(old) => match diff_range(old, &self.doc.raw) {
                Some((range, new_len)) => {
                    let old_slice = old.get(range.clone()).unwrap_or("");
                    let new_slice = self
                        .doc
                        .raw
                        .get(range.start..range.start + new_len)
                        .unwrap_or("");
                    self.is_structural(old_slice) || self.is_structural(new_slice)
                }
                None => false,
            },
            None => true,
        };
        let cleared = if structural {
            self.clear_grid_highlights_for_structure()
        } else {
            0
        };
        if had_undo || cleared > 0 {
            let mut parts = Vec::new();
            if had_undo {
                parts.push("grid undo history cleared".to_owned());
            }
            if cleared > 0 {
                parts.push(format!(
                    "{cleared} grid highlight(s) cleared (records may have shifted)"
                ));
            }
            self.info(format!("Raw edit: {}.", parts.join("; ")));
        }
    }

    /// Undo one grid edit / replace. The current text at the entry's
    /// range must still equal `new_text`; on any mismatch nothing is
    /// changed and both stacks are dropped (QA B1 defence in depth).
    pub fn undo(&mut self) {
        let Some(entry) = self.undo_stack.pop() else {
            return;
        };
        if self.doc.raw.get(entry.range.clone()) != Some(entry.new_text.as_str()) {
            self.undo_stack.clear();
            self.redo_stack.clear();
            self.warn(
                "Undo history no longer matches the document (it was edited \
                 in Raw), so it was cleared. Nothing was changed.",
            );
            return;
        }
        let mut raw = self.doc.raw.clone();
        if replace_range_checked(&mut raw, entry.range.clone(), &entry.old_text) {
            let redo = UndoEntry {
                range: entry.range.start..entry.range.start + entry.old_text.len(),
                old_text: entry.old_text.clone(),
                new_text: entry.new_text.clone(),
                structural: entry.structural,
            };
            self.doc.set_raw(raw);
            self.redo_stack.push(redo);
            if entry.structural {
                let n = self.clear_grid_highlights_for_structure();
                if n > 0 {
                    self.info(format!(
                        "{n} grid highlight(s) cleared (records may have shifted)."
                    ));
                }
            }
            self.visible_stale = true;
            self.ensure_table_ready();
            self.refresh_visible();
        }
    }

    pub fn redo(&mut self) {
        let Some(entry) = self.redo_stack.pop() else {
            return;
        };
        if self.doc.raw.get(entry.range.clone()) != Some(entry.old_text.as_str()) {
            self.undo_stack.clear();
            self.redo_stack.clear();
            self.warn(
                "Redo history no longer matches the document (it was edited \
                 in Raw), so it was cleared. Nothing was changed.",
            );
            return;
        }
        let mut raw = self.doc.raw.clone();
        if replace_range_checked(&mut raw, entry.range.clone(), &entry.new_text) {
            let undo = UndoEntry {
                range: entry.range.start..entry.range.start + entry.new_text.len(),
                old_text: entry.old_text.clone(),
                new_text: entry.new_text.clone(),
                structural: entry.structural,
            };
            self.doc.set_raw(raw);
            self.undo_stack.push(undo);
            if entry.structural {
                let n = self.clear_grid_highlights_for_structure();
                if n > 0 {
                    self.info(format!(
                        "{n} grid highlight(s) cleared (records may have shifted)."
                    ));
                }
            }
            self.visible_stale = true;
            self.ensure_table_ready();
            self.refresh_visible();
        }
    }

    // ---------- highlights ----------

    pub fn selected_record_col(&self) -> Option<(usize, usize)> {
        let (row, col) = self.selection?;
        let record_idx = *self.visible.get(row)?;
        Some((record_idx, col))
    }

    pub fn apply_highlight(&mut self, color: HighlightColor) {
        match self.view {
            View::Grid => {
                if let Some((record_idx, col)) = self.selected_record_col() {
                    if let Some(table) = self.doc.table() {
                        if let Some(record) = table.records.get(record_idx) {
                            self.grid_hl.toggle(record.id, col as u32, color);
                        }
                    }
                }
            }
            View::Raw => {
                if let Some(range) = self.raw_selection_bytes() {
                    if !range.is_empty() {
                        self.raw_hl.toggle(range, color);
                    }
                }
            }
        }
    }

    pub fn remove_highlight(&mut self) {
        match self.view {
            View::Grid => {
                if let Some((record_idx, col)) = self.selected_record_col() {
                    if let Some(table) = self.doc.table() {
                        if let Some(record) = table.records.get(record_idx) {
                            self.grid_hl.remove(record.id, col as u32);
                        }
                    }
                }
            }
            View::Raw => {
                if let Some(range) = self.raw_selection_bytes() {
                    self.raw_hl.remove_overlapping(&range);
                }
            }
        }
    }

    pub fn remove_all_highlights(&mut self) {
        let (n, where_) = match self.view {
            View::Grid => (self.grid_hl.clear(), "Grid"),
            View::Raw => (self.raw_hl.clear(), "Raw"),
        };
        self.info(format!("Removed {n} highlights from {where_}."));
    }

    pub fn raw_selection_bytes(&self) -> Option<Range<usize>> {
        let char_range = self.raw_char_selection.clone()?;
        Some(char_range_to_bytes(&self.doc.raw, &char_range))
    }

    // ---------- jobs ----------

    pub fn poll_jobs(&mut self, ctx: &Context) {
        while let Ok(msg) = self.job_rx.try_recv() {
            // Stale completion (cancelled or superseded job): ignore
            // it completely; it must not touch document, dialog or
            // the currently running job (QA B2).
            if self.job.as_ref().map(|j| j.id) != Some(msg.id()) {
                continue;
            }
            self.job = None;
            match msg {
                JobMsg::ParsedOpen { mut doc, table, .. } => {
                    if self.doc.dirty {
                        // The user edited the current document while
                        // this file was loading; installing would
                        // silently discard those edits.
                        self.warn(format!(
                            "Finished loading {}, but you edited the current \
                             document meanwhile, so it was not opened. \
                             Open it again to switch.",
                            doc.display_name()
                        ));
                        continue;
                    }
                    let generation = doc.generation;
                    let delimiter = doc.delimiter;
                    doc.install_table(table, generation, delimiter);
                    self.install_document(doc);
                }
                JobMsg::ParsedCurrent {
                    generation,
                    delimiter,
                    table,
                    ..
                } => {
                    self.doc.install_table(table, generation, delimiter);
                    self.visible_stale = true;
                    self.widths_stale = true;
                    self.refresh_visible();
                }
                JobMsg::Checksums { source, sums, .. } => {
                    self.dialog = Dialog::Checksum(ChecksumState::Done {
                        source,
                        sums,
                        copied: None,
                    });
                }
                JobMsg::PdfDone { path, pages, .. } => {
                    self.info(format!(
                        "Exported {} ({pages} page{}).",
                        file_name(&path),
                        if pages == 1 { "" } else { "s" }
                    ));
                }
                JobMsg::PdfFailed { error, .. } => {
                    self.error_dialog("PDF export failed", error);
                }
                JobMsg::UpdateDone { result, .. } => {
                    self.dialog = Dialog::Update(match result {
                        Ok(remote) => {
                            let newer = is_newer(&remote, VERSION);
                            UpdateState::Done {
                                text: if newer {
                                    format!("Version {remote} is available.")
                                } else {
                                    format!("You're on the latest version ({VERSION}).")
                                },
                                newer,
                            }
                        }
                        Err(e) => UpdateState::Failed(e),
                    });
                }
            }
        }
        if self.job.is_some() {
            ctx.request_repaint();
        }
    }

    pub fn start_checksum(&mut self) {
        // Source is explicit: saved file on disk, or the unsaved buffer
        // exactly as Save would write it (encoding included).
        let (source, bytes) = if !self.doc.dirty {
            match &self.doc.path {
                Some(path) => match std::fs::read(path) {
                    Ok(b) => (format!("{} (saved file)", self.doc.display_name()), b),
                    Err(e) => {
                        self.dialog = Dialog::Checksum(ChecksumState::Failed(format!(
                            "Couldn't read the saved file: {e}"
                        )));
                        return;
                    }
                },
                None => ("Current buffer".to_owned(), self.doc.bytes_to_save()),
            }
        } else {
            (
                "Current buffer (unsaved changes)".to_owned(),
                self.doc.bytes_to_save(),
            )
        };
        self.dialog = Dialog::Checksum(ChecksumState::Computing);
        let total = bytes.len();
        let (id, cancel, _progress) =
            self.start_job(JobKind::Checksum, "Computing checksums…".to_owned(), total);
        let tx = self.job_tx.clone();
        std::thread::spawn(move || {
            let sums = checksums(&bytes);
            if !cancel.load(Ordering::Relaxed) {
                let _ = tx.send(JobMsg::Checksums { id, source, sums });
            }
        });
    }

    pub fn start_update_check(&mut self) {
        #[cfg(feature = "update-check")]
        {
            self.dialog = Dialog::Update(UpdateState::Checking);
            let (id, cancel, _progress) =
                self.start_job(JobKind::Update, "Checking GitHub…".to_owned(), 1);
            let tx = self.job_tx.clone();
            std::thread::spawn(move || {
                let result = fetch_remote_version();
                if !cancel.load(Ordering::Relaxed) {
                    let _ = tx.send(JobMsg::UpdateDone { id, result });
                }
            });
        }
        #[cfg(not(feature = "update-check"))]
        {
            self.dialog = Dialog::Update(UpdateState::Manual);
        }
    }

    pub fn start_pdf_export(&mut self, visible_only: bool, include_highlights: bool) {
        self.ensure_table_ready();
        let Some(table) = self.doc.table().cloned() else {
            self.warn("The grid is still parsing; try the export again in a moment.");
            return;
        };
        // All columns, not only the displayed 256 (QA M4); the PDF
        // paginates over columns.
        let cols = table.column_count;
        let headers: Vec<String> = (0..cols)
            .map(|c| table.header_name(&self.doc.raw, c))
            .collect();
        let record_indices: Vec<usize> = if visible_only && self.filter.is_some() {
            self.visible.clone()
        } else {
            (1..table.records.len()).collect()
        };
        let rows: Vec<Vec<PdfCell>> = record_indices
            .iter()
            .map(|&record_idx| {
                let id = table.records[record_idx].id;
                (0..cols)
                    .map(|c| PdfCell {
                        text: table.value(&self.doc.raw, record_idx, c).to_owned(),
                        highlight: if include_highlights {
                            self.grid_hl.get(id, c as u32)
                        } else {
                            None
                        },
                    })
                    .collect()
            })
            .collect();
        let suggested = format!(
            "{}.pdf",
            self.doc
                .display_name()
                .rsplit_once('.')
                .map(|(stem, _)| stem.to_owned())
                .unwrap_or_else(|| self.doc.display_name())
        );
        let Some(path) = pick_save_file(&suggested, "pdf") else {
            return;
        };
        let data = PdfData {
            title: self.doc.display_name(),
            headers,
            rows,
        };
        let (id, cancel, progress) = self.start_job(JobKind::Pdf, "Exporting PDF…".to_owned(), 1);
        let tx = self.job_tx.clone();
        std::thread::spawn(move || {
            let prog = progress.clone();
            let result = export_pdf(
                &data,
                Some(&cancel),
                Some(&move |done, total| {
                    if let Ok(mut p) = prog.lock() {
                        *p = (done, total);
                    }
                }),
            );
            match result {
                // Cancel is checked again before the side effect:
                // a cancelled export never writes the file (QA B2).
                Ok(out) => match write_if_not_cancelled(&path, &out.bytes, &cancel) {
                    Ok(true) => {
                        let _ = tx.send(JobMsg::PdfDone {
                            id,
                            path,
                            pages: out.pages,
                        });
                    }
                    Ok(false) => {}
                    Err(e) => {
                        let _ = tx.send(JobMsg::PdfFailed {
                            id,
                            error: format!("Couldn't write {}: {e}", path.display()),
                        });
                    }
                },
                Err(PdfError::Cancelled) => {}
                Err(e) => {
                    let _ = tx.send(JobMsg::PdfFailed {
                        id,
                        error: e.to_string(),
                    });
                }
            }
        });
    }
}

/// Write `bytes` unless the job was cancelled meanwhile. Returns
/// false when cancelled (nothing written).
pub fn write_if_not_cancelled(
    path: &std::path::Path,
    bytes: &[u8],
    cancel: &AtomicBool,
) -> std::io::Result<bool> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(false);
    }
    atomic_write(path, bytes)?;
    Ok(true)
}

pub fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

pub fn char_range_to_bytes(text: &str, char_range: &Range<usize>) -> Range<usize> {
    let mut start = text.len();
    let mut end = text.len();
    for (i, (byte, _)) in text.char_indices().enumerate() {
        if i == char_range.start {
            start = byte;
        }
        if i == char_range.end {
            end = byte;
            break;
        }
    }
    if char_range.start == 0 {
        start = 0;
    }
    start.min(end)..end
}

pub fn byte_range_to_chars(text: &str, byte_range: &Range<usize>) -> Range<usize> {
    let start = text[..byte_range.start.min(text.len())].chars().count();
    let end = start
        + text[byte_range.start.min(text.len())..byte_range.end.min(text.len())]
            .chars()
            .count();
    start..end
}

fn pick_open_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("CSV files", &["csv", "tsv", "txt"])
        .add_filter("All files", &["*"])
        .pick_file()
}

fn pick_save_file(suggested: &str, extension: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_file_name(suggested)
        .add_filter(extension.to_uppercase(), &[extension])
        .save_file()
}

#[cfg(feature = "update-check")]
fn fetch_remote_version() -> Result<String, String> {
    // Manual check only. One GET, no identifiers, bounded response.
    // native-tls: Schannel on Windows (no extra build tools), OpenSSL
    // on Linux. aws-lc/rustls was rejected: it needs NASM/CMake on
    // MSVC and breaks the mingw-less windows-gnu cross-check.
    let config = ureq::Agent::config_builder()
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::NativeTls)
                .build(),
        )
        .timeout_global(Some(std::time::Duration::from_secs(5)))
        .user_agent(format!("CSVcoder/{VERSION}"))
        .build();
    let agent: ureq::Agent = config.into();
    let mut response = agent.get(VERSION_URL).call().map_err(|e| {
        format!("Couldn't reach GitHub. Check your connection and try again.\n\n{e}")
    })?;
    let body = response
        .body_mut()
        .with_config()
        .limit(64 * 1024)
        .read_to_string()
        .map_err(|e| format!("Couldn't read the update response.\n\n{e}"))?;
    parse_version_json(&body)
        .ok_or_else(|| "The update response didn't contain a version.".to_owned())
}

// ---------- UI: shortcuts, bars, search ----------

impl App {
    pub fn handle_shortcuts(&mut self, ctx: &Context) {
        let dialog_open = !matches!(self.dialog, Dialog::None);
        if dialog_open {
            return; // dialogs handle their own Enter/Esc
        }
        let ctrl = Modifiers::CTRL;
        let ctrl_shift = Modifiers::CTRL | Modifiers::SHIFT;
        let pressed = |mods: Modifiers, key: Key| ctx.input_mut(|i| i.consume_key(mods, key));
        if pressed(ctrl_shift, Key::S) {
            self.save_as();
        } else if pressed(ctrl_shift, Key::F) {
            self.open_search(SearchScope::Grid, false);
        } else if pressed(ctrl, Key::N) {
            self.request_action(PendingAction::New);
        } else if pressed(ctrl, Key::O) {
            self.request_action(PendingAction::PickOpen);
        } else if pressed(ctrl, Key::S) {
            self.save();
        } else if pressed(ctrl, Key::F) {
            self.open_search(SearchScope::Raw, false);
        } else if pressed(ctrl, Key::H) {
            self.open_search(SearchScope::Raw, true);
        } else if pressed(ctrl, Key::R) {
            self.view = View::Raw;
        } else if pressed(ctrl, Key::G) {
            self.view = View::Grid;
            self.ensure_table_ready();
        } else if pressed(ctrl, Key::D) {
            self.dark = !self.dark;
            ctx.set_visuals(visuals(self.dark));
        } else if pressed(ctrl, Key::W) {
            self.wrap = !self.wrap;
        } else if pressed(ctrl, Key::K) {
            self.start_checksum();
        } else if pressed(ctrl, Key::U) {
            self.start_update_check();
        } else if pressed(ctrl, Key::Num1) {
            self.apply_highlight(HighlightColor::Red);
        } else if pressed(ctrl, Key::Num2) {
            self.apply_highlight(HighlightColor::Orange);
        } else if pressed(ctrl, Key::Num3) {
            self.apply_highlight(HighlightColor::Yellow);
        } else if pressed(ctrl, Key::Num4) {
            self.apply_highlight(HighlightColor::Green);
        } else if pressed(ctrl, Key::Num0) {
            self.remove_highlight();
        } else if self.editing.is_none()
            && !self.search.input_focused
            && ctx.memory(|m| m.focused()) != Some(Id::unique("raw_editor"))
        {
            // Undo/redo for grid edits and replace; in Raw the text
            // editor's own undo handles typing.
            if pressed(ctrl, Key::Z) {
                self.undo();
            } else if pressed(ctrl, Key::Y) {
                self.redo();
            }
        }
    }

    pub fn open_search(&mut self, scope: SearchScope, replace: bool) {
        self.search.open = true;
        self.search.scope = scope;
        self.search.replace_mode = replace;
        self.search.focus_query = true;
        self.view = match scope {
            SearchScope::Raw => View::Raw,
            SearchScope::Grid => View::Grid,
        };
        if scope == SearchScope::Grid {
            self.ensure_table_ready();
        }
    }

    fn delimiter_label(&self) -> String {
        match self.doc.delimiter {
            '\t' => "Tab".to_owned(),
            c => c.to_string(),
        }
    }

    pub fn top_bar(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let mut action: Option<TopAction> = None;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if ui
                .button("New")
                .on_hover_text("New document (Ctrl+N)")
                .clicked()
            {
                action = Some(TopAction::New);
            }
            if ui
                .button("Open")
                .on_hover_text("Open file (Ctrl+O)")
                .clicked()
            {
                action = Some(TopAction::Open);
            }
            let save_label = if self.doc.dirty { "Save •" } else { "Save" };
            let save_btn = egui::Button::new(RichText::new(save_label).color(if self.doc.dirty {
                p.text
            } else {
                p.muted
            }));
            if ui.add(save_btn).on_hover_text("Save (Ctrl+S)").clicked() {
                action = Some(TopAction::Save);
            }
            ui.separator();
            // Segmented Raw | Grid
            egui::Frame::new()
                .fill(p.panel2)
                .corner_radius(CornerRadius::same(6))
                .inner_margin(2.0)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (view, label, tip) in [
                        (View::Raw, "Raw", "Raw CSV (Ctrl+R)"),
                        (View::Grid, "Grid", "Decoded Grid (Ctrl+G)"),
                    ] {
                        let active = self.view == view;
                        let btn = egui::Button::new(RichText::new(label).color(if active {
                            p.text
                        } else {
                            p.muted
                        }))
                        .fill(if active {
                            p.accent_fill
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::NONE);
                        if ui.add(btn).on_hover_text(tip).clicked() {
                            action = Some(TopAction::SetView(view));
                        }
                    }
                });
            ui.separator();
            // Delimiter menu
            let delim_text = format!("Delimiter: {} ▾", self.delimiter_label());
            ui.menu_button(delim_text, |ui| {
                for (label, delim) in [("Comma ,", ','), ("Semicolon ;", ';'), ("Tab", '\t')] {
                    let check = if self.doc.delimiter == delim {
                        "✓ "
                    } else {
                        "   "
                    };
                    if ui.button(format!("{check}{label}")).clicked() {
                        action = Some(TopAction::SetDelimiter(delim));
                        ui.close();
                    }
                }
                if ui.button("   Custom…").clicked() {
                    action = Some(TopAction::CustomDelimiter);
                    ui.close();
                }
            });
            ui.separator();
            // Highlight palette
            for (i, color) in HighlightColor::ALL.into_iter().enumerate() {
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                ui.painter()
                    .circle_filled(rect.center(), 7.0, highlight_dot(color));
                if resp.hovered() {
                    ui.painter()
                        .circle_stroke(rect.center(), 9.0, Stroke::new(1.5, p.accent));
                }
                if resp
                    .on_hover_text(format!(
                        "Highlight {} (Ctrl+{}) — click again to remove",
                        color.name(),
                        i + 1
                    ))
                    .clicked()
                {
                    action = Some(TopAction::Highlight(color));
                }
            }
            if ui
                .button("⌫")
                .on_hover_text("Remove highlight (Ctrl+0)")
                .clicked()
            {
                action = Some(TopAction::RemoveHighlight);
            }
            ui.separator();
            if ui
                .button("⌕")
                .on_hover_text("Find (Ctrl+F / Ctrl+Shift+F)")
                .clicked()
            {
                action = Some(TopAction::Find);
            }
            // Overflow menu
            ui.menu_button("⋯", |ui| {
                ui.set_min_width(280.0);
                let item = |ui: &mut Ui, label: &str, shortcut: &str| -> bool {
                    let mut clicked = false;
                    ui.horizontal(|ui| {
                        if ui.button(label).clicked() {
                            clicked = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(shortcut).color(p.muted).small());
                        });
                    });
                    clicked
                };
                if item(ui, "Save As…", "Ctrl+Shift+S") {
                    action = Some(TopAction::SaveAs);
                    ui.close();
                }
                if item(ui, "Export Grid as PDF…", "") {
                    action = Some(TopAction::Pdf);
                    ui.close();
                }
                ui.separator();
                let dark_label = format!("{} Dark mode", if self.dark { "✓" } else { " " });
                if item(ui, &dark_label, "Ctrl+D") {
                    action = Some(TopAction::ToggleDark);
                    ui.close();
                }
                let wrap_label = format!("{} Word wrap", if self.wrap { "✓" } else { " " });
                if item(ui, &wrap_label, "Ctrl+W") {
                    action = Some(TopAction::ToggleWrap);
                    ui.close();
                }
                ui.menu_button("Font", |ui| {
                    for choice in FontChoice::ALL {
                        let check = if self.font == choice { "✓ " } else { "   " };
                        let note = self.font_availability.note(choice);
                        let label = match note {
                            Some(_) => format!("{check}{} (fallback)", choice.name()),
                            None => format!("{check}{}", choice.name()),
                        };
                        let resp = ui.button(label);
                        let resp = match note {
                            Some(n) => resp.on_hover_text(n),
                            None => resp,
                        };
                        if resp.clicked() {
                            action = Some(TopAction::SetFont(choice));
                            ui.close();
                        }
                    }
                });
                ui.separator();
                if item(ui, "Highlight all matching…", "") {
                    action = Some(TopAction::HighlightAll);
                    ui.close();
                }
                if item(ui, "Column cells not containing…", "") {
                    action = Some(TopAction::ColumnRule);
                    ui.close();
                }
                if item(ui, "Remove all highlights", "") {
                    action = Some(TopAction::RemoveAllHighlights);
                    ui.close();
                }
                ui.separator();
                if item(ui, "Checksums (MD5 / SHA-256)", "Ctrl+K") {
                    action = Some(TopAction::Checksum);
                    ui.close();
                }
                if item(ui, "Check for updates…", "Ctrl+U") {
                    action = Some(TopAction::Update);
                    ui.close();
                }
                if item(ui, "Keyboard shortcuts…", "") {
                    action = Some(TopAction::Shortcuts);
                    ui.close();
                }
                if item(ui, "About CSVcoder", "") {
                    action = Some(TopAction::About);
                    ui.close();
                }
            });
        });
        if let Some(action) = action {
            self.run_top_action(ui.ctx(), action);
        }
    }

    fn run_top_action(&mut self, ctx: &Context, action: TopAction) {
        match action {
            TopAction::New => self.request_action(PendingAction::New),
            TopAction::Open => self.request_action(PendingAction::PickOpen),
            TopAction::Save => {
                self.save();
            }
            TopAction::SaveAs => {
                self.save_as();
            }
            TopAction::SetView(view) => {
                self.view = view;
                if view == View::Grid {
                    self.ensure_table_ready();
                }
            }
            TopAction::SetDelimiter(d) => self.set_delimiter(d),
            TopAction::CustomDelimiter => {
                self.dialog = Dialog::CustomDelimiter {
                    input: String::new(),
                };
            }
            TopAction::Highlight(color) => self.apply_highlight(color),
            TopAction::RemoveHighlight => self.remove_highlight(),
            TopAction::Find => {
                let scope = match self.view {
                    View::Raw => SearchScope::Raw,
                    View::Grid => SearchScope::Grid,
                };
                self.open_search(scope, false);
            }
            TopAction::Pdf => {
                self.view = View::Grid;
                self.ensure_table_ready();
                self.dialog = Dialog::Pdf {
                    visible_only: self.filter.is_some(),
                    include_highlights: true,
                };
            }
            TopAction::ToggleDark => {
                self.dark = !self.dark;
                ctx.set_visuals(visuals(self.dark));
            }
            TopAction::ToggleWrap => self.wrap = !self.wrap,
            TopAction::SetFont(choice) => {
                self.font = choice;
                self.widths_stale = true;
            }
            TopAction::HighlightAll => {
                self.dialog = Dialog::HighlightAll {
                    color: HighlightColor::Yellow,
                };
            }
            TopAction::ColumnRule => {
                self.view = View::Grid;
                self.ensure_table_ready();
                let column = self.selection.map(|(_, c)| c).unwrap_or(0);
                self.dialog = Dialog::ColumnRule {
                    column,
                    input: String::new(),
                    color: HighlightColor::Red,
                    count_cache: (u64::MAX, String::new(), 0),
                };
            }
            TopAction::RemoveAllHighlights => self.remove_all_highlights(),
            TopAction::Checksum => self.start_checksum(),
            TopAction::Update => self.start_update_check(),
            TopAction::Shortcuts => self.dialog = Dialog::Shortcuts,
            TopAction::About => self.dialog = Dialog::About,
        }
    }

    /// Derived warnings (banner material), first non-dismissed wins.
    fn current_warning(&mut self) -> Option<(&'static str, Message)> {
        let table = self.doc.table();
        if let Some(table) = table {
            if table.column_count > MAX_GRID_COLUMNS && !self.dismissed_warnings.contains("columns")
            {
                return Some((
                    "columns",
                    Message {
                        text: format!(
                            "This file has {} columns. Grid shows the first {}; \
                             search, Highlight All, PDF export, Raw and saving \
                             all cover every column.",
                            table.column_count, MAX_GRID_COLUMNS
                        ),
                        kind: MessageKind::Warning,
                        action: Some(MessageAction::OpenRaw),
                    },
                ));
            }
            if table.diagnostic_total > 0 && !self.dismissed_warnings.contains("diagnostics") {
                let first = table
                    .diagnostics
                    .first()
                    .map(|d| d.describe())
                    .unwrap_or_default();
                return Some((
                    "diagnostics",
                    Message {
                        text: format!(
                            "{} parse warning(s). First: {first}. Rows are shown as parsed.",
                            table.diagnostic_total
                        ),
                        kind: MessageKind::Warning,
                        action: None,
                    },
                ));
            }
            // Semicolon count cached per generation (not per frame).
            if self.semicolon_cache.0 != self.doc.generation {
                self.semicolon_cache = (self.doc.generation, self.doc.raw.matches(';').count());
            }
            if table.column_count == 1
                && table.data_row_count() > 0
                && self.doc.delimiter == ','
                && self.semicolon_cache.1 > table.data_row_count()
                && !self.dismissed_warnings.contains("delimiter")
            {
                return Some((
                    "delimiter",
                    Message {
                        text: "Parsed as 1 column. This file contains many \";\" characters."
                            .to_owned(),
                        kind: MessageKind::Warning,
                        action: Some(MessageAction::UseDelimiter(';')),
                    },
                ));
            }
        }
        if self.doc.raw.len() > LARGE_FILE_BYTES && !self.dismissed_warnings.contains("large-file")
        {
            return Some((
                "large-file",
                Message {
                    text: format!(
                        "Large file ({:.0} MB). Parsing, checksum and PDF export \
                         run in the background and can be cancelled.",
                        self.doc.raw.len() as f64 / 1_000_000.0
                    ),
                    kind: MessageKind::Warning,
                    action: None,
                },
            ));
        }
        if self.view == View::Raw
            && self.doc.raw.len() > RAW_BANNER_BYTES
            && !self.dismissed_warnings.contains("raw-large")
        {
            return Some((
                "raw-large",
                Message {
                    text: if self.doc.raw.len() > RAW_PREVIEW_BYTES {
                        "Large file — Raw shows a read-only preview. \
                         Grid stays fast and saving keeps the full data."
                            .to_owned()
                    } else {
                        "Large file — Raw editing may be slow. Grid stays fast.".to_owned()
                    },
                    kind: MessageKind::Warning,
                    action: None,
                },
            ));
        }
        None
    }

    pub fn context_strip(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let warning = self.current_warning();
        let has_content = self.job.is_some()
            || warning.is_some()
            || self.message.is_some()
            || self.filter.is_some()
            || self.search.open;
        if !has_content {
            return;
        }
        egui::Panel::top("context_strip")
            .frame(
                egui::Frame::new()
                    .fill(p.panel2)
                    .inner_margin(egui::Margin::symmetric(10, 5)),
            )
            .resizable(false)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if let Some(job) = &self.job {
                        ui.spinner();
                        ui.label(&job.label);
                        let (done, total) = job.progress.lock().map(|p| *p).unwrap_or((0, 1));
                        if total > 1 {
                            let frac = (done as f32 / total as f32).clamp(0.0, 1.0);
                            ui.add(
                                egui::ProgressBar::new(frac)
                                    .desired_width(160.0)
                                    .show_percentage(),
                            );
                        }
                        if ui.button("Cancel").clicked() {
                            // Retires the job id: a late completion
                            // is ignored, so this message stays true
                            // (QA B2).
                            match self.cancel_job() {
                                Some(JobKind::Pdf) => {
                                    self.info("Export cancelled; no file was written.")
                                }
                                Some(JobKind::Checksum) => self.info("Checksum cancelled."),
                                Some(JobKind::Update) => self.info("Update check cancelled."),
                                _ => self.info("Cancelled. Your document is unchanged."),
                            }
                        }
                        ui.separator();
                    }
                    if let Some((id, msg)) = warning {
                        ui.label(RichText::new("⚠").color(p.warn));
                        ui.label(&msg.text);
                        if let Some(action) = msg.action {
                            let label = match action {
                                MessageAction::UseDelimiter(d) => {
                                    format!("Use delimiter {d}")
                                }
                                MessageAction::OpenRaw => "Open Raw".to_owned(),
                            };
                            if ui.button(label).clicked() {
                                self.run_message_action(action);
                            }
                        }
                        if ui.button("×").clicked() {
                            self.dismissed_warnings.insert(id);
                        }
                        ui.separator();
                    }
                    if let Some(msg) = self.message.clone() {
                        let color = match msg.kind {
                            MessageKind::Info => p.text,
                            MessageKind::Warning => p.warn,
                        };
                        ui.label(RichText::new(&msg.text).color(color));
                        if ui.button("×").clicked() {
                            self.message = None;
                        }
                        ui.separator();
                    }
                    if let Some(filter) = self.filter.clone() {
                        let header = self
                            .doc
                            .table()
                            .map(|t| t.header_name(&self.doc.raw, filter.column))
                            .unwrap_or_default();
                        ui.label(format!("Filter: {header} = \"{}\"", filter.value));
                        ui.label(
                            RichText::new(format!(
                                "{} of {} rows",
                                self.visible.len(),
                                self.total_rows()
                            ))
                            .color(p.muted),
                        );
                        if ui.button("×").on_hover_text("Clear filter").clicked() {
                            self.filter = None;
                            self.visible_stale = true;
                            self.refresh_visible();
                        }
                        ui.separator();
                    }
                    if self.search.open {
                        self.search_bar(ui);
                    }
                });
            });
    }

    fn run_message_action(&mut self, action: MessageAction) {
        match action {
            MessageAction::UseDelimiter(d) => self.set_delimiter(d),
            MessageAction::OpenRaw => self.view = View::Raw,
        }
    }

    pub fn status_bar(&mut self, ui: &mut Ui) {
        let p = self.pal();
        ui.horizontal_centered(|ui| {
            let total = self.total_rows();
            let cols = self.doc.table().map(|t| t.column_count).unwrap_or(0);
            let rows_text = if self.filter.is_some() {
                format!(
                    "{} of {} rows · {} columns",
                    self.visible.len(),
                    total,
                    cols
                )
            } else {
                format!("{total} rows · {cols} columns")
            };
            ui.label(RichText::new(rows_text).small());
            let hl_count = match self.view {
                View::Grid => self.grid_hl.len(),
                View::Raw => self.raw_hl.len(),
            };
            if hl_count > 0 {
                ui.label(
                    RichText::new(format!("· {hl_count} highlighted"))
                        .small()
                        .color(p.muted),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.doc.dirty {
                    ui.label(RichText::new("● Modified").small().color(p.warn));
                } else if self.doc.path.is_some() {
                    ui.label(RichText::new("Saved").small().color(p.ok));
                } else {
                    ui.label(RichText::new("Not saved yet").small().color(p.muted));
                }
                ui.separator();
                let position = match self.view {
                    View::Grid => match self.selected_record_col() {
                        Some((record_idx, col)) => {
                            let header = self
                                .doc
                                .table()
                                .map(|t| t.header_name(&self.doc.raw, col))
                                .unwrap_or_default();
                            format!("Row {record_idx} · Column \"{header}\"")
                        }
                        None => String::new(),
                    },
                    View::Raw => {
                        let (_, _, line, col) = self.raw_cursor_cache;
                        match &self.raw_char_selection {
                            Some(sel) if !sel.is_empty() => {
                                format!("{} characters selected", sel.end - sel.start)
                            }
                            _ => format!("Ln {line}, Col {col}"),
                        }
                    }
                };
                if !position.is_empty() {
                    ui.label(RichText::new(position).small().color(p.muted));
                    ui.separator();
                }
                // Delimiter pill (same menu as the top bar).
                let mut chosen: Option<char> = None;
                let mut custom = false;
                ui.menu_button(
                    RichText::new(format!("Delimiter {}", self.delimiter_label())).small(),
                    |ui| {
                        for (label, delim) in
                            [("Comma ,", ','), ("Semicolon ;", ';'), ("Tab", '\t')]
                        {
                            if ui.button(label).clicked() {
                                chosen = Some(delim);
                                ui.close();
                            }
                        }
                        if ui.button("Custom…").clicked() {
                            custom = true;
                            ui.close();
                        }
                    },
                );
                if let Some(d) = chosen {
                    self.set_delimiter(d);
                }
                if custom {
                    self.dialog = Dialog::CustomDelimiter {
                        input: String::new(),
                    };
                }
                ui.label(
                    RichText::new(self.doc.encoding.label())
                        .small()
                        .color(p.muted),
                )
                .on_hover_text("Detected on open. Saving keeps this encoding.");
            });
        });
    }

    // ---------- search ----------

    fn refresh_raw_matches(&mut self) {
        let key = (
            self.doc.generation,
            self.search.query.clone(),
            self.search.case_sensitive,
        );
        if self.search.cache_key != key {
            self.search.raw_matches = find_all(
                &self.doc.raw,
                &self.search.query,
                self.search.case_sensitive,
            );
            self.search.raw_match_index = None;
            self.search.cache_key = key;
        }
    }

    fn refresh_grid_count(&mut self) {
        let key = (
            self.doc.generation,
            self.search.query.clone(),
            self.search.case_sensitive,
            self.visible.len(),
            self.filter.as_ref().map(|f| (f.column, f.value.clone())),
        );
        if self.search.grid_cache_key != key {
            self.search.grid_count = match self.doc.table() {
                Some(table) => count_in_grid(
                    &self.doc.raw,
                    table,
                    &self.visible,
                    &self.search.query,
                    self.search.case_sensitive,
                ),
                None => 0,
            };
            self.search.grid_cache_key = key;
        }
    }

    pub fn search_next(&mut self, backwards: bool) {
        match self.search.scope {
            SearchScope::Raw => {
                self.refresh_raw_matches();
                if self.search.raw_matches.is_empty() {
                    return;
                }
                let count = self.search.raw_matches.len();
                let next = match self.search.raw_match_index {
                    None => {
                        if backwards {
                            count - 1
                        } else {
                            0
                        }
                    }
                    Some(i) => {
                        if backwards {
                            (i + count - 1) % count
                        } else {
                            (i + 1) % count
                        }
                    }
                };
                self.search.raw_match_index = Some(next);
                let byte_range = self.search.raw_matches[next].clone();
                self.pending_raw_selection = Some(byte_range_to_chars(&self.doc.raw, &byte_range));
                self.view = View::Raw;
            }
            SearchScope::Grid => {
                self.ensure_table_ready();
                self.refresh_visible();
                let found = match self.doc.table() {
                    Some(table) => find_in_grid(
                        &self.doc.raw,
                        table,
                        &self.visible,
                        &self.search.query,
                        self.search.case_sensitive,
                        self.selection,
                        backwards,
                    ),
                    None => None,
                };
                if let Some(pos) = found {
                    self.selection = Some(pos);
                    self.scroll_to_selection = true;
                    self.view = View::Grid;
                    if pos.1 >= MAX_GRID_COLUMNS {
                        self.info(format!(
                            "Found in column {}, beyond the {} columns Grid \
                             displays. Raw shows the full row.",
                            pos.1 + 1,
                            MAX_GRID_COLUMNS
                        ));
                    }
                }
            }
        }
    }

    fn search_bar(&mut self, ui: &mut Ui) {
        let p = self.pal();
        // Scope switch
        for (scope, label) in [(SearchScope::Raw, "Raw"), (SearchScope::Grid, "Grid")] {
            let active = self.search.scope == scope;
            let btn = egui::Button::new(RichText::new(label).color(if active {
                p.text
            } else {
                p.muted
            }))
            .fill(if active {
                p.accent_fill
            } else {
                Color32::TRANSPARENT
            })
            .stroke(Stroke::NONE);
            if ui.add(btn).clicked() {
                self.search.scope = scope;
                self.view = match scope {
                    SearchScope::Raw => View::Raw,
                    SearchScope::Grid => View::Grid,
                };
                if scope == SearchScope::Grid {
                    self.ensure_table_ready();
                }
            }
        }
        let edit = TextEdit::singleline(&mut self.search.query)
            .hint_text("Find…")
            .desired_width(180.0);
        let resp = ui.add(edit);
        self.search.input_focused = resp.has_focus();
        if self.search.focus_query {
            resp.request_focus();
            self.search.focus_query = false;
        }
        if resp.changed() {
            self.search.raw_match_index = None;
        }
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        let shift = ui.input(|i| i.modifiers.shift);
        if resp.has_focus() && enter {
            self.search_next(shift);
        }
        // Counter
        let counter = match self.search.scope {
            SearchScope::Raw => {
                self.refresh_raw_matches();
                if self.search.query.is_empty() {
                    String::new()
                } else if self.search.raw_matches.is_empty() {
                    "No matches".to_owned()
                } else {
                    match self.search.raw_match_index {
                        Some(i) => format!("{} of {}", i + 1, self.search.raw_matches.len()),
                        None => format!("{} matches", self.search.raw_matches.len()),
                    }
                }
            }
            SearchScope::Grid => {
                self.refresh_grid_count();
                if self.search.query.is_empty() {
                    String::new()
                } else if self.search.grid_count == 0 {
                    "No matches".to_owned()
                } else {
                    format!("{} cells", self.search.grid_count)
                }
            }
        };
        if !counter.is_empty() {
            let color = if counter == "No matches" {
                p.warn
            } else {
                p.muted
            };
            ui.label(RichText::new(counter).color(color));
        }
        if ui
            .button("↑")
            .on_hover_text("Previous (Shift+Enter)")
            .clicked()
        {
            self.search_next(true);
        }
        if ui.button("↓").on_hover_text("Next (Enter)").clicked() {
            self.search_next(false);
        }
        let aa = egui::Button::new(RichText::new("Aa").color(if self.search.case_sensitive {
            p.text
        } else {
            p.muted
        }))
        .fill(if self.search.case_sensitive {
            p.accent_fill
        } else {
            Color32::TRANSPARENT
        })
        .stroke(Stroke::NONE);
        if ui.add(aa).on_hover_text("Match case").clicked() {
            self.search.case_sensitive = !self.search.case_sensitive;
        }
        if self.search.replace_mode {
            ui.add(
                TextEdit::singleline(&mut self.search.replacement)
                    .hint_text("Replace with…")
                    .desired_width(160.0),
            );
            if ui.button("Replace").clicked() {
                self.replace_one();
            }
            if ui.button("Replace all").clicked() {
                self.replace_all_clicked();
            }
        }
        if ui.button("×").on_hover_text("Close search (Esc)").clicked() {
            self.search.open = false;
            self.search.replace_mode = false;
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) && self.search.input_focused {
            self.search.open = false;
            self.search.replace_mode = false;
        }
    }

    fn replace_one(&mut self) {
        self.refresh_raw_matches();
        let Some(index) = self.search.raw_match_index else {
            self.search_next(false);
            return;
        };
        let Some(range) = self.search.raw_matches.get(index).cloned() else {
            return;
        };
        let old_text = self.doc.raw[range.clone()].to_owned();
        let replacement = self.search.replacement.clone();
        let mut raw = self.doc.raw.clone();
        if replace_range_checked(&mut raw, range.clone(), &replacement) {
            let structural = self.is_structural(&old_text) || self.is_structural(&replacement);
            // Older undo entries point into the pre-replace text;
            // only this replace stays undoable (QA B1).
            self.undo_stack.clear();
            self.redo_stack.clear();
            self.push_undo(UndoEntry {
                range: range.start..range.start + replacement.len(),
                old_text,
                new_text: replacement,
                structural,
            });
            self.raw_hl
                .adjust_for_edit(range, self.search.replacement.len());
            self.doc.set_raw(raw);
            self.visible_stale = true;
            self.search.cache_key.0 = u64::MAX;
            if structural {
                let n = self.clear_grid_highlights_for_structure();
                if n > 0 {
                    self.info(format!(
                        "Replaced 1 occurrence. {n} grid highlight(s) cleared \
                         (records may have shifted)."
                    ));
                    return;
                }
            }
            self.info("Replaced 1 occurrence.");
        }
    }

    fn replace_all_clicked(&mut self) {
        if self.search.query.is_empty() {
            self.warn("Enter a search term first; an empty search cannot be replaced.");
            return;
        }
        self.refresh_raw_matches();
        let count = self.search.raw_matches.len();
        if count == 0 {
            self.warn("No matches to replace.");
            return;
        }
        if count > 1000 {
            self.dialog = Dialog::ConfirmReplaceAll { count };
            return;
        }
        self.do_replace_all();
    }

    pub fn do_replace_all(&mut self) {
        match replace_all(
            &self.doc.raw,
            &self.search.query,
            &self.search.replacement,
            self.search.case_sensitive,
        ) {
            Ok((new_raw, count)) => {
                let mut cleared = 0;
                if count > 0 {
                    let structural = self.is_structural(&self.search.query)
                        || self.is_structural(&self.search.replacement);
                    let old_raw = self.doc.raw.clone();
                    // Older undo entries point into the pre-replace
                    // text; only this replace stays undoable (B1).
                    self.undo_stack.clear();
                    self.redo_stack.clear();
                    self.push_undo(UndoEntry {
                        range: 0..new_raw.len(),
                        old_text: old_raw,
                        new_text: new_raw.clone(),
                        structural,
                    });
                    self.raw_hl.clear();
                    self.doc.set_raw(new_raw);
                    self.visible_stale = true;
                    self.search.cache_key.0 = u64::MAX;
                    self.search.raw_match_index = None;
                    if structural {
                        cleared = self.clear_grid_highlights_for_structure();
                    }
                }
                if cleared > 0 {
                    self.info(format!(
                        "Replaced {count} occurrence{}. {cleared} grid \
                         highlight(s) cleared (records may have shifted).",
                        if count == 1 { "" } else { "s" }
                    ));
                } else {
                    self.info(format!(
                        "Replaced {count} occurrence{}.",
                        if count == 1 { "" } else { "s" }
                    ));
                }
            }
            Err(ReplaceError::EmptyNeedle) => {
                self.warn("An empty search term cannot be replaced.");
            }
        }
    }
}

enum TopAction {
    New,
    Open,
    Save,
    SaveAs,
    SetView(View),
    SetDelimiter(char),
    CustomDelimiter,
    Highlight(HighlightColor),
    RemoveHighlight,
    Find,
    Pdf,
    ToggleDark,
    ToggleWrap,
    SetFont(FontChoice),
    HighlightAll,
    ColumnRule,
    RemoveAllHighlights,
    Checksum,
    Update,
    Shortcuts,
    About,
}

// ---------- UI: empty state, grid, raw ----------

impl App {
    pub fn empty_state(&mut self, ui: &mut Ui) {
        let p = self.pal();
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.32).max(40.0));
            // Stylised table mark.
            let (rect, _) = ui.allocate_exact_size(Vec2::new(72.0, 52.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_stroke(
                rect,
                CornerRadius::same(6),
                Stroke::new(2.0, p.accent),
                egui::StrokeKind::Inside,
            );
            for i in 1..3 {
                let y = rect.top() + rect.height() * i as f32 / 3.0;
                painter.line_segment(
                    [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                    Stroke::new(1.0, p.border),
                );
            }
            for i in 1..4 {
                let x = rect.left() + rect.width() * i as f32 / 4.0;
                painter.line_segment(
                    [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                    Stroke::new(1.0, p.border),
                );
            }
            painter.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(rect.width(), rect.height() / 3.0)),
                CornerRadius::same(6),
                p.accent_fill,
            );
            ui.add_space(16.0);
            ui.label(RichText::new("Open a CSV file to get started").size(17.0));
            ui.label(RichText::new("or drop a file anywhere in this window").color(p.muted));
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                // Centre the button row approximately.
                ui.add_space((ui.available_width() / 2.0 - 150.0).max(0.0));
                let open = egui::Button::new("Open file…  Ctrl+O").fill(p.accent_fill);
                if ui.add(open).clicked() {
                    self.request_action(PendingAction::PickOpen);
                }
                if ui.button("New document  Ctrl+N").clicked() {
                    self.request_action(PendingAction::New);
                }
            });
            ui.add_space(18.0);
            ui.label(
                RichText::new(
                    "256 columns max in Grid · highlights are never saved into your file",
                )
                .small()
                .color(p.faint),
            );
        });
    }

    #[allow(clippy::needless_range_loop)] // column index addresses several arrays
    fn ensure_widths(&mut self, ui: &Ui) {
        let cols = self.display_columns();
        if !self.widths_stale && self.col_widths.len() == cols {
            return;
        }
        self.widths_stale = false;
        let Some(table) = self.doc.table() else {
            self.col_widths = vec![120.0; cols];
            return;
        };
        let font = self.data_font(13.5);
        let char_w = ui
            .painter()
            .layout_no_wrap("M".to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
            .max(6.0);
        let mut widths = vec![72.0f32; cols];
        for c in 0..cols {
            let header_len = table.header_name(&self.doc.raw, c).chars().count();
            let mut max_chars = header_len;
            for &record_idx in self.visible.iter().take(1000) {
                let len = table
                    .value(&self.doc.raw, record_idx, c)
                    .chars()
                    .count()
                    .min(80);
                if len > max_chars {
                    max_chars = len;
                }
            }
            widths[c] = (max_chars as f32 * char_w + 24.0).clamp(72.0, 320.0);
        }
        self.col_widths = widths;
    }

    fn autofit_column(&mut self, ui: &Ui, col: usize) {
        let Some(table) = self.doc.table() else {
            return;
        };
        // Longest value in the full, unfiltered column (original behaviour).
        let mut longest = table.header_name(&self.doc.raw, col);
        for record_idx in 1..table.records.len() {
            let value = table.value(&self.doc.raw, record_idx, col);
            if value.chars().count() > longest.chars().count() {
                longest = value.chars().take(200).collect();
            }
        }
        let width = ui
            .painter()
            .layout_no_wrap(longest, self.data_font(13.5), Color32::WHITE)
            .size()
            .x
            + 24.0;
        if let Some(slot) = self.col_widths.get_mut(col) {
            *slot = width.clamp(48.0, 480.0);
        }
    }

    pub fn grid_view(&mut self, ui: &mut Ui) {
        self.ensure_table_ready();
        self.refresh_visible();
        let p = self.pal();
        if self.doc.table().is_none() {
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                ui.spinner();
                ui.label("Parsing…");
            });
            return;
        }
        self.ensure_widths(ui);
        let cols = self.display_columns();
        let total_w: f32 = self.col_widths.iter().sum();
        let rows = self.visible.len();

        // Header strip (offset mirrors the body scroll from last frame).
        let header_rect =
            Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), HEADER_H));
        ui.allocate_rect(header_rect, Sense::hover());
        let painter = ui.painter_at(header_rect);
        painter.rect_filled(header_rect, CornerRadius::ZERO, p.panel2);
        painter.rect_filled(
            Rect::from_min_size(header_rect.min, Vec2::new(GUTTER_W, HEADER_H)),
            CornerRadius::ZERO,
            p.panel2,
        );
        let mut header_action: Option<HeaderAction> = None;
        {
            let clip = Rect::from_min_max(
                Pos2::new(header_rect.left() + GUTTER_W, header_rect.top()),
                header_rect.max,
            );
            let hp = ui.painter_at(clip);
            let mut x = header_rect.left() + GUTTER_W - self.scroll_offset.x;
            let Some(table) = self.doc.table() else {
                return;
            };
            for col in 0..cols {
                let w = self.col_widths[col];
                let cell =
                    Rect::from_min_size(Pos2::new(x, header_rect.top()), Vec2::new(w, HEADER_H));
                if cell.right() > clip.left() && cell.left() < clip.right() {
                    let is_filtered = self.filter.as_ref().is_some_and(|f| f.column == col);
                    hp.rect_filled(cell, CornerRadius::ZERO, p.panel2);
                    if is_filtered {
                        hp.rect_filled(
                            Rect::from_min_size(
                                Pos2::new(cell.left(), cell.bottom() - 2.0),
                                Vec2::new(w, 2.0),
                            ),
                            CornerRadius::ZERO,
                            p.accent,
                        );
                    }
                    hp.line_segment(
                        [cell.right_top(), cell.right_bottom()],
                        Stroke::new(1.0, p.border),
                    );
                    let name = table.header_name(&self.doc.raw, col);
                    let generic = table.header_is_generic(&self.doc.raw, col);
                    let label = if is_filtered {
                        format!("{name}  ⧩")
                    } else {
                        name
                    };
                    let galley = hp.layout_no_wrap(
                        truncate_chars(&label, 60),
                        self.data_font(12.5),
                        if generic { p.muted } else { p.text },
                    );
                    let text_pos =
                        Pos2::new(cell.left() + 10.0, cell.center().y - galley.size().y / 2.0);
                    hp.with_clip_rect(cell.shrink2(Vec2::new(4.0, 0.0)))
                        .galley(text_pos, galley, p.text);
                    // Header click = filter; separator drag = resize,
                    // separator double-click = autofit.
                    let sep_rect = Rect::from_min_size(
                        Pos2::new(cell.right() - 4.0, cell.top()),
                        Vec2::new(8.0, HEADER_H),
                    );
                    let sep_resp = ui.interact(
                        sep_rect,
                        Id::unique(("col-sep", col)),
                        Sense::click_and_drag(),
                    );
                    if sep_resp.double_clicked() {
                        header_action = Some(HeaderAction::Autofit(col));
                    } else if sep_resp.dragged() {
                        let delta = sep_resp.drag_delta().x;
                        if delta != 0.0 {
                            header_action = Some(HeaderAction::Resize(col, delta));
                        }
                    }
                    if sep_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    }
                    let head_resp = ui.interact(
                        cell.shrink2(Vec2::new(5.0, 0.0)),
                        Id::unique(("col-head", col)),
                        Sense::click(),
                    );
                    if head_resp.clicked() {
                        header_action = Some(HeaderAction::Filter(col, cell.left_bottom()));
                    }
                    head_resp.context_menu(|ui| {
                        if ui.button("Filter this column…").clicked() {
                            header_action = Some(HeaderAction::Filter(col, cell.left_bottom()));
                            ui.close();
                        }
                        if ui.button("Fit column width").clicked() {
                            header_action = Some(HeaderAction::Autofit(col));
                            ui.close();
                        }
                    });
                }
                x += w;
            }
            painter.line_segment(
                [header_rect.left_bottom(), header_rect.right_bottom()],
                Stroke::new(1.0, p.border),
            );
        }
        match header_action {
            Some(HeaderAction::Autofit(col)) => self.autofit_column(ui, col),
            Some(HeaderAction::Resize(col, delta)) => {
                if let Some(slot) = self.col_widths.get_mut(col) {
                    *slot = (*slot + delta).clamp(40.0, 800.0);
                }
            }
            Some(HeaderAction::Filter(col, anchor)) => {
                let input = if let Some(f) = &self.filter {
                    if f.column == col {
                        f.value.clone()
                    } else {
                        String::new()
                    }
                } else if let Some((record_idx, sel_col)) = self.selected_record_col() {
                    if sel_col == col {
                        self.doc
                            .table()
                            .map(|t| t.value(&self.doc.raw, record_idx, col).to_owned())
                            .unwrap_or_default()
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };
                self.dialog = Dialog::Filter {
                    column: col,
                    input,
                    anchor,
                    count_cache: (u64::MAX, String::new(), 0),
                };
            }
            None => {}
        }

        // Body: gutter + virtualised cells.
        self.grid_body_min = ui.cursor().min;
        let body_height = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            // Row-number gutter (original record indices).
            let gutter_rect =
                Rect::from_min_size(ui.cursor().min, Vec2::new(GUTTER_W, body_height));
            ui.allocate_rect(gutter_rect, Sense::hover());
            let gp = ui.painter_at(gutter_rect);
            gp.rect_filled(gutter_rect, CornerRadius::ZERO, p.panel2);
            let first_row = (self.scroll_offset.y / ROW_H).floor().max(0.0) as usize;
            let visible_rows = (body_height / ROW_H).ceil() as usize + 2;
            for i in 0..visible_rows {
                let row = first_row + i;
                if row >= rows {
                    break;
                }
                let y = gutter_rect.top() + row as f32 * ROW_H - self.scroll_offset.y;
                let record_idx = self.visible[row];
                let galley =
                    gp.layout_no_wrap(record_idx.to_string(), FontId::monospace(12.0), p.muted);
                let pos = Pos2::new(
                    gutter_rect.right() - 8.0 - galley.size().x,
                    y + (ROW_H - galley.size().y) / 2.0,
                );
                gp.galley(pos, galley, p.muted);
            }
            gp.line_segment(
                [gutter_rect.right_top(), gutter_rect.right_bottom()],
                Stroke::new(1.0, p.border),
            );

            // Cells.
            let mut cell_action: Option<CellAction> = None;
            let scroll_to = self.scroll_to_selection;
            let selection = self.selection;
            let editing_pos = self
                .editing
                .as_ref()
                .filter(|e| !e.multiline)
                .map(|e| (e.record_idx, e.col));
            let Some(table) = self.doc.table() else {
                return;
            };
            let output = ScrollArea::both()
                .id_salt("grid_scroll")
                .auto_shrink([false, false])
                .show_viewport(ui, |ui, viewport| {
                    let content_size = Vec2::new(total_w.max(1.0), rows as f32 * ROW_H);
                    let (content_rect, _) = ui.allocate_exact_size(content_size, Sense::hover());
                    let origin = content_rect.min;
                    // viewport is in content coordinates.
                    let first_row = (viewport.top() / ROW_H).floor().max(0.0) as usize;
                    let last_row = ((viewport.bottom() / ROW_H).ceil() as usize).min(rows);
                    // Visible column range.
                    let mut col_starts = Vec::with_capacity(cols);
                    let mut acc = 0.0;
                    for w in &self.col_widths {
                        col_starts.push(acc);
                        acc += w;
                    }
                    let painter = ui.painter();
                    for row in first_row..last_row {
                        let record_idx = self.visible[row];
                        let record_id = table.records[record_idx].id;
                        let y = origin.y + row as f32 * ROW_H;
                        for col in 0..cols {
                            let cx = origin.x + col_starts[col];
                            let w = self.col_widths[col];
                            if cx + w < origin.x + viewport.left()
                                || cx > origin.x + viewport.right()
                            {
                                continue;
                            }
                            let cell = Rect::from_min_size(Pos2::new(cx, y), Vec2::new(w, ROW_H));
                            let is_selected = selection == Some((row, col));
                            let highlight = self.grid_hl.get(record_id, col as u32);
                            let resp = ui.interact(
                                cell,
                                Id::unique(("cell", record_idx, col)),
                                Sense::click(),
                            );
                            let (fill, text_color) = match highlight {
                                Some(color) => highlight_colors(color, self.dark),
                                None => {
                                    let base = if resp.hovered() {
                                        p.hover
                                    } else if is_selected {
                                        p.selected
                                    } else if row % 2 == 1 {
                                        p.zebra
                                    } else {
                                        p.row_base
                                    };
                                    (base, p.text)
                                }
                            };
                            painter.rect_filled(cell, CornerRadius::ZERO, fill);
                            painter.line_segment(
                                [cell.right_top(), cell.right_bottom()],
                                Stroke::new(1.0, p.border),
                            );
                            if is_selected {
                                painter.rect_stroke(
                                    cell.shrink(1.0),
                                    CornerRadius::ZERO,
                                    Stroke::new(2.0, p.accent),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let value = table.value(&self.doc.raw, record_idx, col);
                            if !value.is_empty() && editing_pos != Some((record_idx, col)) {
                                let flat = flatten(value);
                                let display = truncate_for_cell(&flat, w, self.data_font(13.5), ui);
                                let galley = painter.layout_no_wrap(
                                    display,
                                    self.data_font(13.5),
                                    text_color,
                                );
                                let pos = Pos2::new(
                                    cell.left() + 10.0,
                                    cell.center().y - galley.size().y / 2.0,
                                );
                                painter
                                    .with_clip_rect(cell.shrink2(Vec2::new(4.0, 0.0)))
                                    .galley(pos, galley, text_color);
                                if value.chars().count() > 60 || value.contains('\n') {
                                    resp.clone().on_hover_text(truncate_chars(value, 2000));
                                }
                            }
                            if resp.double_clicked() {
                                cell_action = Some(CellAction::Edit(row, col));
                            } else if resp.clicked() {
                                cell_action = Some(CellAction::Select(row, col));
                            }
                            resp.context_menu(|ui| {
                                cell_action = Some(CellAction::Select(row, col));
                                ui.menu_button("Highlight", |ui| {
                                    for (i, color) in HighlightColor::ALL.into_iter().enumerate() {
                                        ui.horizontal(|ui| {
                                            let (r, _) = ui.allocate_exact_size(
                                                Vec2::splat(14.0),
                                                Sense::hover(),
                                            );
                                            ui.painter().circle_filled(
                                                r.center(),
                                                6.0,
                                                highlight_dot(color),
                                            );
                                            if ui
                                                .button(format!(
                                                    "{}  Ctrl+{}",
                                                    capitalize(color.name()),
                                                    i + 1
                                                ))
                                                .clicked()
                                            {
                                                cell_action =
                                                    Some(CellAction::Highlight(row, col, color));
                                                ui.close();
                                            }
                                        });
                                    }
                                    ui.separator();
                                    if ui.button("Remove highlight  Ctrl+0").clicked() {
                                        cell_action = Some(CellAction::RemoveHighlight(row, col));
                                        ui.close();
                                    }
                                });
                                if ui.button("Highlight all matching…").clicked() {
                                    cell_action = Some(CellAction::HighlightAll(row, col));
                                    ui.close();
                                }
                                if ui.button("Column cells not containing…").clicked() {
                                    cell_action = Some(CellAction::ColumnRule(col));
                                    ui.close();
                                }
                                ui.separator();
                                if ui.button("Remove all highlights").clicked() {
                                    cell_action = Some(CellAction::RemoveAllHighlights);
                                    ui.close();
                                }
                            });
                        }
                    }
                    if scroll_to {
                        if let Some((row, col)) = selection {
                            if row < rows && col < cols {
                                let cell = Rect::from_min_size(
                                    Pos2::new(
                                        origin.x + col_starts[col],
                                        origin.y + row as f32 * ROW_H,
                                    ),
                                    Vec2::new(self.col_widths[col], ROW_H),
                                );
                                ui.scroll_to_rect(cell, Some(Align::Center));
                            }
                        }
                    }
                });
            self.scroll_offset = output.state.clamped_offset();
            self.scroll_to_selection = false;
            match cell_action {
                Some(CellAction::Select(row, col)) => {
                    self.selection = Some((row, col));
                }
                Some(CellAction::Edit(row, col)) => {
                    self.selection = Some((row, col));
                    self.start_cell_edit(row, col);
                }
                Some(CellAction::Highlight(row, col, color)) => {
                    self.selection = Some((row, col));
                    self.apply_highlight(color);
                }
                Some(CellAction::RemoveHighlight(row, col)) => {
                    self.selection = Some((row, col));
                    self.remove_highlight();
                }
                Some(CellAction::HighlightAll(row, col)) => {
                    self.selection = Some((row, col));
                    self.dialog = Dialog::HighlightAll {
                        color: HighlightColor::Yellow,
                    };
                }
                Some(CellAction::ColumnRule(col)) => {
                    self.dialog = Dialog::ColumnRule {
                        column: col,
                        input: String::new(),
                        color: HighlightColor::Red,
                        count_cache: (u64::MAX, String::new(), 0),
                    };
                }
                Some(CellAction::RemoveAllHighlights) => {
                    self.remove_all_highlights();
                }
                None => {}
            }
        });

        if rows == 0 {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                if self.filter.is_some() {
                    ui.label(RichText::new("No rows match this filter.").color(p.muted));
                    if ui.button("Clear filter").clicked() {
                        self.filter = None;
                        self.visible_stale = true;
                        self.refresh_visible();
                    }
                } else if self.doc.table().is_some_and(|t| !t.records.is_empty()) {
                    ui.label(RichText::new("No data rows.").color(p.muted));
                }
            });
        }
        self.grid_keyboard(ui);
        self.inline_editor(ui);
    }

    fn start_cell_edit(&mut self, row: usize, col: usize) {
        let Some(&record_idx) = self.visible.get(row) else {
            return;
        };
        let value = self
            .doc
            .table()
            .map(|t| t.value(&self.doc.raw, record_idx, col).to_owned())
            .unwrap_or_default();
        let multiline = value.contains('\n') || value.chars().count() > 80;
        self.editing = Some(EditState {
            record_idx,
            col,
            buffer: value,
            multiline,
            focus_done: false,
        });
    }

    fn inline_editor(&mut self, ui: &mut Ui) {
        // Multiline / long-cell editor as a popover window.
        let Some(edit) = &self.editing else {
            return;
        };
        if !edit.multiline {
            self.inline_singleline_editor(ui);
            return;
        }
        let record_idx = edit.record_idx;
        let col = edit.col;
        let mut buffer = edit.buffer.clone();
        let mut focus_done = edit.focus_done;
        let mut outcome: Option<bool> = None; // Some(true)=save
        Window::new("Edit cell")
            .collapsible(false)
            .resizable(true)
            .default_width(480.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ui.ctx(), |ui| {
                let resp = ui.add(
                    TextEdit::multiline(&mut buffer)
                        .id_salt(Id::unique("cell_editor_multi"))
                        .font(self.data_font(13.5))
                        .desired_rows(6)
                        .desired_width(f32::INFINITY),
                );
                if !focus_done {
                    resp.request_focus();
                    select_all_text(ui.ctx(), Id::unique("cell_editor_multi"), &buffer);
                    focus_done = true;
                }
                if buffer.chars().count() > MAX_CELL_DISPLAY_CHARS {
                    ui.label(
                        RichText::new(format!(
                            "Cell has {} characters. The full text is kept; \
                             the Grid only truncates for display.",
                            buffer.chars().count()
                        ))
                        .small()
                        .color(self.pal().warn),
                    );
                }
                ui.horizontal(|ui| {
                    if ui.button("Save cell (Ctrl+Enter)").clicked() {
                        outcome = Some(true);
                    }
                    if ui.button("Cancel (Esc)").clicked() {
                        outcome = Some(false);
                    }
                });
            });
        if ui.input(|i| i.modifiers.ctrl && i.key_pressed(Key::Enter)) {
            outcome = Some(true);
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            outcome = Some(false);
        }
        match outcome {
            Some(true) => {
                self.editing = None;
                self.commit_cell_edit(record_idx, col, buffer);
            }
            Some(false) => {
                self.editing = None;
            }
            None => {
                if let Some(edit) = &mut self.editing {
                    edit.buffer = buffer;
                    edit.focus_done = focus_done;
                }
            }
        }
    }

    fn grid_keyboard(&mut self, ui: &mut Ui) {
        if self.editing.is_some()
            || !matches!(self.dialog, Dialog::None)
            || self.search.input_focused
        {
            return;
        }
        let rows = self.visible.len();
        let cols = self.display_columns();
        if rows == 0 || cols == 0 {
            return;
        }
        let (mut row, mut col) = self.selection.unwrap_or((0, 0));
        let mut moved = false;
        let mut start_edit = false;
        ui.input(|i| {
            if i.key_pressed(Key::ArrowDown) {
                row = (row + 1).min(rows - 1);
                moved = true;
            }
            if i.key_pressed(Key::ArrowUp) {
                row = row.saturating_sub(1);
                moved = true;
            }
            if i.key_pressed(Key::ArrowRight) {
                col = (col + 1).min(cols - 1);
                moved = true;
            }
            if i.key_pressed(Key::ArrowLeft) {
                col = col.saturating_sub(1);
                moved = true;
            }
            if i.key_pressed(Key::Home) {
                if i.modifiers.ctrl {
                    row = 0;
                }
                col = 0;
                moved = true;
            }
            if i.key_pressed(Key::End) {
                if i.modifiers.ctrl {
                    row = rows - 1;
                }
                col = cols - 1;
                moved = true;
            }
            if i.key_pressed(Key::PageDown) {
                row = (row + 20).min(rows - 1);
                moved = true;
            }
            if i.key_pressed(Key::PageUp) {
                row = row.saturating_sub(20);
                moved = true;
            }
            if i.key_pressed(Key::Enter) || i.key_pressed(Key::F2) {
                start_edit = true;
            }
        });
        if moved {
            self.selection = Some((row, col));
            self.scroll_to_selection = true;
        }
        if start_edit {
            self.selection = Some((row, col));
            self.start_cell_edit(row, col);
        }
    }

    /// Refresh the read-only raw preview when the document changed
    /// since it was taken (QA M5: it used to show the previous
    /// document forever).
    pub fn ensure_raw_preview(&mut self) {
        if self.raw_preview_generation != self.doc.generation {
            let mut end = 500_000.min(self.doc.raw.len());
            while end > 0 && !self.doc.raw.is_char_boundary(end) {
                end -= 1;
            }
            self.raw_preview = self.doc.raw[..end].to_owned();
            self.raw_preview_generation = self.doc.generation;
        }
    }

    pub fn raw_view(&mut self, ui: &mut Ui) {
        let p = self.pal();
        if self.doc.raw.len() > RAW_PREVIEW_BYTES {
            // Trap 1 for very large files: read-only preview instead of a
            // frozen editor. Full data stays in the document.
            self.ensure_raw_preview();
            let mut preview = self.raw_preview.clone();
            ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add(
                        TextEdit::multiline(&mut preview)
                            .font(self.data_font(13.5))
                            .desired_width(f32::INFINITY)
                            .interactive(false),
                    );
                });
            return;
        }
        self.raw_preview.clear();
        self.raw_preview_generation = u64::MAX;

        let highlights_active =
            !self.raw_hl.is_empty() && self.doc.raw.len() <= RAW_HIGHLIGHT_MAX_BYTES;
        if !self.raw_hl.is_empty() && self.doc.raw.len() > RAW_HIGHLIGHT_MAX_BYTES {
            ui.label(
                RichText::new(
                    "Raw highlights are hidden in files this large; \
                     search and replace still work.",
                )
                .small()
                .color(p.warn),
            );
        }

        // Apply a pending search selection before the editor renders.
        let editor_id = Id::unique("raw_editor");
        if let Some(char_range) = self.pending_raw_selection.take() {
            let mut state =
                egui::text_edit::TextEditState::load(ui.ctx(), editor_id).unwrap_or_default();
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(char_range.start),
                    egui::text::CCursor::new(char_range.end),
                )));
            state.store(ui.ctx(), editor_id);
            ui.ctx().memory_mut(|m| m.request_focus(editor_id));
        }

        // Snapshot for highlight adjustment and for deciding whether
        // the edit is structural (grid highlights / undo, QA B1/M2).
        let snapshot = if highlights_active
            || !self.grid_hl.is_empty()
            || !self.undo_stack.is_empty()
            || !self.redo_stack.is_empty()
        {
            Some(self.doc.raw.clone())
        } else {
            None
        };
        let wrap = self.wrap;
        let font = self.data_font(13.5);
        let text_color = p.text;
        let hl_ranges: Vec<(Range<usize>, HighlightColor)> = if highlights_active {
            self.raw_hl.ranges().to_vec()
        } else {
            Vec::new()
        };
        let dark = self.dark;
        let mut layouter = move |ui: &Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = if wrap { wrap_width } else { f32::INFINITY };
            let s = text.as_str();
            if hl_ranges.is_empty() {
                job.append(
                    s,
                    0.0,
                    egui::TextFormat {
                        font_id: font.clone(),
                        color: text_color,
                        ..Default::default()
                    },
                );
            } else {
                let mut cursor = 0usize;
                for (range, color) in &hl_ranges {
                    let start = range.start.min(s.len());
                    let end = range.end.min(s.len());
                    if start > cursor {
                        job.append(
                            &s[cursor..start],
                            0.0,
                            egui::TextFormat {
                                font_id: font.clone(),
                                color: text_color,
                                ..Default::default()
                            },
                        );
                    }
                    if end > start {
                        let (fill, fg) = highlight_colors(*color, dark);
                        job.append(
                            &s[start..end],
                            0.0,
                            egui::TextFormat {
                                font_id: font.clone(),
                                color: fg,
                                background: fill,
                                ..Default::default()
                            },
                        );
                    }
                    cursor = cursor.max(end);
                }
                if cursor < s.len() {
                    job.append(
                        &s[cursor..],
                        0.0,
                        egui::TextFormat {
                            font_id: font.clone(),
                            color: text_color,
                            ..Default::default()
                        },
                    );
                }
            }
            ui.fonts_mut(|f| f.layout_job(job))
        };

        let output = ScrollArea::both()
            .id_salt("raw_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let font_id = self.data_font(13.5);
                let desired = if self.wrap {
                    ui.available_width()
                } else {
                    f32::INFINITY
                };
                let edit = TextEdit::multiline(&mut self.doc.raw)
                    .id_salt(editor_id)
                    .font(font_id)
                    .desired_width(desired)
                    .desired_rows(40)
                    .layouter(&mut layouter);
                edit.show(ui)
            })
            .inner;

        if output.response.changed() {
            self.doc.generation += 1;
            self.doc.dirty = true;
            self.visible_stale = true;
            self.search.cache_key.0 = u64::MAX;
            let mut dropped = 0;
            if let (Some(old), true) = (&snapshot, highlights_active) {
                if let Some((edit_range, new_len)) = diff_range(old, &self.doc.raw) {
                    dropped = self.raw_hl.adjust_for_edit(edit_range, new_len);
                }
            }
            // Invalidate grid undo; clear grid highlights when the
            // edit may have shifted records (QA B1/M2). This may set
            // an info message; the raw-highlight note only replaces
            // it when nothing else was reported.
            let message_before = self.message.clone();
            self.note_raw_edited(snapshot.as_deref());
            if dropped > 0
                && self.message.as_ref().map(|m| &m.text)
                    == message_before.as_ref().map(|m| &m.text)
            {
                self.info(format!(
                    "{dropped} raw highlight(s) overlapped the edit and were removed."
                ));
            }
        }
        // Track selection + cursor for highlights and the status bar.
        if let Some(char_range) = output.state.cursor.char_range() {
            let primary: usize = char_range.primary.index.into();
            let secondary: usize = char_range.secondary.index.into();
            let range = primary.min(secondary)..primary.max(secondary);
            self.raw_char_selection = Some(range.clone());
            let cache = self.raw_cursor_cache;
            if cache.0 != self.doc.generation || cache.1 != range.start {
                let byte = char_range_to_bytes(&self.doc.raw, &(range.start..range.start));
                let before = &self.doc.raw[..byte.start.min(self.doc.raw.len())];
                let line = before.matches('\n').count() + 1;
                let col = before
                    .rsplit('\n')
                    .next()
                    .map(|s| s.chars().count() + 1)
                    .unwrap_or(1);
                self.raw_cursor_cache = (self.doc.generation, range.start, line, col);
            }
        }
        // Right-click menu in Raw (UX 5.6): highlight the selection.
        let mut menu_action: Option<MenuAction> = None;
        output.response.context_menu(|ui| {
            ui.menu_button("Highlight selection", |ui| {
                for (i, color) in HighlightColor::ALL.into_iter().enumerate() {
                    if ui
                        .button(format!("{}  Ctrl+{}", capitalize(color.name()), i + 1))
                        .clicked()
                    {
                        menu_action = Some(MenuAction::Highlight(color));
                        ui.close();
                    }
                }
            });
            if ui.button("Remove highlight  Ctrl+0").clicked() {
                menu_action = Some(MenuAction::RemoveHighlight);
                ui.close();
            }
            if ui.button("Highlight all matching…").clicked() {
                menu_action = Some(MenuAction::HighlightAll);
                ui.close();
            }
            if ui.button("Remove all highlights").clicked() {
                menu_action = Some(MenuAction::RemoveAllHighlights);
                ui.close();
            }
        });
        match menu_action {
            Some(MenuAction::Highlight(color)) => self.apply_highlight(color),
            Some(MenuAction::RemoveHighlight) => self.remove_highlight(),
            Some(MenuAction::HighlightAll) => {
                self.dialog = Dialog::HighlightAll {
                    color: HighlightColor::Yellow,
                }
            }
            Some(MenuAction::RemoveAllHighlights) => self.remove_all_highlights(),
            None => {}
        }
    }
}

enum MenuAction {
    Highlight(HighlightColor),
    RemoveHighlight,
    HighlightAll,
    RemoveAllHighlights,
}

enum HeaderAction {
    Filter(usize, Pos2),
    Autofit(usize),
    Resize(usize, f32),
}

enum CellAction {
    Select(usize, usize),
    Edit(usize, usize),
    Highlight(usize, usize, HighlightColor),
    RemoveHighlight(usize, usize),
    HighlightAll(usize, usize),
    ColumnRule(usize),
    RemoveAllHighlights,
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn flatten(value: &str) -> String {
    value
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect()
}

fn truncate_chars(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_owned()
    } else {
        let mut out: String = value.chars().take(max).collect();
        out.push('…');
        out
    }
}

fn truncate_for_cell(value: &str, cell_width: f32, font: FontId, ui: &Ui) -> String {
    let max_chars = ((cell_width - 16.0) / 7.0).max(1.0) as usize;
    let capped: String = value.chars().take(4095).collect();
    if capped.chars().count() <= max_chars {
        return capped;
    }
    // Binary-search the longest prefix that fits, then add an ellipsis.
    let chars: Vec<char> = capped.chars().collect();
    let budget = cell_width - 20.0;
    let mut lo = 0usize;
    let mut hi = chars.len().min(max_chars + 8);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let candidate: String = chars[..mid].iter().collect();
        let w = ui
            .painter()
            .layout_no_wrap(candidate, font.clone(), Color32::WHITE)
            .size()
            .x;
        if w <= budget {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut out: String = chars[..lo].iter().collect();
    out.push('…');
    out
}

/// Common prefix/suffix diff: the edited range in the old text and the
/// length of its replacement in the new text.
fn diff_range(old: &str, new: &str) -> Option<(Range<usize>, usize)> {
    if old == new {
        return None;
    }
    let old_b = old.as_bytes();
    let new_b = new.as_bytes();
    let mut prefix = 0;
    while prefix < old_b.len().min(new_b.len()) && old_b[prefix] == new_b[prefix] {
        prefix += 1;
    }
    while prefix > 0 && (!old.is_char_boundary(prefix) || !new.is_char_boundary(prefix)) {
        prefix -= 1;
    }
    let mut suffix = 0;
    while suffix < (old_b.len() - prefix).min(new_b.len() - prefix)
        && old_b[old_b.len() - 1 - suffix] == new_b[new_b.len() - 1 - suffix]
    {
        suffix += 1;
    }
    while suffix > 0
        && (!old.is_char_boundary(old_b.len() - suffix)
            || !new.is_char_boundary(new_b.len() - suffix))
    {
        suffix += 1;
        if suffix > old_b.len() - prefix {
            suffix = old_b.len() - prefix;
            break;
        }
    }
    let old_range = prefix..old_b.len() - suffix;
    let new_len = new_b.len() - suffix - prefix;
    Some((old_range, new_len))
}

// ---------- UI: inline editor + dialogs ----------

impl App {
    fn inline_singleline_editor(&mut self, ui: &mut Ui) {
        let Some(edit) = &self.editing else {
            return;
        };
        let (record_idx, col) = (edit.record_idx, edit.col);
        let Some(row) = self.visible.iter().position(|&r| r == record_idx) else {
            self.editing = None;
            return;
        };
        let col_x: f32 = self.col_widths.iter().take(col).sum();
        let width = self.col_widths.get(col).copied().unwrap_or(120.0);
        let rect = Rect::from_min_size(
            Pos2::new(
                self.grid_body_min.x + GUTTER_W + col_x - self.scroll_offset.x,
                self.grid_body_min.y + row as f32 * ROW_H - self.scroll_offset.y,
            ),
            Vec2::new(width.max(120.0), ROW_H),
        );
        let mut buffer = edit.buffer.clone();
        let mut focus_done = edit.focus_done;
        let resp = ui.put(
            rect,
            TextEdit::singleline(&mut buffer)
                .id_salt(Id::unique("cell_editor_single"))
                .font(self.data_font(13.5))
                .desired_width(width.max(120.0)),
        );
        if !focus_done {
            resp.request_focus();
            select_all_text(ui.ctx(), Id::unique("cell_editor_single"), &buffer);
            focus_done = true;
        }
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        let tab = ui.input(|i| i.key_pressed(Key::Tab));
        let escape = ui.input(|i| i.key_pressed(Key::Escape));
        if escape {
            self.editing = None;
        } else if enter || tab {
            self.editing = None;
            self.commit_cell_edit(record_idx, col, buffer);
            if tab {
                let cols = self.display_columns();
                if col + 1 < cols {
                    self.selection = Some((row, col + 1));
                } else if row + 1 < self.visible.len() {
                    self.selection = Some((row + 1, 0));
                }
                self.scroll_to_selection = true;
            }
        } else if let Some(edit) = &mut self.editing {
            edit.buffer = buffer;
            edit.focus_done = focus_done;
        }
    }

    pub fn dialogs(&mut self, ui: &mut Ui) {
        if matches!(self.dialog, Dialog::None) {
            return;
        }
        let p = self.pal();
        // Modal backdrop: dim + absorb clicks.
        let screen = ui.ctx().content_rect();
        let backdrop = ui.ctx().layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            Id::unique("dialog_backdrop"),
        ));
        backdrop.rect_filled(screen, CornerRadius::ZERO, Color32::from_black_alpha(120));
        let mut close = false;
        // Take the dialog out to avoid borrow conflicts; put it back if
        // it stays open.
        let dialog = std::mem::replace(&mut self.dialog, Dialog::None);
        let mut reopen: Option<Dialog> = None;
        match dialog {
            Dialog::None => {}
            Dialog::Confirm(action) => {
                let name = self.doc.display_name();
                Window::new("Unsaved changes")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label(format!("Save changes to \"{name}\"?"));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Save").clicked() {
                                if self.save_then(Some(action.clone())) {
                                    self.perform_action(action.clone());
                                    close = true;
                                } else if matches!(self.dialog, Dialog::None) {
                                    // Save failed/cancelled without
                                    // opening another dialog: stay here.
                                    // (A lossy-save confirmation carries
                                    // the action itself.)
                                    reopen = Some(Dialog::Confirm(action.clone()));
                                } else {
                                    close = true;
                                }
                            }
                            if ui.button("Don't save").clicked() {
                                self.perform_action(action.clone());
                                close = true;
                            }
                            if ui.button("Cancel").clicked() {
                                close = true;
                            }
                        });
                    });
                if !close && reopen.is_none() {
                    reopen = Some(Dialog::Confirm(action));
                }
            }
            Dialog::ConfirmReplaceAll { count } => {
                Window::new("Replace all")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label(format!(
                            "Replace {count} occurrences? This is one undo step."
                        ));
                        ui.horizontal(|ui| {
                            if ui.button("Replace all").clicked() {
                                self.do_replace_all();
                                close = true;
                            }
                            if ui.button("Cancel").clicked() {
                                close = true;
                            }
                        });
                    });
                if !close {
                    reopen = Some(Dialog::ConfirmReplaceAll { count });
                }
            }
            Dialog::ConfirmLossySave {
                path,
                adopt_path,
                then,
            } => {
                let n = self.doc.decode_report.invalid_sequences;
                let name = file_name(&path);
                let mut confirmed = false;
                Window::new("Invalid bytes will be replaced")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label(format!(
                            "This document contains {n} invalid sequence(s) shown \
                             as \u{FFFD}. Saving to \"{name}\" writes \u{FFFD} in \
                             their place; the original bytes cannot be recovered \
                             from the saved file."
                        ));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Save anyway").clicked() {
                                confirmed = true;
                                close = true;
                            }
                            if ui.button("Cancel").clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                close = true;
                            }
                        });
                    });
                if confirmed {
                    if self.confirm_lossy_save(path.clone(), adopt_path) {
                        if let Some(action) = then.clone() {
                            self.perform_action(action);
                        }
                    }
                } else if !close {
                    reopen = Some(Dialog::ConfirmLossySave {
                        path,
                        adopt_path,
                        then,
                    });
                }
            }
            Dialog::ConfirmLargeOpen {
                path,
                fields_est,
                table_mb_est,
            } => {
                let name = file_name(&path);
                let mut confirmed = false;
                Window::new("Very dense file")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label(format!(
                            "\"{name}\" looks like up to {fields_est} fields \
                             (about {table_mb_est} MB of field tables alone). \
                             Opening it may use a lot of memory."
                        ));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Open anyway").clicked() {
                                confirmed = true;
                                close = true;
                            }
                            if ui.button("Cancel").clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                close = true;
                            }
                        });
                    });
                if confirmed {
                    self.open_path_confirmed(path.clone(), true);
                } else if !close {
                    reopen = Some(Dialog::ConfirmLargeOpen {
                        path,
                        fields_est,
                        table_mb_est,
                    });
                }
            }
            Dialog::Error { title, body } => {
                Window::new(&title)
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label(RichText::new(&body).color(p.text));
                        ui.add_space(8.0);
                        if ui.button("OK").clicked() {
                            close = true;
                        }
                    });
                if !close {
                    reopen = Some(Dialog::Error { title, body });
                }
            }
            Dialog::Filter {
                column,
                mut input,
                anchor,
                mut count_cache,
            } => {
                let header = self
                    .doc
                    .table()
                    .map(|t| t.header_name(&self.doc.raw, column))
                    .unwrap_or_default();
                if count_cache.0 != self.doc.generation || count_cache.1 != input {
                    let matches = self
                        .doc
                        .table()
                        .map(|t| count_filter(&self.doc.raw, t, column, &input))
                        .unwrap_or(0);
                    count_cache = (self.doc.generation, input.clone(), matches);
                }
                let matches = count_cache.2;
                let total = self.total_rows();
                let mut apply = false;
                let mut clear = false;
                Window::new(format!("Filter \"{header}\""))
                    .collapsible(false)
                    .resizable(false)
                    .fixed_pos(anchor)
                    .show(ui.ctx(), |ui| {
                        let resp = ui.add(
                            TextEdit::singleline(&mut input)
                                .hint_text("Exact value…")
                                .desired_width(220.0),
                        );
                        resp.request_focus();
                        if matches == 0 {
                            ui.label(
                                RichText::new("No rows match this exact value.")
                                    .color(p.warn)
                                    .small(),
                            );
                        } else {
                            ui.label(
                                RichText::new(format!("{matches} of {total} rows match"))
                                    .color(p.muted)
                                    .small(),
                            );
                        }
                        ui.label(
                            RichText::new("Exact match, case-insensitive.")
                                .color(p.faint)
                                .small(),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Apply filter").clicked()
                                || ui.input(|i| i.key_pressed(Key::Enter))
                            {
                                apply = true;
                            }
                            if self.filter.as_ref().is_some_and(|f| f.column == column)
                                && ui.button("Clear filter").clicked()
                            {
                                clear = true;
                            }
                            if ui.button("Cancel").clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                close = true;
                            }
                        });
                    });
                if apply {
                    self.filter = Some(Filter {
                        column,
                        value: input,
                    });
                    self.visible_stale = true;
                    self.refresh_visible();
                    self.selection = if self.visible.is_empty() {
                        None
                    } else {
                        Some((0, column))
                    };
                    close = true;
                } else if clear {
                    self.filter = None;
                    self.visible_stale = true;
                    self.refresh_visible();
                    close = true;
                } else if !close {
                    reopen = Some(Dialog::Filter {
                        column,
                        input,
                        anchor,
                        count_cache,
                    });
                }
            }
            Dialog::CustomDelimiter { mut input } => {
                let validation = validate_custom_delimiter(&input);
                let mut apply = false;
                Window::new("Custom delimiter")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 60.0))
                    .show(ui.ctx(), |ui| {
                        ui.label("One character, for example | or §:");
                        let resp = ui.add(
                            TextEdit::singleline(&mut input)
                                .hint_text("One character")
                                .desired_width(120.0),
                        );
                        resp.request_focus();
                        if let Err(e) = &validation {
                            if !input.is_empty() {
                                ui.label(RichText::new(e).color(p.danger).small());
                            }
                        }
                        ui.horizontal(|ui| {
                            let enabled = validation.is_ok();
                            if ui
                                .add_enabled(enabled, egui::Button::new("Apply"))
                                .clicked()
                                || (enabled && ui.input(|i| i.key_pressed(Key::Enter)))
                            {
                                apply = true;
                            }
                            if ui.button("Cancel").clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                close = true;
                            }
                        });
                    });
                if apply {
                    if let Ok(delim) = validation {
                        self.set_delimiter(delim);
                    }
                    close = true;
                } else if !close {
                    reopen = Some(Dialog::CustomDelimiter { input });
                }
            }
            Dialog::ColumnRule {
                column,
                mut input,
                mut color,
                mut count_cache,
            } => {
                let header = self
                    .doc
                    .table()
                    .map(|t| t.header_name(&self.doc.raw, column))
                    .unwrap_or_default();
                let total = self.total_rows();
                if count_cache.0 != self.doc.generation || count_cache.1 != input {
                    let n = self
                        .doc
                        .table()
                        .map(|t| column_rule_matches(&self.doc.raw, t, column, &input).len())
                        .unwrap_or(0);
                    count_cache = (self.doc.generation, input.clone(), n);
                }
                let will_mark = count_cache.2;
                let mut apply = false;
                Window::new("Highlight column cells")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label(format!(
                            "In column \"{header}\", mark cells that do not contain:"
                        ));
                        let resp = ui.add(
                            TextEdit::singleline(&mut input)
                                .hint_text("Text…")
                                .desired_width(240.0),
                        );
                        resp.request_focus();
                        ui.horizontal(|ui| {
                            ui.label("Colour:");
                            for c in HighlightColor::ALL {
                                let (rect, resp) =
                                    ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                                ui.painter()
                                    .circle_filled(rect.center(), 8.0, highlight_dot(c));
                                if c == color {
                                    ui.painter().circle_stroke(
                                        rect.center(),
                                        10.0,
                                        Stroke::new(2.0, p.accent),
                                    );
                                }
                                if resp.on_hover_text(capitalize(c.name())).clicked() {
                                    color = c;
                                }
                            }
                        });
                        let warn = will_mark == 0 || will_mark == total;
                        ui.label(
                            RichText::new(format!("{will_mark} of {total} cells will be marked."))
                                .color(if warn { p.warn } else { p.muted })
                                .small(),
                        );
                        ui.label(
                            RichText::new(
                                "Contains-check, case-insensitive. Existing \
                                 highlights in this column are overwritten.",
                            )
                            .color(p.faint)
                            .small(),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Apply").clicked() {
                                apply = true;
                            }
                            if ui.button("Cancel").clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                close = true;
                            }
                        });
                    });
                if apply {
                    if let Some(table) = self.doc.table().cloned() {
                        let n = apply_column_rule(
                            &self.doc.raw,
                            &table,
                            &mut self.grid_hl,
                            column,
                            &input,
                            color,
                        );
                        self.info(format!("Marked {n} cells in column \"{header}\"."));
                    }
                    close = true;
                } else if !close {
                    reopen = Some(Dialog::ColumnRule {
                        column,
                        input,
                        color,
                        count_cache,
                    });
                }
            }
            Dialog::HighlightAll { mut color } => {
                let description = match self.view {
                    View::Grid => match self.selected_record_col() {
                        Some((record_idx, col)) => {
                            let value = self
                                .doc
                                .table()
                                .map(|t| t.value(&self.doc.raw, record_idx, col).to_owned())
                                .unwrap_or_default();
                            format!(
                                "Mark every cell with the exact value \"{}\" \
                                 (case-insensitive). Choosing the same colour \
                                 again removes the marks.",
                                truncate_chars(&value, 60)
                            )
                        }
                        None => "Select a cell first.".to_owned(),
                    },
                    View::Raw => {
                        let term = self.highlight_all_raw_term();
                        match term {
                            Some(t) => format!(
                                "Mark every occurrence of \"{}\" in Raw. \
                                 Choosing the same colour again removes the marks.",
                                truncate_chars(&t, 60)
                            ),
                            None => "Select text or enter a search term first.".to_owned(),
                        }
                    }
                };
                let mut apply = false;
                Window::new("Highlight all matching")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label(description);
                        ui.horizontal(|ui| {
                            ui.label("Colour:");
                            for c in HighlightColor::ALL {
                                let (rect, resp) =
                                    ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                                ui.painter()
                                    .circle_filled(rect.center(), 8.0, highlight_dot(c));
                                if c == color {
                                    ui.painter().circle_stroke(
                                        rect.center(),
                                        10.0,
                                        Stroke::new(2.0, p.accent),
                                    );
                                }
                                if resp.on_hover_text(capitalize(c.name())).clicked() {
                                    color = c;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Apply").clicked() {
                                apply = true;
                            }
                            if ui.button("Cancel").clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                close = true;
                            }
                        });
                    });
                if apply {
                    self.apply_highlight_all(color);
                    close = true;
                } else if !close {
                    reopen = Some(Dialog::HighlightAll { color });
                }
            }
            Dialog::Checksum(state) => {
                let mut next_state: Option<ChecksumState> = None;
                let mut want_close = false;
                Window::new("Checksums")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        match &state {
                            ChecksumState::Computing => {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label("Computing…");
                                });
                            }
                            ChecksumState::Failed(e) => {
                                ui.label(RichText::new(e).color(p.danger));
                            }
                            ChecksumState::Done {
                                source,
                                sums,
                                copied,
                            } => {
                                ui.label(format!("Source: {source}"));
                                ui.label(
                                    RichText::new(format!("{} bytes", sums.byte_len))
                                        .color(p.muted)
                                        .small(),
                                );
                                ui.add_space(6.0);
                                for (label, hash) in
                                    [("MD5", &sums.md5_hex), ("SHA-256", &sums.sha256_hex)]
                                {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(label).monospace().color(p.muted));
                                        ui.label(RichText::new(hash).monospace().size(12.5));
                                        let btn = if *copied == Some(label) {
                                            "Copied"
                                        } else {
                                            "Copy"
                                        };
                                        if ui.button(btn).clicked() {
                                            ui.ctx().copy_text(hash.clone());
                                            next_state = Some(ChecksumState::Done {
                                                source: source.clone(),
                                                sums: sums.clone(),
                                                copied: Some(label),
                                            });
                                        }
                                    });
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(
                                        "Computed over the source shown above: \
                                     the saved file's bytes, or the buffer \
                                     exactly as Save would write it (encoding \
                                     included). MD5 is shown for compatibility, \
                                     not security.",
                                    )
                                    .color(p.faint)
                                    .small(),
                                );
                            }
                        }
                        ui.add_space(8.0);
                        if ui.button("Close").clicked() || ui.input(|i| i.key_pressed(Key::Escape))
                        {
                            want_close = true;
                        }
                    });
                if want_close {
                    close = true;
                } else {
                    reopen = Some(Dialog::Checksum(next_state.unwrap_or(state)));
                }
            }
            Dialog::Update(state) => {
                let mut open_releases = false;
                Window::new("Check for updates")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label(
                            RichText::new(
                                "CSVcoder only connects when you click Check. \
                                 No telemetry.",
                            )
                            .color(p.muted)
                            .small(),
                        );
                        ui.add_space(6.0);
                        match &state {
                            UpdateState::Checking => {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label("Checking GitHub…");
                                });
                            }
                            UpdateState::Done { text, newer } => {
                                ui.label(text);
                                if *newer && ui.button("Open release page").clicked() {
                                    open_releases = true;
                                }
                            }
                            UpdateState::Failed(e) => {
                                ui.label(RichText::new(e).color(p.warn));
                            }
                            UpdateState::Manual => {
                                ui.label(
                                    "Automatic checking is not built into this \
                                     version. Open the release page to compare \
                                     versions.",
                                );
                                if ui.button("Open release page").clicked() {
                                    open_releases = true;
                                }
                            }
                        }
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if matches!(state, UpdateState::Failed(_) | UpdateState::Done { .. })
                                && ui.button("Check again").clicked()
                            {
                                self.start_update_check();
                                close = true;
                            }
                            if ui.button("Close").clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                close = true;
                            }
                        });
                    });
                if open_releases {
                    ui.ctx().open_url(OpenUrl::new_tab(RELEASES_URL));
                }
                if !close {
                    reopen = Some(Dialog::Update(state));
                }
            }
            Dialog::Pdf {
                mut visible_only,
                mut include_highlights,
            } => {
                let visible_n = self.visible.len();
                let total = self.total_rows();
                let mut export = false;
                Window::new("Export Grid as PDF")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label("Rows:");
                        ui.radio_value(
                            &mut visible_only,
                            true,
                            format!("Visible (filtered) — {visible_n} rows"),
                        );
                        ui.radio_value(
                            &mut visible_only,
                            false,
                            format!("All rows — {total} rows"),
                        );
                        ui.checkbox(&mut include_highlights, "Include highlights");
                        let cols = self.doc.table().map(|t| t.column_count).unwrap_or(0);
                        if cols > MAX_GRID_COLUMNS {
                            ui.label(
                                RichText::new(format!(
                                    "All {cols} columns will be exported \
                                     (Grid displays the first {MAX_GRID_COLUMNS})."
                                ))
                                .color(p.warn)
                                .small(),
                            );
                        }
                        ui.label(
                            RichText::new(
                                "A4 landscape, header repeated on every page. \
                                 The PDF uses its own embedded Unicode font \
                                 (DejaVu Sans); characters it does not cover \
                                 (for example CJK) appear as boxes.",
                            )
                            .color(p.faint)
                            .small(),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Export…").clicked() {
                                export = true;
                            }
                            if ui.button("Cancel").clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                close = true;
                            }
                        });
                    });
                if export {
                    close = true;
                    self.start_pdf_export(visible_only, include_highlights);
                } else if !close {
                    reopen = Some(Dialog::Pdf {
                        visible_only,
                        include_highlights,
                    });
                }
            }
            Dialog::About => {
                Window::new("About CSVcoder")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        ui.label(RichText::new("CSVcoder").size(20.0).strong());
                        ui.label(format!("Version {VERSION} (Rust rewrite)"));
                        ui.add_space(6.0);
                        ui.label(
                            "A compact CSV viewer and editor: raw text and \
                             decoded grid, exact-match filtering, highlights \
                             that never touch your data, checksums and PDF \
                             export with Unicode.",
                        );
                        ui.label(
                            "No telemetry. The only network connection is \
                             the manual update check (Ctrl+U).",
                        );
                        ui.label(
                            RichText::new(
                                "Built with egui/eframe. PDF font: DejaVu Sans \
                                 (free licence). Highlights are visual metadata \
                                 and are never saved into your file.",
                            )
                            .color(p.muted)
                            .small(),
                        );
                        ui.add_space(8.0);
                        if ui.button("Close").clicked() || ui.input(|i| i.key_pressed(Key::Escape))
                        {
                            close = true;
                        }
                    });
                if !close {
                    reopen = Some(Dialog::About);
                }
            }
            Dialog::Shortcuts => {
                Window::new("Keyboard shortcuts")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ui.ctx(), |ui| {
                        egui::Grid::new("shortcuts_grid")
                            .num_columns(2)
                            .spacing([24.0, 4.0])
                            .show(ui, |ui| {
                                for (action, keys) in SHORTCUTS {
                                    ui.label(*action);
                                    ui.label(RichText::new(*keys).monospace().color(p.muted));
                                    ui.end_row();
                                }
                            });
                        ui.add_space(8.0);
                        if ui.button("Close").clicked() || ui.input(|i| i.key_pressed(Key::Escape))
                        {
                            close = true;
                        }
                    });
                if !close {
                    reopen = Some(Dialog::Shortcuts);
                }
            }
        }
        if !close {
            if let Some(dialog) = reopen {
                // Don't clobber a dialog opened by an action above
                // (e.g. save error, update re-check).
                if matches!(self.dialog, Dialog::None) {
                    self.dialog = dialog;
                }
            }
        }
    }

    fn highlight_all_raw_term(&self) -> Option<String> {
        if !self.search.query.is_empty() {
            return Some(self.search.query.clone());
        }
        let range = self.raw_selection_bytes()?;
        if range.is_empty() {
            return None;
        }
        self.doc.raw.get(range).map(|s| s.to_owned())
    }

    fn apply_highlight_all(&mut self, color: HighlightColor) {
        match self.view {
            View::Grid => {
                let Some((record_idx, col)) = self.selected_record_col() else {
                    self.warn("Select a cell first.");
                    return;
                };
                let Some(table) = self.doc.table().cloned() else {
                    return;
                };
                let value = table.value(&self.doc.raw, record_idx, col).to_owned();
                let (n, capped) =
                    highlight_all_exact(&self.doc.raw, &table, &mut self.grid_hl, &value, color);
                if capped {
                    self.warn(format!(
                        "Marked {n} cells (limit reached; more matches exist)."
                    ));
                } else {
                    self.info(format!("Highlighted {n} matching cells."));
                }
            }
            View::Raw => {
                let Some(term) = self.highlight_all_raw_term() else {
                    self.warn("Select text or enter a search term first.");
                    return;
                };
                if self.doc.raw.len() > RAW_HIGHLIGHT_MAX_BYTES {
                    self.warn(
                        "Raw highlights are disabled in files this large; \
                         use Grid highlights or search instead.",
                    );
                    return;
                }
                let matches = find_all(&self.doc.raw, &term, self.search.case_sensitive);
                let capped = matches.len() > MAX_HIGHLIGHT_ALL;
                let matches: Vec<_> = matches.into_iter().take(MAX_HIGHLIGHT_ALL).collect();
                // One linear merge in core (QA M1); the old
                // matches x ranges scans hung at this cap.
                let (n, removed) = self.raw_hl.toggle_all(&matches, color);
                if removed {
                    self.info(format!("Removed {n} highlights."));
                } else if capped {
                    self.warn(format!(
                        "Marked {n} occurrences (limit reached; more exist)."
                    ));
                } else {
                    self.info(format!("Highlighted {n} occurrences."));
                }
            }
        }
    }
}

/// Select the whole editor content (UX 5.3: opening a cell editor
/// selects its text, so typing replaces it).
fn select_all_text(ctx: &Context, id: Id, text: &str) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(text.chars().count()),
        )));
    state.store(ctx, id);
}

fn validate_custom_delimiter(input: &str) -> Result<char, String> {
    let mut chars = input.chars();
    let Some(c) = chars.next() else {
        return Err("Enter one character.".to_owned());
    };
    if chars.next().is_some() {
        return Err("Exactly one character, please.".to_owned());
    }
    validate_delimiter(c)
}

const SHORTCUTS: &[(&str, &str)] = &[
    (
        "New / Open / Save / Save As",
        "Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+Shift+S",
    ),
    (
        "Find in Raw / Find in Grid / Replace",
        "Ctrl+F / Ctrl+Shift+F / Ctrl+H",
    ),
    ("Raw view / Grid view", "Ctrl+R / Ctrl+G"),
    (
        "Highlight red / orange / yellow / green",
        "Ctrl+1 / Ctrl+2 / Ctrl+3 / Ctrl+4",
    ),
    ("Remove highlight", "Ctrl+0"),
    ("Dark mode / Word wrap", "Ctrl+D / Ctrl+W"),
    ("Checksums / Check for updates", "Ctrl+K / Ctrl+U"),
    ("Edit cell / confirm / cancel", "Enter or F2 / Enter / Esc"),
    ("Move selection", "Arrow keys, Home/End, PageUp/PageDown"),
    ("Undo / Redo (grid edits, replace)", "Ctrl+Z / Ctrl+Y"),
    ("Close search or dialog", "Esc"),
];

#[cfg(test)]
mod headless_ui_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn run_frames(app: &mut App, frames: usize) {
        let ctx = Context::default();
        app.font_availability = install_fonts(&ctx);
        ctx.set_visuals(visuals(app.dark));
        for _ in 0..frames {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1180.0, 760.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                app.top_bar(ui);
                app.context_strip(ui);
                if app.doc.is_empty() && app.view == View::Grid {
                    app.empty_state(ui);
                } else {
                    match app.view {
                        View::Grid => app.grid_view(ui),
                        View::Raw => app.raw_view(ui),
                    }
                }
                app.status_bar(ui);
                app.dialogs(ui);
            });
            output.textures_delta.clear();
        }
    }

    fn sample_app() -> App {
        let mut app = App::new_headless();
        let raw = "name,city,status\nJaap,Leek,Open\nSelina,Höringen,Closed\n\
                   \"Multi\nline\",Groningen,Open\n";
        let mut doc = Document::from_bytes(raw.as_bytes(), PathBuf::from("sample.csv"), ',');
        doc.ensure_table();
        app.install_document(doc);
        app
    }

    #[test]
    fn grid_raw_and_empty_state_render() {
        let mut app = App::new_headless();
        run_frames(&mut app, 2); // empty state
        let mut app = sample_app();
        run_frames(&mut app, 3); // grid
        app.view = View::Raw;
        run_frames(&mut app, 3); // raw
        app.dark = false;
        app.view = View::Grid;
        run_frames(&mut app, 2); // light grid
    }

    #[test]
    fn dialogs_and_search_render() {
        let mut app = sample_app();
        app.open_search(SearchScope::Grid, false);
        app.search.query = "Open".into();
        run_frames(&mut app, 2);
        app.open_search(SearchScope::Raw, true);
        run_frames(&mut app, 2);
        for dialog in [
            Dialog::About,
            Dialog::Shortcuts,
            Dialog::CustomDelimiter { input: "§".into() },
            Dialog::Filter {
                column: 2,
                input: "Open".into(),
                anchor: Pos2::new(100.0, 100.0),
                count_cache: (u64::MAX, String::new(), 0),
            },
            Dialog::ColumnRule {
                column: 2,
                input: "Open".into(),
                color: HighlightColor::Red,
                count_cache: (u64::MAX, String::new(), 0),
            },
            Dialog::HighlightAll {
                color: HighlightColor::Yellow,
            },
            Dialog::Pdf {
                visible_only: true,
                include_highlights: true,
            },
            Dialog::Confirm(PendingAction::New),
            Dialog::Error {
                title: "Couldn't open".into(),
                body: "reason".into(),
            },
            Dialog::Update(UpdateState::Manual),
            Dialog::ConfirmLossySave {
                path: PathBuf::from("legacy.csv"),
                adopt_path: false,
                then: None,
            },
            Dialog::ConfirmLargeOpen {
                path: PathBuf::from("dense.csv"),
                fields_est: 10_000_001,
                table_mb_est: 120,
            },
        ] {
            app.dialog = dialog;
            run_frames(&mut app, 2);
            app.dialog = Dialog::None;
        }
    }

    #[test]
    fn filter_highlight_edit_flow() {
        let mut app = sample_app();
        app.filter = Some(Filter {
            column: 2,
            value: "open".into(),
        });
        app.visible_stale = true;
        app.refresh_visible();
        assert_eq!(app.visible.len(), 2);
        app.selection = Some((0, 0));
        app.apply_highlight(HighlightColor::Red);
        assert_eq!(app.grid_hl.len(), 1);
        run_frames(&mut app, 2);
        // Edit the filtered cell: correct source record changes.
        let record_idx = app.visible[0];
        app.commit_cell_edit(record_idx, 0, "Jaap E.".into());
        assert!(app.doc.raw.contains("Jaap E.,Leek,Open"));
        assert!(app.doc.dirty);
        app.undo();
        assert!(app.doc.raw.contains("Jaap,Leek,Open"));
        app.redo();
        assert!(app.doc.raw.contains("Jaap E.,Leek,Open"));
        // Multiline editor renders.
        app.start_cell_edit(0, 0);
        if let Some(edit) = &mut app.editing {
            edit.multiline = true;
        }
        run_frames(&mut app, 2);
    }

    #[test]
    fn large_grid_renders_virtualised() {
        let mut raw = String::from("id,name,status\n");
        for i in 0..100_000 {
            raw.push_str(&format!("{i},Person {i},Open\n"));
        }
        let mut app = App::new_headless();
        let mut doc = Document::from_bytes(raw.as_bytes(), PathBuf::from("big.csv"), ',');
        doc.ensure_table();
        app.install_document(doc);
        let t0 = std::time::Instant::now();
        run_frames(&mut app, 5);
        eprintln!("5 headless grid frames over 100k rows: {:?}", t0.elapsed());
    }
    // ---------- QA fix round regressions ----------

    #[test]
    fn undo_after_raw_edit_cannot_corrupt() {
        // QA B1 reproduction: grid edit, raw prefix typed, Ctrl+Z used
        // to replace text at the stale offset.
        let mut app = sample_app();
        app.commit_cell_edit(1, 0, "Jaap E.".into());
        assert!(app.doc.raw.contains("Jaap E.,Leek"));
        let old = app.doc.raw.clone();
        app.doc.raw = format!("PREFIX\n{old}");
        app.doc.generation += 1;
        app.doc.dirty = true;
        app.note_raw_edited(Some(&old));
        assert!(app.undo_stack.is_empty(), "raw edit invalidates undo");
        let before = app.doc.raw.clone();
        app.undo();
        assert_eq!(app.doc.raw, before, "undo after raw edit changes nothing");
        assert!(app.doc.raw.contains("Jaap E.,Leek"));
    }

    #[test]
    fn stale_undo_entry_is_refused_not_applied() {
        // Defence in depth: even a hand-planted stale entry (range
        // content no longer matches) must not splice.
        let mut app = sample_app();
        let before = app.doc.raw.clone();
        app.undo_stack.push(UndoEntry {
            range: 0..4,
            old_text: "XXXX".into(),
            new_text: "YYYY".into(), // not what is at 0..4 ("name")
            structural: false,
        });
        app.undo();
        assert_eq!(app.doc.raw, before);
        assert!(app.undo_stack.is_empty() && app.redo_stack.is_empty());
        assert!(app.message.is_some(), "user is told");
    }

    #[test]
    fn structural_raw_edit_clears_grid_highlights() {
        // QA M2: inserting a row in Raw must not shift highlights.
        let mut app = sample_app();
        app.selection = Some((0, 0));
        app.apply_highlight(HighlightColor::Red);
        assert_eq!(app.grid_hl.len(), 1);
        // Non-structural typing keeps the highlight.
        let old = app.doc.raw.clone();
        app.doc.raw = old.replacen("Jaap", "Jaapx", 1);
        app.doc.generation += 1;
        app.note_raw_edited(Some(&old));
        assert_eq!(app.grid_hl.len(), 1, "letter edit keeps highlight");
        // Structural edit (new row on top) clears it with a message.
        let old = app.doc.raw.clone();
        app.doc.raw = format!("new,row,here\n{old}");
        app.doc.generation += 1;
        app.note_raw_edited(Some(&old));
        assert!(app.grid_hl.is_empty(), "row insert clears highlights");
        assert!(app.selection.is_none());
        let msg = app
            .message
            .as_ref()
            .map(|m| m.text.clone())
            .unwrap_or_default();
        assert!(msg.contains("highlight"), "message explains: {msg}");
    }

    #[test]
    fn replace_clears_prior_undo_and_structural_highlights() {
        let mut app = sample_app();
        app.commit_cell_edit(1, 0, "Jaap E.".into());
        app.selection = Some((0, 2));
        app.apply_highlight(HighlightColor::Green);
        assert_eq!(app.grid_hl.len(), 1);
        // Non-structural replace: highlight stays, prior undo gone.
        app.search.query = "Open".into();
        app.search.replacement = "Closed".into();
        app.do_replace_all();
        assert_eq!(app.grid_hl.len(), 1);
        assert_eq!(app.undo_stack.len(), 1, "only the replace is undoable");
        app.undo();
        assert!(app.doc.raw.contains("Jaap E.,Leek,Open"));
        app.undo(); // no older entry to misapply
        assert!(app.doc.raw.contains("Jaap E.,Leek,Open"));
        // Structural replace clears highlights.
        app.search.query = ",".into();
        app.search.replacement = ";".into();
        app.do_replace_all();
        assert!(app.grid_hl.is_empty());
    }

    #[test]
    fn cancelled_job_completion_is_ignored() {
        // QA B2: cancel, then the worker finishes anyway.
        let mut app = sample_app();
        let (id, _cancel, _progress) = app.start_job(JobKind::Open, "Loading big.csv…".into(), 10);
        assert_eq!(app.cancel_job(), Some(JobKind::Open));
        app.info("Cancelled. Your document is unchanged.");
        let before = app.doc.raw.clone();
        let mut other = Document::from_bytes(b"a,b\n9,9", PathBuf::from("other.csv"), ',');
        other.ensure_table();
        let table = other.table().cloned().unwrap();
        app.job_tx
            .send(JobMsg::ParsedOpen {
                id,
                doc: other,
                table,
            })
            .unwrap();
        app.poll_jobs(&Context::default());
        assert_eq!(app.doc.raw, before, "cancelled open must not install");
        assert_eq!(
            app.message.as_ref().map(|m| m.text.as_str()),
            Some("Cancelled. Your document is unchanged.")
        );
    }

    #[test]
    fn superseded_job_cannot_clear_or_overwrite_new_job() {
        let mut app = sample_app();
        let (old_id, old_cancel, _) = app.start_job(JobKind::Checksum, "Computing…".into(), 1);
        let (new_id, _, _) = app.start_job(JobKind::Update, "Checking…".into(), 1);
        assert!(
            old_cancel.load(Ordering::Relaxed),
            "superseded job cancelled"
        );
        app.job_tx
            .send(JobMsg::Checksums {
                id: old_id,
                source: "stale".into(),
                sums: checksums(b"x"),
            })
            .unwrap();
        app.poll_jobs(&Context::default());
        assert_eq!(app.job.as_ref().map(|j| j.id), Some(new_id));
        assert!(matches!(app.dialog, Dialog::None), "stale dialog not shown");
    }

    #[test]
    fn async_open_does_not_discard_edits_made_meanwhile() {
        let mut app = sample_app();
        let (id, _, _) = app.start_job(JobKind::Open, "Loading big.csv…".into(), 10);
        app.commit_cell_edit(1, 0, "Edited meanwhile".into());
        assert!(app.doc.dirty);
        let mut other = Document::from_bytes(b"a,b\n9,9", PathBuf::from("other.csv"), ',');
        other.ensure_table();
        let table = other.table().cloned().unwrap();
        app.job_tx
            .send(JobMsg::ParsedOpen {
                id,
                doc: other,
                table,
            })
            .unwrap();
        app.poll_jobs(&Context::default());
        assert!(app.doc.raw.contains("Edited meanwhile"));
        let msg = app
            .message
            .as_ref()
            .map(|m| m.text.clone())
            .unwrap_or_default();
        assert!(msg.contains("not opened"), "warned: {msg}");
    }

    #[test]
    fn pdf_write_respects_cancel() {
        let dir = std::env::temp_dir().join(format!("csvcoder-pdfcancel-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("out.pdf");
        let cancel = AtomicBool::new(true);
        assert!(!write_if_not_cancelled(&path, b"%PDF", &cancel).unwrap());
        assert!(!path.exists(), "cancelled export writes nothing");
        let cancel = AtomicBool::new(false);
        assert!(write_if_not_cancelled(&path, b"%PDF", &cancel).unwrap());
        assert!(path.exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn save_without_changes_never_rewrites_lossy_bytes() {
        // QA M3: windows-1252 file, Ctrl+S without edits.
        let dir = std::env::temp_dir().join(format!("csvcoder-lossy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("legacy.csv");
        let original: &[u8] = b"name,city\ncaf\xe9,Leek\n";
        std::fs::write(&path, original).unwrap();
        let mut app = App::new_headless();
        let mut doc = Document::from_bytes(original, path.clone(), ',');
        doc.ensure_table();
        assert!(doc.save_is_lossy());
        app.install_document(doc);
        assert!(app.save(), "no-change save reports success");
        assert_eq!(std::fs::read(&path).unwrap(), original, "bytes untouched");
        // After an edit, save asks first and writes nothing yet.
        app.commit_cell_edit(1, 1, "Groningen".into());
        assert!(!app.save(), "lossy save opens confirmation");
        assert!(matches!(app.dialog, Dialog::ConfirmLossySave { .. }));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        // Confirmed: writes, with the replacement character.
        assert!(app.confirm_lossy_save(path.clone(), false));
        let written = std::fs::read(&path).unwrap();
        assert!(String::from_utf8_lossy(&written).contains("Groningen"));
        assert!(String::from_utf8_lossy(&written).contains('\u{FFFD}'));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn raw_preview_follows_current_document() {
        // QA M5.
        let mut app = App::new_headless();
        let big_a = format!("a,b\n{}", "1,2\n".repeat(100));
        let mut doc = Document::from_bytes(big_a.as_bytes(), PathBuf::from("a.csv"), ',');
        doc.ensure_table();
        app.install_document(doc);
        app.ensure_raw_preview();
        assert!(app.raw_preview.starts_with("a,b"));
        let big_b = format!("x,y\n{}", "3,4\n".repeat(100));
        let mut doc = Document::from_bytes(big_b.as_bytes(), PathBuf::from("b.csv"), ',');
        doc.ensure_table();
        app.install_document(doc);
        assert!(app.raw_preview.is_empty(), "preview cleared on switch");
        app.ensure_raw_preview();
        assert!(app.raw_preview.starts_with("x,y"), "preview of B, not A");
        // A grid edit (generation bump) refreshes it too.
        app.commit_cell_edit(1, 0, "changed".into());
        app.ensure_raw_preview();
        assert!(app.raw_preview.contains("changed"));
    }

    #[test]
    fn raw_highlight_all_via_app_is_fast_and_toggles() {
        // QA M1 through the app path (1 MB of "a,").
        let mut app = App::new_headless();
        let raw = "a,".repeat(200_000);
        let mut doc = Document::from_bytes(raw.as_bytes(), PathBuf::from("dense.csv"), ',');
        doc.ensure_table();
        app.install_document(doc);
        app.view = View::Raw;
        app.search.query = "a".into();
        let t0 = std::time::Instant::now();
        app.apply_highlight_all(HighlightColor::Yellow);
        let on = t0.elapsed();
        assert_eq!(app.raw_hl.len(), 200_000);
        let t0 = std::time::Instant::now();
        app.apply_highlight_all(HighlightColor::Yellow);
        let off = t0.elapsed();
        assert!(app.raw_hl.is_empty());
        eprintln!("app raw highlight-all 200k: on {on:?}, off {off:?}");
        assert!(on.as_secs() < 5 && off.as_secs() < 5);
    }
}
