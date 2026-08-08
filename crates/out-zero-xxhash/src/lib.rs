#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! XXH32 and XXH64 non-cryptographic hashes, verified against the xxHash
//! reference sanity-check vectors (seed 0). No heap, no external dependencies.

const PRIME32_1: u32 = 0x9E37_79B1;
const PRIME32_2: u32 = 0x85EB_CA77;
const PRIME32_3: u32 = 0xC2B2_AE3D;
const PRIME32_4: u32 = 0x27D4_EB2F;
const PRIME32_5: u32 = 0x1656_67B1;

const PRIME64_1: u64 = 0x9E37_79B1_85EB_CA87;
const PRIME64_2: u64 = 0xC2B2_AE3D_27D4_EB4F;
const PRIME64_3: u64 = 0x1656_67B1_9E37_79F9;
const PRIME64_4: u64 = 0x85EB_CA77_C2B2_AE63;
const PRIME64_5: u64 = 0x27D4_EB2F_1656_67C5;

#[inline]
fn rotl32(x: u32, r: u32) -> u32 {
    x.rotate_left(r)
}

#[inline]
fn rotl64(x: u64, r: u32) -> u64 {
    x.rotate_left(r)
}

#[inline]
fn xxh32_round(mut acc: u32, input: u32) -> u32 {
    acc = acc.wrapping_add(input.wrapping_mul(PRIME32_2));
    acc = rotl32(acc, 13);
    acc.wrapping_mul(PRIME32_1)
}

#[inline]
fn xxh32_merge_round(mut acc: u32, input: u32) -> u32 {
    let mut val = input.wrapping_mul(PRIME32_3);
    val = rotl32(val, 17);
    val = val.wrapping_mul(PRIME32_4);
    acc ^= val;
    acc = acc.wrapping_mul(PRIME32_2).wrapping_add(PRIME32_3);
    acc
}

/// Compute XXH32 over `data` with `seed`.
///
/// ```
/// use out_zero_xxhash::xxh32;
///
/// assert_eq!(xxh32(b"", 0), 0x02CC_5D05);
/// assert_eq!(xxh32(b"abc", 0), 0xA4CD_4900);
/// ```
pub fn xxh32(data: &[u8], seed: u32) -> u32 {
    let len = data.len();
    let mut h: u32;
    let mut i = 0;
    if len >= 16 {
        let mut v1 = seed.wrapping_add(PRIME32_1).wrapping_add(PRIME32_2);
        let mut v2 = seed.wrapping_add(PRIME32_2);
        let mut v3 = seed;
        let mut v4 = seed.wrapping_sub(PRIME32_1);
        while i + 16 <= len {
            v1 = xxh32_round(v1, read_u32(&data[i..]));
            v2 = xxh32_round(v2, read_u32(&data[i + 4..]));
            v3 = xxh32_round(v3, read_u32(&data[i + 8..]));
            v4 = xxh32_round(v4, read_u32(&data[i + 12..]));
            i += 16;
        }
        h = rotl32(v1, 1)
            .wrapping_add(rotl32(v2, 7))
            .wrapping_add(rotl32(v3, 12))
            .wrapping_add(rotl32(v4, 18));
        h = xxh32_merge_round(h, v1);
        h = xxh32_merge_round(h, v2);
        h = xxh32_merge_round(h, v3);
        h = xxh32_merge_round(h, v4);
    } else {
        h = seed.wrapping_add(PRIME32_5);
    }
    h = h.wrapping_add(len as u32);

    while i + 4 <= len {
        h ^= read_u32(&data[i..]).wrapping_mul(PRIME32_3);
        h = rotl32(h, 17).wrapping_mul(PRIME32_4);
        i += 4;
    }
    while i < len {
        h ^= (data[i] as u32).wrapping_mul(PRIME32_5);
        h = rotl32(h, 11).wrapping_mul(PRIME32_1);
        i += 1;
    }

    h ^= h >> 15;
    h = h.wrapping_mul(PRIME32_2);
    h ^= h >> 13;
    h = h.wrapping_mul(PRIME32_3);
    h ^= h >> 16;
    h
}

#[inline]
fn read_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

