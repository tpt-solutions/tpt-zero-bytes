#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! FNV-1a hashing (32-bit and 64-bit).
//!
//! Provides both one-shot functions and a `core::hash::Hasher` implementation
//! so FNV-1a can be used with `core::hash::Hash` types in `no_std` contexts.
//! Reference vectors are checked against the FNV test suite.

const OFFSET_32: u32 = 0x811C_9DC5;
const PRIME_32: u32 = 0x0100_0193;
const OFFSET_64: u64 = 0xCBF2_9CE4_8422_2325;
const PRIME_64: u64 = 0x0000_0100_0000_01B3;

/// Compute the 32-bit FNV-1a hash of `data`.
pub fn fnv1a_32(data: &[u8]) -> u32 {
    let mut hash = OFFSET_32;
    for &b in data {
        hash ^= b as u32;
        hash = hash.wrapping_mul(PRIME_32);
    }
    hash
}

/// Compute the 64-bit FNV-1a hash of `data`.
///
/// ```
/// use out_zero_fnv::fnv1a_64;
///
/// assert_eq!(fnv1a_64(b""), 0xCBF2_9CE4_8422_2325);
/// assert_eq!(fnv1a_64(b"foobar"), 0x8594_4171_F739_67E8);
/// ```
pub fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash = OFFSET_64;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(PRIME_64);
    }
    hash
}

/// A `core::hash::Hasher` implementing FNV-1a (64-bit by default).
#[derive(Debug, Clone)]
pub struct FnvHasher {
    hash: u64,
}

impl FnvHasher {
    /// Create a new hasher in its initial state.
    pub const fn new() -> Self {
        FnvHasher { hash: OFFSET_64 }
    }
}

impl Default for FnvHasher {
    #[inline]
    fn default() -> Self {
        FnvHasher::new()
    }
}

impl core::hash::Hasher for FnvHasher {
    fn write(&mut self, bytes: &[u8]) {
        let mut hash = self.hash;
        for &b in bytes {
            hash ^= b as u64;
            hash = hash.wrapping_mul(PRIME_64);
        }
        self.hash = hash;
    }

    fn finish(&self) -> u64 {
        self.hash
    }
}

/// Type alias of a `core::hash::BuildHasher` backed by [`FnvHasher`].
pub type FnvBuildHasher = core::hash::BuildHasherDefault<FnvHasher>;

#[cfg(test)]
mod tests {
    use super::*;
    use core::hash::{BuildHasher, Hasher};
    use proptest::prelude::*;

    #[test]
    fn fnv1a_32_vectors() {
        assert_eq!(fnv1a_32(b""), 0x811C_9DC5);
        assert_eq!(fnv1a_32(b"a"), 0xE40C_292C);
        assert_eq!(fnv1a_32(b"foobar"), 0xBF9C_F968);
    }

    #[test]
    fn fnv1a_64_vectors() {
        assert_eq!(fnv1a_64(b""), OFFSET_64);
        assert_eq!(fnv1a_64(b"a"), 0xAF63_DC4C_8601_EC8C);
        assert_eq!(fnv1a_64(b"foobar"), 0x8594_4171_F739_67E8);
    }

    #[test]
    fn hasher_matches_fnv1a_64() {
        let mut h = FnvHasher::new();
        h.write(b"foobar");
        assert_eq!(h.finish(), fnv1a_64(b"foobar"));
    }

    #[test]
    fn hasher_with_hash_trait() {
        // Building a hasher via `BuildHasher` and writing the raw bytes must
        // match the one-shot function. (Hashing via the `Hash` trait on a
        // slice/array is intentionally avoided here because the standard
        // `Hash` impls add length/element framing.)
        let mut h = FnvBuildHasher::default().build_hasher();
        h.write(b"foobar");
        assert_eq!(h.finish(), fnv1a_64(b"foobar"));
    }

    proptest::proptest! {
        #[test]
        fn fnv1a_64_consistent(
            data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..128),
        ) {
            let mut h = FnvHasher::new();
            h.write(&data);
            prop_assert_eq!(h.finish(), fnv1a_64(&data));
        }
    }
}
