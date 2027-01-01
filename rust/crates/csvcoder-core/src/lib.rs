//! CSVcoder core: parser, document model, encoding, filter/search/
//! highlight logic, checksums and PDF export.
//!
//! Design invariants (from the debug report on the FASM original):
//! - Raw text is canonical; the table is a derived view of field spans.
//! - Cell edits splice one field span; the rest stays byte-identical.
//! - No panic/unwrap on user input; malformed input yields diagnostics.
//! - Bulk operations are one pass; Replace All never re-scans its output.
//! - Highlights/filter key on record identity, never visible position.
//! - Display limits (256 columns, 4095 chars) never destroy data.

#![forbid(unsafe_code)]

pub(crate) mod base64;
pub mod checksum;
pub mod document;
pub mod encoding;
pub mod ops;
pub mod parser;
pub mod pdf;
pub mod serialize;
pub mod version;

pub use checksum::{checksums, Checksums};
pub use document::{
    atomic_write, estimate_parse_load, read_file_guarded, Document, ParseLoad,
    DENSE_BYTES_PER_FIELD, DENSE_FIELD_THRESHOLD, LARGE_FILE_BYTES, MAX_TABLE_BYTES_EST,
};
pub use encoding::{decode, encode, DecodeReport, Encoding};
pub use ops::{
    apply_column_rule, apply_filter, column_rule_matches, contains_ci, count_filter, count_in_grid,
    find_all, find_in_grid, highlight_all_exact, replace_all, Filter, HighlightColor,
    HighlightStore, RawHighlights, ReplaceError, MAX_HIGHLIGHT_ALL,
};
pub use parser::{
    parse, validate_delimiter, Cancelled, DiagnosticKind, Newline, ParseDiagnostic, RecordId,
    Table, MAX_CELL_DISPLAY_CHARS, MAX_GRID_COLUMNS,
};
pub use pdf::{export_pdf, PdfCell, PdfData, PdfError, PdfOutput};
pub use serialize::{
    quote_field, replace_range_checked, serialize_table, splice_cell, Splice, MAX_SPLICE_COLUMN,
};
pub use version::{is_newer, parse_version_json};
