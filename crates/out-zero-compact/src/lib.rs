#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Compact unsigned-integer encoding for network payloads.
//!
//! Small values (0..250) take a single byte. Larger values use a one-byte
//! tag followed by a fixed-width big-endian body: `250` => u16, `251` => u32,
//! `252` => u64. Encodes into / decodes from caller-supplied buffers with no
//! heap and no external dependencies.

/// Errors returned by [`encode`] and [`decode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The output buffer is too small to hold the encoded value.
    BufferTooSmall,
    /// The input ended before the full value was present.
    UnexpectedEnd,
    /// The tag byte was not a recognized value.
    InvalidTag(u8),
}

/// Maximum bytes [`encode`] will ever write (tag + u64 body).
pub const MAX_LEN: usize = 9;

/// Number of bytes [`encode`] will write for `value`.
pub const fn encoded_len(value: u64) -> usize {
    match value {
        0..250 => 1,
        250..0x1_0000 => 3,
        0x1_0000..0x1_0000_0000 => 5,
        _ => 9,
    }
}

/// Encode `value` into `output`.
///
/// Returns the slice of `output` that was written.
///
/// ```
/// use out_zero_compact::encode;
///
/// let mut buf = [0u8; 9];
/// let small = encode(5, &mut buf).unwrap();
/// assert_eq!(small, &[5]);
/// let large = encode(0x1_0000, &mut buf).unwrap();
/// assert_eq!(large, &[251, 0x00, 0x01, 0x00, 0x00]);
/// ```
pub fn encode(value: u64, output: &mut [u8]) -> Result<&mut [u8], Error> {
    let needed = encoded_len(value);
    if output.len() < needed {
        return Err(Error::BufferTooSmall);
    }
    match value {
        0..250 => {
            output[0] = value as u8;
            Ok(&mut output[..1])
        }
        250..0x1_0000 => {
            output[0] = 250;
            output[1..3].copy_from_slice(&(value as u16).to_be_bytes());
            Ok(&mut output[..3])
        }
        0x1_0000..0x1_0000_0000 => {
            output[0] = 251;
            output[1..5].copy_from_slice(&(value as u32).to_be_bytes());
            Ok(&mut output[..5])
        }
        _ => {
            output[0] = 252;
            output[1..9].copy_from_slice(&value.to_be_bytes());
            Ok(&mut output[..9])
        }
    }
}

/// Decode a compact integer from `input`.
///
/// Returns the value and the number of bytes consumed.
pub fn decode(input: &[u8]) -> Result<(u64, usize), Error> {
    let Some(&tag) = input.first() else {
        return Err(Error::UnexpectedEnd);
    };
    match tag {
        0..250 => Ok((tag as u64, 1)),
        250 => {
            let body = input.get(1..3).ok_or(Error::UnexpectedEnd)?;
            Ok(((u16::from_be_bytes([body[0], body[1]]) as u64), 3))
        }
        251 => {
            let body = input.get(1..5).ok_or(Error::UnexpectedEnd)?;
            Ok((
                (u32::from_be_bytes([body[0], body[1], body[2], body[3]]) as u64),
                5,
            ))
        }
        252 => {
            let body = input.get(1..9).ok_or(Error::UnexpectedEnd)?;
            let mut b = [0u8; 8];
            b.copy_from_slice(body);
            Ok((u64::from_be_bytes(b), 9))
        }
        t => Err(Error::InvalidTag(t)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn small_values_one_byte() {
        for v in 0u64..250 {
            let mut buf = [0u8; MAX_LEN];
            let w = encode(v, &mut buf).unwrap();
            assert_eq!(w.len(), 1);
            let (d, n) = decode(w).unwrap();
            assert_eq!(d, v);
            assert_eq!(n, 1);
        }
    }

    #[test]
    fn boundary_values() {
        let cases: &[u64] = &[
            249,
            250,
            251,
            0xFFFF,
            0x10000,
            0xFFFF_FFFF,
            0x1_0000_0000,
            u64::MAX,
        ];
        for &v in cases {
            let mut buf = [0u8; MAX_LEN];
            let w = encode(v, &mut buf).unwrap();
            let (d, n) = decode(w).unwrap();
            assert_eq!(d, v, "value {v}");
            assert_eq!(n, w.len());
        }
    }

    #[test]
    fn errors() {
        let mut buf = [0u8; 1];
        assert_eq!(encode(0x10000, &mut buf), Err(Error::BufferTooSmall));
        assert_eq!(decode(&[]), Err(Error::UnexpectedEnd));
        assert_eq!(decode(&[253]), Err(Error::InvalidTag(253)));
        assert_eq!(decode(&[250]), Err(Error::UnexpectedEnd));
    }

    proptest::proptest! {
        #[test]
        fn round_trip(v in proptest::prelude::any::<u64>()) {
            let mut buf = [0u8; MAX_LEN];
            let w = encode(v, &mut buf).unwrap();
            let (d, n) = decode(w).unwrap();
            prop_assert_eq!(d, v);
            prop_assert_eq!(n, w.len());
        }
    }
}
