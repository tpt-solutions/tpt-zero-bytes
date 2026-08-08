#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Z85 (ZeroMQ RFC 32) Base85 encoding/decoding into caller-supplied
//! buffers. No heap allocation, no external dependencies.
//!
//! Z85 encodes groups of 4 input bytes into 5 output characters. The input
//! length must therefore be a multiple of 4. Like `out-zero-base64`,
//! [`encode`] and [`decode`] write into a caller-provided output buffer.

/// The Z85 ASCII alphabet, in index order (RFC 32).
const ALPHABET: &[u8; 85] =
    b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#";
const INVALID: u8 = 0xFF;

const fn build_decode_table() -> [u8; 256] {
    let mut table = [INVALID; 256];
    let mut i = 0;
    while i < 85 {
        table[ALPHABET[i] as usize] = i as u8;
        i += 1;
    }
    table
}

const DECODE_TABLE: [u8; 256] = build_decode_table();

/// Errors returned by [`encode`] and [`decode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The output buffer is too small to hold the result.
    BufferTooSmall,
    /// Input length is not a multiple of 4 (encoding) or 5 (decoding).
    InvalidLength,
    /// A byte in the input is not part of the Z85 alphabet.
    InvalidByte(u8),
    /// A decoded 5-character group's value does not fit in 32 bits.
    Overflow,
}

/// Number of bytes `encode` writes for an input of `input_len` bytes.
///
/// Z85 produces 5 characters per 4 input bytes, so this is
/// `input_len / 4 * 5` (the integer division floors; `encode` itself
/// rejects inputs whose length is not a multiple of 4).
pub const fn encoded_len(input_len: usize) -> usize {
    input_len / 4 * 5
}

/// Number of bytes `decode` writes for an input of `input_len` Z85 chars.
///
/// Z85 produces 4 bytes per 5 input chars, so this is
/// `input_len / 5 * 4` (the integer division floors; `decode` itself
/// rejects inputs whose length is not a multiple of 5).
pub const fn decoded_len(input_len: usize) -> usize {
    input_len / 5 * 4
}

/// Encode `input` (length a multiple of 4) into `output` as Z85 text.
///
/// Returns the encoded text as a `&str` (Z85 output is always ASCII).
///
/// ```
/// use tpt_zero_base85::{decode, encode};
///
/// let input = [0x86u8, 0x4F, 0xD2, 0x6F, 0xB5, 0x59, 0xF7, 0x5B];
/// let mut buf = [0u8; 10];
/// let encoded = encode(&input, &mut buf).unwrap();
/// assert_eq!(encoded, "HelloWorld");
/// let mut out = [0u8; 8];
/// assert_eq!(decode(encoded.as_bytes(), &mut out).unwrap(), &input[..]);
/// ```
pub fn encode<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a str, Error> {
    if input.len() % 4 != 0 {
        return Err(Error::InvalidLength);
    }
    let needed = encoded_len(input.len());
    if output.len() < needed {
        return Err(Error::BufferTooSmall);
    }
    let mut oi = 0;
    let mut i = 0;
    while i < input.len() {
        let v = (input[i] as u32) << 24
            | (input[i + 1] as u32) << 16
            | (input[i + 2] as u32) << 8
            | input[i + 3] as u32;
        output[oi] = ALPHABET[(v / 52_200_625) as usize];
        output[oi + 1] = ALPHABET[((v / 614_125) % 85) as usize];
        output[oi + 2] = ALPHABET[((v / 7225) % 85) as usize];
        output[oi + 3] = ALPHABET[((v / 85) % 85) as usize];
        output[oi + 4] = ALPHABET[(v % 85) as usize];
        oi += 5;
        i += 4;
    }
    core::str::from_utf8(&output[..oi]).map_err(|_| Error::InvalidLength)
}

/// Decode `input` (Z85 text, length a multiple of 5) into `output`.
pub fn decode<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], Error> {
    if input.len() % 5 != 0 {
        return Err(Error::InvalidLength);
    }
    if input.is_empty() {
        return Ok(&output[..0]);
    }
    let max_out = decoded_len(input.len());
    if output.len() < max_out {
        return Err(Error::BufferTooSmall);
    }
    let mut oi = 0;
    let mut i = 0;
    while i < input.len() {
        let mut v: u32 = 0;
        for k in 0..5 {
            let c = input[i + k];
            let d = DECODE_TABLE[c as usize];
            if d == INVALID {
                return Err(Error::InvalidByte(c));
            }
            v = v
                .checked_mul(85)
                .and_then(|v| v.checked_add(d as u32))
                .ok_or(Error::Overflow)?;
        }
        output[oi] = (v >> 24) as u8;
        output[oi + 1] = (v >> 16) as u8;
        output[oi + 2] = (v >> 8) as u8;
        output[oi + 3] = v as u8;
        oi += 4;
        i += 5;
    }
    Ok(&output[..oi])
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn enc(data: &[u8]) -> String {
        let mut buf = vec![0u8; encoded_len(data.len())];
        encode(data, &mut buf).unwrap().to_string()
    }

    fn dec(s: &str) -> Vec<u8> {
        let mut buf = vec![0u8; decoded_len(s.len())];
        decode(s.as_bytes(), &mut buf).unwrap().to_vec()
    }

    #[test]
    fn rfc32_worked_example() {
        let input: [u8; 8] = [0x86, 0x4F, 0xD2, 0x6F, 0xB5, 0x59, 0xF7, 0x5B];
        let mut buf = [0u8; 10];
        let encoded = encode(&input, &mut buf).unwrap();
        assert_eq!(encoded, "HelloWorld");
        let mut out = [0u8; 8];
        let decoded = decode(encoded.as_bytes(), &mut out).unwrap();
        assert_eq!(decoded, &input[..]);
    }

    #[test]
    fn rfc32_single_block() {
        let input: [u8; 4] = [0, 0, 0, 0];
        let mut buf = [0u8; 5];
        assert_eq!(encode(&input, &mut buf).unwrap(), "00000");
        let mut out = [0u8; 4];
        assert_eq!(decode(b"00000", &mut out).unwrap(), &input[..]);
    }

    #[test]
    fn buffer_too_small_is_reported() {
        let mut buf = [0u8; 2];
        assert_eq!(encode(&[0u8; 4], &mut buf), Err(Error::BufferTooSmall));
        let mut buf = [0u8; 1];
        assert_eq!(decode(b"00000", &mut buf), Err(Error::BufferTooSmall));
    }

    #[test]
    fn invalid_length_and_byte_are_rejected() {
        let mut buf = [0u8; 5];
        assert_eq!(encode(&[0u8; 3], &mut buf), Err(Error::InvalidLength));
        assert_eq!(decode(b"0000", &mut buf), Err(Error::InvalidLength));
        assert_eq!(decode(b"0 000", &mut buf), Err(Error::InvalidByte(b' ')));
    }

    #[test]
    fn overflowing_group_is_rejected() {
        // '#' is the last alphabet character (value 84); five of them decode
        // to 84*(85^4+85^3+85^2+85+1) = 4_437_053_124, which overflows u32.
        let mut out = [0u8; 4];
        assert_eq!(decode(b"#####", &mut out), Err(Error::Overflow));
    }

    proptest! {
        #[test]
        fn round_trip(data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..256).prop_filter("mult4", |d| d.len() % 4 == 0)) {
            let encoded = enc(&data);
            prop_assert_eq!(encoded.len(), encoded_len(data.len()));
            prop_assert_eq!(dec(&encoded), data);
        }
    }
}
