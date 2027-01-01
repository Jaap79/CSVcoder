//! MD5 + SHA-256 over exact bytes. MD5 is shown for compatibility with
//! the original only; it is not a security primitive.

use md5::{Digest as _, Md5};
use sha2::Sha256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checksums {
    pub md5_hex: String,
    pub sha256_hex: String,
    pub byte_len: usize,
}

pub fn checksums(bytes: &[u8]) -> Checksums {
    let mut md5 = Md5::new();
    md5.update(bytes);
    let mut sha = Sha256::new();
    sha.update(bytes);
    Checksums {
        md5_hex: hex(&md5.finalize()),
        sha256_hex: hex(&sha.finalize()),
        byte_len: bytes.len(),
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}
