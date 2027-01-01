//! Integration tests: parser edge cases, encodings, splice round-trip,
//! replace-all regressions from the debug report, filter/highlight logic,
//! checksum vectors, PDF structure, fuzz-style robustness and perf.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use csvcoder_core::*;
use std::path::PathBuf;
use std::time::Instant;

fn parsed(raw: &str, delim: char) -> Table {
    parse(raw, delim, None, None).unwrap()
}

fn values(raw: &str, table: &Table) -> Vec<Vec<String>> {
    (0..table.records.len())
        .map(|r| {
            (0..table.records[r].field_count as usize)
                .map(|c| table.value(raw, r, c).to_owned())
                .collect()
        })
        .collect()
}

// ---------- parser ----------

#[test]
fn basic_comma_and_header() {
    let raw = "name,city\nJaap,Leek\nSelina,Höringen\n";
    let t = parsed(raw, ',');
    assert_eq!(t.records.len(), 3);
    assert_eq!(t.column_count, 2);
    assert_eq!(t.value(raw, 2, 1), "Höringen");
    assert_eq!(t.data_row_count(), 2);
    assert!(t.diagnostics.is_empty());
}

#[test]
fn delimiters_semicolon_tab_custom_unicode() {
    assert_eq!(values("a;b\n1;2", &parsed("a;b\n1;2", ';'))[1], ["1", "2"]);
    assert_eq!(
        values("a\tb\n1\t2", &parsed("a\tb\n1\t2", '\t'))[1],
        ["1", "2"]
    );
    let raw = "a§b\n1§2";
    assert_eq!(values(raw, &parsed(raw, '§'))[1], ["1", "2"]);
    // Multi-byte emoji delimiter (impossible in the original).
    let raw = "a😀b\n1😀2";
    assert_eq!(values(raw, &parsed(raw, '😀'))[1], ["1", "2"]);
    assert!(validate_delimiter('"').is_err());
    assert!(validate_delimiter('\n').is_err());
    assert!(validate_delimiter('\0').is_err());
    assert!(validate_delimiter('|').is_ok());
}

#[test]
fn quoted_fields_escapes_and_embedded_newlines() {
    let raw = "a,b\n\"x,y\",\"he said \"\"hi\"\"\"\n\"line1\nline2\",z";
    let t = parsed(raw, ',');
    assert_eq!(t.records.len(), 3);
    assert_eq!(t.value(raw, 1, 0), "x,y");
    assert_eq!(t.value(raw, 1, 1), "he said \"hi\"");
    assert_eq!(t.value(raw, 2, 0), "line1\nline2");
    assert_eq!(t.value(raw, 2, 1), "z");
}

#[test]
fn empty_fields_and_delimiter_at_line_end() {
    let raw = "a,b,\n,,\nx,,";
    let t = parsed(raw, ',');
    assert_eq!(values(raw, &t)[0], ["a", "b", ""]);
    assert_eq!(values(raw, &t)[1], ["", "", ""]);
    assert_eq!(values(raw, &t)[2], ["x", "", ""]);
    // Trailing newline does not invent a record; blank line in the
    // middle is a record with one empty field.
    assert_eq!(parsed("a\nb\n", ',').records.len(), 2);
    assert_eq!(parsed("a\n\nb", ',').records.len(), 3);
    assert_eq!(parsed("", ',').records.len(), 0);
    assert_eq!(parsed("only,header", ',').records.len(), 1);
}

#[test]
fn cr_lf_crlf_mix() {
    let raw = "a,b\r\n1,2\n3,4\r5,6\r\n";
    let t = parsed(raw, ',');
    assert_eq!(t.records.len(), 4);
    assert_eq!(t.value(raw, 3, 0), "5");
}

#[test]
fn unterminated_quote_is_diagnostic_not_hang() {
    let raw = "a,b\n\"never closed,rest of file\nmore";
    let t = parsed(raw, ',');
    assert_eq!(t.records.len(), 2);
    assert!(t
        .diagnostics
        .iter()
        .any(|d| d.kind == DiagnosticKind::UnterminatedQuote));
    assert!(t.value(raw, 1, 0).contains("never closed"));
}

#[test]
fn stray_quote_and_text_after_closing_quote() {
    let raw = "a,b\nx\"y,\"abc\"def";
    let t = parsed(raw, ',');
    assert_eq!(t.value(raw, 1, 0), "x\"y");
    assert_eq!(t.value(raw, 1, 1), "abcdef");
    assert!(t
        .diagnostics
        .iter()
        .any(|d| d.kind == DiagnosticKind::StrayQuote));
    assert!(t
        .diagnostics
        .iter()
        .any(|d| d.kind == DiagnosticKind::TextAfterClosingQuote));
}

