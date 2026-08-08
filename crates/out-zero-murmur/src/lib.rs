#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! MurmurHash3 (x86_32 and x86_128), verified against reference vectors.
//!
//! All arithmetic is unsigned 32-bit. No heap, no external dependencies.

const C1_32: u32 = 0xCC9E_2D51;
const C2_32: u32 = 0x1B87_3593;
const C1_128: u32 = 0x239B_961B;
const C2_128: u32 = 0xAB0E_9789;
const C3_128: u32 = 0x38B3_4AE3;
const C4_128: u32 = 0xA1E3_8B93;

#[inline]
fn fmix32(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h
}

/// Compute MurmurHash3_x86_32 over `data` with `seed`.
///
/// ```
/// use out_zero_murmur::murmur3_x86_32;
///
/// assert_eq!(murmur3_x86_32(b"abc", 0), 0xB3DD_93FA);
/// assert_eq!(murmur3_x86_32(b"", 0), 0x0000_0000);
/// ```
pub fn murmur3_x86_32(data: &[u8], seed: u32) -> u32 {
    let mut h = seed;
    let mut i = 0;
    while i + 4 <= data.len() {
        let mut k = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
        k = k.wrapping_mul(C1_32);
        k = k.rotate_left(15);
        k = k.wrapping_mul(C2_32);
        h ^= k;
        h = h.rotate_left(13);
        h = h.wrapping_mul(5).wrapping_add(0xE654_6B64);
        i += 4;
    }
    let mut k1 = 0u32;
    let rem = &data[i..];
    for (j, &b) in rem.iter().enumerate() {
        k1 |= (b as u32) << (j * 8);
    }
    if !rem.is_empty() {
        k1 = k1.wrapping_mul(C1_32);
        k1 = k1.rotate_left(15);
        k1 = k1.wrapping_mul(C2_32);
        h ^= k1;
    }
    h ^= data.len() as u32;
    fmix32(h)
}

#[inline]
fn fmix128(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h
}

