#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Const-evaluable byte-order conversion for unsigned integers.
//!
//! Every function is `const`, so conversions can run in a `const` context
//! with no heap and no external dependencies. Functions are grouped per
//! integer width in their own module (e.g. [`u32`]).
//!
//! ```
//! use out_zero_endian::u32;
//!
//! assert_eq!(u32::to_be(0x0102_0304), [1, 2, 3, 4]);
//! assert_eq!(u32::from_be([1, 2, 3, 4]), 0x0102_0304);
//! ```

macro_rules! impl_endian {
    ($u:ty, $n:literal, $modname:ident) => {
        #[doc = concat!("Byte-order conversions for `", stringify!($u), "`.")]
        pub mod $modname {
            /// Convert from host to little-endian bytes.
            pub const fn to_le(x: $u) -> [u8; $n] {
                x.to_le_bytes()
            }

            /// Convert from host to big-endian bytes.
            pub const fn to_be(x: $u) -> [u8; $n] {
                x.to_be_bytes()
            }

            /// Convert from host (native) endian bytes.
            pub const fn to_ne(x: $u) -> [u8; $n] {
                x.to_ne_bytes()
            }

            /// Convert little-endian bytes into a value.
            pub const fn from_le(b: [u8; $n]) -> $u {
                <$u>::from_le_bytes(b)
            }

            /// Convert big-endian bytes into a value.
            pub const fn from_be(b: [u8; $n]) -> $u {
                <$u>::from_be_bytes(b)
            }

            /// Convert native-endian bytes into a value.
            pub const fn from_ne(b: [u8; $n]) -> $u {
                <$u>::from_ne_bytes(b)
            }
        }
    };
}

impl_endian!(u16, 2, u16);
impl_endian!(u32, 4, u32);
impl_endian!(u64, 8, u64);
impl_endian!(u128, 16, u128);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u16_roundtrip() {
        let v: u16 = 0x1234;
        assert_eq!(u16::from_le(u16::to_le(v)), v);
        assert_eq!(u16::from_be(u16::to_be(v)), v);
        assert_eq!(u16::from_ne(u16::to_ne(v)), v);
    }

    #[test]
    fn u32_roundtrip() {
        let v: u32 = 0x01020304;
        assert_eq!(u32::from_le(u32::to_le(v)), v);
        assert_eq!(u32::from_be(u32::to_be(v)), v);
        assert_eq!(u32::from_ne(u32::to_ne(v)), v);
    }

    #[test]
    fn u64_roundtrip() {
        let v: u64 = 0x0102030405060708;
        assert_eq!(u64::from_le(u64::to_le(v)), v);
        assert_eq!(u64::from_be(u64::to_be(v)), v);
        assert_eq!(u64::from_ne(u64::to_ne(v)), v);
    }

    #[test]
    fn u128_roundtrip() {
        let v: u128 = 0x0102030405060708090a0b0c0d0e0f10;
        assert_eq!(u128::from_le(u128::to_le(v)), v);
        assert_eq!(u128::from_be(u128::to_be(v)), v);
        assert_eq!(u128::from_ne(u128::to_ne(v)), v);
    }

    #[test]
    fn const_context() {
        const LE: [u8; 4] = u32::to_be(0x01020304u32);
        assert_eq!(LE, [1, 2, 3, 4]);
        const V: u32 = u32::from_be([1, 2, 3, 4]);
        assert_eq!(V, 0x01020304);
    }

    #[test]
    fn endianness_values() {
        assert_eq!(u16::to_be(0x1234u16), [0x12, 0x34]);
        assert_eq!(u16::to_le(0x1234u16), [0x34, 0x12]);
        assert_eq!(u16::from_be([0x12, 0x34]), 0x1234u16);
        assert_eq!(u16::from_le([0x34, 0x12]), 0x1234u16);
    }
}