#[test]
fn ragged_rows_parse_and_report() {
    let raw = "a,b,c\n1\n2,3,4,5\n6,7,8";
    let t = parsed(raw, ',');
    assert_eq!(t.column_count, 4);
    assert_eq!(t.value(raw, 1, 2), ""); // missing reads empty
    assert_eq!(t.value(raw, 2, 3), "5"); // extra is kept
    assert_eq!(
        t.diagnostics
            .iter()
            .filter(|d| matches!(d.kind, DiagnosticKind::RaggedRow { .. }))
            .count(),
        2
    );
}

#[test]
fn nul_and_invalid_utf8_are_reported_not_truncating() {
    let (text, report) = decode(b"a,b\nx\0y,2\n3,4");
    assert!(report.contains_nul);
    let t = parsed(&text, ',');
    assert_eq!(t.records.len(), 3);
    assert_eq!(t.value(&text, 2, 0), "3");

    let (text, report) = decode(b"name\ncaf\xe9\nok");
    assert_eq!(report.invalid_sequences, 1);
    assert!(text.contains('\u{FFFD}'));
    assert!(text.contains("ok"));
}

#[test]
fn wide_and_long_cells_survive() {
    // >256 columns and >4095 chars: display limits, never data loss.
    let header: Vec<String> = (0..300).map(|i| format!("c{i}")).collect();
    let long = "x".repeat(10_000);
    let mut row: Vec<String> = (0..300).map(|i| i.to_string()).collect();
    row[299] = long.clone();
    let raw = format!("{}\n{}", header.join(","), row.join(","));
    let t = parsed(&raw, ',');
    assert_eq!(t.column_count, 300);
    assert_eq!(t.value(&raw, 1, 299), long);
}

// ---------- encoding ----------

#[test]
fn encoding_roundtrips() {
    for enc in [
        Encoding::Utf8,
        Encoding::Utf8Bom,
        Encoding::Utf16LeBom,
        Encoding::Utf16BeBom,
    ] {
        let text = "name,city\nJaap,Leek €\n";
        let bytes = encode(text, enc);
        let (back, report) = decode(&bytes);
        assert_eq!(back, text, "{enc:?}");
        assert_eq!(report.encoding, enc);
        assert_eq!(encode(&back, enc), bytes);
    }
}

#[test]
fn empty_utf16be_does_not_crash() {
    // Regression: original looped ~4 billion times on BOM-only BE file.
    let (text, report) = decode(&[0xFE, 0xFF]);
    assert_eq!(text, "");
    assert_eq!(report.encoding, Encoding::Utf16BeBom);
    assert_eq!(encode("", Encoding::Utf16BeBom), vec![0xFE, 0xFF]);
    let (text, _) = decode(&[0xFF, 0xFE]);
    assert_eq!(text, "");
    assert_eq!(encode("", Encoding::Utf16LeBom), vec![0xFF, 0xFE]);
}

#[test]
fn utf16_odd_byte_and_lone_surrogate_reported() {
    let (_, report) = decode(&[0xFF, 0xFE, b'a', 0, b'b']);
    assert_eq!(report.invalid_sequences, 1);
    // Lone high surrogate in LE.
    let (_, report) = decode(&[0xFF, 0xFE, 0x00, 0xD8, b'a', 0]);
    assert_eq!(report.invalid_sequences, 1);
}

// ---------- splice / round-trip ----------

#[test]
fn splice_changes_only_the_edited_cell() {
    let raw = "a,b,c\r\n\"x,y\",2,3\r\n4,5,6";
    let mut doc = Document::from_bytes(raw.as_bytes(), PathBuf::from("t.csv"), ',');
    doc.edit_cell(1, 1, "hello, \"world\"").unwrap();
    assert_eq!(
        doc.raw,
        "a,b,c\r\n\"x,y\",\"hello, \"\"world\"\"\",3\r\n4,5,6"
    );
    let t = doc.ensure_table().clone();
    assert_eq!(t.value(&doc.raw.clone(), 1, 1), "hello, \"world\"");
}

#[test]
fn splice_ragged_append_and_wide_file() {
    let raw = "a,b,c\n1\n";
    let mut doc = Document::from_bytes(raw.as_bytes(), PathBuf::from("t.csv"), ',');
    doc.edit_cell(1, 2, "z").unwrap();
    assert_eq!(doc.raw, "a,b,c\n1,,z\n");

    // Editing one cell in a 300-column file keeps all 300 columns.
    let header: Vec<String> = (0..300).map(|i| format!("c{i}")).collect();
    let row: Vec<String> = (0..300).map(|i| i.to_string()).collect();
    let raw = format!("{}\n{}", header.join(","), row.join(","));
    let mut doc = Document::from_bytes(raw.as_bytes(), PathBuf::from("t.csv"), ',');
    doc.edit_cell(1, 0, "changed").unwrap();
    let t = parsed(&doc.raw, ',');
    assert_eq!(t.column_count, 300);
    assert_eq!(t.value(&doc.raw, 1, 299), "299");
}

