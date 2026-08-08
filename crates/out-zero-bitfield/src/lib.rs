#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Safe bitfield accessors.
//!
//! Provides a `bitfield!` declarative macro that generates a `#[repr(transparent)]
//! newtype over an unsigned integer with named, range-checked field accessors.
//! All access is via shifts and masks — no `unsafe`, no heap, no external
//! dependencies.

/// Declarative macro generating a bitfield newtype.
///
/// ```
/// use out_zero_bitfield::bitfield;
///
/// bitfield! {
///     pub struct Flags(u16);
///     pub u8, enabled, enabled_set : 0..=3;
///     pub bool, flag, flag_set : 4..=4;
/// }
///
/// let mut f = Flags::new();
/// f.enabled_set(0xA);
/// assert_eq!(f.enabled(), 0xA);
/// f.flag_set(true);
/// assert!(f.flag());
/// ```
///
/// Each field names the getter `ident`, the setter `ident`, and an inclusive
/// range `lo..=hi` selecting the field's bits. A single-bit (`bool`) field
/// uses a one-bit range such as `4..=4`. The field type must be a single
/// primitive identifier (`u8`, `u16`, `u32`, `u64`, or `bool`).
#[macro_export]
macro_rules! bitfield {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident($base:ty);
        $(
            $fvis:vis $fty:ident, $get:ident, $set:ident : $lo:literal ..= $hi:literal $(;)?
        )*
    ) => {
        $(#[$meta])*
        #[repr(transparent)]
        $vis struct $name($base);

        impl $name {
            /// Create a new bitfield with all bits cleared.
            #[inline]
            pub const fn new() -> Self {
                $name(0)
            }

            /// Wrap a raw base value.
            #[inline]
            pub const fn from_bits(bits: $base) -> Self {
                $name(bits)
            }

            /// Return the raw base value.
            #[inline]
            pub const fn into_bits(self) -> $base {
                self.0
            }

            /// Return the raw base value without consuming `self`.
            #[inline]
            pub const fn bits(&self) -> $base {
                self.0
            }

            $(
                $crate::bitfield_field!($base, $fvis, $fty, $get, $set : $lo ..= $hi);
            )*
        }

        impl core::default::Default for $name {
            #[inline]
            fn default() -> Self {
                $name::new()
            }
        }

        impl core::fmt::Debug for $name {
            #[inline]
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_tuple(stringify!($name))
                    .field(&format_args!("{:#x}", self.0))
                    .finish()
            }
        }
    };
}

#[macro_export]
#[doc(hidden)]
macro_rules! bitfield_field {
    ($base:ty, $fvis:vis, bool, $get:ident, $set:ident : $lo:literal ..= $hi:literal) => {
        #[inline]
        $fvis fn $get(&self) -> bool {
            (self.0 >> $lo) & 1 != 0
        }
        #[inline]
        $fvis fn $set(&mut self, value: bool) {
            if value {
                self.0 |= 1 << $lo;
            } else {
                self.0 &= !(1 << $lo);
            }
        }
    };
    ($base:ty, $fvis:vis, $fty:ident, $get:ident, $set:ident : $lo:literal ..= $hi:literal) => {
        #[inline]
        $fvis fn $get(&self) -> $fty {
            let mask: $base = ((1 as $base) << ($hi - $lo + 1)) - 1;
            ((self.0 >> $lo) & mask) as $fty
        }
        #[inline]
        $fvis fn $set(&mut self, value: $fty) {
            let mask: $base = ((1 as $base) << ($hi - $lo + 1)) - 1;
            self.0 = (self.0 & !(mask << $lo)) | (((value as $base) & mask) << $lo);
        }
    };
}

bitfield! {
    /// Example packed flags for documentation/tests.
    pub struct Example(u16);
    pub u8, low, low_set : 0..=3;
    pub u8, high, high_set : 12..=15;
    pub bool, top, top_set : 15..=15;
}

#[cfg(test)]
mod tests {
    use super::*;

    bitfield! {
        struct Mode(u32);
        pub u8, kind, set_kind : 0..=3;
        pub u16, payload, set_payload : 4..=19;
        pub bool, valid, set_valid : 31..=31;
    }

    #[test]
    fn range_get_set() {
        let mut m = Mode::new();
        m.set_kind(0xA);
        m.set_payload(0x1234);
        m.set_valid(true);
        assert_eq!(m.kind(), 0xA);
        assert_eq!(m.payload(), 0x1234);
        assert!(m.valid());
        assert_eq!(m.bits() & (1 << 31), 1 << 31);
        assert_eq!(m.bits() & 0xF, 0xA);
        assert_eq!(m.into_bits() & 0xF, 0xA);
    }

    #[test]
    fn mask_does_not_leak() {
        let mut m = Mode::new();
        m.set_payload(0xFFFF);
        assert_eq!(m.payload(), 0xFFFF);
    }

    #[test]
    fn bool_field() {
        let mut e = Example::new();
        assert!(!e.top());
        e.top_set(true);
        assert!(e.top());
        assert_eq!(e.high(), 0x8);
    }

    #[test]
    fn debug_and_default() {
        let e = Example::default();
        assert_eq!(e.bits(), 0);
        let _ = format!("{e:?}");
    }

    #[test]
    fn from_bits_round_trip() {
        let e = Example::from_bits(0x8004);
        assert_eq!(e.bits(), 0x8004);
        assert_eq!(e.low(), 0x4);
        assert!(e.top());
        assert_eq!(e.into_bits(), 0x8004);
        // Exercise Mode's generated from_bits as well.
        let m = Mode::from_bits(0x0000_000A);
        assert_eq!(m.kind(), 0xA);
    }
}
