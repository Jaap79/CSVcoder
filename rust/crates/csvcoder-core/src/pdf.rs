//! Direct-to-file PDF export with an embedded Unicode font.
//!
//! Decision (plan §3.5 spike): an own minimal writer instead of printpdf.
//! It embeds DejaVu Sans (free licence, see assets/DejaVuSans-LICENSE.txt;
//! stored as base64 text in assets/DejaVuSans.ttf.b64, see base64.rs)
//! as a CIDFontType2 with Identity-H encoding and a ToUnicode CMap, so
//! text stays copyable/searchable and accented / € / CJK-adjacent glyphs
//! that DejaVu covers render correctly. Streams are Flate-compressed.
//! A4 landscape, paginated over rows and columns, header repeated on
//! every page, highlight fills drawn as cell backgrounds.

use crate::ops::HighlightColor;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// The embedded font, stored as base64 text so every file in the tree
/// stays plain UTF-8 (see `base64.rs` for the rationale and the exact
/// regeneration command). Decoded once, on first PDF export; the
/// bytes are identical to the original `DejaVuSans.ttf` (a unit test
/// pins the length and SHA-256).
static FONT_B64: &str = include_str!("../assets/DejaVuSans.ttf.b64");

fn font_bytes() -> Result<&'static [u8], PdfError> {
    static FONT: OnceLock<Result<Vec<u8>, &'static str>> = OnceLock::new();
    FONT.get_or_init(|| crate::base64::decode(FONT_B64))
        .as_deref()
        .map_err(|e| PdfError::Font(format!("embedded font base64: {e}")))
}

#[derive(Debug, Clone)]
pub struct PdfCell {
    pub text: String,
    pub highlight: Option<HighlightColor>,
}

#[derive(Debug, Clone)]
pub struct PdfData {
    pub title: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<PdfCell>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PdfError {
    Cancelled,
    Font(String),
}

impl std::fmt::Display for PdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PdfError::Cancelled => write!(f, "Export cancelled."),
            PdfError::Font(m) => write!(f, "Embedded font error: {m}"),
        }
    }
}
impl std::error::Error for PdfError {}

// ---------- minimal TrueType reader (cmap fmt 4/12, hmtx, head, hhea, maxp) ----------

struct Ttf<'a> {
    /// The decoded font bytes this reader indexes into.
    font: &'a [u8],
    units_per_em: u16,
    num_h_metrics: u16,
    cmap_offset: usize,
    cmap_format: u16,
    hmtx_offset: usize,
    bbox: [i16; 4],
    ascent: i16,
    descent: i16,
}

fn be_u16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*b.get(at)?, *b.get(at + 1)?]))
}
fn be_i16(b: &[u8], at: usize) -> Option<i16> {
    be_u16(b, at).map(|v| v as i16)
}
fn be_u32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes([
        *b.get(at)?,
        *b.get(at + 1)?,
        *b.get(at + 2)?,
        *b.get(at + 3)?,
    ]))
}

