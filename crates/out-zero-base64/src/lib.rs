#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Standard and URL-safe Base64 (RFC 4648) encoding/decoding into
//! caller-supplied buffers. No heap allocation, no external dependencies.

const STANDARD_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_SAFE_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const PAD: u8 = b'=';
const INVALID: u8 = 0xFF;

/// Which Base64 alphabet to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alphabet {
    /// RFC 4648 standard alphabet (`+`, `/`).
    Standard,
    /// RFC 4648 URL- and filename-safe alphabet (`-`, `_`).
    UrlSafe,
}

impl Alphabet {
    const fn encode_table(self) -> &'static [u8; 64] {
        match self {
            Alphabet::Standard => STANDARD_ALPHABET,
            Alphabet::UrlSafe => URL_SAFE_ALPHABET,
        }
    }

    const fn decode_table(self) -> &'static [u8; 256] {
        match self {
            Alphabet::Standard => &STANDARD_DECODE,
            Alphabet::UrlSafe => &URL_SAFE_DECODE,
        }
    }
}

const fn build_decode_table(alphabet: &[u8; 64]) -> [u8; 256] {
    let mut table = [INVALID; 256];
    let mut i = 0;
    while i < 64 {
        table[alphabet[i] as usize] = i as u8;
        i += 1;
    }
    table
}

const STANDARD_DECODE: [u8; 256] = build_decode_table(STANDARD_ALPHABET);
const URL_SAFE_DECODE: [u8; 256] = build_decode_table(URL_SAFE_ALPHABET);

/// Errors returned by [`encode`] and [`decode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The output buffer is too small to hold the result.
    BufferTooSmall,
    /// Input length is not a multiple of 4 (decoding only).
    InvalidLength,
    /// A byte in the input is not part of the chosen alphabet.
    InvalidByte(u8),
}

/// Number of bytes `encode` writes for an input of `input_len` bytes.
pub const fn encoded_len(input_len: usize) -> usize {
    input_len.div_ceil(3) * 4
}

/// Maximum number of bytes `decode` could write for an input of `input_len`
/// Base64 bytes (the actual output may be up to 2 bytes shorter due to
/// padding).
pub const fn decoded_len(input_len: usize) -> usize {
    input_len / 4 * 3
}

/// Encode `input` into `output` using `alphabet`, with `=` padding.
///
/// Returns the encoded text as a `&str` (Base64 output is always ASCII).
///
/// ```
/// use out_zero_base64::{encode, Alphabet};
///
/// let mut buf = [0u8; 8];
/// let encoded = encode(b"foobar", Alphabet::Standard, &mut buf).unwrap();
/// assert_eq!(encoded, "Zm9vYmFy");
/// ```
pub fn encode<'a>(
    input: &[u8],
    alphabet: Alphabet,
    output: &'a mut [u8],
) -> Result<&'a str, Error> {
    let needed = encoded_len(input.len());
    if output.len() < needed {
        return Err(Error::BufferTooSmall);
    }
    let table = alphabet.encode_table();
    let mut oi = 0;
    let mut chunks = input.chunks_exact(3);
    for chunk in &mut chunks {
        let n = (chunk[0] as u32) << 16 | (chunk[1] as u32) << 8 | chunk[2] as u32;
        output[oi] = table[(n >> 18 & 0x3F) as usize];
        output[oi + 1] = table[(n >> 12 & 0x3F) as usize];
        output[oi + 2] = table[(n >> 6 & 0x3F) as usize];
        output[oi + 3] = table[(n & 0x3F) as usize];
        oi += 4;
    }
    match chunks.remainder() {
        [] => {}
        &[b0] => {
            let n = (b0 as u32) << 16;
            output[oi] = table[(n >> 18 & 0x3F) as usize];
            output[oi + 1] = table[(n >> 12 & 0x3F) as usize];
            output[oi + 2] = PAD;
            output[oi + 3] = PAD;
            oi += 4;
        }
        &[b0, b1] => {
            let n = (b0 as u32) << 16 | (b1 as u32) << 8;
            output[oi] = table[(n >> 18 & 0x3F) as usize];
            output[oi + 1] = table[(n >> 12 & 0x3F) as usize];
            output[oi + 2] = table[(n >> 6 & 0x3F) as usize];
            output[oi + 3] = PAD;
            oi += 4;
        }
        _ => unreachable!("chunks_exact(3) remainder is always 0, 1, or 2 bytes"),
    }
    core::str::from_utf8(&output[..oi]).map_err(|_| Error::InvalidLength)
}

