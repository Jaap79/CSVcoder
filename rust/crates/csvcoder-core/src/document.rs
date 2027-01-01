//! The document: raw text is canonical, the table is a derived view.
//! Path/encoding are only committed after a successful load, and saving
//! is atomic (temp file in the same directory + rename), fixing the
//! original's data-loss paths around failed opens and failed saves.

use crate::encoding::{decode, encode, DecodeReport, Encoding};
use crate::parser::{parse, Cancelled, Newline, Table};
use crate::serialize::{splice_cell, Splice};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

pub const MAX_FILE_BYTES: u64 = 2_000_000_000;

#[derive(Debug, Clone)]
pub struct Document {
    pub raw: String,
    pub encoding: Encoding,
    pub delimiter: char,
    pub newline: Newline,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub generation: u64,
    pub decode_report: DecodeReport,
    table: Option<Table>,
    table_generation: u64,
    table_delimiter: char,
}

impl Default for Document {
    fn default() -> Self {
        Self::new_empty(',')
    }
}

impl Document {
    pub fn new_empty(delimiter: char) -> Self {
        Document {
            raw: String::new(),
            encoding: Encoding::Utf8,
            delimiter,
            newline: Newline::Crlf,
            path: None,
            dirty: false,
            generation: 0,
            decode_report: DecodeReport::default(),
            table: None,
            table_generation: u64::MAX,
            table_delimiter: delimiter,
        }
    }

    /// Build a document from file bytes. Pure: on any failure the caller
    /// keeps its previous document untouched.
    pub fn from_bytes(bytes: &[u8], path: PathBuf, delimiter: char) -> Self {
        let (raw, report) = decode(bytes);
        let newline = Newline::detect(&raw);
        Document {
            encoding: report.encoding,
            raw,
            delimiter,
            newline,
            path: Some(path),
            dirty: false,
            generation: 0,
            decode_report: report,
            table: None,
            table_generation: u64::MAX,
            table_delimiter: delimiter,
        }
    }