impl<'a> Ttf<'a> {
    fn parse(font: &'a [u8]) -> Result<Ttf<'a>, PdfError> {
        let err = |m: &str| PdfError::Font(m.to_owned());
        let num_tables = be_u16(font, 4).ok_or_else(|| err("truncated"))? as usize;
        let mut tables: BTreeMap<[u8; 4], (usize, usize)> = BTreeMap::new();
        for i in 0..num_tables {
            let rec = 12 + i * 16;
            let tag = [
                *font.get(rec).ok_or_else(|| err("table dir"))?,
                *font.get(rec + 1).ok_or_else(|| err("table dir"))?,
                *font.get(rec + 2).ok_or_else(|| err("table dir"))?,
                *font.get(rec + 3).ok_or_else(|| err("table dir"))?,
            ];
            let offset = be_u32(font, rec + 8).ok_or_else(|| err("table dir"))? as usize;
            let length = be_u32(font, rec + 12).ok_or_else(|| err("table dir"))? as usize;
            tables.insert(tag, (offset, length));
        }
        let get = |tag: &[u8; 4]| tables.get(tag).copied().ok_or_else(|| err("missing table"));
        let (head, _) = get(b"head")?;
        let (hhea, _) = get(b"hhea")?;
        let (maxp, _) = get(b"maxp")?;
        let (hmtx, _) = get(b"hmtx")?;
        let (cmap, _) = get(b"cmap")?;
        // Pick a Unicode cmap subtable: platform 3,1 / 0,* preferring format 12.
        let num_sub = be_u16(font, cmap + 2).ok_or_else(|| err("cmap"))? as usize;
        let mut chosen: Option<(usize, u16)> = None;
        for i in 0..num_sub {
            let rec = cmap + 4 + i * 8;
            let platform = be_u16(font, rec).unwrap_or(0);
            let encoding = be_u16(font, rec + 2).unwrap_or(0);
            let offset = be_u32(font, rec + 4).unwrap_or(0) as usize;
            if !(platform == 3 && (encoding == 1 || encoding == 10)) && platform != 0 {
                continue;
            }
            let format = be_u16(font, cmap + offset).unwrap_or(0);
            if format == 12 {
                chosen = Some((cmap + offset, 12));
                break;
            }
            if format == 4 && chosen.is_none() {
                chosen = Some((cmap + offset, 4));
            }
        }
        let (cmap_offset, cmap_format) = chosen.ok_or_else(|| err("no unicode cmap"))?;
        let _ = be_u16(font, maxp + 4).ok_or_else(|| err("maxp"))?;
        Ok(Ttf {
            font,
            units_per_em: be_u16(font, head + 18).ok_or_else(|| err("head"))?,
            bbox: [
                be_i16(font, head + 36).unwrap_or(0),
                be_i16(font, head + 38).unwrap_or(0),
                be_i16(font, head + 40).unwrap_or(0),
                be_i16(font, head + 42).unwrap_or(0),
            ],
            ascent: be_i16(font, hhea + 4).unwrap_or(0),
            descent: be_i16(font, hhea + 6).unwrap_or(0),
            num_h_metrics: be_u16(font, hhea + 34).ok_or_else(|| err("hhea"))?,
            cmap_offset,
            cmap_format,
            hmtx_offset: hmtx,
        })
    }

    fn glyph(&self, codepoint: u32) -> u16 {
        let font = self.font;
        match self.cmap_format {
            12 => {
                let n = be_u32(font, self.cmap_offset + 12).unwrap_or(0) as usize;
                let mut lo = 0usize;
                let mut hi = n;
                while lo < hi {
                    let mid = (lo + hi) / 2;
                    let rec = self.cmap_offset + 16 + mid * 12;
                    let start = be_u32(font, rec).unwrap_or(0);
                    let end = be_u32(font, rec + 4).unwrap_or(0);
                    if codepoint < start {
                        hi = mid;
                    } else if codepoint > end {
                        lo = mid + 1;
                    } else {
                        let base = be_u32(font, rec + 8).unwrap_or(0);
                        return (base + (codepoint - start)) as u16;
                    }
                }
                0
            }
            _ => {
                // Format 4 (BMP only).
                if codepoint > 0xFFFF {
                    return 0;
                }
                let cp = codepoint as u16;
                let seg_count = (be_u16(font, self.cmap_offset + 6).unwrap_or(0) / 2) as usize;
                let end_codes = self.cmap_offset + 14;
                let start_codes = end_codes + 2 * seg_count + 2;
                let id_deltas = start_codes + 2 * seg_count;
                let id_range_offsets = id_deltas + 2 * seg_count;
                for seg in 0..seg_count {
                    let end = be_u16(font, end_codes + seg * 2).unwrap_or(0);
                    if cp > end {
                        continue;
                    }
                    let start = be_u16(font, start_codes + seg * 2).unwrap_or(0);
                    if cp < start {
                        return 0;
                    }
                    let delta = be_i16(font, id_deltas + seg * 2).unwrap_or(0) as i32;
                    let range_offset =
                        be_u16(font, id_range_offsets + seg * 2).unwrap_or(0) as usize;
                    if range_offset == 0 {
                        return (cp as i32 + delta) as u16;
                    }
                    let glyph_at =
                        id_range_offsets + seg * 2 + range_offset + 2 * (cp - start) as usize;
                    let gid = be_u16(font, glyph_at).unwrap_or(0);
                    if gid == 0 {
                        return 0;
                    }
                    return (gid as i32 + delta) as u16;
                }
                0
            }
        }
    }

    /// Advance width in thousandths of an em.
    fn width1000(&self, glyph: u16) -> u32 {
        let font = self.font;
        let idx = glyph.min(self.num_h_metrics.saturating_sub(1)) as usize;
        let advance = be_u16(font, self.hmtx_offset + idx * 4).unwrap_or(0) as u32;
        let upem = self.units_per_em.max(1) as u32;
        advance * 1000 / upem
    }
}

// ---------- layout ----------

const PAGE_W: f32 = 841.89; // A4 landscape
const PAGE_H: f32 = 595.28;
const MARGIN: f32 = 36.0;
const FONT_SIZE: f32 = 9.0;
const ROW_H: f32 = 14.0;
const HEADER_H: f32 = 16.0;
const CELL_PAD: f32 = 4.0;

fn text_width(ttf: &Ttf, text: &str, size: f32) -> f32 {
    text.chars()
        .map(|c| {
            let g = ttf.glyph(c as u32);
            ttf.width1000(g) as f32 / 1000.0 * size
        })
        .sum()
}

fn truncate_to_width(ttf: &Ttf, text: &str, max_width: f32, size: f32) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();
    if text_width(ttf, &flat, size) <= max_width {
        return flat;
    }
    let ellipsis = "…";
    let budget = max_width - text_width(ttf, ellipsis, size);
    let mut out = String::new();
    let mut w = 0.0;
    for c in flat.chars() {
        let cw = ttf.width1000(ttf.glyph(c as u32)) as f32 / 1000.0 * size;
        if w + cw > budget {
            break;
        }
        w += cw;
        out.push(c);
    }
    out.push_str(ellipsis);
    out
}

