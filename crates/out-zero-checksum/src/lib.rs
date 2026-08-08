#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Non-cryptographic checksums: Adler-32 and Fletcher-16 / Fletcher-32.
//!
//! Each is verified against a published reference vector. No heap, no
//! external dependencies.

/// Compute Adler-32 (modulo 65521).
///
/// Reference: the empty input is `1`, and `"Wikipedia"` is `0x11E6_0398`.
///
/// ```
/// use out_zero_checksum::adler32;
///
/// assert_eq!(adler32(b""), 1);
/// assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
/// ```
pub fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

/// Compute Fletcher-16 (modulo 255, two 8-bit sums).
///
/// Reference: `"abcde"` is `0xC8F0` (s1 = 0x8E, s2 = 0x3E).
///
/// ```
/// use out_zero_checksum::fletcher16;
///
/// assert_eq!(fletcher16(b"abcde"), 0xC8F0);
/// ```
pub fn fletcher16(data: &[u8]) -> u16 {
    let mut s1: u16 = 0;
    let mut s2: u16 = 0;
    for &byte in data {
        s1 = (s1 + byte as u16) % 255;
        s2 = (s2 + s1) % 255;
    }
    (s2 << 8) | s1
}

/// Compute Fletcher-32 (modulo 65535, two 16-bit sums).
///
/// Reference: the 8-byte input `0x01,0x02,0x03,0x04,0x05,0x06,0x07,0x08` is
/// `0x1E28_1014`.
///
/// ```
/// use out_zero_checksum::fletcher32;
///
/// let input = [0x01u8, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
/// assert_eq!(fletcher32(&input), 0x1E28_1014);
/// ```
pub fn fletcher32(data: &[u8]) -> u32 {
    let mut s1: u32 = 0;
    let mut s2: u32 = 0;
    let mut i = 0;
    while i < data.len() {
        let hi = data[i] as u32;
        let lo = if i + 1 < data.len() {
            data[i + 1] as u32
        } else {
            0
        };
        let word = (hi << 8) | lo;
        s1 = (s1 + word) % 65535;
        s2 = (s2 + s1) % 65535;
        i += 2;
    }
    (s2 << 16) | s1
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn adler32_vectors() {
        assert_eq!(adler32(b""), 1);
        assert_eq!(adler32(b"a"), 0x0062_0062);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn fletcher16_vectors() {
        assert_eq!(fletcher16(b"abcde"), 0xC8F0);
        assert_eq!(fletcher16(b"Wikipedia"), 0xEE9A);
        assert_eq!(fletcher16(b""), 0x0000);
    }

    #[test]
    fn fletcher32_vectors() {
        let input = [0x01u8, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
        assert_eq!(fletcher32(&input), 0x1E28_1014);
        assert_eq!(fletcher32(b""), 0x0000_0000);
    }

    proptest::proptest! {
        #[test]
        fn adler32_distinct_inputs_differ(
            a in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..64),
            b in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..64),
        ) {
            if a != b {
                prop_assert_ne!(adler32(&a), adler32(&b));
            }
        }
    }
}