#[test]
fn serialize_reparse_roundtrip() {
    let raw = "a,b\n\"x,y\",\"q\"\"q\"\nplain,";
    let t = parsed(raw, ',');
    let rebuilt = serialize_table(raw, &t, ',', "\n");
    let t2 = parsed(&rebuilt, ',');
    assert_eq!(values(raw, &t), values(&rebuilt, &t2));
}

// ---------- replace (debug regressions) ----------

#[test]
fn replace_all_terminates_when_replacement_contains_needle() {
    // Original: infinite loop, document grows forever.
    let (out, n) = replace_all("a,b,c", ",", ", ", true).unwrap();
    assert_eq!(out, "a, b, c");
    assert_eq!(n, 2);
    let (out, n) = replace_all("2026 and 2026", "2026", "2026-01", true).unwrap();
    assert_eq!(out, "2026-01 and 2026-01");
    assert_eq!(n, 2);
}

#[test]
fn replace_all_boundary_reformation_terminates() {
    // Original: "abb" -> "ab" -> wrap finds "ab" again -> infinite.
    let (out, n) = replace_all("abb", "ab", "a", true).unwrap();
    assert_eq!(out, "ab");
    assert_eq!(n, 1);
}

#[test]
fn replace_all_empty_needle_refused_and_case_insensitive() {
    assert_eq!(
        replace_all("abc", "", "x", true),
        Err(ReplaceError::EmptyNeedle)
    );
    let (out, n) = replace_all("Foo foo FOO", "foo", "bar", false).unwrap();
    assert_eq!(out, "bar bar bar");
    assert_eq!(n, 3);
    // Unicode case folding with length change (İ -> i̇).
    let found = find_all("İstanbul", "i̇stanbul", false);
    assert_eq!(found.len(), 1);
}

// ---------- filter / highlight / column rule ----------

#[test]
fn filter_exact_case_insensitive_keeps_highlights() {
    let raw = "name,status\nA,Open\nB,closed\nC,OPEN\nD,Open now";
    let t = parsed(raw, ',');
    let visible = apply_filter(
        raw,
        &t,
        &Filter {
            column: 1,
            value: "open".into(),
        },
    );
    assert_eq!(visible, vec![1, 3]); // exact only, "Open now" excluded
    assert_eq!(count_filter(raw, &t, 1, "OPEN"), 2);

    let mut store = HighlightStore::default();
    store.toggle(t.records[3].id, 0, HighlightColor::Red);
    // Filter on/off does not move the highlight: keyed by RecordId.
    assert_eq!(store.get(t.records[3].id, 0), Some(HighlightColor::Red));
    // Same colour toggles off.
    assert!(!store.toggle(t.records[3].id, 0, HighlightColor::Red));
    assert!(store.is_empty());
}

#[test]
fn column_rule_marks_not_containing() {
    let raw = "id,status\n1,Open\n2,Closed\n3,open now\n4,";
    let t = parsed(raw, ',');
    assert_eq!(column_rule_matches(raw, &t, 1, "open").len(), 2);
    let mut store = HighlightStore::default();
    store.set(t.records[1].id, 1, HighlightColor::Green);
    let n = apply_column_rule(raw, &t, &mut store, 1, "open", HighlightColor::Red);
    assert_eq!(n, 2);
    // Existing highlight in the column was overwritten/cleared.
    assert_eq!(store.get(t.records[1].id, 1), None);
    assert_eq!(store.get(t.records[2].id, 1), Some(HighlightColor::Red));
    // Data untouched.
    assert_eq!(raw, "id,status\n1,Open\n2,Closed\n3,open now\n4,");
}

#[test]
fn highlight_all_exact_toggles() {
    let raw = "a,b\nx,1\ny,x\nx,2";
    let t = parsed(raw, ',');
    let mut store = HighlightStore::default();
    let (n, capped) = highlight_all_exact(raw, &t, &mut store, "X", HighlightColor::Yellow);
    assert_eq!(n, 3);
    assert!(!capped);
    assert_eq!(store.len(), 3);
    let (n, _) = highlight_all_exact(raw, &t, &mut store, "x", HighlightColor::Yellow);
    assert_eq!(n, 3);
    assert!(store.is_empty());
}