pub struct PdfOutput {
    pub bytes: Vec<u8>,
    pub pages: usize,
}

/// Generate the PDF. `progress(pages_done, pages_total)` and `cancel`
/// support the background-job UI.
// Column index addresses headers/rows/widths together; range loop is clearest.
#[allow(clippy::needless_range_loop)]
pub fn export_pdf(
    data: &PdfData,
    cancel: Option<&AtomicBool>,
    progress: Option<&dyn Fn(usize, usize)>,
) -> Result<PdfOutput, PdfError> {
    let font = font_bytes()?;
    let ttf = Ttf::parse(font)?;
    // Cells beyond the header row are exported too, under a generic
    // "Column N" header, never silently dropped (QA m5/M4).
    let cols = data
        .headers
        .len()
        .max(data.rows.iter().map(|r| r.len()).max().unwrap_or(0))
        .max(1);
    // Column widths from header + sampled cell content, capped.
    let mut widths = vec![60.0f32; cols];
    for (c, h) in data.headers.iter().enumerate() {
        widths[c] = widths[c].max(text_width(&ttf, h, FONT_SIZE) + CELL_PAD * 2.0);
    }
    // Sample up to ~500 rows spread over the whole table, so a long
    // value late in the file still widens its column (QA m5).
    let stride = (data.rows.len() / 500).max(1);
    for row in data.rows.iter().step_by(stride).take(500) {
        for (c, cell) in row.iter().enumerate().take(cols) {
            let w = text_width(&ttf, &cell.text, FONT_SIZE) + CELL_PAD * 2.0;
            if w > widths[c] {
                widths[c] = w;
            }
        }
    }
    let usable_w = PAGE_W - MARGIN * 2.0;
    for w in widths.iter_mut() {
        *w = w.clamp(36.0, usable_w * 0.6);
    }
    // Column page chunks.
    let mut col_chunks: Vec<(usize, usize)> = Vec::new(); // [start, end)
    let mut start = 0;
    while start < cols {
        let mut end = start;
        let mut acc = 0.0;
        while end < cols && (end == start || acc + widths[end] <= usable_w) {
            acc += widths[end];
            end += 1;
        }
        col_chunks.push((start, end));
        start = end;
    }
    let usable_h = PAGE_H - MARGIN * 2.0 - HEADER_H - 18.0; // title/footer space
    let rows_per_page = ((usable_h / ROW_H).floor() as usize).max(1);
    let row_chunks = data.rows.len().div_ceil(rows_per_page).max(1);
    let total_pages = col_chunks.len() * row_chunks;

    // Collect used glyphs for ToUnicode + widths.
    let mut used: BTreeMap<u16, char> = BTreeMap::new();
    let collect = |text: &str, used: &mut BTreeMap<u16, char>| {
        for c in text.chars() {
            let g = ttf.glyph(c as u32);
            if g != 0 {
                used.entry(g).or_insert(c);
            }
        }
    };
    collect(&data.title, &mut used);
    collect("Page of … Column 0123456789", &mut used);
    for h in &data.headers {
        collect(h, &mut used);
    }
    for row in &data.rows {
        for cell in row {
            collect(&cell.text, &mut used);
        }
    }

    let mut page_streams: Vec<Vec<u8>> = Vec::new();
    let mut page_no = 0usize;
    for rc in 0..row_chunks {
        for &(cs, ce) in &col_chunks {
            if let Some(c) = cancel {
                if c.load(Ordering::Relaxed) {
                    return Err(PdfError::Cancelled);
                }
            }
            page_no += 1;
            let mut s = String::new();
            // Title (truncated to the page, QA m5) + page number.
            let title = truncate_to_width(&ttf, &data.title, usable_w, 11.0);
            draw_text(
                &mut s,
                &ttf,
                MARGIN,
                PAGE_H - MARGIN + 6.0,
                11.0,
                &title,
                (0.1, 0.1, 0.12),
            );
            let footer = format!("Page {page_no} of {total_pages}");
            let fw = text_width(&ttf, &footer, 8.0);
            draw_text(
                &mut s,
                &ttf,
                PAGE_W - MARGIN - fw,
                MARGIN - 16.0,
                8.0,
                &footer,
                (0.4, 0.4, 0.45),
            );
            let top = PAGE_H - MARGIN - 12.0;
            // Header row.
            let mut x = MARGIN;
            for c in cs..ce {
                let w = widths[c];
                fill_rect(
                    &mut s,
                    x,
                    top - HEADER_H,
                    w,
                    HEADER_H,
                    (0.933, 0.941, 0.957),
                );
                stroke_rect(&mut s, x, top - HEADER_H, w, HEADER_H, (0.75, 0.77, 0.82));
                let label = data
                    .headers
                    .get(c)
                    .cloned()
                    .unwrap_or_else(|| format!("Column {}", c + 1));
                let label = truncate_to_width(&ttf, &label, w - CELL_PAD * 2.0, FONT_SIZE);
                draw_text(
                    &mut s,
                    &ttf,
                    x + CELL_PAD,
                    top - HEADER_H + 5.0,
                    FONT_SIZE,
                    &label,
                    (0.1, 0.12, 0.15),
                );
                x += w;
            }
            // Data rows.
            let row_start = rc * rows_per_page;
            let row_end = (row_start + rows_per_page).min(data.rows.len());
            for (i, row) in data.rows[row_start..row_end].iter().enumerate() {
                let y_top = top - HEADER_H - i as f32 * ROW_H;
                let mut x = MARGIN;
                for c in cs..ce {
                    let w = widths[c];
                    let cell = row.get(c);
                    if let Some(color) = cell.and_then(|cell| cell.highlight) {
                        fill_rect(&mut s, x, y_top - ROW_H, w, ROW_H, color.pdf_rgb());
                    } else if i % 2 == 1 {
                        fill_rect(&mut s, x, y_top - ROW_H, w, ROW_H, (0.969, 0.973, 0.980));
                    }
                    stroke_rect(&mut s, x, y_top - ROW_H, w, ROW_H, (0.87, 0.88, 0.91));
                    if let Some(cell) = cell {
                        if !cell.text.is_empty() {
                            let label =
                                truncate_to_width(&ttf, &cell.text, w - CELL_PAD * 2.0, FONT_SIZE);
                            draw_text(
                                &mut s,
                                &ttf,
                                x + CELL_PAD,
                                y_top - ROW_H + 4.0,
                                FONT_SIZE,
                                &label,
                                (0.11, 0.12, 0.15),
                            );
                        }
                    }
                    x += w;
                }
            }
            if data.rows.is_empty() {
                draw_text(
                    &mut s,
                    &ttf,
                    MARGIN,
                    top - HEADER_H - 16.0,
                    FONT_SIZE,
                    "No data rows.",
                    (0.4, 0.4, 0.45),
                );
            }
            page_streams.push(s.into_bytes());
            if let Some(p) = progress {
                p(page_no, total_pages);
            }
        }
    }

    let bytes = assemble(&ttf, &used, &page_streams, &data.title);
    Ok(PdfOutput {
        bytes,
        pages: total_pages,
    })
}