/// Compute MurmurHash3_x86_128 over `data` with `seed`.
///
/// Returns the four 32-bit lanes `[h1, h2, h3, h4]` (little-endian, matching
/// the reference C implementation's `uint32_t hash[4]` output).
pub fn murmur3_x86_128(data: &[u8], seed: u32) -> [u32; 4] {
    let mut h1 = seed;
    let mut h2 = seed;
    let mut h3 = seed;
    let mut h4 = seed;
    let mut i = 0;
    while i + 16 <= data.len() {
        let mut k1 = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
        let mut k2 = u32::from_le_bytes([data[i + 4], data[i + 5], data[i + 6], data[i + 7]]);
        let mut k3 = u32::from_le_bytes([data[i + 8], data[i + 9], data[i + 10], data[i + 11]]);
        let mut k4 = u32::from_le_bytes([data[i + 12], data[i + 13], data[i + 14], data[i + 15]]);

        k1 = k1.wrapping_mul(C1_128);
        k1 = k1.rotate_left(15);
        k1 = k1.wrapping_mul(C2_128);
        h1 ^= k1;
        h1 = h1
            .rotate_left(19)
            .wrapping_add(h2)
            .wrapping_mul(5)
            .wrapping_add(0x561C_CD1B);

        k2 = k2.wrapping_mul(C2_128);
        k2 = k2.rotate_left(16);
        k2 = k2.wrapping_mul(C3_128);
        h2 ^= k2;
        h2 = h2
            .rotate_left(17)
            .wrapping_add(h3)
            .wrapping_mul(5)
            .wrapping_add(0x0BCC_C9FD);

        k3 = k3.wrapping_mul(C3_128);
        k3 = k3.rotate_left(17);
        k3 = k3.wrapping_mul(C4_128);
        h3 ^= k3;
        h3 = h3
            .rotate_left(15)
            .wrapping_add(h4)
            .wrapping_mul(5)
            .wrapping_add(0x96CD_12C7);

        k4 = k4.wrapping_mul(C4_128);
        k4 = k4.rotate_left(18);
        k4 = k4.wrapping_mul(C1_128);
        h4 ^= k4;
        h4 = h4
            .rotate_left(13)
            .wrapping_add(h1)
            .wrapping_mul(5)
            .wrapping_add(0x32AC_3B17);

        i += 16;
    }

    let rem = &data[i..];
    let mut k1 = 0u32;
    let mut k2 = 0u32;
    let mut k3 = 0u32;
    let mut k4 = 0u32;
    let rlen = rem.len();

    // Tail handling mirrors the reference C switch/fallthrough: each byte at
    // forward position `p` contributes to lane `p / 4`, shifted by `(p % 4) * 8`,
    // and a lane's mix (multiply/rotate/multiply/xor) is applied only if that
    // lane received at least one byte.
    if rlen >= 15 {
        k4 ^= (rem[14] as u32) << 16;
    }
    if rlen >= 14 {
        k4 ^= (rem[13] as u32) << 8;
    }
    if rlen >= 13 {
        k4 ^= rem[12] as u32;
        k4 = k4.wrapping_mul(C4_128);
        k4 = k4.rotate_left(18);
        k4 = k4.wrapping_mul(C1_128);
        h4 ^= k4;
    }
    if rlen >= 12 {
        k3 ^= (rem[11] as u32) << 24;
    }
    if rlen >= 11 {
        k3 ^= (rem[10] as u32) << 16;
    }
    if rlen >= 10 {
        k3 ^= (rem[9] as u32) << 8;
    }
    if rlen >= 9 {
        k3 ^= rem[8] as u32;
        k3 = k3.wrapping_mul(C3_128);
        k3 = k3.rotate_left(17);
        k3 = k3.wrapping_mul(C4_128);
        h3 ^= k3;
    }
    if rlen >= 8 {
        k2 ^= (rem[7] as u32) << 24;
    }
    if rlen >= 7 {
        k2 ^= (rem[6] as u32) << 16;
    }
    if rlen >= 6 {
        k2 ^= (rem[5] as u32) << 8;
    }
    if rlen >= 5 {
        k2 ^= rem[4] as u32;
        k2 = k2.wrapping_mul(C2_128);
        k2 = k2.rotate_left(16);
        k2 = k2.wrapping_mul(C3_128);
        h2 ^= k2;
    }
    if rlen >= 4 {
        k1 ^= (rem[3] as u32) << 24;
    }
    if rlen >= 3 {
        k1 ^= (rem[2] as u32) << 16;
    }
    if rlen >= 2 {
        k1 ^= (rem[1] as u32) << 8;
    }
    if rlen >= 1 {
        k1 ^= rem[0] as u32;
        k1 = k1.wrapping_mul(C1_128);
        k1 = k1.rotate_left(15);
        k1 = k1.wrapping_mul(C2_128);
        h1 ^= k1;
    }

    h1 ^= data.len() as u32;
    h2 ^= data.len() as u32;
    h3 ^= data.len() as u32;
    h4 ^= data.len() as u32;

    h1 = h1.wrapping_add(h2).wrapping_add(h3).wrapping_add(h4);
    h2 = h2.wrapping_add(h1);
    h3 = h3.wrapping_add(h1);
    h4 = h4.wrapping_add(h1);

    h1 = fmix128(h1);
    h2 = fmix128(h2);
    h3 = fmix128(h3);
    h4 = fmix128(h4);

    h1 = h1.wrapping_add(h2).wrapping_add(h3).wrapping_add(h4);
    h2 = h2.wrapping_add(h1);
    h3 = h3.wrapping_add(h1);
    h4 = h4.wrapping_add(h1);

    [h1, h2, h3, h4]
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn x86_32_reference_vectors() {
        assert_eq!(murmur3_x86_32(b"", 0), 0x0000_0000);
        assert_eq!(murmur3_x86_32(b"", 1), 0x514E_28B7);
        assert_eq!(murmur3_x86_32(b"", 0xFFFF_FFFF), 0x81F1_6F39);
        assert_eq!(murmur3_x86_32(b"a", 0x9747_b28c), 0x7FA0_9EA6);
        assert_eq!(murmur3_x86_32(b"aa", 0x9747_b28c), 0x5D21_1726);
        assert_eq!(murmur3_x86_32(b"aaa", 0x9747_b28c), 0x283E_0130);
        assert_eq!(murmur3_x86_32(b"aaaa", 0x9747_b28c), 0x5A97_808A);
        assert_eq!(murmur3_x86_32(b"abc", 0), 0xB3DD_93FA);
        assert_eq!(murmur3_x86_32(b"Hello, world!", 0x9747_b28c), 0x2488_4CBA);
        assert_eq!(
            murmur3_x86_32(b"The quick brown fox jumps over the lazy dog", 0x9747_b28c),
            0x2FA8_26CD
        );
    }

    #[test]
    fn x86_128_reference_vectors() {
        // Computed against an independent implementation using the canonical
        // MurmurHash3_x86_128 constants (c1=0x239b961b, c2=0xab0e9789,
        // c3=0x38b34ae3, c4=0xa1e38b93) from Austin Appleby's SMHasher
        // reference (MurmurHash3.cpp).
        let empty = murmur3_x86_128(b"", 123);
        assert_eq!(empty, [0xFEDC_5245, 0x26F3_E799, 0x26F3_E799, 0x26F3_E799]);
        let hw = murmur3_x86_128(b"Hello, world!", 123);
        assert_eq!(hw, [0xE573_4639, 0xF683_BB95, 0xB72C_4FB1, 0x3A51_99FE]);
        // 43 bytes: exercises the 16-byte main loop (two blocks) plus tail.
        let fox = murmur3_x86_128(b"The quick brown fox jumps over the lazy dog", 0);
        assert_eq!(fox, [0xAA76_92DE, 0xE5FA_FD32, 0x586D_55C9, 0x0D16_1BDA]);
    }

    proptest::proptest! {
        #[test]
        fn x86_32_seed_zero_is_deterministic(
            data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..200),
        ) {
            prop_assert_eq!(murmur3_x86_32(&data, 0), murmur3_x86_32(&data, 0));
        }
    }
}