#[inline]
fn read_u64(b: &[u8]) -> u64 {
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

#[inline]
fn xxh64_round(mut acc: u64, input: u64) -> u64 {
    acc = acc.wrapping_add(input.wrapping_mul(PRIME64_2));
    acc = rotl64(acc, 31);
    acc.wrapping_mul(PRIME64_1)
}

#[inline]
fn xxh64_merge_round(mut acc: u64, input: u64) -> u64 {
    let val = xxh64_round(0, input);
    acc ^= val;
    acc = rotl64(acc, 27)
        .wrapping_mul(PRIME64_1)
        .wrapping_add(PRIME64_4);
    acc
}

/// Compute XXH64 over `data` with `seed`.
pub fn xxh64(data: &[u8], seed: u64) -> u64 {
    let len = data.len();
    let mut h: u64;
    let mut i = 0;
    if len >= 32 {
        let mut v1 = seed.wrapping_add(PRIME64_1).wrapping_add(PRIME64_2);
        let mut v2 = seed.wrapping_add(PRIME64_2);
        let mut v3 = seed;
        let mut v4 = seed.wrapping_sub(PRIME64_1);
        while i + 32 <= len {
            v1 = xxh64_round(v1, read_u64(&data[i..]));
            v2 = xxh64_round(v2, read_u64(&data[i + 8..]));
            v3 = xxh64_round(v3, read_u64(&data[i + 16..]));
            v4 = xxh64_round(v4, read_u64(&data[i + 24..]));
            i += 32;
        }
        h = rotl64(v1, 1)
            .wrapping_add(rotl64(v2, 7))
            .wrapping_add(rotl64(v3, 12))
            .wrapping_add(rotl64(v4, 18));
        h = xxh64_merge_round(h, v1);
        h = xxh64_merge_round(h, v2);
        h = xxh64_merge_round(h, v3);
        h = xxh64_merge_round(h, v4);
    } else {
        h = seed.wrapping_add(PRIME64_5);
    }
    h = h.wrapping_add(len as u64);

    while i + 8 <= len {
        let k1 = xxh64_round(0, read_u64(&data[i..]));
        h ^= k1;
        h = rotl64(h, 27)
            .wrapping_mul(PRIME64_1)
            .wrapping_add(PRIME64_4);
        i += 8;
    }
    if i + 4 <= len {
        h ^= (read_u32(&data[i..]) as u64).wrapping_mul(PRIME64_1);
        h = rotl64(h, 23)
            .wrapping_mul(PRIME64_2)
            .wrapping_add(PRIME64_3);
        i += 4;
    }
    while i < len {
        h ^= (data[i] as u64).wrapping_mul(PRIME64_5);
        h = rotl64(h, 11).wrapping_mul(PRIME64_1);
        i += 1;
    }

    h ^= h >> 33;
    h = h.wrapping_mul(PRIME64_2);
    h ^= h >> 29;
    h = h.wrapping_mul(PRIME64_3);
    h ^= h >> 32;
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // A 43-byte input to exercise the 16-byte (XXH32) and 32-byte (XXH64)
    // main loop as well as the tail handling.
    const FOX: &[u8] = b"The quick brown fox jumps over the lazy dog";

    #[test]
    fn xxh32_reference_vectors() {
        // Canonical xxHash values (seed 0 unless noted).
        assert_eq!(xxh32(b"", 0), 0x02CC_5D05);
        assert_eq!(xxh32(b"a", 0), 0xC987_AE01);
        assert_eq!(xxh32(b"abc", 0), 0xA4CD_4900);
        assert_eq!(xxh32(b"1234567", 0), 0x0F38_46DE);
        assert_eq!(xxh32(b"123456789", 0), 0xF758_4115);
        assert_eq!(xxh32(FOX, 0), 0x1365_A9F3);
        // With a non-zero seed.
        assert_eq!(xxh32(b"", 1), 0x0B2C_B792);
        assert_eq!(xxh32(FOX, 1), 0xF44E_4251);
    }

    #[test]
    fn xxh64_reference_vectors() {
        // Canonical xxHash values (seed 0 unless noted).
        assert_eq!(xxh64(b"", 0), 0xEF46_DB37_51D8_E999);
        assert_eq!(xxh64(b"a", 0), 0xD24E_C4F1_A98C_6E5B);
        assert_eq!(xxh64(b"abc", 0), 0x44BC_2CF5_AD77_0999);
        assert_eq!(xxh64(b"123456789", 0), 0x8CB8_41DB_40E6_AE83);
        assert_eq!(xxh64(FOX, 0), 0x8D86_5A0D_EC1A_0CC0);
        // With a non-zero seed.
        assert_eq!(xxh64(b"", 1), 0xD5AF_BA13_36A3_BE4B);
        assert_eq!(xxh64(FOX, 1), 0xF2DA_B238_F40C_A373);
    }

    proptest::proptest! {
        #[test]
        fn xxh32_seed_zero_deterministic(
            data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..200),
        ) {
            prop_assert_eq!(xxh32(&data, 0), xxh32(&data, 0));
        }

        #[test]
        fn xxh64_seed_zero_deterministic(
            data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..200),
        ) {
            prop_assert_eq!(xxh64(&data, 0), xxh64(&data, 0));
        }
    }
}
