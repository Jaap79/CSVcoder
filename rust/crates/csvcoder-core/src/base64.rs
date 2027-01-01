//! Minimal standard-alphabet base64 decoder (RFC 4648, with padding).
//!
//! Why this exists: the two binary assets (embedded PDF font and the
//! Windows icon) are stored in the repository as base64 *text*
//! (`*.b64`, wrapped at 76 columns) instead of as binary files. That
//! keeps every file in the tree plain UTF-8 text, which makes the
//! assets reviewable in a diff and lets text-only tooling (including
//! the snapshot push used to publish this branch) carry them without
//! a binary channel. The decoded bytes are identical to the original
//! binaries; a unit test pins the font's length and SHA-256.
//!
//! Regenerate an asset after replacing the original binary, e.g.:
//! `base64 -w 76 DejaVuSans.ttf > assets/DejaVuSans.ttf.b64`
//! (GNU coreutils; on macOS: `base64 -b 76 -i DejaVuSans.ttf -o
//! assets/DejaVuSans.ttf.b64`).
//!
//! A copy of this decoder lives in `crates/csvcoder-app/build.rs`
//! (build scripts cannot use this crate); keep the two in sync.
//! Writing a decoder here instead of adding the `base64` crate keeps
//! the dependency surface unchanged for ~50 lines of stable logic.

/// Decode standard base64. ASCII whitespace (the 76-column wrapping)
/// is ignored; padding must be present and correct. Anything else is
/// an error, never a panic and never a silent truncation.
pub(crate) fn decode(input: &str) -> Result<Vec<u8>, &'static str> {
    let symbols: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if symbols.len() % 4 != 0 {
        return Err("base64 length is not a multiple of 4");
    }
    let padding = symbols.iter().rev().take_while(|&&b| b == b'=').count();
    if padding > 2 {
        return Err("base64 has more than two padding characters");
    }
    let data_len = symbols.len() - padding;
    if symbols[..data_len].contains(&b'=') {
        return Err("base64 padding is not at the end");
    }
    let mut out = Vec::with_capacity(symbols.len() / 4 * 3);
    for quad in symbols.chunks_exact(4) {
        let mut acc: u32 = 0;
        for &symbol in quad {
            let value = match symbol {
                b'A'..=b'Z' => u32::from(symbol - b'A'),
                b'a'..=b'z' => u32::from(symbol - b'a') + 26,
                b'0'..=b'9' => u32::from(symbol - b'0') + 52,
                b'+' => 62,
                b'/' => 63,
                b'=' => 0,
                _ => return Err("invalid base64 character"),
            };
            acc = (acc << 6) | value;
        }
        out.push((acc >> 16) as u8);
        out.push((acc >> 8) as u8);
        out.push(acc as u8);
    }
    out.truncate(out.len() - padding);
    Ok(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::decode;

    #[test]
    fn rfc4648_vectors() {
        // RFC 4648 section 10 test vectors.
        assert_eq!(decode("").unwrap(), b"");
        assert_eq!(decode("Zg==").unwrap(), b"f");
        assert_eq!(decode("Zm8=").unwrap(), b"fo");
        assert_eq!(decode("Zm9v").unwrap(), b"foo");
        assert_eq!(decode("Zm9vYg==").unwrap(), b"foob");
        assert_eq!(decode("Zm9vYmE=").unwrap(), b"fooba");
        assert_eq!(decode("Zm9vYmFy").unwrap(), b"foobar");
    }

    #[test]
    fn whitespace_and_binary_bytes() {
        // 76-column wrapping and other ASCII whitespace are ignored.
        assert_eq!(decode("Zm9v\nYmFy\r\n").unwrap(), b"foobar");
        assert_eq!(decode("  Zm9v\tYmFy  ").unwrap(), b"foobar");
        // Non-text bytes survive: NULs and 0xFF.
        assert_eq!(decode("AAEC").unwrap(), [0, 1, 2]);
        assert_eq!(decode("/w==").unwrap(), [255]);
        assert_eq!(decode("////").unwrap(), [255, 255, 255]);
    }

    #[test]
    fn invalid_input_is_an_error_not_a_panic() {
        for bad in [
            "Z",        // length not a multiple of 4
            "Zg=",      // short padding
            "Zg",       // missing padding
            "====",     // only padding
            "Z===",     // three padding characters
            "Zg=a",     // padding in the middle
            "Zm=v",     // padding in the middle
            "Zm9v====", // four padding characters
            "Zm9!",     // outside the alphabet
            "Zm9-",     // URL-safe alphabet is not accepted
            "Zm9_",     // URL-safe alphabet is not accepted
        ] {
            assert!(decode(bad).is_err(), "expected error for {bad:?}");
        }
    }
}