#[test]
fn raw_highlights_toggle_and_adjust() {
    let mut h = RawHighlights::default();
    assert!(h.toggle(2..5, HighlightColor::Red));
    assert!(!h.toggle(2..5, HighlightColor::Red));
    h.toggle(10..12, HighlightColor::Green);
    // Insert 3 bytes at position 0: range shifts.
    assert_eq!(h.adjust_for_edit(0..0, 3), 0);
    assert_eq!(h.ranges()[0].0, 13..15);
    // Edit overlapping the range drops it.
    assert_eq!(h.adjust_for_edit(14..20, 1), 1);
    assert!(h.is_empty());
}

#[test]
fn grid_search_finds_and_wraps() {
    let raw = "a,b\nfoo,1\n2,bar\n3,Foo";
    let t = parsed(raw, ',');
    let visible: Vec<usize> = (1..t.records.len()).collect();
    assert_eq!(count_in_grid(raw, &t, &visible, "foo", false), 2);
    assert_eq!(
        find_in_grid(raw, &t, &visible, "foo", false, None, false),
        Some((0, 0))
    );
    assert_eq!(
        find_in_grid(raw, &t, &visible, "foo", false, Some((0, 0)), false),
        Some((2, 1))
    );
    // Wrap back to the first.
    assert_eq!(
        find_in_grid(raw, &t, &visible, "foo", false, Some((2, 1)), false),
        Some((0, 0))
    );
    assert_eq!(
        find_in_grid(raw, &t, &visible, "zzz", false, None, false),
        None
    );
}

// ---------- checksum / version ----------