fn fill_rect(s: &mut String, x: f32, y: f32, w: f32, h: f32, rgb: (f32, f32, f32)) {
    s.push_str(&format!(
        "{:.3} {:.3} {:.3} rg {:.2} {:.2} {:.2} {:.2} re f\n",
        rgb.0, rgb.1, rgb.2, x, y, w, h
    ));
}
fn stroke_rect(s: &mut String, x: f32, y: f32, w: f32, h: f32, rgb: (f32, f32, f32)) {
    s.push_str(&format!(
        "{:.3} {:.3} {:.3} RG 0.5 w {:.2} {:.2} {:.2} {:.2} re S\n",
        rgb.0, rgb.1, rgb.2, x, y, w, h
    ));
}
fn draw_text(
    s: &mut String,
    ttf: &Ttf,
    x: f32,
    y: f32,
    size: f32,
    text: &str,
    rgb: (f32, f32, f32),
) {
    let mut hex = String::with_capacity(text.len() * 4);
    for c in text.chars() {
        let g = ttf.glyph(c as u32);
        hex.push_str(&format!("{g:04X}"));
    }
    s.push_str(&format!(
        "BT /F1 {:.1} Tf {:.3} {:.3} {:.3} rg {:.2} {:.2} Td <{}> Tj ET\n",
        size, rgb.0, rgb.1, rgb.2, x, y, hex
    ));
}

