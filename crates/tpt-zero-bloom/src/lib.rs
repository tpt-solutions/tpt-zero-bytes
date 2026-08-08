#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Fixed-size Bloom filter with self-contained internal hashing.
//!
//! Two independent hash functions are derived from a single FNV-style mix so
//! the crate has no dependency on `zero-fnv` or `zero-murmur`. Storage is a
//! stack-allocated bit array of `M` bytes (`M * 8` bits). No heap, no external
//! dependencies.

/// A Bloom filter over `M * 8` bits (a `M`-byte buffer) using `K` hash
/// functions.
#[derive(Clone, Copy)]
pub struct Bloom<const M: usize, const K: usize> {
    bits: [u8; M],
}

impl<const M: usize, const K: usize> Bloom<M, K> {
    const BITS: usize = M * 8;

    /// Create a new, empty Bloom filter.
    pub const fn new() -> Self {
        Bloom { bits: [0u8; M] }
    }

    const fn split(hash: u64) -> (u32, u32) {
        ((hash & 0xFFFF_FFFF) as u32, (hash >> 32) as u32)
    }

    fn bit_set(&mut self, idx: usize) {
        let byte = idx / 8;
        let bit = idx % 8;
        self.bits[byte] |= 1 << bit;
    }

    fn bit_test(&self, idx: usize) -> bool {
        let byte = idx / 8;
        let bit = idx % 8;
        self.bits[byte] & (1 << bit) != 0
    }

    /// Insert `item` into the filter.
    ///
    /// ```
    /// use tpt_zero_bloom::Bloom;
    ///
    /// let mut filter = Bloom::<1024, 4>::new();
    /// filter.insert(b"apple");
    /// filter.insert(b"banana");
    /// assert!(filter.contains(b"apple"));
    /// assert!(filter.contains(b"banana"));
    /// // An item that was never inserted is usually reported absent.
    /// let _ = filter.contains(b"cherry");
    /// ```
    pub fn insert(&mut self, item: &[u8]) {
        if Self::BITS == 0 {
            return;
        }
        let h = mix(item);
        let (a, mut b) = Self::split(h);
        for _ in 0..K {
            let idx = (a.wrapping_add(b) as usize) % Self::BITS;
            self.bit_set(idx);
            b = b.wrapping_add(a);
        }
    }

    /// Returns `true` if `item` may be in the filter (false positives
    /// possible), or `false` if it is definitely absent.
    pub fn contains(&self, item: &[u8]) -> bool {
        if Self::BITS == 0 {
            return false;
        }
        let h = mix(item);
        let (a, mut b) = Self::split(h);
        for _ in 0..K {
            let idx = (a.wrapping_add(b) as usize) % Self::BITS;
            if !self.bit_test(idx) {
                return false;
            }
            b = b.wrapping_add(a);
        }
        true
    }

    /// Clear all bits.
    pub fn clear(&mut self) {
        for b in self.bits.iter_mut() {
            *b = 0;
        }
    }
}

impl<const M: usize, const K: usize> Default for Bloom<M, K> {
    fn default() -> Self {
        Self::new()
    }
}

const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;

fn mix(data: &[u8]) -> u64 {
    let mut h = FNV_OFFSET;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn absent_is_false() {
        let mut bf: Bloom<64, 3> = Bloom::new();
        bf.insert(b"hello");
        assert!(bf.contains(b"hello"));
        assert!(!bf.contains(b"world"));
    }

    #[test]
    fn no_false_negatives() {
        let mut bf: Bloom<256, 4> = Bloom::new();
        for i in 0..50u32 {
            bf.insert(&i.to_le_bytes());
        }
        for i in 0..50u32 {
            assert!(bf.contains(&i.to_le_bytes()), "missing {i}");
        }
    }

    #[test]
    fn clear_resets() {
        let mut bf: Bloom<64, 3> = Bloom::new();
        bf.insert(b"x");
        assert!(bf.contains(b"x"));
        bf.clear();
        assert!(!bf.contains(b"x"));
    }

    #[test]
    fn zero_capacity_does_not_panic() {
        let mut bf: Bloom<0, 3> = Bloom::new();
        bf.insert(b"anything");
        assert!(!bf.contains(b"anything"));
    }

    proptest::proptest! {
        #[test]
        fn insert_implies_contains(data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..32)) {
            let mut bf: Bloom<128, 3> = Bloom::new();
            bf.insert(&data);
            prop_assert!(bf.contains(&data));
        }
    }
}