    pub fn display_name(&self) -> String {
        match &self.path {
            Some(p) => p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.to_string_lossy().into_owned()),
            None => "Untitled".to_owned(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.raw.is_empty() && self.path.is_none()
    }

    pub fn table_is_current(&self) -> bool {
        self.table.is_some()
            && self.table_generation == self.generation
            && self.table_delimiter == self.delimiter
    }

    pub fn table(&self) -> Option<&Table> {
        if self.table_is_current() {
            self.table.as_ref()
        } else {
            None
        }
    }

    /// Install a table parsed elsewhere (background thread).
    pub fn install_table(&mut self, table: Table, generation: u64, delimiter: char) {
        if generation == self.generation && delimiter == self.delimiter {
            self.table = Some(table);
            self.table_generation = generation;
            self.table_delimiter = delimiter;
        }
    }

    pub fn ensure_table(&mut self) -> &Table {
        if !self.table_is_current() {
            let parsed = parse(&self.raw, self.delimiter, None, None).unwrap_or_default();
            self.table = Some(parsed);
            self.table_generation = self.generation;
            self.table_delimiter = self.delimiter;
        }
        // Invariant: installed above when missing; EMPTY_TABLE is a
        // defensive fallback that should be unreachable.
        self.table.as_ref().unwrap_or(&EMPTY_TABLE)
    }

    pub fn parse_cancellable(
        &self,
        cancel: &AtomicBool,
        progress: &dyn Fn(usize),
    ) -> Result<Table, Cancelled> {
        parse(&self.raw, self.delimiter, Some(cancel), Some(progress))
    }

    /// Raw text changed (typing, replace, undo). Table becomes stale.
    pub fn set_raw(&mut self, raw: String) {
        if raw != self.raw {
            self.raw = raw;
            self.generation += 1;
            self.dirty = true;
        }
    }

    pub fn set_delimiter(&mut self, delimiter: char) {
        if delimiter != self.delimiter {
            self.delimiter = delimiter;
            // Raw is unchanged, but the derived table is stale.
            self.generation += 1;
        }
    }

    /// Edit one cell by splicing its field span. Other bytes are
    /// untouched. The cached table's spans are shifted in place when
    /// possible so highlights/filter keep their record identity.
    pub fn edit_cell(&mut self, record_idx: usize, col: usize, new_value: &str) -> Option<Splice> {
        self.ensure_table();
        let table = self.table.take()?;
        let old_field_count = table
            .records
            .get(record_idx)
            .map(|r| r.field_count as usize)
            .unwrap_or(0);
        let splice = match splice_cell(
            &mut self.raw,
            &table,
            record_idx,
            col,
            new_value,
            self.delimiter,
        ) {
            Some(splice) => splice,
            None => {
                // Nothing changed; keep the cached table.
                self.table = Some(table);
                return None;
            }
        };
        self.generation += 1;
        self.dirty = true;
        if col < old_field_count {
            // Shift spans after the edited field; no full reparse.
            let mut table = table;
            let delta = splice.new_text.len() as isize - splice.old_text.len() as isize;
            let edited_start = splice.range_in_new.start;
            for field in table.fields.iter_mut() {
                let fstart = field.start as usize;
                if fstart == edited_start && field.len as usize == splice.old_text.len() {
                    field.len = splice.new_text.len() as u32;
                    // Decoded value: quoted text needs decoding, plain
                    // text is its own value.
                    if crate::serialize::needs_quoting(new_value, self.delimiter) {
                        if field.decoded_idx != u32::MAX {
                            if let Some(slot) = table.decoded.get_mut(field.decoded_idx as usize) {
                                *slot = new_value.into();
                            }
                        } else {
                            table.decoded.push(new_value.into());
                            field.decoded_idx = (table.decoded.len() - 1) as u32;
                        }
                    } else {
                        field.decoded_idx = u32::MAX;
                    }
                } else if fstart > edited_start {
                    field.start = (fstart as isize + delta).max(0) as u32;
                }
            }
            self.table = Some(table);
            self.table_generation = self.generation;
            self.table_delimiter = self.delimiter;
        }
        // Ragged-append path: leave table stale; next ensure_table reparses.
        Some(splice)
    }

    /// True when decoding replaced invalid bytes with U+FFFD, so the
    /// bytes Save would write differ from the file on disk even where
    /// the user changed nothing. The app must not save such a document
    /// silently (QA M3): no-op when unchanged, confirm when edited.
    pub fn save_is_lossy(&self) -> bool {
        self.decode_report.invalid_sequences > 0
    }

    /// Exact bytes Save would write (encoding + BOM preserved).
    pub fn bytes_to_save(&self) -> Vec<u8> {
        encode(&self.raw, self.encoding)
    }

    /// Atomic save to `path`. On error nothing is truncated and the
    /// caller must keep the dirty flag set.
    ///
    /// Lossy guard (QA M3) at the API level too: saving an unchanged
    /// lossy document back to its own path is a no-op (the bytes on
    /// disk stay exactly as they were), and any other lossy save is
    /// refused until the caller explicitly confirms via
    /// [`Document::save_to_lossy_confirmed`].
    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if self.save_is_lossy() {
            if !self.dirty && self.path.as_deref() == Some(path) {
                return Ok(());
            }
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "Refusing to save: {} invalid sequence(s) would be \
                     written as U+FFFD. Confirm explicitly to proceed.",
                    self.decode_report.invalid_sequences
                ),
            ));
        }
        atomic_write(path, &self.bytes_to_save())
    }

    /// Save after the user explicitly accepted that invalid source
    /// bytes become U+FFFD in the written file.
    pub fn save_to_lossy_confirmed(&self, path: &Path) -> std::io::Result<()> {
        atomic_write(path, &self.bytes_to_save())
    }
}

static EMPTY_TABLE: Table = Table {
    records: Vec::new(),
    fields: Vec::new(),
    decoded: Vec::new(),
    column_count: 0,
    diagnostics: Vec::new(),
    diagnostic_total: 0,
};

