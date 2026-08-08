#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Cyclic redundancy checks: CRC-8, CRC-16 (CCITT-FALSE), and CRC-32
//! (ISO-HDLC / PKZIP).
//!
//! All algorithms are table-driven and verified against the standard
//! `"123456789"` check value. No heap, no external dependencies.

const fn build_table(poly: u32, width: u8) -> [u32; 256] {
    let mut table = [0u32; 256];
    let mask: u32 = if width >= 32 {
        u32::MAX
    } else {
        (1u32 << width) - 1
    };
    let mut i = 0;
    while i < 256 {
        let mut crc = (i as u32) << (width as usize - 8);
        let mut j = 0;
        while j < 8 {
            if crc & (1 << (width - 1)) != 0 {
                crc = (crc << 1) ^ poly;
            } else {
                crc <<= 1;
            }
            j += 1;
        }
        table[i] = crc & mask;
        i += 1;
    }
    table
}

const CRC8_TABLE: [u32; 256] = build_table(0x07, 8);
const CRC16_TABLE: [u32; 256] = build_table(0x1021, 16);
const CRC32_TABLE: [u32; 256] = build_table_reflected(0xEDB8_8320);

/// Build a reflected CRC table (LSB-first) for a 32-bit reflected algorithm.
const fn build_table_reflected(poly: u32) -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut j = 0;
        while j < 8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ poly;
            } else {
                crc >>= 1;
            }
            j += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

/// Compute CRC-8 (polynomial 0x07, no reflection, init 0x00).
pub fn crc8(data: &[u8]) -> u8 {
    let mut crc: u32 = 0;
    for &b in data {
        let idx = (crc ^ b as u32) & 0xFF;
        crc = CRC8_TABLE[idx as usize];
    }
    crc as u8
}

/// Compute CRC-16/CCITT-FALSE (poly 0x1021, init 0xFFFF, no reflection).
pub fn crc16(data: &[u8]) -> u16 {
    let mut crc: u32 = 0xFFFF;
    for &b in data {
        let idx = ((crc >> 8) ^ b as u32) & 0xFF;
        crc = ((crc << 8) ^ CRC16_TABLE[idx as usize]) & 0xFFFF;
    }
    crc as u16
}

/// Compute CRC-32/ISO-HDLC (PKZIP): poly 0x04C11DB7, init 0xFFFFFFFF,
/// reflected input/output, final XOR 0xFFFFFFFF.
///
/// ```
/// use out_zero_crc::crc32;
///
/// assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
/// assert_eq!(crc32(b""), 0x0000_0000);
/// ```
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFFFFFF;
    for &b in data {
        let idx = (crc ^ b as u32) & 0xFF;
        crc = (crc >> 8) ^ CRC32_TABLE[idx as usize];
    }
    crc ^ 0xFFFFFFFF
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const CHECK: &[u8] = b"123456789";

    #[test]
    fn crc8_check_vector() {
        assert_eq!(crc8(CHECK), 0xF4);
        assert_eq!(crc8(b""), 0x00);
    }

    #[test]
    fn crc16_check_vector() {
        assert_eq!(crc16(CHECK), 0x29B1);
        assert_eq!(crc16(b""), 0xFFFF);
    }

    #[test]
    fn crc32_check_vector() {
        assert_eq!(crc32(CHECK), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0x0000_0000);
    }

    proptest::proptest! {
        #[test]
        fn crc_is_length_and_value_dependent(
            a in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..64),
            b in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..64),
        ) {
            if a != b {
                prop_assert_ne!(crc32(&a), crc32(&b));
            }
        }
    }
}
