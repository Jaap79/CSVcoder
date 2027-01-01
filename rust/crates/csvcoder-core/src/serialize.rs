//! Field quoting and surgical cell splice. Editing one cell rewrites only
//! that field's span in the raw text; everything else stays byte-identical
//! (the original re-serialized the whole grid, truncating >256 columns and
//! >4095-char cells permanently).

use crate::parser::Table;
use std::ops::Range;

pub fn needs_quoting(value: &str, delimiter: char) -> bool {
    value.contains(delimiter) || value.contains('"') || value.contains('\n') || value.contains('\r')
}

pub fn quote_field(value: &str, delimiter: char) -> String {
    if needs_quoting(value, delimiter) {
        let mut out = String::with_capacity(value.len() + 2);
        out.push('"');
        for c in value.chars() {
            if c == '"' {
                out.push('"');
            }
            out.push(c);
        }
        out.push('"');
        out
    } else {
        value.to_owned()
    }
}

/// Result of splicing one cell: enough information to undo exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Splice {
    /// Byte range in the *new* raw text that holds `new_text`.
    pub range_in_new: Range<usize>,
    pub old_text: String,
    pub new_text: String,
}

/// Hard cap on the column index `splice_cell` will materialise, so an
/// inconsistent caller cannot force an unbounded delimiter allocation
/// (QA m2). Far above any real CSV width; the Grid displays 256.
pub const MAX_SPLICE_COLUMN: usize = 65_535;

/// Replace the value of cell (`record_idx`, `col`) in `raw`.
/// Missing cells in a ragged row are materialised with delimiters at the
/// end of that record only. Returns `None` (changing nothing) for an
/// out-of-range record, a column past [`MAX_SPLICE_COLUMN`], or a table
/// whose spans do not fit `raw` (stale/inconsistent input, QA m2).
pub fn splice_cell(
    raw: &mut String,
    table: &Table,
    record_idx: usize,
    col: usize,
    new_value: &str,
    delimiter: char,
) -> Option<Splice> {
    if col > MAX_SPLICE_COLUMN {
        return None;
    }
    let record = table.records.get(record_idx)?;
    if record.field_count == 0 {
        return None;
    }
    let quoted = quote_field(new_value, delimiter);
    if col < record.field_count as usize {
        let field = table.field(record_idx, col)?;
        let start = field.start as usize;
        let end = start.checked_add(field.len as usize)?;
        let old_text = raw.get(start..end)?.to_owned();
        raw.replace_range(start..end, &quoted);
        Some(Splice {
            range_in_new: start..start + quoted.len(),
            old_text,
            new_text: quoted,
        })
    } else {
        // Append delimiters + value after the record's last field.
        let last = table.field(record_idx, record.field_count as usize - 1)?;
        let insert_at = (last.start as usize).checked_add(last.len as usize)?;
        if insert_at > raw.len() || !raw.is_char_boundary(insert_at) {
            return None;
        }
        let missing = col - record.field_count as usize + 1;
        let mut insertion = String::new();
        for _ in 0..missing {
            insertion.push(delimiter);
        }
        insertion.push_str(&quoted);
        raw.insert_str(insert_at, &insertion);
        Some(Splice {
            range_in_new: insert_at..insert_at + insertion.len(),
            old_text: String::new(),
            new_text: insertion,
        })
    }
}

/// Undo/redo helper: replace `range` in `raw` with `text`.
/// Returns false (and changes nothing) if the range is not on char
/// boundaries or out of bounds.
pub fn replace_range_checked(raw: &mut String, range: Range<usize>, text: &str) -> bool {
    if range.start > range.end
        || range.end > raw.len()
        || !raw.is_char_boundary(range.start)
        || !raw.is_char_boundary(range.end)
    {
        return false;
    }
    raw.replace_range(range, text);
    true
}

/// Full rebuild from decoded values. Only used as a fallback / in tests;
/// normal editing splices.
pub fn serialize_table(raw: &str, table: &Table, delimiter: char, newline: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for (i, record) in table.records.iter().enumerate() {
        if i > 0 {
            out.push_str(newline);
        }
        for col in 0..record.field_count as usize {
            if col > 0 {
                out.push(delimiter);
            }
            out.push_str(&quote_field(table.value(raw, i, col), delimiter));
        }
    }
    // A trailing record of one empty field would vanish on reparse
    // ("a\n\n" -> "a\n" -> one record); terminate it explicitly so
    // parse -> serialize -> parse keeps every record (QA m1).
    if let Some(last) = table.records.last() {
        if last.field_count == 1 && table.value(raw, table.records.len() - 1, 0).is_empty() {
            out.push_str(newline);
        }
    }
    out
}