/// Decode `input` (Base64 text, padded to a multiple of 4 bytes) into
/// `output` using `alphabet`.
pub fn decode<'a>(
    input: &[u8],
    alphabet: Alphabet,
    output: &'a mut [u8],
) -> Result<&'a [u8], Error> {
    if input.len() % 4 != 0 {
        return Err(Error::InvalidLength);
    }
    if input.is_empty() {
        return Ok(&output[..0]);
    }
    let max_out = decoded_len(input.len());
    if output.len() < max_out {
        return Err(Error::BufferTooSmall);
    }
    let table = alphabet.decode_table();
    let last_chunk_start = input.len() - 4;
    let mut oi = 0;
    let mut ii = 0;
    while ii < input.len() {
        let is_last = ii == last_chunk_start;
        let mut vals = [0u8; 4];
        let mut pad_count = 0u8;
        for (i, v) in vals.iter_mut().enumerate() {
            let b = input[ii + i];
            if b == PAD {
                if !is_last || i < 2 {
                    return Err(Error::InvalidByte(b));
                }
                pad_count += 1;
            } else {
                if pad_count > 0 {
                    return Err(Error::InvalidByte(b));
                }
                let decoded = table[b as usize];
                if decoded == INVALID {
                    return Err(Error::InvalidByte(b));
                }
                *v = decoded;
            }
        }
        let n = (vals[0] as u32) << 18
            | (vals[1] as u32) << 12
            | (vals[2] as u32) << 6
            | vals[3] as u32;
        output[oi] = (n >> 16) as u8;
        oi += 1;
        if pad_count < 2 {
            output[oi] = (n >> 8) as u8;
            oi += 1;
        }
        if pad_count < 1 {
            output[oi] = n as u8;
            oi += 1;
        }
        ii += 4;
    }
    Ok(&output[..oi])
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn enc(s: &str, a: Alphabet) -> String {
        let mut buf = vec![0u8; encoded_len(s.len())];
        encode(s.as_bytes(), a, &mut buf).unwrap().to_string()
    }

    fn dec(s: &str, a: Alphabet) -> Vec<u8> {
        let mut buf = vec![0u8; decoded_len(s.len())];
        decode(s.as_bytes(), a, &mut buf).unwrap().to_vec()
    }

    #[test]
    fn rfc4648_test_vectors_standard() {
        let cases: &[(&str, &str)] = &[
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ];
        for &(input, expected) in cases {
            assert_eq!(enc(input, Alphabet::Standard), expected);
            assert_eq!(dec(expected, Alphabet::Standard), input.as_bytes());
        }
    }

    #[test]
    fn url_safe_alphabet_swaps_chars() {
        let data = [0xFBu8, 0xFF, 0xBF];
        let mut buf = [0u8; 8];
        let standard = encode(&data, Alphabet::Standard, &mut buf).unwrap();
        assert!(standard.contains('+') || standard.contains('/'));

        let mut buf2 = [0u8; 8];
        let url = encode(&data, Alphabet::UrlSafe, &mut buf2).unwrap();
        assert!(!url.contains('+') && !url.contains('/'));
    }

    #[test]
    fn buffer_too_small_is_reported() {
        let mut buf = [0u8; 2];
        assert_eq!(
            encode(b"foo", Alphabet::Standard, &mut buf),
            Err(Error::BufferTooSmall)
        );
        let mut buf = [0u8; 1];
        assert_eq!(
            decode(b"Zm9v", Alphabet::Standard, &mut buf),
            Err(Error::BufferTooSmall)
        );
    }

    #[test]
    fn invalid_length_and_byte_are_rejected() {
        let mut buf = [0u8; 8];
        assert_eq!(
            decode(b"Zm9", Alphabet::Standard, &mut buf),
            Err(Error::InvalidLength)
        );
        assert_eq!(
            decode(b"Z!9v", Alphabet::Standard, &mut buf),
            Err(Error::InvalidByte(b'!'))
        );
    }

    proptest::proptest! {
        #[test]
        fn round_trip_standard(data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
            let mut enc_buf = vec![0u8; encoded_len(data.len())];
            let encoded = encode(&data, Alphabet::Standard, &mut enc_buf).unwrap();
            let mut dec_buf = vec![0u8; decoded_len(encoded.len())];
            let decoded = decode(encoded.as_bytes(), Alphabet::Standard, &mut dec_buf).unwrap();
            prop_assert_eq!(decoded, &data[..]);
        }

        #[test]
        fn round_trip_url_safe(data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
            let mut enc_buf = vec![0u8; encoded_len(data.len())];
            let encoded = encode(&data, Alphabet::UrlSafe, &mut enc_buf).unwrap();
            let mut dec_buf = vec![0u8; decoded_len(encoded.len())];
            let decoded = decode(encoded.as_bytes(), Alphabet::UrlSafe, &mut dec_buf).unwrap();
            prop_assert_eq!(decoded, &data[..]);
        }
    }
}
