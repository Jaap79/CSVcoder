//! Tolerant RFC4180-style parser producing a table of field spans into the
//! canonical raw text. Never panics or hangs on input: every loop iteration
//! consumes at least one byte, diagnostics are capped, and malformed input
//! is reported instead of silently mangled.

use std::sync::atomic::{AtomicBool, Ordering};

pub const MAX_GRID_COLUMNS: usize = 256;
pub const MAX_CELL_DISPLAY_CHARS: usize = 4095;
const MAX_DIAGNOSTICS: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticKind {
    UnterminatedQuote,
    StrayQuote,
    TextAfterClosingQuote,
    RaggedRow { expected: usize, found: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseDiagnostic {
    /// 0-based record index (0 = header record).
    pub record: usize,
    pub kind: DiagnosticKind,
}

impl ParseDiagnostic {
    pub fn describe(&self) -> String {
        match &self.kind {
            DiagnosticKind::UnterminatedQuote => {
                format!("Row {}: quoted field is never closed", self.record + 1)
            }
            DiagnosticKind::StrayQuote => {
                format!("Row {}: stray quote inside a field", self.record + 1)
            }
            DiagnosticKind::TextAfterClosingQuote => {
                format!("Row {}: text after closing quote", self.record + 1)
            }
            DiagnosticKind::RaggedRow { expected, found } => format!(
                "Row {}: {} fields, expected {}",
                self.record + 1,
                found,
                expected
            ),
        }
    }
}

/// Stable identity of a record within one parse; highlights and the filter
/// key on this, never on visible position.
pub type RecordId = u32;

#[derive(Debug, Clone, Copy)]
pub struct Field {
    /// Byte range of the raw field text (including quotes) in the document.
    pub start: u32,
    pub len: u32,
    /// Index into `Table::decoded`, or `u32::MAX` when the value is exactly
    /// the raw slice (the common, allocation-free case).
    pub decoded_idx: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct Record {
    pub id: RecordId,
    pub first_field: u32,
    pub field_count: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Table {
    pub records: Vec<Record>,
    pub fields: Vec<Field>,
    pub decoded: Vec<Box<str>>,
    pub column_count: usize,
    pub diagnostics: Vec<ParseDiagnostic>,
    /// Total diagnostics including those beyond the stored cap.
    pub diagnostic_total: usize,
}

impl Table {
    pub fn data_row_count(&self) -> usize {
        self.records.len().saturating_sub(1)
    }

    pub fn field(&self, record_idx: usize, col: usize) -> Option<&Field> {
        let record = self.records.get(record_idx)?;
        if col >= record.field_count as usize {
            return None;
        }
        self.fields.get(record.first_field as usize + col)
    }

    /// Decoded value of a cell; missing cells in ragged rows read as empty.
    pub fn value<'a>(&'a self, raw: &'a str, record_idx: usize, col: usize) -> &'a str {
        match self.field(record_idx, col) {
            None => "",
            Some(f) => self.field_value(raw, f),
        }
    }

    pub fn field_value<'a>(&'a self, raw: &'a str, field: &Field) -> &'a str {
        if field.decoded_idx != u32::MAX {
            if let Some(s) = self.decoded.get(field.decoded_idx as usize) {
                return s;
            }
        }
        let start = field.start as usize;
        let end = start.saturating_add(field.len as usize).min(raw.len());
        raw.get(start..end).unwrap_or("")
    }

    pub fn header_name(&self, raw: &str, col: usize) -> String {
        let value = self.value(raw, 0, col);
        if value.is_empty() {
            format!("Column {}", col + 1)
        } else {
            value.to_owned()
        }
    }

    pub fn header_is_generic(&self, raw: &str, col: usize) -> bool {
        self.value(raw, 0, col).is_empty()
    }
}

pub fn validate_delimiter(d: char) -> Result<char, String> {
    match d {
        '"' => Err("Delimiter cannot be a quote character.".to_owned()),
        '\r' | '\n' => Err("Delimiter cannot be a line break.".to_owned()),
        '\0' => Err("Delimiter cannot be NUL.".to_owned()),
        _ => Ok(d),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancelled;

struct DiagSink {
    list: Vec<ParseDiagnostic>,
    total: usize,
}

impl DiagSink {
    fn push(&mut self, record: usize, kind: DiagnosticKind) {
        self.total += 1;
        if self.list.len() < MAX_DIAGNOSTICS {
            self.list.push(ParseDiagnostic { record, kind });
        }
    }
}

/// Parse `raw` with `delimiter`. `progress` is called with bytes consumed
/// roughly every megabyte; `cancel` aborts cooperatively.
pub fn parse(
    raw: &str,
    delimiter: char,
    cancel: Option<&AtomicBool>,
    progress: Option<&dyn Fn(usize)>,
) -> Result<Table, Cancelled> {
    let bytes = raw.as_bytes();
    let delim = delimiter.to_string();
    let delim_bytes = delim.as_bytes();
    let mut table = Table::default();
    if raw.is_empty() {
        return Ok(table);
    }
    // Cheap capacity estimate: newline count is an upper bound on records
    // only when no quoted newlines exist; reserve is a hint, not a limit.
    let est_records = bytes.iter().filter(|&&b| b == b'\n').count() + 1;
    let _ = table.records.try_reserve(est_records.min(1_000_000));
    let _ = table
        .fields
        .try_reserve(est_records.saturating_mul(4).min(4_000_000));

    let mut diag = DiagSink {
        list: Vec::new(),
        total: 0,
    };
    let mut pos = 0usize;
    let mut record_idx = 0usize;
    let mut next_progress = 1usize << 20;

    while pos < bytes.len() {
        if pos >= next_progress {
            next_progress = pos + (1 << 20);
            if let Some(c) = cancel {
                if c.load(Ordering::Relaxed) {
                    return Err(Cancelled);
                }
            }
            if let Some(p) = progress {
                p(pos);
            }
        }
        let first_field = table.fields.len() as u32;
        let mut field_count = 0u32;
        loop {
            let (field, next, term) = parse_field(
                raw,
                bytes,
                pos,
                delim_bytes,
                record_idx,
                &mut diag,
                &mut table.decoded,
            );
            table.fields.push(field);
            field_count += 1;
            pos = next;
            match term {
                Term::Delimiter => continue,
                Term::Newline | Term::Eof => break,
            }
        }
        table.records.push(Record {
            id: record_idx as RecordId,
            first_field,
            field_count,
        });
        if field_count as usize > table.column_count {
            table.column_count = field_count as usize;
        }
        record_idx += 1;
    }

    // Ragged-row diagnostics relative to the header width (or max width
    // when the header itself is the odd one out, header wins: it defines
    // the columns the user sees).
    if let Some(header) = table.records.first() {
        let expected = header.field_count as usize;
        for (i, record) in table.records.iter().enumerate().skip(1) {
            let found = record.field_count as usize;
            if found != expected {
                diag.push(i, DiagnosticKind::RaggedRow { expected, found });
            }
        }
    }
    table.diagnostics = diag.list;
    table.diagnostic_total = diag.total;
    Ok(table)
}

#[derive(PartialEq)]
enum Term {
    Delimiter,
    Newline,
    Eof,
}

/// Parse one field starting at `pos`. Returns the field, the position just
/// past the terminator, and what terminated the field.
fn parse_field(
    raw: &str,
    bytes: &[u8],
    pos: usize,
    delim: &[u8],
    record_idx: usize,
    diag: &mut DiagSink,
    decoded: &mut Vec<Box<str>>,
) -> (Field, usize, Term) {
    let start = pos;
    if bytes.get(pos) == Some(&b'"') {
        // Quoted field.
        let mut i = pos + 1;
        let mut value = String::new();
        let mut closed = false;
        while i < bytes.len() {
            match bytes[i] {
                b'"' => {
                    if bytes.get(i + 1) == Some(&b'"') {
                        value.push('"');
                        i += 2;
                    } else {
                        closed = true;
                        i += 1;
                        break;
                    }
                }
                _ => {
                    // Copy the whole UTF-8 char.
                    let ch_len = utf8_len(bytes[i]);
                    let end = (i + ch_len).min(bytes.len());
                    if let Some(s) = raw.get(i..end) {
                        value.push_str(s);
                    }
                    i = end;
                }
            }
        }
        if !closed {
            diag.push(record_idx, DiagnosticKind::UnterminatedQuote);
            let field = make_decoded_field(start, bytes.len() - start, value, decoded);
            return (field, bytes.len(), Term::Eof);
        }
        // Anything between closing quote and delimiter/newline is kept
        // literally (tolerant reading) but reported.
        let tail_start = i;
        let (tail_end, next, term) = scan_to_terminator(bytes, i, delim);
        if tail_end > tail_start {
            diag.push(record_idx, DiagnosticKind::TextAfterClosingQuote);
            if let Some(s) = raw.get(tail_start..tail_end) {
                value.push_str(s);
            }
        }
        let field = make_decoded_field(start, tail_end - start, value, decoded);
        (field, next, term)
    } else {
        let (end, next, term) = scan_to_terminator(bytes, pos, delim);
        if raw.get(start..end).is_some_and(|s| s.contains('"')) {
            diag.push(record_idx, DiagnosticKind::StrayQuote);
        }
        let field = Field {
            start: start as u32,
            len: (end - start) as u32,
            decoded_idx: u32::MAX,
        };
        (field, next, term)
    }
}

fn make_decoded_field(
    start: usize,
    len: usize,
    value: String,
    decoded: &mut Vec<Box<str>>,
) -> Field {
    decoded.push(value.into_boxed_str());
    Field {
        start: start as u32,
        len: len as u32,
        decoded_idx: (decoded.len() - 1) as u32,
    }
}

/// Scan an unquoted run until delimiter, CR, LF or EOF.
/// Returns (field_end, position_past_terminator, terminator).
fn scan_to_terminator(bytes: &[u8], mut i: usize, delim: &[u8]) -> (usize, usize, Term) {
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            return (i, i + 1, Term::Newline);
        }
        if b == b'\r' {
            let next = if bytes.get(i + 1) == Some(&b'\n') {
                i + 2
            } else {
                i + 1
            };
            return (i, next, Term::Newline);
        }
        if bytes[i..].starts_with(delim) {
            return (i, i + delim.len(), Term::Delimiter);
        }
        i += utf8_len(b).max(1);
    }
    (bytes.len(), bytes.len(), Term::Eof)
}

fn utf8_len(first: u8) -> usize {
    if first < 0x80 {
        1
    } else if first >> 5 == 0b110 {
        2
    } else if first >> 4 == 0b1110 {
        3
    } else if first >> 3 == 0b11110 {
        4
    } else {
        1
    }
}

/// Dominant newline style, for text the app itself inserts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Newline {
    #[default]
    Crlf,
    Lf,
}

impl Newline {
    pub fn detect(raw: &str) -> Newline {
        let crlf = raw.matches("\r\n").count();
        let lf = raw.matches('\n').count().saturating_sub(crlf);
        if lf > crlf {
            Newline::Lf
        } else {
            Newline::Crlf
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Newline::Crlf => "\r\n",
            Newline::Lf => "\n",
        }
    }
}
