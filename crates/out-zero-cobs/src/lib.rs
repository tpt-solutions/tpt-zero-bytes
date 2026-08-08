#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Consistent Overhead Byte Stuffing (COBS).
//!
//! Encodes a message so that it contains no zero bytes, allowing it to be
//! framed by a zero-byte delimiter. Decoding is the exact inverse. No heap,
//! no external dependencies.

/// Errors returned by [`encode`] and [`decode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The output buffer is too small to hold the encoded result.
    BufferTooSmall,
    /// The encoded input is malformed (a length code points past the end, or
    /// the final length code is inconsistent).
    Corrupt,
}

/// Number of bytes [`encode`] will write for an input of `input_len` bytes.
///
/// COBS overhead is at most one byte per 254 bytes of input, plus a trailing
/// zero delimiter.
pub const fn encoded_len(input_len: usize) -> usize {
    input_len + (input_len / 254) + 1 + 1
}

/// Number of bytes [`decode`] will write for an encoded input of
/// `encoded_len` bytes (an upper bound).
pub const fn decoded_len(encoded_len: usize) -> usize {
    encoded_len.saturating_sub(1)
}

/// Encode `input` (COBS) into `output`.
///
/// The result is `N + 1` bytes: the stuffed message followed by a zero
/// delimiter. Returns the encoded slice including the delimiter.
///
/// ```
/// use out_zero_cobs::encode;
///
/// let mut buf = [0u8; 5];
/// let encoded = encode(b"\x01\x02\x03", &mut buf).unwrap();
/// assert_eq!(encoded, &[0x04, 0x01, 0x02, 0x03, 0x00]);
/// ```
pub fn encode<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], Error> {
    let needed = encoded_len(input.len());
    if output.len() < needed {
        return Err(Error::BufferTooSmall);
    }
    if input.is_empty() {
        output[0] = 0x01;
        output[1] = 0x00;
        return Ok(&output[..2]);
    }
    let mut code_index = 0usize;
    let mut code = 1u8;
    let mut oi = 1;
    let mut ii = 0;
    while ii < input.len() {
        let b = input[ii];
        if b == 0 {
            output[code_index] = code;
            code_index = oi;
            code = 1;
            oi += 1;
        } else {
            output[oi] = b;
            oi += 1;
            code += 1;
            if code == 0xFF {
                output[code_index] = code;
                code_index = oi;
                code = 1;
                oi += 1;
            }
        }
        ii += 1;
    }
    output[code_index] = code;
    output[oi] = 0x00;
    Ok(&output[..oi + 1])
}

/// Decode COBS-encoded `input` into `output`, dropping the trailing zero
/// delimiter.
///
/// Returns the decoded message slice.
pub fn decode<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], Error> {
    if input.is_empty() {
        return Err(Error::Corrupt);
    }
    let needed = decoded_len(input.len());
    if output.len() < needed {
        return Err(Error::BufferTooSmall);
    }
    let mut oi = 0;
    let mut ii = 0;
    let n = input.len();
    while ii < n - 1 {
        let code = input[ii];
        if code == 0 {
            return Err(Error::Corrupt);
        }
        if ii + code as usize > n {
            return Err(Error::Corrupt);
        }
        let mut j = 1usize;
        while j < code as usize {
            let b = input[ii + j];
            if b == 0 {
                return Err(Error::Corrupt);
            }
            output[oi] = b;
            oi += 1;
            j += 1;
        }
        ii += code as usize;
        if ii < n - 1 && code != 0xFF {
            output[oi] = 0;
            oi += 1;
        }
    }
    Ok(&output[..oi])
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn enc(data: &[u8]) -> Vec<u8> {
        let mut buf = vec![0u8; encoded_len(data.len())];
        encode(data, &mut buf).unwrap().to_vec()
    }

    fn dec(data: &[u8]) -> Vec<u8> {
        let mut buf = vec![0u8; decoded_len(data.len())];
        decode(data, &mut buf).unwrap().to_vec()
    }

    #[test]
    fn worked_examples() {
        assert_eq!(enc(b""), vec![0x01, 0x00]);
        assert_eq!(enc(b"\x01\x02\x03"), vec![0x04, 0x01, 0x02, 0x03, 0x00]);
        assert_eq!(
            enc(b"123456789"),
            vec![
                0x0a, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x00
            ]
        );
    }

    #[test]
    fn round_trip_examples() {
        let cases: &[&[u8]] = &[
            b"",
            b"\x00",
            b"\x01\x02\x03",
            b"Hello\x00World",
            b"\x00\x00\x00",
        ];
        for &c in cases {
            assert_eq!(dec(&enc(c)), c.to_vec());
        }
    }

    #[test]
    fn round_trip_long_runs() {
        // Exercise the 0xFF (254-byte block) boundary and beyond.
        for len in [253usize, 254, 255, 256, 508, 509, 512, 1000] {
            let nonzero: Vec<u8> = (0..len).map(|i| (i % 255) as u8 + 1).collect();
            assert_eq!(dec(&enc(&nonzero)), nonzero, "nonzero len={len}");
            let withzeros: Vec<u8> = (0..len).map(|i| (i % 256) as u8).collect();
            assert_eq!(dec(&enc(&withzeros)), withzeros, "withzeros len={len}");
        }
    }

    #[test]
    fn encoded_has_no_internal_zero_before_delimiter() {
        let e = enc(b"\x00\x01\x00\x02\x00");
        assert!(e[..e.len() - 1].iter().all(|&b| b != 0));
        assert_eq!(e[e.len() - 1], 0);
    }

    #[test]
    fn errors() {
        let mut buf = [0u8; 4];
        assert_eq!(encode(b"123456789", &mut buf), Err(Error::BufferTooSmall));
        assert_eq!(decode(b"", &mut buf), Err(Error::Corrupt));
        assert_eq!(decode(b"\x03\x00\x00", &mut buf), Err(Error::Corrupt));
    }

    proptest::proptest! {
        #[test]
        fn round_trip(data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
            let mut enc_buf = vec![0u8; encoded_len(data.len())];
            let encoded = encode(&data, &mut enc_buf).unwrap();
            let mut dec_buf = vec![0u8; decoded_len(encoded.len())];
            let decoded = decode(encoded, &mut dec_buf).unwrap();
            prop_assert_eq!(decoded, &data[..]);
        }
    }
}