/// Atomic write: unique temp file in the same directory, fsync,
/// rename over the target. Hardening (QA M6):
/// - The temp name is short and unpredictable and created with
///   `create_new` (O_EXCL), so a pre-planted symlink at a guessed
///   temp path is never followed, and a 254-char target name works.
/// - An existing target's permissions are copied onto the temp file
///   before the rename, so mode 640 stays 640 instead of inheriting
///   the umask default. (Windows ACLs beyond the read-only flag are
///   not copied; that needs security-descriptor APIs.)
/// - If `path` itself is a symlink, its target is written (like a
///   normal editor) and the link stays a link. A dangling symlink is
///   an error, never silently replaced. Hard links are not preserved:
///   the rename gives this name a new file, other names keep the old
///   content.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    // Resolve a symlink target first; write there, keep the link.
    let target: PathBuf = match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => std::fs::canonicalize(path).map_err(|e| {
            std::io::Error::new(
                e.kind(),
                format!(
                    "\"{}\" is a symlink whose target cannot be resolved ({e}); \
                         refusing to replace the link itself.",
                    path.display()
                ),
            )
        })?,
        _ => path.to_path_buf(),
    };
    let existing_permissions = std::fs::metadata(&target).ok().map(|m| m.permissions());
    let dir = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    // Create the temp file exclusively, retrying on a name collision.
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let mut attempt = 0u32;
    let (tmp_path, mut file) = loop {
        let seq = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        // Mix pid, time and counter; unpredictability only needs to
        // defeat pre-planting, create_new does the real work.
        let rand =
            nanos ^ (u64::from(std::process::id()) << 32) ^ seq.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let tmp_path = dir.join(format!(".csvcoder-tmp-{rand:016x}"));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        // On Unix create the temp with the target's mode right away,
        // so sensitive content never sits in a world-readable temp.
        #[cfg(unix)]
        {
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            if let Some(perms) = &existing_permissions {
                options.mode(perms.mode());
            }
        }
        match options.open(&tmp_path) {
            Ok(file) => break (tmp_path, file),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && attempt < 100 => {
                attempt += 1;
                continue;
            }
            Err(e) => return Err(e),
        }
    };

    let result = (|| -> std::io::Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        if let Some(perms) = existing_permissions {
            // After writing (a read-only temp must not block the
            // write itself). Best effort on exotic filesystems; on
            // Unix/Windows this preserves mode / read-only flag.
            let _ = file.set_permissions(perms);
        }
        drop(file);
        std::fs::rename(&tmp_path, &target)?;
        // Best-effort directory fsync so the rename itself is durable.
        #[cfg(unix)]
        {
            if let Ok(dir_file) = std::fs::File::open(&dir) {
                let _ = dir_file.sync_all();
            }
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp_path);
    }
    result
}

/// Rough parse-load estimate, computed before parsing so extreme
/// field density can ask first instead of allocating blindly (QA M7:
/// 10 MB of commas is 10M fields and ~127 MB RSS). Counts are upper
/// bounds: delimiters/newlines inside quoted fields are counted too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseLoad {
    pub fields_est: usize,
    pub records_est: usize,
    /// Estimated bytes for the field/record span tables alone
    /// (12 bytes per field + 12 per record), excluding the raw text.
    pub table_bytes_est: usize,
}

/// Confirmation thresholds for opening: more than this many estimated
/// fields at under [`DENSE_BYTES_PER_FIELD`] bytes per field, or a
/// span table estimated over [`MAX_TABLE_BYTES_EST`], asks the user
/// first. A normal large file (500k x 20, ~8.7 bytes/field, ~126 MB
/// of tables) stays well under both and opens without asking.
pub const DENSE_FIELD_THRESHOLD: usize = 5_000_000;
pub const DENSE_BYTES_PER_FIELD: usize = 4;
pub const MAX_TABLE_BYTES_EST: usize = 1_000_000_000;
/// Files larger than this get a "large file" banner after opening.
pub const LARGE_FILE_BYTES: usize = 100_000_000;

pub fn estimate_parse_load(raw: &str, delimiter: char) -> ParseLoad {
    let delimiters = raw.matches(delimiter).count();
    let newlines = raw.matches('\n').count();
    let fields_est = delimiters + newlines + 1;
    let records_est = newlines + 1;
    ParseLoad {
        fields_est,
        records_est,
        table_bytes_est: fields_est * 12 + records_est * 12,
    }
}

impl ParseLoad {
    /// True when opening should ask for confirmation first.
    pub fn needs_confirmation(&self, raw_len: usize) -> bool {
        let dense = self.fields_est > DENSE_FIELD_THRESHOLD
            && raw_len < self.fields_est * DENSE_BYTES_PER_FIELD;
        dense || self.table_bytes_est > MAX_TABLE_BYTES_EST
    }
}

/// Read a file with a size guard. Errors leave the caller's document
/// completely untouched (the original overwrote the path first).
pub fn read_file_guarded(path: &Path) -> std::io::Result<Vec<u8>> {
    let meta = std::fs::metadata(path)?;
    if meta.len() > MAX_FILE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!(
                "File is {} bytes; CSVcoder refuses files over {} bytes.",
                meta.len(),
                MAX_FILE_BYTES
            ),
        ));
    }
    std::fs::read(path)
}
