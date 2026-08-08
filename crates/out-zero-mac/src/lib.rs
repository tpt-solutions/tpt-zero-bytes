#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! MAC (Ethernet) address parsing and formatting.
//!
//! Supports colon (`a:b:c:d:e:f`), hyphen (`a-b-c-d-e-f`), and dot
//! (`ab.cd.ef`) textual forms, plus 16-bit-grouped dot form (`abcd.ef12`).
//! No heap, no external dependencies.

/// A 48-bit MAC address stored as 6 bytes.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Mac {
    octets: [u8; 6],
}

/// Errors returned by [`Mac::parse`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The input string was not a recognized MAC form.
    InvalidFormat,
}

impl Mac {
    /// The broadcast address (`ff:ff:ff:ff:ff:ff`).
    pub const fn broadcast() -> Self {
        Mac { octets: [0xFF; 6] }
    }

    /// Create a MAC from six octets.
    pub const fn from_octets(octets: [u8; 6]) -> Self {
        Mac { octets }
    }

    /// Return the six octets.
    pub const fn octets(&self) -> [u8; 6] {
        self.octets
    }

    /// Parse a MAC address from separated or grouped notation.
    ///
    /// Separated form is six 2-hex-digit octets joined by `:`, `-`, or `.`
    /// (`01:23:45:67:89:ab`, `01-23-45-67-89-ab`, `01.23.45.67.89.ab`). Grouped
    /// dot form is three 4-hex-digit groups separated by `.` (`0123.4567.89ab`).
    ///
    /// ```
    /// use out_zero_mac::Mac;
    ///
    /// let mac = Mac::parse(b"01:23:45:67:89:ab").unwrap();
    /// assert_eq!(mac.octets(), [0x01, 0x23, 0x45, 0x67, 0x89, 0xAB]);
    /// ```
    pub fn parse(input: &[u8]) -> Result<Self, Error> {
        if input.len() == 17 {
            return Self::parse_colon_hyphen(input);
        }
        if input.len() == 14 {
            return Self::parse_dot(input);
        }
        Err(Error::InvalidFormat)
    }

    fn parse_colon_hyphen(input: &[u8]) -> Result<Self, Error> {
        let sep = input[2];
        if sep != b':' && sep != b'-' && sep != b'.' {
            return Err(Error::InvalidFormat);
        }
        let mut out = [0u8; 6];
        for (o, slot) in out.iter_mut().enumerate() {
            let base = o * 3;
            if o > 0 && input[base - 1] != sep {
                return Err(Error::InvalidFormat);
            }
            let hi = hex_val(input[base])?;
            let lo = hex_val(input[base + 1])?;
            *slot = (hi << 4) | lo;
        }
        Ok(Mac { octets: out })
    }

    fn parse_dot(input: &[u8]) -> Result<Self, Error> {
        if input[4] != b'.' || input[9] != b'.' {
            return Err(Error::InvalidFormat);
        }
        let mut out = [0u8; 6];
        let mut o = 0;
        for grp in 0..3 {
            let start = grp * 5;
            let hi = hex_val(input[start])?;
            let lo = hex_val(input[start + 1])?;
            out[o] = (hi << 4) | lo;
            o += 1;
            let hi2 = hex_val(input[start + 2])?;
            let lo2 = hex_val(input[start + 3])?;
            out[o] = (hi2 << 4) | lo2;
            o += 1;
        }
        Ok(Mac { octets: out })
    }

    /// Format the MAC with `sep` between octets into `out`, returning the
    /// written slice (17 bytes).
    pub fn format_sep<'a>(&self, sep: u8, out: &'a mut [u8; 17]) -> &'a [u8; 17] {
        let hex = b"0123456789abcdef";
        let mut oi = 0;
        for o in 0..6 {
            let b = self.octets[o];
            out[oi] = hex[(b >> 4) as usize];
            out[oi + 1] = hex[(b & 0x0F) as usize];
            oi += 2;
            if o < 5 {
                out[oi] = sep;
                oi += 1;
            }
        }
        out
    }

    /// Format the MAC in dot notation (`0123.4567.89ab`) into `out`,
    /// returning the written slice (14 bytes).
    pub fn format_dot<'a>(&self, out: &'a mut [u8; 14]) -> &'a [u8; 14] {
        let hex = b"0123456789abcdef";
        let mut oi = 0;
        for o in 0..6 {
            let b = self.octets[o];
            out[oi] = hex[(b >> 4) as usize];
            out[oi + 1] = hex[(b & 0x0F) as usize];
            oi += 2;
            if o == 1 || o == 3 {
                out[oi] = b'.';
                oi += 1;
            }
        }
        out
    }
}

fn hex_val(b: u8) -> Result<u8, Error> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(Error::InvalidFormat),
    }
}

impl core::fmt::Debug for Mac {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut buf = [0u8; 17];
        let s = self.format_sep(b':', &mut buf);
        f.write_str(core::str::from_utf8(s).unwrap())
    }
}

impl core::fmt::Display for Mac {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut buf = [0u8; 17];
        let s = self.format_sep(b':', &mut buf);
        f.write_str(core::str::from_utf8(s).unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn parse_colon_hyphen() {
        let a = Mac::parse(b"01:23:45:67:89:ab").unwrap();
        let b = Mac::parse(b"01-23-45-67-89-ab").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.octets(), [0x01, 0x23, 0x45, 0x67, 0x89, 0xAB]);
        let mut buf = [0u8; 17];
        assert_eq!(a.format_sep(b':', &mut buf), b"01:23:45:67:89:ab");
        assert_eq!(b.format_sep(b'-', &mut buf), b"01-23-45-67-89-ab");
    }

    #[test]
    fn parse_dot_forms() {
        let two = Mac::parse(b"01.23.45.67.89.ab").unwrap();
        let four = Mac::parse(b"0123.4567.89ab").unwrap();
        assert_eq!(two, four);
        assert_eq!(two.octets(), [0x01, 0x23, 0x45, 0x67, 0x89, 0xAB]);
        let mut buf = [0u8; 14];
        assert_eq!(two.format_dot(&mut buf), b"0123.4567.89ab");
    }

    #[test]
    fn roundtrip_all_forms() {
        let mac = Mac::from_octets([0xDE, 0xAD, 0xBE, 0xEF, 0x00, 0x01]);
        {
            let mut buf = [0u8; 17];
            let s = mac.format_sep(b':', &mut buf);
            assert_eq!(Mac::parse(s).unwrap(), mac);
        }
        {
            let mut buf = [0u8; 14];
            let s = mac.format_dot(&mut buf);
            assert_eq!(Mac::parse(s).unwrap(), mac);
        }
        assert_eq!(Mac::broadcast().octets(), [0xFF; 6]);
    }

    #[test]
    fn errors() {
        assert_eq!(Mac::parse(b"zz"), Err(Error::InvalidFormat));
        assert_eq!(Mac::parse(b"01:23:45:67:89"), Err(Error::InvalidFormat));
        assert_eq!(Mac::parse(b"01:23:45:67:89:az"), Err(Error::InvalidFormat));
    }

    proptest::proptest! {
        #[test]
        fn colon_roundtrip(octets in proptest::collection::vec(proptest::prelude::any::<u8>(), 6)) {
            let mut arr = [0u8; 6];
            arr.copy_from_slice(&octets);
            let mac = Mac::from_octets(arr);
            let mut buf = [0u8; 17];
            let s = mac.format_sep(b':', &mut buf);
            prop_assert_eq!(Mac::parse(s).unwrap(), mac);
        }
    }
}