fn compress(data: &[u8]) -> Option<Vec<u8>> {
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    enc.write_all(data).ok()?;
    enc.finish().ok()
}

/// One stream object. If compression ever fails, the raw bytes are
/// stored WITHOUT a FlateDecode filter instead of lying about the
/// encoding (QA m5); `extra_dict` carries e.g. /Length1 for the font.
fn stream_object(data: &[u8], extra_dict: &str) -> Vec<u8> {
    let (body, filter) = match compress(data) {
        Some(compressed) => (compressed, " /Filter /FlateDecode"),
        None => (data.to_vec(), ""),
    };
    let mut obj =
        format!("<< /Length {}{filter}{extra_dict} >>\nstream\n", body.len()).into_bytes();
    obj.extend_from_slice(&body);
    obj.extend_from_slice(b"\nendstream");
    obj
}

fn assemble(
    ttf: &Ttf,
    used: &BTreeMap<u16, char>,
    page_streams: &[Vec<u8>],
    title: &str,
) -> Vec<u8> {
    // Object layout:
    // 1 catalog, 2 pages, 3 font (Type0), 4 CIDFont, 5 descriptor,
    // 6 font file, 7 ToUnicode, then page/content pairs.
    let mut objects: Vec<Vec<u8>> = Vec::new();
    let page_obj = |i: usize| 8 + i * 2;
    let kids: Vec<String> = (0..page_streams.len())
        .map(|i| format!("{} 0 R", page_obj(i)))
        .collect();
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    objects.push(
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            page_streams.len()
        )
        .into_bytes(),
    );
    objects.push(
        b"<< /Type /Font /Subtype /Type0 /BaseFont /DejaVuSans /Encoding /Identity-H \
          /DescendantFonts [4 0 R] /ToUnicode 7 0 R >>"
            .to_vec(),
    );
    // Widths array for used glyphs.
    let mut widths = String::new();
    for &g in used.keys() {
        widths.push_str(&format!("{} [{}] ", g, ttf.width1000(g)));
    }
    let scale = |v: i16| (v as i32 * 1000) / ttf.units_per_em.max(1) as i32;
    objects.push(
        format!(
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /DejaVuSans \
             /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> \
             /FontDescriptor 5 0 R /DW 600 /W [{}] >>",
            widths
        )
        .into_bytes(),
    );
    objects.push(
        format!(
            "<< /Type /FontDescriptor /FontName /DejaVuSans /Flags 4 \
             /FontBBox [{} {} {} {}] /Ascent {} /Descent {} /CapHeight 700 \
             /StemV 80 /ItalicAngle 0 /FontFile2 6 0 R >>",
            scale(ttf.bbox[0]),
            scale(ttf.bbox[1]),
            scale(ttf.bbox[2]),
            scale(ttf.bbox[3]),
            scale(ttf.ascent),
            scale(ttf.descent)
        )
        .into_bytes(),
    );
    objects.push(stream_object(
        ttf.font,
        &format!(" /Length1 {}", ttf.font.len()),
    ));

    // ToUnicode CMap (bfchar in chunks of 100).
    let mut cmap = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
         /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
         /CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
         1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    let entries: Vec<(&u16, &char)> = used.iter().collect();
    for chunk in entries.chunks(100) {
        cmap.push_str(&format!("{} beginbfchar\n", chunk.len()));
        for (glyph, ch) in chunk {
            let mut utf16 = [0u16; 2];
            let encoded = ch.encode_utf16(&mut utf16);
            let hex: String = encoded.iter().map(|u| format!("{u:04X}")).collect();
            cmap.push_str(&format!("<{glyph:04X}> <{hex}>\n"));
        }
        cmap.push_str("endbfchar\n");
    }
    cmap.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
    objects.push(stream_object(cmap.as_bytes(), ""));

    for (i, stream) in page_streams.iter().enumerate() {
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] \
                 /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                PAGE_W,
                PAGE_H,
                page_obj(i) + 1
            )
            .into_bytes(),
        );
        objects.push(stream_object(stream, ""));
    }

    // Info object (title, UTF-16BE hex).
    let info_id = objects.len() + 1;
    let mut title_hex = String::from("FEFF");
    for u in title.encode_utf16() {
        title_hex.push_str(&format!("{u:04X}"));
    }
    objects.push(format!("<< /Title <{title_hex}> /Producer (CSVcoder) >>").into_bytes());

    let mut out = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = Vec::new();
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(obj);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref_at = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for offset in &offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /Info {} 0 R >>\nstartxref\n{}\n%%EOF\n",
            objects.len() + 1,
            info_id,
            xref_at
        )
        .as_bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::font_bytes;

    /// The base64 asset must decode to the exact original font bytes.
    /// If the font is ever replaced on purpose, update the length and
    /// hash here in the same commit (see base64.rs for regeneration).
    #[test]
    fn embedded_font_decodes_byte_identically() {
        let font = font_bytes().unwrap();
        assert_eq!(font.len(), 759_720);
        // TrueType sfnt version 1.0 magic.
        assert_eq!(&font[..4], &[0x00, 0x01, 0x00, 0x00]);
        assert_eq!(
            crate::checksum::checksums(font).sha256_hex,
            "ae7b7855e115a5966d8b1b3f80f254ccc117ec86f9965e202ee2940453837280"
        );
        // Decoding is cached: same slice on the second call.
        assert!(std::ptr::eq(font, font_bytes().unwrap()));
    }
}
