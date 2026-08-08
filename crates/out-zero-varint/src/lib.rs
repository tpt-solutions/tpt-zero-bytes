#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! LEB128 variable-length integer encoding (unsigned and zigzag signed).
//!
//! Encodes into and decodes from caller-supplied buffers, with no heap and
//! no external dependencies.

/// Errors returned by [`encode_*`] and [`decode_*`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The output buffer is too small to hold the encoded value.
    BufferTooSmall,
    /// The input ended before the value was fully decoded.
    UnexpectedEnd,
    /// A non-terminal byte had its continuation bit set incorrectly / the
    /// encoding is longer than needed (over-long form).
    Overflow,
}

/// Maximum bytes an unsigned LEB128 value needs for a `u64`.
pub const MAX_LEN_U64: usize = 10;
/// Maximum bytes a signed (zigzag) LEB128 value needs for an `i64`.
pub const MAX_LEN_I64: usize = 10;

/// Number of bytes [`encode_u64`] will write for `value` (between 1 and
/// [`MAX_LEN_U64`]).
pub const fn encoded_len_u64(value: u64) -> usize {
    let mut v = value;
    let mut n = 1;
    while v >= 0x80 {
        v >>= 7;
        n += 1;
    }
    n
}

/// Number of bytes [`encode_i64`] will write for `value` (between 1 and
/// [`MAX_LEN_I64`]).
pub const fn encoded_len_i64(value: i64) -> usize {
    encoded_len_u64(zigzag(value))
}

const fn zigzag(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)) as u64
}

const fn unzigzag(value: u64) -> i64 {
    ((value >> 1) as i64) ^ -((value & 1) as i64)
}

/// Encode `value` as unsigned LEB128 into `output`.
///
/// Returns the slice of `output` that was written.
///
/// ```
/// use out_zero_varint::encode_u64;
///
/// let mut buf = [0u8; 10];
/// let written = encode_u64(300, &mut buf).unwrap();
/// assert_eq!(written, &[0xAC, 0x02]);
/// ```
pub fn encode_u64(value: u64, output: &mut [u8]) -> Result<&mut [u8], Error> {
    let needed = encoded_len_u64(value);
    if output.len() < needed {
        return Err(Error::BufferTooSmall);
    }
    let mut v = value;
    let mut i = 0;
    loop {
        let mut byte = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            byte |= 0x80;
        }
        output[i] = byte;
        i += 1;
        if v == 0 {
            break;
        }
    }
    Ok(&mut output[..needed])
}

/// Encode `value` as zigzag LEB128 into `output`.
///
/// Returns the slice of `output` that was written.
pub fn encode_i64(value: i64, output: &mut [u8]) -> Result<&mut [u8], Error> {
    encode_u64(zigzag(value), output)
}

/// Decode an unsigned LEB128 value from `input`.
///
/// Returns the value and the number of bytes consumed.
pub fn decode_u64(input: &[u8]) -> Result<(u64, usize), Error> {
    let mut result: u64 = 0;
    let mut shift = 0;
    let mut i = 0;
    loop {
        let Some(&byte) = input.get(i) else {
            return Err(Error::UnexpectedEnd);
        };
        if shift >= 64 {
            return Err(Error::Overflow);
        }
        result |= ((byte & 0x7F) as u64) << shift;
        i += 1;
        if byte & 0x80 == 0 {
            if shift > 0 && byte == 0 && i > 1 {
                return Err(Error::Overflow);
            }
            return Ok((result, i));
        }
        shift += 7;
    }
}

/// Decode a zigzag LEB128 value from `input`.
///
/// Returns the value and the number of bytes consumed.
pub fn decode_i64(input: &[u8]) -> Result<(i64, usize), Error> {
    let (u, n) = decode_u64(input)?;
    Ok((unzigzag(u), n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn encode_decode_u64_known() {
        let cases: &[u64] = &[0, 1, 127, 128, 300, 16384, u64::MAX];
        for &v in cases {
            let mut buf = [0u8; MAX_LEN_U64];
            let written = encode_u64(v, &mut buf).unwrap();
            let (decoded, n) = decode_u64(written).unwrap();
            assert_eq!(decoded, v);
            assert_eq!(n, written.len());
        }
    }

    #[test]
    fn encode_decode_i64_known() {
        let cases: &[i64] = &[0, -1, 1, -64, 63, -300, 300, i64::MIN, i64::MAX];
        for &v in cases {
            let mut buf = [0u8; MAX_LEN_I64];
            let written = encode_i64(v, &mut buf).unwrap();
            let (decoded, n) = decode_i64(written).unwrap();
            assert_eq!(decoded, v);
            assert_eq!(n, written.len());
        }
    }

    #[test]
    fn buffer_too_small() {
        let mut buf = [0u8; 1];
        assert_eq!(encode_u64(128, &mut buf), Err(Error::BufferTooSmall));
    }

    #[test]
    fn truncated_input() {
        assert_eq!(decode_u64(&[0x80]), Err(Error::UnexpectedEnd));
    }

    proptest::proptest! {
        #[test]
        fn round_trip_u64(v in proptest::prelude::any::<u64>()) {
            let mut buf = [0u8; MAX_LEN_U64];
            let written = encode_u64(v, &mut buf).unwrap();
            let (decoded, n) = decode_u64(written).unwrap();
            prop_assert_eq!(decoded, v);
            prop_assert_eq!(n, written.len());
        }

        #[test]
        fn round_trip_i64(v in proptest::prelude::any::<i64>()) {
            let mut buf = [0u8; MAX_LEN_I64];
            let written = encode_i64(v, &mut buf).unwrap();
            let (decoded, n) = decode_i64(written).unwrap();
            prop_assert_eq!(decoded, v);
            prop_assert_eq!(n, written.len());
        }
    }
}
