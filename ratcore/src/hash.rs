//! Canonical content hashing shared by evidence and documentation tooling.

/// Computes the lowercase hexadecimal BLAKE3 digest of `bytes`.
#[must_use]
pub fn blake3_hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}
