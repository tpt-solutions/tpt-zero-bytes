#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Fixed-size bit set backed by stack-allocated storage.
//!
//! `BitSet<N>` stores `N` bits using the minimum number of `u32` words.
//! No heap, no external dependencies, no crate interdependencies.

/// A fixed-size set of `N` bits backed by stack-allocated storage.
///
/// `N` is the number of addressable bits; storage holds one `u32` word per
/// bit, so `BitSet<N>` occupies `N * 4` bytes. This keeps the type
/// `const`-generic-friendly on stable toolchains with zero external
/// dependencies and no heap. For a bit-packed (smaller) set, see `bitvec` or
/// `fixedbitset`; `tpt-zero-bitset` is chosen when a dependency-free,
/// `no_std` leaf crate is the priority.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BitSet<const N: usize> {
    words: [u32; N],
}

impl<const N: usize> BitSet<N> {
    const WORD_BITS: usize = 32;

    /// Create a new, empty bit set.
    pub const fn new() -> Self {
        BitSet { words: [0u32; N] }
    }

    const fn word_and_mask(bit: usize) -> (usize, u32) {
        (bit / Self::WORD_BITS, 1u32 << (bit % Self::WORD_BITS))
    }

    /// Set bit `bit` (panics if `bit >= N`).
    ///
    /// ```
    /// use tpt_zero_bitset::BitSet;
    ///
    /// let mut bits = BitSet::<128>::new();
    /// bits.set(3);
    /// bits.set(64);
    /// assert!(bits.test(3));
    /// assert!(bits.test(64));
    /// assert_eq!(bits.count(), 2);
    /// ```
    pub fn set(&mut self, bit: usize) {
        assert!(bit < N, "bit index out of range");
        let (w, m) = Self::word_and_mask(bit);
        self.words[w] |= m;
    }

    /// Clear bit `bit` (panics if `bit >= N`).
    pub fn clear(&mut self, bit: usize) {
        assert!(bit < N, "bit index out of range");
        let (w, m) = Self::word_and_mask(bit);
        self.words[w] &= !m;
    }

    /// Toggle bit `bit` (panics if `bit >= N`).
    pub fn toggle(&mut self, bit: usize) {
        assert!(bit < N, "bit index out of range");
        let (w, m) = Self::word_and_mask(bit);
        self.words[w] ^= m;
    }

    /// Test bit `bit` (panics if `bit >= N`).
    pub fn test(&self, bit: usize) -> bool {
        assert!(bit < N, "bit index out of range");
        let (w, m) = Self::word_and_mask(bit);
        self.words[w] & m != 0
    }

    /// Return the number of set bits.
    pub fn count(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// Return `true` if no bits are set.
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|w| *w == 0)
    }

    /// Clear all bits.
    pub fn reset(&mut self) {
        for w in self.words.iter_mut() {
            *w = 0;
        }
    }

    /// Iterate over the indices of all set bits.
    pub fn iter_set(&self) -> impl Iterator<Item = usize> + '_ {
        let mut bit = 0;
        core::iter::from_fn(move || {
            while bit < N {
                let b = bit;
                bit += 1;
                if self.test(b) {
                    return Some(b);
                }
            }
            None
        })
    }
}

impl<const N: usize> Default for BitSet<N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn set_clear_test() {
        let mut bs = BitSet::<64>::new();
        assert!(bs.is_empty());
        bs.set(0);
        bs.set(63);
        assert!(bs.test(0));
        assert!(bs.test(63));
        assert_eq!(bs.count(), 2);
        bs.clear(0);
        assert!(!bs.test(0));
        assert_eq!(bs.count(), 1);
        bs.reset();
        assert!(bs.is_empty());
    }

    #[test]
    fn toggle() {
        let mut bs = BitSet::<32>::new();
        bs.toggle(5);
        assert!(bs.test(5));
        bs.toggle(5);
        assert!(!bs.test(5));
    }

    #[test]
    fn spans_multiple_words() {
        let mut bs = BitSet::<100>::new();
        bs.set(33);
        bs.set(99);
        assert!(bs.test(33));
        assert!(bs.test(99));
        assert_eq!(bs.count(), 2);
        let collected: Vec<usize> = bs.iter_set().collect();
        assert_eq!(collected, vec![33, 99]);
    }

    #[test]
    fn zero_sized() {
        let bs = BitSet::<0>::new();
        assert!(bs.is_empty());
    }

    proptest::proptest! {
        #[test]
        fn set_then_test_consistent(bits in proptest::collection::vec(0..64usize, 0..32)) {
            let mut bs = BitSet::<64>::new();
            for &b in &bits {
                bs.set(b);
            }
            for &b in &bits {
                prop_assert!(bs.test(b));
            }
        }
    }
}
