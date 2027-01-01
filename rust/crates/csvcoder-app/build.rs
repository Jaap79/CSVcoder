//! Windows only: embed icon + version info via winresource.
//!
//! The icon is stored as base64 text (`assets/icon.ico.b64`) so every
//! file in the tree stays plain UTF-8 and reviewable as text (see
//! `crates/csvcoder-core/src/base64.rs` for the rationale). This
//! script decodes it to `OUT_DIR/icon.ico` and hands that path to
//! winresource. Regenerate after replacing the icon with:
//! `base64 -w 76 icon.ico > assets/icon.ico.b64`
//! (GNU coreutils; on macOS: `base64 -b 76 -i icon.ico -o
//! assets/icon.ico.b64`).
//!
//! Everything here is tolerant by design: a missing resource
//! compiler (cross-check without mingw), a missing/unreadable asset
//! or a decode failure must never break `cargo check`; it only
//! skips the icon/resource step with a warning. A real Windows
//! build has the resource compiler and embeds both.

fn main() {
    // The build script itself runs on the host, so check the
    // *target* OS via the environment.
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    match decoded_icon_path() {
        Ok(icon_path) => {
            res.set_icon(&icon_path);
        }
        Err(e) => {
            println!("cargo:warning=icon skipped: {e}");
        }
    }
    res.set("ProductName", "CSVcoder");
    res.set("FileDescription", "CSVcoder - CSV viewer and editor");
    res.set(
        "FileVersion",
        &std::env::var("CARGO_PKG_VERSION").unwrap_or_default(),
    );
    if let Err(e) = res.compile() {
        // Missing resource compiler (e.g. cross-check without mingw)
        // must not break `cargo check`; a real Windows build has it.
        println!("cargo:warning=winresource skipped: {e}");
    }
}

/// Decode `assets/icon.ico.b64` into `OUT_DIR/icon.ico` and return
/// its path as a string for `winresource::WindowsResource::set_icon`.
fn decoded_icon_path() -> Result<String, String> {
    let manifest_dir =
        std::env::var("CARGO_MANIFEST_DIR").map_err(|e| format!("CARGO_MANIFEST_DIR: {e}"))?;
    let b64_path = std::path::Path::new(&manifest_dir).join("assets/icon.ico.b64");
    let b64 = std::fs::read_to_string(&b64_path)
        .map_err(|e| format!("cannot read {}: {e}", b64_path.display()))?;
    let icon = decode_base64(&b64).map_err(|e| format!("{}: {e}", b64_path.display()))?;
    let out_dir = std::env::var("OUT_DIR").map_err(|e| format!("OUT_DIR: {e}"))?;
    let icon_path = std::path::Path::new(&out_dir).join("icon.ico");
    std::fs::write(&icon_path, &icon)
        .map_err(|e| format!("cannot write {}: {e}", icon_path.display()))?;
    icon_path
        .to_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("icon path is not valid UTF-8: {}", icon_path.display()))
}

/// Standard-alphabet base64 decoder (RFC 4648, with padding);
/// ASCII whitespace is ignored. Copy of
/// `crates/csvcoder-core/src/base64.rs` — build scripts cannot use
/// that crate, so keep the two implementations in sync.
fn decode_base64(input: &str) -> Result<Vec<u8>, &'static str> {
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
