#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! SipHash-2-4 and SipHash-1-3, verified against the reference test suite.
//!
//! The paper's test suite uses a 16-byte key `00 01 02 ... 0f` and hashes the
//! messages `b""`, `b"\x00"`, `b"\x00\x01"`, ... `b"\x00...\x3e"` (i.e. the
//! first `i` bytes for `i` in `0..=63`). Those 64 expected digests are baked
//! into the tests below.

/// Errors returned by [`SipHash::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The key is not exactly 16 bytes.
    BadKeyLength,
}

const C0: u64 = 0x736f_6d65_7073_6575;
const C1: u64 = 0x646f_7261_6e64_6f6d;
const C2: u64 = 0x6c79_6765_6e65_7261;
const C3: u64 = 0x7465_6462_7974_6573;

#[inline]
fn rotl(x: u64, b: u32) -> u64 {
    x.rotate_left(b)
}

#[inline]
fn sipround(v0: &mut u64, v1: &mut u64, v2: &mut u64, v3: &mut u64) {
    *v0 = v0.wrapping_add(*v1);
    *v1 = rotl(*v1, 13);
    *v1 ^= *v0;
    *v0 = rotl(*v0, 32);
    *v2 = v2.wrapping_add(*v3);
    *v3 = rotl(*v3, 16);
    *v3 ^= *v2;
    *v0 = v0.wrapping_add(*v3);
    *v3 = rotl(*v3, 21);
    *v3 ^= *v0;
    *v2 = v2.wrapping_add(*v1);
    *v1 = rotl(*v1, 17);
    *v1 ^= *v2;
    *v2 = rotl(*v2, 32);
}

/// A SipHash state configured with `c` compression and `d` finalization
/// rounds.
pub struct SipHash {
    v0: u64,
    v1: u64,
    v2: u64,
    v3: u64,
    c: u32,
    d: u32,
    buf: u64,
    buflen: u32,
    total: u32,
}

impl SipHash {
    /// Create a hasher with `c` compression rounds and `d` finalization
    /// rounds (e.g. `(2, 4)` for SipHash-2-4, `(1, 3)` for SipHash-1-3).
    pub fn new(key: &[u8; 16], c: u32, d: u32) -> Self {
        let k0 = u64::from_le_bytes(key[..8].try_into().unwrap());
        let k1 = u64::from_le_bytes(key[8..].try_into().unwrap());
        SipHash {
            v0: k0 ^ C0,
            v1: k1 ^ C1,
            v2: k0 ^ C2,
            v3: k1 ^ C3,
            c,
            d,
            buf: 0,
            buflen: 0,
            total: 0,
        }
    }

    fn process(&mut self, mi: u64) {
        self.v3 ^= mi;
        for _ in 0..self.c {
            sipround(&mut self.v0, &mut self.v1, &mut self.v2, &mut self.v3);
        }
        self.v0 ^= mi;
    }

    /// Feed `data` into the hasher.
    pub fn update(&mut self, mut data: &[u8]) {
        let total = self.total + data.len() as u32;
        if self.buflen > 0 {
            while self.buflen < 8 && !data.is_empty() {
                self.buf |= (data[0] as u64) << (self.buflen * 8);
                self.buflen += 1;
                data = &data[1..];
            }
            if self.buflen == 8 {
                let m = self.buf;
                self.buf = 0;
                self.buflen = 0;
                self.process(m);
            }
        }
        while data.len() >= 8 {
            let mut chunk = [0u8; 8];
            chunk.copy_from_slice(&data[..8]);
            self.process(u64::from_le_bytes(chunk));
            data = &data[8..];
        }
        while !data.is_empty() {
            self.buf |= (data[0] as u64) << (self.buflen * 8);
            self.buflen += 1;
            data = &data[1..];
        }
        self.total = total;
    }

    /// Finalize and return the 64-bit digest.
    pub fn digest(&self) -> u64 {
        let mut v0 = self.v0;
        let mut v1 = self.v1;
        let mut v2 = self.v2;
        let mut v3 = self.v3;
        let b: u64 = ((self.total as u64 & 0xFF) << 56) | self.buf;
        v3 ^= b;
        for _ in 0..self.c {
            sipround(&mut v0, &mut v1, &mut v2, &mut v3);
        }
        v0 ^= b;
        v2 ^= 0xFF;
        for _ in 0..self.d {
            sipround(&mut v0, &mut v1, &mut v2, &mut v3);
        }
        v0 ^ v1 ^ v2 ^ v3
    }
}

/// Compute SipHash-2-4 over `data` with `key`.
///
/// ```
/// use out_zero_siphash::siphash24;
///
/// let key: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
/// assert_eq!(siphash24(&key, b""), 0x726F_DB47_DD0E_0E31);
/// ```
pub fn siphash24(key: &[u8; 16], data: &[u8]) -> u64 {
    let mut h = SipHash::new(key, 2, 4);
    h.update(data);
    h.digest()
}