#[test]
fn checksum_known_vectors() {
    let c = checksums(b"");
    assert_eq!(c.md5_hex, "d41d8cd98f00b204e9800998ecf8427e");
    assert_eq!(
        c.sha256_hex,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    let c = checksums(b"abc");
    assert_eq!(c.md5_hex, "900150983cd24fb0d6963f7d28e17f72");
    assert_eq!(
        c.sha256_hex,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn version_json_parsing_is_bounded() {
    assert_eq!(
        parse_version_json("{\"version\": \"2.0.0\"}").as_deref(),
        Some("2.0.0")
    );
    assert_eq!(parse_version_json("{\"version\": 123}"), None);
    // Unterminated string is rejected, not accepted as a version (m6).
    assert_eq!(parse_version_json("{\"version\": \"2.0"), None);
    assert_eq!(parse_version_json("not json"), None);
    assert_eq!(parse_version_json(""), None);
    assert!(is_newer("2.0.0", "2.0.0-alpha.1"));
    assert!(is_newer("1.2.0", "1.1.9"));
    assert!(!is_newer("1.1.0", "1.1.0"));
    assert!(!is_newer("1.0.0", "2.0.0"));
}

// ---------- document save/open safety ----------

#[test]
fn atomic_save_and_failed_open_keeps_document() {
    let dir = std::env::temp_dir().join(format!("csvcoder-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("data.csv");
    let mut doc = Document::from_bytes(b"a,b\n1,2", path.clone(), ',');
    doc.edit_cell(1, 0, "changed");
    assert!(doc.dirty);
    doc.save_to(&path).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "a,b\nchanged,2");
    // No temp file left behind.
    let leftovers: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains("csvcoder-tmp"))
        .collect();
    assert!(leftovers.is_empty());

    // Failed open: read errors, existing document untouched.
    let missing = dir.join("does-not-exist.csv");
    assert!(read_file_guarded(&missing).is_err());
    assert_eq!(doc.path.as_deref(), Some(path.as_path()));
    assert_eq!(doc.raw, "a,b\nchanged,2");

    // Save to an impossible location errors instead of truncating.
    let bad = dir.join("no-such-dir").join("x.csv");
    assert!(doc.save_to(&bad).is_err());
    std::fs::remove_dir_all(&dir).ok();
}

// ---------- PDF ----------

#[test]
fn pdf_structure_unicode_and_pagination() {
    let data = PdfData {
        title: "klanten.csv".into(),
        headers: vec!["Naam".into(), "Bedrag".into(), "Notitie".into()],
        rows: (0..80)
            .map(|i| {
                vec![
                    PdfCell {
                        text: format!("Persoon {i} éè €"),
                        highlight: if i == 3 {
                            Some(HighlightColor::Yellow)
                        } else {
                            None
                        },
                    },
                    PdfCell {
                        text: format!("{i},50"),
                        highlight: None,
                    },
                    PdfCell {
                        text: "日本語テスト".into(),
                        highlight: None,
                    },
                ]
            })
            .collect(),
    };
    let out = export_pdf(&data, None, None).unwrap();
    assert!(out.bytes.starts_with(b"%PDF-1.4"));
    assert!(out.bytes.windows(5).any(|w| w == b"%%EOF"));
    assert!(out.pages >= 2, "80 rows should paginate, got {}", out.pages);
    let text = String::from_utf8_lossy(&out.bytes);
    assert!(text.contains("/Type0"));
    assert!(text.contains("/ToUnicode"));
    assert!(text.contains("/FontFile2"));
}

#[test]
fn pdf_empty_and_single_cell() {
    let empty = PdfData {
        title: "empty".into(),
        headers: vec!["A".into()],
        rows: vec![],
    };
    let out = export_pdf(&empty, None, None).unwrap();
    assert_eq!(out.pages, 1);
    let one = PdfData {
        title: "one".into(),
        headers: vec!["A".into()],
        rows: vec![vec![PdfCell {
            text: "x".into(),
            highlight: Some(HighlightColor::Red),
        }]],
    };
    assert!(export_pdf(&one, None, None).is_ok());
}

// ---------- fuzz-style robustness ----------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*, deterministic.
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

#[test]
fn fuzz_random_input_never_panics_or_hangs() {
    let alphabet: &[char] = &[
        'a', 'b', ',', ';', '"', '\n', '\r', '\t', '§', 'é', '\0', ' ', '=', '😀',
    ];
    let mut rng = Rng(0x1234_5678_9abc_def0);
    for _ in 0..10_000 {
        let len = (rng.next() % 200) as usize;
        let raw: String = (0..len)
            .map(|_| alphabet[(rng.next() as usize) % alphabet.len()])
            .collect();
        for delim in [',', ';', '§'] {
            let t = parsed(&raw, delim);
            // Every field value must be readable.
            for r in 0..t.records.len() {
                for c in 0..t.column_count.min(300) {
                    let _ = t.value(&raw, r, c);
                }
            }
            let _ = apply_filter(
                &raw,
                &t,
                &Filter {
                    column: 0,
                    value: "a".into(),
                },
            );
        }
        // Replace-all always terminates with count == matches in original.
        let (out, n) = replace_all(&raw, "a", "aa", true).unwrap();
        assert_eq!(n, find_all(&raw, "a", true).len());
        let _ = out;
        // Random bytes through decode.
        let bytes: Vec<u8> = (0..len).map(|_| (rng.next() % 256) as u8).collect();
        let (text, _) = decode(&bytes);
        let _ = parsed(&text, ',');
    }
}

#[test]
fn property_splice_isolation_random() {
    let mut rng = Rng(42);
    for _ in 0..500 {
        let rows = 1 + (rng.next() % 8) as usize;
        let cols = 1 + (rng.next() % 6) as usize;
        let mut raw = String::new();
        for r in 0..rows {
            for c in 0..cols {
                if c > 0 {
                    raw.push(',');
                }
                raw.push_str(&format!("v{r}_{c}"));
            }
            raw.push('\n');
        }
        let before = values(&raw, &parsed(&raw, ','));
        let mut doc = Document::from_bytes(raw.as_bytes(), PathBuf::from("t.csv"), ',');
        let er = (rng.next() as usize) % rows;
        let ec = (rng.next() as usize) % cols;
        doc.edit_cell(er, ec, "NEW, \"val\"").unwrap();
        let after = values(&doc.raw, &parsed(&doc.raw, ','));
        for r in 0..rows {
            for c in 0..cols {
                if r == er && c == ec {
                    assert_eq!(after[r][c], "NEW, \"val\"");
                } else {
                    assert_eq!(after[r][c], before[r][c], "cell {r},{c} changed");
                }
            }
        }
    }
}

// ---------- performance ----------

#[test]
fn perf_100k_rows() {
    let mut raw = String::with_capacity(20_000_000);
    raw.push_str("id,name,city,status,amount,note,a,b,c,d,e,f,g,h,i,j,k,l,m,n\n");
    for i in 0..100_000 {
        raw.push_str(&format!(
            "{i},Person {i},City{},{},{i}.50,note text {i},1,2,3,4,5,6,7,8,9,10,11,12,13\n",
            i % 50,
            if i % 3 == 0 { "Open" } else { "Closed" }
        ));
    }
    let t0 = Instant::now();
    let t = parsed(&raw, ',');
    let parse_time = t0.elapsed();
    assert_eq!(t.records.len(), 100_001);

    let t0 = Instant::now();
    let visible = apply_filter(
        &raw,
        &t,
        &Filter {
            column: 3,
            value: "open".into(),
        },
    );
    let filter_time = t0.elapsed();
    assert_eq!(visible.len(), 33_334);

    let t0 = Instant::now();
    let found = find_all(&raw, "Person 99999", false);
    let search_time = t0.elapsed();
    assert_eq!(found.len(), 1);

    eprintln!(
        "perf 100k x 20 ({} bytes): parse {:?}, filter {:?}, search {:?}",
        raw.len(),
        parse_time,
        filter_time,
        search_time
    );
    // Generous ceilings: these guard against algorithmic regressions
    // (quadratic behaviour), not machine speed.
    assert!(parse_time.as_secs() < 10, "parse too slow: {parse_time:?}");
    assert!(
        filter_time.as_secs() < 5,
        "filter too slow: {filter_time:?}"
    );
}

// ---------- QA fix round (2027-01-01) regressions ----------

#[test]
fn grid_search_fresh_start_visits_every_cell() {
    // QA B3: a fresh search used to skip the second cell entirely.
    // Needle in each position of a 2x3 grid, fresh forwards/backwards.
    for needle_at in 0..6usize {
        let mut cells = ["x", "x", "x", "x", "x", "x"];
        cells[needle_at] = "needle";
        let raw = format!(
            "a,b,c\n{},{},{}\n{},{},{}",
            cells[0], cells[1], cells[2], cells[3], cells[4], cells[5]
        );
        let t = parsed(&raw, ',');
        let visible: Vec<usize> = (1..t.records.len()).collect();
        let expect = Some((needle_at / 3, needle_at % 3));
        assert_eq!(
            find_in_grid(&raw, &t, &visible, "needle", false, None, false),
            expect,
            "fresh forwards, needle at {needle_at}"
        );
        assert_eq!(
            find_in_grid(&raw, &t, &visible, "needle", false, None, true),
            expect,
            "fresh backwards, needle at {needle_at}"
        );
    }
    // The exact QA reproduction: needle only in the second cell.
    let raw = "a,b\nx,needle";
    let t = parsed(raw, ',');
    assert_eq!(
        find_in_grid(raw, &t, &[1], "needle", false, None, false),
        Some((0, 1))
    );
    // Wrap-around from after the last cell, and backwards wrap.
    let raw = "a,b\nneedle,x\ny,z";
    let t = parsed(raw, ',');
    let visible = vec![1, 2];
    assert_eq!(
        find_in_grid(raw, &t, &visible, "needle", false, Some((1, 1)), false),
        Some((0, 0))
    );
    assert_eq!(
        find_in_grid(raw, &t, &visible, "needle", false, Some((0, 0)), true),
        Some((0, 0)),
        "backwards from the match wraps all the way around to it"
    );
    // Inconsistent inputs do not panic (QA m2): zero columns, stale
    // start position.
    let empty = Table::default();
    assert_eq!(
        find_in_grid("", &empty, &[1], "x", false, None, false),
        None
    );
    assert_eq!(
        find_in_grid(raw, &t, &visible, "needle", false, Some((99, 99)), false),
        Some((0, 0))
    );
}

#[test]
fn search_and_highlight_cover_columns_beyond_256() {
    // QA M4: the 256 limit is display-only; search/count/highlight
    // must see column 299.
    let header: Vec<String> = (0..300).map(|i| format!("c{i}")).collect();
    let mut row: Vec<String> = (0..300).map(|_| "x".to_owned()).collect();
    row[299] = "needle".to_owned();
    let raw = format!("{}\n{}", header.join(","), row.join(","));
    let t = parsed(&raw, ',');
    assert_eq!(t.column_count, 300);
    assert_eq!(count_in_grid(&raw, &t, &[1], "needle", false), 1);
    assert_eq!(
        find_in_grid(&raw, &t, &[1], "needle", false, None, false),
        Some((0, 299))
    );
    let mut store = HighlightStore::default();
    let (n, capped) = highlight_all_exact(&raw, &t, &mut store, "needle", HighlightColor::Red);
    assert_eq!((n, capped), (1, false));
    assert_eq!(store.get(t.records[1].id, 299), Some(HighlightColor::Red));
}

#[test]
fn raw_highlight_all_is_linear_at_the_cap() {
    // QA M1: 200k occurrences used to take minutes (quadratic).
    let raw = "a,".repeat(200_000);
    let matches = find_all(&raw, "a", true);
    assert_eq!(matches.len(), 200_000);
    let mut h = RawHighlights::default();
    let t0 = Instant::now();
    let (n, removed) = h.toggle_all(&matches, HighlightColor::Yellow);
    let on_time = t0.elapsed();
    assert_eq!((n, removed), (200_000, false));
    assert_eq!(h.len(), 200_000);
    let t0 = Instant::now();
    let (n, removed) = h.toggle_all(&matches, HighlightColor::Yellow);
    let off_time = t0.elapsed();
    assert_eq!((n, removed), (200_000, true));
    assert!(h.is_empty());
    eprintln!("raw highlight-all 200k: on {on_time:?}, off {off_time:?}");
    assert!(on_time.as_secs() < 5, "toggle on too slow: {on_time:?}");
    assert!(off_time.as_secs() < 5, "toggle off too slow: {off_time:?}");
    // Overlapping existing highlights are replaced, others kept.
    h.toggle(0..3, HighlightColor::Red); // covers first "a,"
    h.toggle(500_000..500_001, HighlightColor::Green); // far away
    let (n, removed) = h.toggle_all(&matches[..10], HighlightColor::Yellow);
    assert_eq!((n, removed), (10, false));
    assert!(h.ranges().iter().all(|(r, _)| r.start != 0 || r.end != 3));
    assert!(h
        .ranges()
        .iter()
        .any(|(r, c)| *r == (500_000..500_001) && *c == HighlightColor::Green));
}

#[test]
fn raw_highlights_set_all_restores_invariant() {
    // QA m3: overlapping/empty ranges must not survive set_all.
    let mut h = RawHighlights::default();
    h.set_all(vec![
        (5..9, HighlightColor::Red),
        (0..6, HighlightColor::Green),
        (9..9, HighlightColor::Yellow),
        (20..22, HighlightColor::Red),
    ]);
    assert_eq!(
        h.ranges(),
        &[(0..6, HighlightColor::Green), (20..22, HighlightColor::Red)]
    );
}

#[test]
fn version_prerelease_comparison_is_semver() {
    // QA M8.
    assert!(is_newer("2.0.0-alpha.2", "2.0.0-alpha.1"));
    assert!(!is_newer("2.0.0-alpha.1", "2.0.0-alpha.2"));
    assert!(is_newer("2.0.0-alpha.10", "2.0.0-alpha.9"));
    assert!(is_newer("2.0.0-beta", "2.0.0-alpha.99"));
    assert!(is_newer("2.0.0-alpha.1", "2.0.0-alpha"));
    assert!(is_newer("2.0.0", "2.0.0-rc.1"));
    assert!(!is_newer("2.0.0-rc.1", "2.0.0"));
    // Build metadata ignored, hyphen inside it is not a prerelease.
    assert!(!is_newer("2.0.0+build-1", "2.0.0"));
    assert!(!is_newer("2.0.0", "2.0.0+build-1"));
    assert!(is_newer("2.0.1+build", "2.0.0"));
    assert!(!is_newer("2.0.0-alpha.1", "2.0.0-alpha.1"));
}

#[test]
fn serialize_keeps_trailing_empty_record() {
    // QA m1.
    for raw in ["a\n\n", "\n", "\n\n", "a,b\n1,2\n\n", "\"\""] {
        let t = parsed(raw, ',');
        let rebuilt = serialize_table(raw, &t, ',', "\n");
        let t2 = parsed(&rebuilt, ',');
        assert_eq!(
            values(raw, &t),
            values(&rebuilt, &t2),
            "round-trip of {raw:?} via {rebuilt:?}"
        );
    }
}

#[test]
fn splice_refuses_inconsistent_input() {
    // QA m2: stale table, absurd column, zero-field record.
    let mut raw = "a,b\n1,2".to_owned();
    let t = parsed(&raw, ',');
    assert!(splice_cell(&mut raw, &t, 1, 1_000_000, "x", ',').is_none());
    assert_eq!(raw, "a,b\n1,2", "refused splice must not mutate");
    let stale = parsed("a,b,c,d,e,f,g,h\n1,2,3,4,5,6,7,8,9,10", ',');
    let mut short = "x".to_owned();
    assert!(splice_cell(&mut short, &stale, 1, 9, "y", ',').is_none());
    assert_eq!(short, "x");
    assert!(splice_cell(&mut short, &Table::default(), 0, 0, "y", ',').is_none());
}

#[test]
fn case_insensitive_is_consistent() {
    // QA m4: sigma, dotted capital I, sharp s — same answer in raw
    // search and in the grid/contains path.
    assert_eq!(find_all("ΟΣ", "ος", false).len(), 1);
    assert!(contains_ci("ΟΣ", "ος"));
    assert_eq!(find_all("ΟΣ", "οσ", false).len(), 0);
    assert!(!contains_ci("ΟΣ", "οσ"));
    assert_eq!(find_all("İ", "i", false), vec![0..2]);
    assert!(contains_ci("İ", "i"));
    // ß is not ss under lowercasing (documented, consistent).
    assert!(find_all("straße", "STRASSE", false).is_empty());
    assert!(!contains_ci("straße", "STRASSE"));
    assert_eq!(find_all("straße", "STRAßE", false).len(), 1);
    assert!(contains_ci("straße", "STRAßE"));
}

#[test]
fn utf32_bom_is_not_misread_as_utf16() {
    // QA m6.
    let le = [
        0xFF, 0xFE, 0x00, 0x00, b'a', 0, 0, 0, b',', 0, 0, 0, b'b', 0, 0, 0,
    ];
    let (text, report) = decode(&le);
    assert_eq!(text, "a,b");
    assert_eq!(report.encoding, Encoding::Utf32LeBom);
    assert_eq!(encode(&text, report.encoding), le);
    let be = [0x00, 0x00, 0xFE, 0xFF, 0, 0, 0, b'a'];
    let (text, report) = decode(&be);
    assert_eq!(text, "a");
    assert_eq!(report.encoding, Encoding::Utf32BeBom);
    assert_eq!(encode(&text, report.encoding), be);
}

#[test]
fn parse_load_estimate_flags_extreme_density() {
    // QA M7: 10 MB of commas asks; a normal large file does not.
    let commas = ",".repeat(10_000_000);
    let load = estimate_parse_load(&commas, ',');
    assert_eq!(load.fields_est, 10_000_001);
    assert!(load.needs_confirmation(commas.len()));
    let mut normal = String::from("id,name,city,status\n");
    for i in 0..500_000 {
        normal.push_str(&format!("{i},Person {i},Leek,Open\n"));
    }
    let load = estimate_parse_load(&normal, ',');
    assert!(!load.needs_confirmation(normal.len()));
    let small = estimate_parse_load("a,b\n1,2", ',');
    assert!(!small.needs_confirmation(7));
}

#[cfg(unix)]
#[test]
fn atomic_write_preserves_mode_symlink_and_long_names() {
    // QA M6.
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = std::env::temp_dir().join(format!("csvcoder-atomic-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    // Mode 640 survives a save.
    let path = dir.join("mode.csv");
    std::fs::write(&path, "old").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    atomic_write(&path, b"new").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o640
    );

    // Saving through a symlink writes the target, keeps the link.
    let target = dir.join("real.csv");
    let link = dir.join("link.csv");
    std::fs::write(&target, "old").unwrap();
    symlink(&target, &link).unwrap();
    atomic_write(&link, b"via link").unwrap();
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "via link");
    assert!(std::fs::symlink_metadata(&link)
        .unwrap()
        .file_type()
        .is_symlink());

    // A dangling symlink is an error, not silently replaced.
    let dangling = dir.join("dangling.csv");
    symlink(dir.join("missing-target.csv"), &dangling).unwrap();
    assert!(atomic_write(&dangling, b"x").is_err());
    assert!(std::fs::symlink_metadata(&dangling)
        .unwrap()
        .file_type()
        .is_symlink());

    // A pre-planted symlink at the old predictable temp path is not
    // followed; the victim file stays untouched.
    let victim = dir.join("victim.txt");
    std::fs::write(&victim, "precious").unwrap();
    let planted = dir.join(format!(".data.csv.csvcoder-tmp-{}", std::process::id()));
    symlink(&victim, &planted).unwrap();
    atomic_write(&dir.join("data.csv"), b"a,b").unwrap();
    assert_eq!(std::fs::read_to_string(&victim).unwrap(), "precious");

    // 254-char file name saves fine (short temp name).
    let long_name = format!("{}.csv", "x".repeat(250));
    assert_eq!(long_name.len(), 254);
    let long_path = dir.join(&long_name);
    atomic_write(&long_path, b"a,b").unwrap();
    assert_eq!(std::fs::read_to_string(&long_path).unwrap(), "a,b");

    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn pdf_exports_cells_beyond_headers() {
    // QA m5/M4: extra cells get a generic header, not dropped.
    let data = PdfData {
        title: "t".into(),
        headers: vec!["A".into()],
        rows: vec![vec![
            PdfCell {
                text: "one".into(),
                highlight: None,
            },
            PdfCell {
                text: "VERLOREN-CEL".into(),
                highlight: None,
            },
        ]],
    };
    let out = export_pdf(&data, None, None).unwrap();
    assert!(out.bytes.starts_with(b"%PDF"));
    // The extra column header text is in the ToUnicode map; page count
    // stays 1 and generation succeeds with both columns laid out.
    assert_eq!(out.pages, 1);
}

#[test]
fn lossy_save_guard_in_core() {
    // QA M3 at API level: unchanged lossy save to own path is a
    // no-op, other lossy saves refuse until explicitly confirmed.
    let dir = std::env::temp_dir().join(format!("csvcoder-lossy-core-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("legacy.csv");
    let original: &[u8] = b"caf\xe9,b";
    std::fs::write(&path, original).unwrap();
    let mut doc = Document::from_bytes(original, path.clone(), ',');
    assert!(doc.save_is_lossy());
    doc.save_to(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), original);
    doc.edit_cell(0, 1, "changed");
    assert!(doc.save_to(&path).is_err(), "dirty lossy save refused");
    assert_eq!(std::fs::read(&path).unwrap(), original);
    doc.save_to_lossy_confirmed(&path).unwrap();
    assert!(String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains("changed"));
    std::fs::remove_dir_all(&dir).ok();
}
