//! FNV-1a 32-bit, used for manifest hashes and actor hashes.

pub(crate) const OFFSET_BASIS: u32 = 0x811c9dc5;
pub(crate) const PRIME: u32 = 0x01000193;

pub(crate) fn fnv1a_32(bytes: &[u8]) -> u32 {
    let mut hash = OFFSET_BASIS;
    for byte in bytes {
        hash ^= *byte as u32;
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

pub(crate) fn hex8(hash: u32) -> String {
    format!("{:08x}", hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vectors() {
        assert_eq!(hex8(fnv1a_32(b"")), "811c9dc5");
        assert_eq!(hex8(fnv1a_32(b"a")), "e40c292c");
        assert_eq!(hex8(fnv1a_32(b"foobar")), "bf9cf968");
    }
}