/// Compute SipHash-1-3 over `data` with `key`.
pub fn siphash13(key: &[u8; 16], data: &[u8]) -> u64 {
    let mut h = SipHash::new(key, 1, 3);
    h.update(data);
    h.digest()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ref_key() -> [u8; 16] {
        let mut k = [0u8; 16];
        for (i, b) in k.iter_mut().enumerate() {
            *b = i as u8;
        }
        k
    }

    const VECTORS_24: &[u64] = &[
        0x726f_db47_dd0e_0e31,
        0x74f8_39c5_93dc_67fd,
        0x0d6c_8009_d9a9_4f5a,
        0x8567_6696_d7fb_7e2d,
        0xcf27_94e0_2771_87b7,
        0x1876_5564_cd99_a68d,
        0xcbc9_466e_58fe_e3ce,
        0xab02_00f5_8b01_d137,
        0x93f5_f579_9a93_2462,
        0x9e00_82df_0ba9_e4b0,
        0x7a5d_bbc5_94dd_b9f3,
        0xf4b3_2f46_226b_ada7,
        0x751e_8fbc_860e_e5fb,
        0x14ea_5627_c084_3d90,
        0xf723_ca90_8e7a_f2ee,
        0xa129_ca61_49be_45e5,
        0x3f2a_cc7f_57c2_9bdb,
        0x699a_e9f5_2cbe_4794,
        0x4bc1_b3f0_968d_d39c,
        0xbb6d_c91d_a779_61bd,
        0xbed6_5cf2_1aa2_ee98,
        0xd0f2_cbb0_2e3b_67c7,
        0x9353_6795_e3a3_3e88,
        0xa80c_038c_cd5c_cec8,
        0xb8ad_50c6_f649_af94,
        0xbce1_92de_8a85_b8ea,
        0x17d8_35b8_5bbb_15f3,
        0x2f2e_6163_076b_cfad,
        0xde4d_aaac_a71d_c9a5,
        0xa6a2_5066_8795_6571,
        0xad87_a353_5c49_ef28,
        0x32d8_92fa_d841_c342,
        0x7127_512f_72f2_7cce,
        0xa7f3_2346_f959_78e3,
        0x12e0_b01a_bb05_1238,
        0x15e0_34d4_0fa1_97ae,
        0x314d_ffbe_0815_a3b4,
        0x0279_90f0_2962_3981,
        0xcadc_d4e5_9ef4_0c4d,
        0x9abf_d876_6a33_735c,
        0x0e3e_a96b_5304_a7d0,
        0xad0c_42d6_fc58_5992,
        0x1873_06c8_9bc2_15a9,
        0xd4a6_0abc_f379_2b95,
        0xf935_451d_e4f2_1df2,
        0xa953_8f04_1975_5787,
        0xdb9a_cddf_f56c_a510,
        0xd06c_98cd_5c09_75eb,
        0xe612_a3cb_9ecb_a951,
        0xc766_e62c_fcad_af96,
        0xee64_435a_9752_fe72,
        0xa192_d576_b245_165a,
        0x0a87_87bf_8ecb_74b2,
        0x81b3_e73d_20b4_9b6f,
        0x7fa8_220b_a3b2_ecea,
        0x2457_31c1_3ca4_2499,
        0xb78d_bfaf_3a8d_83bd,
        0xea1a_d565_322a_1a0b,
        0x60e6_1c23_a379_5013,
        0x6606_d7e4_4628_2b93,
        0x6ca4_ecb1_5c5f_91e1,
        0x9f62_6da1_5c96_25f3,
        0xe51b_3860_8ef2_5f57,
        0x958a_324c_eb06_4572,
    ];

    #[test]
    fn siphash24_reference_vectors() {
        let key = ref_key();
        for (i, &expected) in VECTORS_24.iter().enumerate() {
            let msg: Vec<u8> = (0..i as u8).collect();
            assert_eq!(siphash24(&key, &msg), expected, "length {i}");
        }
    }

    #[test]
    fn siphash13_known_vector() {
        let key = ref_key();
        let empty = siphash13(&key, &[]);
        assert_eq!(empty, 0xabac_0158_050f_c4dc);
    }

    #[test]
    fn incremental_matches_one_shot() {
        let key = ref_key();
        let msg: Vec<u8> = (0..=63u8).collect();
        let one_shot = siphash24(&key, &msg);
        let mut h = SipHash::new(&key, 2, 4);
        h.update(&msg[..10]);
        h.update(&msg[10..40]);
        h.update(&msg[40..]);
        assert_eq!(h.digest(), one_shot);
    }
}
