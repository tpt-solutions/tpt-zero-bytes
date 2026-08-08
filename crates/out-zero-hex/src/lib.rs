#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Zero-allocation hexadecimal encoding and decoding.
//!
//! Both upper- and lower-case output are supported, and decoding accepts
//! either case. All operations write into caller-supplied buffers.

/// Case used when encoding to hexadecimal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// `0-9A-F`.
    Upper,
    /// `0-9a-f`.
    Lower,
}

/// Errors returned by [`decode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The output buffer is too small to hold the result.
    BufferTooSmall,
    /// The input length is odd (a byte needs two hex digits).
    OddLength,
    /// A byte in the input is not a valid hex digit.
    InvalidByte(u8),
}

const LOWER: &[u8; 16] = b"0123456789abcdef";
const UPPER: &[u8; 16] = b"0123456789ABCDEF";

/// Number of bytes `encode` writes for `input_len` bytes (always
/// `input_len * 2`).
pub const fn encoded_len(input_len: usize) -> usize {
    input_len * 2
}

/// Number of bytes `decode` writes for `input_len` hex digits (the output is
/// `input_len / 2` bytes; an odd `input_len` is rejected).
pub const fn decoded_len(input_len: usize) -> usize {
    input_len / 2
}

/// Encode `input` as hexadecimal into `output` using `case`.
///
/// Returns the encoded text as a `&str` (hex output is always ASCII).
///
/// ```
/// use out_zero_hex::{encode, Case};
///
/// let mut buf = [0u8; 8];
/// let encoded = encode(b"\xDE\xAD\xBE\xEF", Case::Upper, &mut buf).unwrap();
/// assert_eq!(encoded, "DEADBEEF");
/// ```
pub fn encode<'a>(input: &[u8], case: Case, output: &'a mut [u8]) -> Result<&'a str, Error> {
    let needed = encoded_len(input.len());
    if output.len() < needed {
        return Err(Error::BufferTooSmall);
    }
    let table = match case {
        Case::Lower => LOWER,
        Case::Upper => UPPER,
    };
    let mut oi = 0;
    for &b in input {
        output[oi] = table[(b >> 4) as usize];
        output[oi + 1] = table[(b & 0x0F) as usize];
        oi += 2;
    }
    core::str::from_utf8(&output[..oi]).map_err(|_| Error::OddLength)
}

const fn val(n: u8) -> Result<u8, Error> {
    match n {
        b'0'..=b'9' => Ok(n - b'0'),
        b'a'..=b'f' => Ok(n - b'a' + 10),
        b'A'..=b'F' => Ok(n - b'A' + 10),
        _ => Err(Error::InvalidByte(n)),
    }
}

/// Decode hex `input` into `output`.
///
/// Returns the decoded bytes as a `&[u8]`. Both upper- and lower-case digits
/// are accepted.
pub fn decode<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], Error> {
    if input.len() % 2 != 0 {
        return Err(Error::OddLength);
    }
    let needed = decoded_len(input.len());
    if output.len() < needed {
        return Err(Error::BufferTooSmall);
    }
    let mut oi = 0;
    let mut ii = 0;
    while ii < input.len() {
        let hi = val(input[ii])?;
        let lo = val(input[ii + 1])?;
        output[oi] = (hi << 4) | lo;
        oi += 1;
        ii += 2;
    }
    Ok(&output[..oi])
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn enc(data: &[u8], case: Case) -> String {
        let mut buf = [0u8; 1024];
        encode(data, case, &mut buf).unwrap().to_string()
    }

    fn dec(s: &str) -> Vec<u8> {
        let mut buf = [0u8; 1024];
        decode(s.as_bytes(), &mut buf).unwrap().to_vec()
    }

    #[test]
    fn known_vectors() {
        assert_eq!(enc(&[], Case::Lower), "");
        assert_eq!(enc(&[0x00], Case::Lower), "00");
        assert_eq!(enc(&[0xFF], Case::Lower), "ff");
        assert_eq!(enc(&[0xAB, 0xCD], Case::Upper), "ABCD");
        assert_eq!(enc(&[0x01, 0x23, 0x45], Case::Lower), "012345");
    }

    #[test]
    fn decode_accepts_both_cases() {
        assert_eq!(dec("deadBEEF"), vec![0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(dec("00ff"), vec![0x00, 0xFF]);
        assert_eq!(dec(""), vec![]);
    }

    #[test]
    fn errors() {
        let mut buf = [0u8; 8];
        assert_eq!(decode(b"abc", &mut buf), Err(Error::OddLength));
        assert_eq!(decode(b"zz", &mut buf), Err(Error::InvalidByte(b'z')));
        assert_eq!(
            encode(b"toolong", Case::Lower, &mut buf[..2]),
            Err(Error::BufferTooSmall)
        );
    }

    proptest::proptest! {
        #[test]
        fn round_trip_lower(data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
            let mut enc_buf = vec![0u8; encoded_len(data.len())];
            let encoded = encode(&data, Case::Lower, &mut enc_buf).unwrap();
            let mut dec_buf = vec![0u8; decoded_len(encoded.len())];
            let decoded = decode(encoded.as_bytes(), &mut dec_buf).unwrap();
            prop_assert_eq!(decoded, &data[..]);
        }

        #[test]
        fn round_trip_upper(data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
            let mut enc_buf = vec![0u8; encoded_len(data.len())];
            let encoded = encode(&data, Case::Upper, &mut enc_buf).unwrap();
            let mut dec_buf = vec![0u8; decoded_len(encoded.len())];
            let decoded = decode(encoded.as_bytes(), &mut dec_buf).unwrap();
            prop_assert_eq!(decoded, &data[..]);
        }
    }
}
