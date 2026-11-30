//! Portable content digests for convention bytes.

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

/// Return the portable content digest of raw `.norm` bytes.
///
/// The digest is `sha256:` followed by the lowercase hex SHA-256 of the exact
/// bytes, so a consumer can verify a reference entry against the file it names.
#[must_use]
pub fn content_digest(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut rendered = String::with_capacity(7 + digest.len() * 2);
    rendered.push_str("sha256:");
    for byte in digest {
        let _ = write!(rendered, "{byte:02x}");
    }
    rendered
}

#[cfg(test)]
mod tests {
    use super::content_digest;

    #[test]
    fn digest_is_sha256_over_exact_bytes() {
        assert_eq!(
            content_digest(b"abc"),
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            content_digest(b""),
            "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_ne!(content_digest(b"a\n"), content_digest(b"a"));
    }
}
