//! BOM detection and UTF-8 / UTF-16 / UTF-32 decode+encode. UTF-16
//! without a BOM is not guessed (it reads as UTF-8 with NULs and the
//! NUL warning fires); guessing would misread binary-ish files.
//! No legacy codepages (documented deferral). Invalid input is reported,
//! never silently swallowed: the caller decides how to present it.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Encoding {
    #[default]
    Utf8,
    Utf8Bom,
    Utf16LeBom,
    Utf16BeBom,
    Utf32LeBom,
    Utf32BeBom,
}

impl Encoding {
    pub fn label(self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => "UTF-8 BOM",
            Encoding::Utf16LeBom => "UTF-16LE BOM",
            Encoding::Utf16BeBom => "UTF-16BE BOM",
            Encoding::Utf32LeBom => "UTF-32LE BOM",
            Encoding::Utf32BeBom => "UTF-32BE BOM",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecodeReport {
    pub encoding: Encoding,
    /// Bytes that were not valid in the detected encoding and were
    /// replaced with U+FFFD (or dropped, for a trailing odd UTF-16 byte).
    pub invalid_sequences: usize,
    /// The decoded text contains NUL characters. They are kept in the
    /// document (unlike the original, which truncated at the first NUL).
    pub contains_nul: bool,
}

pub fn decode(bytes: &[u8]) -> (String, DecodeReport) {
    let mut report = DecodeReport::default();
    let text = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        report.encoding = Encoding::Utf8Bom;
        decode_utf8_lossy_counted(&bytes[3..], &mut report)
    } else if bytes.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
        // Must precede the UTF-16LE check: this BOM starts with FF FE
        // and used to be misread as UTF-16LE with NULs (QA m6).
        report.encoding = Encoding::Utf32LeBom;
        decode_utf32(&bytes[4..], true, &mut report)
    } else if bytes.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        report.encoding = Encoding::Utf32BeBom;
        decode_utf32(&bytes[4..], false, &mut report)
    } else if bytes.starts_with(&[0xFF, 0xFE]) {
        report.encoding = Encoding::Utf16LeBom;
        decode_utf16(&bytes[2..], true, &mut report)
    } else if bytes.starts_with(&[0xFE, 0xFF]) {
        report.encoding = Encoding::Utf16BeBom;
        decode_utf16(&bytes[2..], false, &mut report)
    } else {
        report.encoding = Encoding::Utf8;
        decode_utf8_lossy_counted(bytes, &mut report)
    };
    report.contains_nul = text.contains('\0');
    (text, report)
}

fn decode_utf8_lossy_counted(bytes: &[u8], report: &mut DecodeReport) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_owned(),
        Err(_) => {
            // Count invalid sequences the same way from_utf8_lossy replaces them.
            let mut rest = bytes;
            let mut out = String::with_capacity(bytes.len());
            loop {
                match std::str::from_utf8(rest) {
                    Ok(s) => {
                        out.push_str(s);
                        break;
                    }
                    Err(e) => {
                        let valid = e.valid_up_to();
                        if let Ok(s) = std::str::from_utf8(&rest[..valid]) {
                            out.push_str(s);
                        }
                        report.invalid_sequences += 1;
                        out.push('\u{FFFD}');
                        let skip = e.error_len().unwrap_or(rest.len() - valid);
                        rest = &rest[valid + skip..];
                        if rest.is_empty() {
                            break;
                        }
                    }
                }
            }
            out
        }
    }
}

fn decode_utf16(bytes: &[u8], little_endian: bool, report: &mut DecodeReport) -> String {
    if bytes.len() % 2 == 1 {
        // Trailing odd byte: cannot form a code unit. Report, don't hide it.
        report.invalid_sequences += 1;
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| {
            if little_endian {
                u16::from_le_bytes([pair[0], pair[1]])
            } else {
                u16::from_be_bytes([pair[0], pair[1]])
            }
        })
        .collect();
    let mut out = String::with_capacity(units.len());
    for item in char::decode_utf16(units) {
        match item {
            Ok(c) => out.push(c),
            Err(_) => {
                report.invalid_sequences += 1;
                out.push('\u{FFFD}');
            }
        }
    }
    out
}

fn decode_utf32(bytes: &[u8], little_endian: bool, report: &mut DecodeReport) -> String {
    if bytes.len() % 4 != 0 {
        report.invalid_sequences += 1;
    }
    let mut out = String::with_capacity(bytes.len() / 4);
    for chunk in bytes.chunks_exact(4) {
        let v = if little_endian {
            u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
        } else {
            u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
        };
        match char::from_u32(v) {
            Some(c) => out.push(c),
            None => {
                report.invalid_sequences += 1;
                out.push('\u{FFFD}');
            }
        }
    }
    out
}

pub fn encode(text: &str, encoding: Encoding) -> Vec<u8> {
    match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => {
            let mut out = Vec::with_capacity(text.len() + 3);
            out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            out.extend_from_slice(text.as_bytes());
            out
        }
        Encoding::Utf32LeBom | Encoding::Utf32BeBom => {
            let le = encoding == Encoding::Utf32LeBom;
            let mut out = Vec::with_capacity(4 + text.len() * 4);
            out.extend_from_slice(if le {
                &[0xFF, 0xFE, 0x00, 0x00]
            } else {
                &[0x00, 0x00, 0xFE, 0xFF]
            });
            for c in text.chars() {
                let v = c as u32;
                out.extend_from_slice(&if le { v.to_le_bytes() } else { v.to_be_bytes() });
            }
            out
        }
        Encoding::Utf16LeBom | Encoding::Utf16BeBom => {
            let le = encoding == Encoding::Utf16LeBom;
            let mut out = Vec::with_capacity(2 + text.len() * 2);
            out.extend_from_slice(if le { &[0xFF, 0xFE] } else { &[0xFE, 0xFF] });
            // Empty text encodes to just the BOM. (Regression: the original
            // crashed/hung on an empty UTF-16BE document.)
            for unit in text.encode_utf16() {
                out.extend_from_slice(&if le {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                });
            }
            out
        }
    }
}
