//! Filter, search/replace and highlight logic. Pure functions over the
//! document model; highlights are metadata keyed by RecordId and never
//! touch the raw text.

use crate::parser::{RecordId, Table};
use std::collections::HashMap;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HighlightColor {
    Red,
    Orange,
    Yellow,
    Green,
}

impl HighlightColor {
    pub const ALL: [HighlightColor; 4] = [
        HighlightColor::Red,
        HighlightColor::Orange,
        HighlightColor::Yellow,
        HighlightColor::Green,
    ];
    pub fn name(self) -> &'static str {
        match self {
            HighlightColor::Red => "red",
            HighlightColor::Orange => "orange",
            HighlightColor::Yellow => "yellow",
            HighlightColor::Green => "green",
        }
    }
    /// PDF fill colour (light-mode palette, prints well on paper).
    pub fn pdf_rgb(self) -> (f32, f32, f32) {
        match self {
            HighlightColor::Red => (0.984, 0.835, 0.835),
            HighlightColor::Orange => (0.992, 0.890, 0.761),
            HighlightColor::Yellow => (1.0, 0.941, 0.702),
            HighlightColor::Green => (0.804, 0.933, 0.839),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct HighlightStore {
    cells: HashMap<(RecordId, u32), HighlightColor>,
}

impl HighlightStore {
    pub fn get(&self, record: RecordId, col: u32) -> Option<HighlightColor> {
        self.cells.get(&(record, col)).copied()
    }
    pub fn len(&self) -> usize {
        self.cells.len()
    }
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
    pub fn clear(&mut self) -> usize {
        let n = self.cells.len();
        self.cells.clear();
        n
    }
    pub fn remove(&mut self, record: RecordId, col: u32) -> bool {
        self.cells.remove(&(record, col)).is_some()
    }
    pub fn set(&mut self, record: RecordId, col: u32, color: HighlightColor) {
        self.cells.insert((record, col), color);
    }
    /// Same colour again removes the highlight (original behaviour).
    /// Returns true when a highlight is present afterwards.
    pub fn toggle(&mut self, record: RecordId, col: u32, color: HighlightColor) -> bool {
        if self.get(record, col) == Some(color) {
            self.cells.remove(&(record, col));
            false
        } else {
            self.cells.insert((record, col), color);
            true
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = ((RecordId, u32), HighlightColor)> + '_ {
        self.cells.iter().map(|(k, v)| (*k, *v))
    }
}

/// Raw-view highlights: sorted, non-overlapping byte ranges.
#[derive(Debug, Clone, Default)]
pub struct RawHighlights {
    ranges: Vec<(Range<usize>, HighlightColor)>,
}

impl RawHighlights {
    pub fn len(&self) -> usize {
        self.ranges.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }
    pub fn clear(&mut self) -> usize {
        let n = self.ranges.len();
        self.ranges.clear();
        n
    }
    pub fn ranges(&self) -> &[(Range<usize>, HighlightColor)] {
        &self.ranges
    }
    /// Toggle an exact range with a colour. Overlapping ranges are
    /// replaced by the new one; toggling the identical range+colour
    /// removes it. Returns true when present afterwards.
    pub fn toggle(&mut self, range: Range<usize>, color: HighlightColor) -> bool {
        if range.start >= range.end {
            return false;
        }
        let existed = self.ranges.iter().any(|(r, c)| *r == range && *c == color);
        self.ranges
            .retain(|(r, _)| r.end <= range.start || r.start >= range.end);
        if existed {
            false
        } else {
            let at = self
                .ranges
                .iter()
                .position(|(r, _)| r.start > range.start)
                .unwrap_or(self.ranges.len());
            self.ranges.insert(at, (range, color));
            true
        }
    }
    pub fn remove_overlapping(&mut self, range: &Range<usize>) -> usize {
        let before = self.ranges.len();
        self.ranges
            .retain(|(r, _)| r.end <= range.start || r.start >= range.end);
        before - self.ranges.len()
    }
    /// Replace all ranges, restoring the sorted, non-overlapping
    /// invariant: empty ranges are dropped and, where ranges overlap,
    /// the first (leftmost) one wins.
    pub fn set_all(&mut self, mut ranges: Vec<(Range<usize>, HighlightColor)>) {
        ranges.retain(|(r, _)| r.start < r.end);
        ranges.sort_by_key(|(r, _)| (r.start, r.end));
        let mut out: Vec<(Range<usize>, HighlightColor)> = Vec::with_capacity(ranges.len());
        for (range, color) in ranges {
            if out.last().is_some_and(|(last, _)| range.start < last.end) {
                continue; // overlaps the kept range
            }
            out.push((range, color));
        }
        self.ranges = out;
    }

    /// Highlight All in one linear merge (QA M1: the previous
    /// matches × ranges scans hung for minutes at the 200k cap).
    /// `matches` must be sorted and non-overlapping, as `find_all`
    /// returns. Toggling: when every match already has `color`, those
    /// highlights are removed instead. Existing highlights overlapping
    /// a match are replaced. Returns (matches affected, removed).
    pub fn toggle_all(&mut self, matches: &[Range<usize>], color: HighlightColor) -> (usize, bool) {
        if matches.is_empty() {
            return (0, false);
        }
        // One two-pointer pass: is every match already highlighted?
        let mut all_already = true;
        let mut ei = 0usize;
        for m in matches {
            while ei < self.ranges.len() && self.ranges[ei].0.end <= m.start {
                ei += 1;
            }
            match self.ranges.get(ei) {
                Some((r, c)) if *r == *m && *c == color => {}
                _ => {
                    all_already = false;
                    break;
                }
            }
        }
        // Keep existing ranges that overlap no match (single pass).
        let mut kept: Vec<(Range<usize>, HighlightColor)> =
            Vec::with_capacity(self.ranges.len() + matches.len());
        let mut mi = 0usize;
        for (range, c) in self.ranges.drain(..) {
            while mi < matches.len() && matches[mi].end <= range.start {
                mi += 1;
            }
            let overlaps = mi < matches.len() && matches[mi].start < range.end;
            if !overlaps {
                kept.push((range, c));
            }
        }
        if all_already {
            self.ranges = kept;
            return (matches.len(), true);
        }
        // Merge kept (sorted) with the new matches (sorted).
        let mut out = Vec::with_capacity(kept.len() + matches.len());
        let mut kept = kept.into_iter().peekable();
        let mut new = matches.iter().peekable();
        loop {
            match (kept.peek(), new.peek()) {
                (Some((r, _)), Some(m)) => {
                    if r.start < m.start {
                        if let Some(item) = kept.next() {
                            out.push(item);
                        }
                    } else if let Some(m) = new.next() {
                        out.push((m.clone(), color));
                    }
                }
                (Some(_), None) => {
                    out.extend(kept);
                    break;
                }
                (None, Some(_)) => {
                    out.extend(new.map(|m| (m.clone(), color)));
                    break;
                }
                (None, None) => break,
            }
        }
        self.ranges = out;
        (matches.len(), false)
    }
    /// Adjust after a text edit replacing `edit_old` (in the old text)
    /// with `new_len` bytes. Ranges before stay, ranges after shift,
    /// overlapping ranges are dropped. Returns how many were dropped.
    pub fn adjust_for_edit(&mut self, edit_old: Range<usize>, new_len: usize) -> usize {
        let delta = new_len as isize - (edit_old.end - edit_old.start) as isize;
        let before = self.ranges.len();
        self.ranges.retain_mut(|(r, _)| {
            if r.end <= edit_old.start {
                true
            } else if r.start >= edit_old.end {
                r.start = (r.start as isize + delta).max(0) as usize;
                r.end = (r.end as isize + delta).max(0) as usize;
                r.start < r.end
            } else {
                false
            }
        });
        before - self.ranges.len()
    }
}

// ---------- filter ----------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    pub column: usize,
    pub value: String,
}

/// Exact, case-insensitive (Unicode lowercase) match on one column.
/// Returns data record indices (1-based into `table.records`) in order.
/// The header record is never filtered out.
pub fn apply_filter(raw: &str, table: &Table, filter: &Filter) -> Vec<usize> {
    let needle = filter.value.to_lowercase();
    let mut visible = Vec::new();
    for idx in 1..table.records.len() {
        if table.value(raw, idx, filter.column).to_lowercase() == needle {
            visible.push(idx);
        }
    }
    visible
}

pub fn count_filter(raw: &str, table: &Table, column: usize, value: &str) -> usize {
    let needle = value.to_lowercase();
    (1..table.records.len())
        .filter(|&idx| table.value(raw, idx, column).to_lowercase() == needle)
        .count()
}

// ---------- search / replace ----------

/// Case-insensitive matching uses Unicode *lowercase* everywhere in
/// this crate (search, filter, highlight, column rule), so all of them
/// agree. Two consequences, pinned by tests (QA m4):
/// - Greek final sigma: "ΟΣ" lowercases to "ος", so searching "ος"
///   matches and "οσ" does not.
/// - `İ` lowercases to `i` + combining dot, so searching "i" matches
///   the whole `İ` character.
/// - `ß` does not become `ss` (that is case *folding*, not
///   lowercasing): "straße" does not match "STRASSE".
///
/// Lowercase `haystack` while remembering how byte offsets in the
/// lowercased string map back to the original. Needed because Unicode
/// lowercase can change byte lengths (`İ` grows) and is contextual
/// (final sigma). Returns (lower, start_map, end_map): a match
/// starting inside one original char's expansion maps to that char's
/// start; a match ending inside it maps to that char's end, so a
/// partial-expansion match covers the whole original character.
fn lowercase_with_map(haystack: &str) -> (String, Vec<usize>, Vec<usize>) {
    let chars: Vec<(usize, char)> = haystack.char_indices().collect();
    let mut lower = String::with_capacity(haystack.len());
    let mut start_map: Vec<usize> = Vec::with_capacity(haystack.len() + 1);
    let mut end_map: Vec<usize> = Vec::with_capacity(haystack.len() + 1);
    for (i, &(orig_pos, ch)) in chars.iter().enumerate() {
        let orig_end = orig_pos + ch.len_utf8();
        // Contextual final sigma, mirroring str::to_lowercase: Σ at the
        // end of a word (preceded by a cased letter, not followed by
        // one, ignoring case-ignorable chars) becomes ς, else σ.
        let lowered: String = if ch == 'Σ' {
            let prev_cased = chars[..i]
                .iter()
                .rev()
                .map(|&(_, c)| c)
                .find(|c| !is_case_ignorable(*c))
                .is_some_and(|c| c.is_lowercase() || c.is_uppercase());
            let next_cased = chars[i + 1..]
                .iter()
                .map(|&(_, c)| c)
                .find(|c| !is_case_ignorable(*c))
                .is_some_and(|c| c.is_lowercase() || c.is_uppercase());
            if prev_cased && !next_cased {
                "ς".to_owned()
            } else {
                "σ".to_owned()
            }
        } else {
            ch.to_lowercase().collect()
        };
        let before = lower.len();
        lower.push_str(&lowered);
        for p in before..lower.len() {
            // start_map[p]: original char start (also correct at p ==
            // before). end_map[p]: a match ending exactly at `before`
            // ends at orig_pos; ending later covers this char.
            start_map.push(orig_pos);
            end_map.push(if p == before { orig_pos } else { orig_end });
        }
    }
    start_map.push(haystack.len());
    end_map.push(haystack.len());
    (lower, start_map, end_map)
}

/// Approximation of Unicode Case_Ignorable for the final-sigma rule:
/// combining marks and a few joiner/format characters. Exactness here
/// only affects exotic sigma contexts; common cases are exact.
fn is_case_ignorable(c: char) -> bool {
    matches!(c, '\u{00AD}' | '\u{200C}' | '\u{200D}' | '\u{FE0F}')
        || ('\u{0300}'..='\u{036F}').contains(&c)
}

/// All non-overlapping occurrences of `needle` in `haystack` as byte
/// ranges in the original string. Empty needle yields no matches.
pub fn find_all(haystack: &str, needle: &str, case_sensitive: bool) -> Vec<Range<usize>> {
    if needle.is_empty() || haystack.is_empty() {
        return Vec::new();
    }
    if case_sensitive {
        let mut out = Vec::new();
        let mut from = 0;
        while let Some(at) = haystack[from..].find(needle) {
            let start = from + at;
            out.push(start..start + needle.len());
            from = start + needle.len();
        }
        out
    } else if haystack.is_ascii() && needle.is_ascii() {
        // Fast path: ASCII lowercase preserves byte offsets.
        let lower = haystack.to_ascii_lowercase();
        let needle_lower = needle.to_ascii_lowercase();
        let mut out = Vec::new();
        let mut from = 0;
        while let Some(at) = lower[from..].find(&needle_lower) {
            let start = from + at;
            out.push(start..start + needle_lower.len());
            from = start + needle_lower.len();
        }
        out
    } else {
        let (lower, start_map, end_map) = lowercase_with_map(haystack);
        let needle_lower = needle.to_lowercase();
        if needle_lower.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<Range<usize>> = Vec::new();
        let mut from = 0;
        while let Some(at) = lower[from..].find(&needle_lower) {
            let lstart = from + at;
            let lend = lstart + needle_lower.len();
            if let (Some(&ostart), Some(&oend)) = (start_map.get(lstart), end_map.get(lend)) {
                // Skip a second hit inside the same expanded character
                // (its range would overlap the previous one).
                if ostart < oend && out.last().is_none_or(|last| ostart >= last.end) {
                    out.push(ostart..oend);
                }
            }
            from = lend;
        }
        out
    }
}

pub fn contains_ci(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    if haystack.is_ascii() && needle.is_ascii() {
        // Allocation-free ASCII case-insensitive substring search.
        let (h, n) = (haystack.as_bytes(), needle.as_bytes());
        if n.len() > h.len() {
            return false;
        }
        return h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n));
    }
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplaceError {
    EmptyNeedle,
}

/// Replace All as ONE pass over the original text. The replacement is
/// never re-scanned and there is no wrap-around, so a replacement that
/// contains the needle (`,` -> `, `) terminates. This is the direct fix
/// for the original's infinite loop.
pub fn replace_all(
    haystack: &str,
    needle: &str,
    replacement: &str,
    case_sensitive: bool,
) -> Result<(String, usize), ReplaceError> {
    if needle.is_empty() {
        return Err(ReplaceError::EmptyNeedle);
    }
    let matches = find_all(haystack, needle, case_sensitive);
    if matches.is_empty() {
        return Ok((haystack.to_owned(), 0));
    }
    let mut out = String::with_capacity(haystack.len() + matches.len() * replacement.len());
    let mut cursor = 0;
    for m in &matches {
        out.push_str(&haystack[cursor..m.start]);
        out.push_str(replacement);
        cursor = m.end;
    }
    out.push_str(&haystack[cursor..]);
    Ok((out, matches.len()))
}

/// Next cell (record_idx, col) whose value contains `needle`, scanning
/// `visible` data records in order starting after `after`, wrapping once.
/// Returns (position_in_visible, col).
pub fn find_in_grid(
    raw: &str,
    table: &Table,
    visible: &[usize],
    needle: &str,
    case_sensitive: bool,
    after: Option<(usize, usize)>,
    backwards: bool,
) -> Option<(usize, usize)> {
    if needle.is_empty() || visible.is_empty() {
        return None;
    }
    // All columns, not just the 256 the Grid displays (QA M4): a value
    // beyond the display limit must still be findable.
    let cols = table.column_count;
    if cols == 0 {
        return None;
    }
    let total = visible.len() * cols;
    // Fresh start visits the first (or, backwards, last) cell first,
    // then steps on. Starting after a cell steps first, wrapping once
    // so the start cell itself is visited last. (QA B3: the old code
    // special-cased step 1 and thereby skipped the second cell.)
    let (start_linear, first_step) = match after {
        Some((row, col)) if row < visible.len() && col < cols => (row * cols + col, 1usize),
        _ if backwards => (total - 1, 0usize),
        _ => (0, 0usize),
    };
    for step in first_step..first_step + total {
        let linear = if backwards {
            (start_linear + total - (step % total)) % total
        } else {
            (start_linear + step) % total
        };
        let row = linear / cols;
        let col = linear % cols;
        let record_idx = *visible.get(row)?;
        let value = table.value(raw, record_idx, col);
        let hit = if case_sensitive {
            value.contains(needle)
        } else {
            contains_ci(value, needle)
        };
        if hit {
            return Some((row, col));
        }
    }
    None
}

/// Count grid cells containing the needle (for the search counter).
pub fn count_in_grid(
    raw: &str,
    table: &Table,
    visible: &[usize],
    needle: &str,
    case_sensitive: bool,
) -> usize {
    if needle.is_empty() {
        return 0;
    }
    // All columns, not only the displayed 256 (QA M4).
    let cols = table.column_count;
    let mut n = 0;
    for &record_idx in visible {
        for col in 0..cols {
            let value = table.value(raw, record_idx, col);
            let hit = if case_sensitive {
                value.contains(needle)
            } else {
                contains_ci(value, needle)
            };
            if hit {
                n += 1;
            }
        }
    }
    n
}

// ---------- highlight bulk operations ----------

pub const MAX_HIGHLIGHT_ALL: usize = 200_000;

/// Highlight every data cell exactly equal (case-insensitive) to `value`.
/// Toggling: if all matching cells already have `color`, they are
/// un-highlighted instead. Returns (affected, capped).
pub fn highlight_all_exact(
    raw: &str,
    table: &Table,
    store: &mut HighlightStore,
    value: &str,
    color: HighlightColor,
) -> (usize, bool) {
    let needle = value.to_lowercase();
    // All columns, not only the displayed 256 (QA M4).
    let cols = table.column_count;
    let mut matches: Vec<(RecordId, u32)> = Vec::new();
    let mut capped = false;
    'outer: for idx in 1..table.records.len() {
        let id = table.records[idx].id;
        for col in 0..cols {
            if table.value(raw, idx, col).to_lowercase() == needle {
                if matches.len() >= MAX_HIGHLIGHT_ALL {
                    capped = true;
                    break 'outer;
                }
                matches.push((id, col as u32));
            }
        }
    }
    let all_already = !matches.is_empty()
        && matches
            .iter()
            .all(|&(id, col)| store.get(id, col) == Some(color));
    for &(id, col) in &matches {
        if all_already {
            store.remove(id, col);
        } else {
            store.set(id, col, color);
        }
    }
    (matches.len(), capped)
}

/// Column rule: mark cells in `column` whose value does NOT contain
/// `needle` (case-insensitive substring). Existing highlights in the
/// column are overwritten / removed accordingly.
pub fn column_rule_matches(raw: &str, table: &Table, column: usize, needle: &str) -> Vec<RecordId> {
    let mut out = Vec::new();
    for idx in 1..table.records.len() {
        if !contains_ci(table.value(raw, idx, column), needle) {
            out.push(table.records[idx].id);
        }
    }
    out
}

pub fn apply_column_rule(
    raw: &str,
    table: &Table,
    store: &mut HighlightStore,
    column: usize,
    needle: &str,
    color: HighlightColor,
) -> usize {
    let matches = column_rule_matches(raw, table, column, needle);
    // Clear existing highlights in this column first (documented overwrite).
    let existing: Vec<(RecordId, u32)> = store
        .iter()
        .filter(|&((_, col), _)| col as usize == column)
        .map(|(k, _)| k)
        .collect();
    for (id, col) in existing {
        store.remove(id, col);
    }
    for id in &matches {
        store.set(*id, column as u32, color);
    }
    matches.len()
}
