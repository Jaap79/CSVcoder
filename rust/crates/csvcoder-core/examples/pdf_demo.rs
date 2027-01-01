//! Generate a sample PDF for manual inspection: cargo run --example pdf_demo -- out.pdf
#![allow(clippy::expect_used)]
use csvcoder_core::{export_pdf, HighlightColor, PdfCell, PdfData};

fn main() {
    let rows = (0..60)
        .map(|i| {
            vec![
                PdfCell {
                    text: format!("Persoon {i} éè"),
                    highlight: None,
                },
                PdfCell {
                    text: if i % 3 == 0 {
                        "Open".into()
                    } else {
                        "Closed".into()
                    },
                    highlight: if i % 3 == 0 {
                        Some(HighlightColor::Yellow)
                    } else {
                        None
                    },
                },
                PdfCell {
                    text: format!("€ {i},50 — 日本語"),
                    highlight: None,
                },
            ]
        })
        .collect();
    let data = PdfData {
        title: "klanten.csv".into(),
        headers: vec!["Naam".into(), "Status".into(), "Bedrag".into()],
        rows,
    };
    let out = export_pdf(&data, None, None).expect("pdf");
    let path = std::env::args().nth(1).unwrap_or_else(|| "out.pdf".into());
    std::fs::write(&path, &out.bytes).expect("write");
    println!("{} pages, {} bytes -> {}", out.pages, out.bytes.len(), path);
}
