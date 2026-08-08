#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! UUID parsing and formatting for all versions, plus v4 generation from
//! caller-supplied random bytes.
//!
//! This crate has no built-in entropy source: v4 UUIDs are built from bytes
//! the caller provides (e.g. from a TRNG or OS RNG). No heap, no external
//! dependencies.

/// A 128-bit UUID stored as 16 big-endian bytes.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Uuid {
    bytes: [u8; 16],
}

/// Errors returned by [`Uuid::parse`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The input string was not a valid UUID representation.
    InvalidFormat,
}

impl Uuid {
    /// The nil (all-zero) UUID.
    pub const fn nil() -> Self {
        Uuid { bytes: [0; 16] }
    }

    /// Create a UUID from its 16 raw bytes.
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Uuid { bytes }
    }

    /// Return the 16 raw bytes (big-endian / network order).
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.bytes
    }

    /// The UUID version (the high nibble of byte 6), or 0 if not set.
    pub const fn version(&self) -> u8 {
        (self.bytes[6] >> 4) & 0x0F
    }

    /// Build a v4 UUID from 16 random bytes supplied by the caller.
    ///
    /// The variant and version bits are set appropriately.
    pub fn v4_from_random(random: [u8; 16]) -> Self {
        let mut bytes = random;
        bytes[6] = (bytes[6] & 0x0F) | 0x40;
        bytes[8] = (bytes[8] & 0x3F) | 0x80;
        Uuid { bytes }
    }

    /// Parse a UUID from its hyphenated, brace, or URN representation.
    ///
    /// ```
    /// use out_zero_uuid::Uuid;
    ///
    /// let u = Uuid::parse(b"123e4567-e89b-12d3-a456-426614174000").unwrap();
    /// assert_eq!(u.version(), 1);
    /// ```
    pub fn parse(input: &[u8]) -> Result<Self, Error> {
        let mut s = input;
        if s.len() >= 9 && ascii_ieq(&s[..9], b"urn:uuid:") {
            s = &s[9..];
        }
        if s.len() >= 2 && s[0] == b'{' && s[s.len() - 1] == b'}' {
            s = &s[1..s.len() - 1];
        }
        if s.len() != 36 {
            return Err(Error::InvalidFormat);
        }
        let mut out = [0u8; 16];
        let mut oi = 0;
        let mut group = 0;
        let mut grp_len = 0;
        let groups: [usize; 5] = [8, 4, 4, 4, 12];
        let mut si = 0;
        while si < s.len() {
            let b = s[si];
            if b == b'-' {
                if grp_len != groups[group] {
                    return Err(Error::InvalidFormat);
                }
                group += 1;
                grp_len = 0;
                si += 1;
                continue;
            }
            if group >= 5 || grp_len >= groups[group] {
                return Err(Error::InvalidFormat);
            }
            let hi = hex_val(b)?;
            si += 1;
            if si >= s.len() {
                return Err(Error::InvalidFormat);
            }
            let lo = hex_val(s[si])?;
            si += 1;
            out[oi] = (hi << 4) | lo;
            oi += 1;
            grp_len += 2;
        }
        if grp_len != groups[group] || group != 4 {
            return Err(Error::InvalidFormat);
        }
        Ok(Uuid { bytes: out })
    }

    /// Format the UUID as 36 hyphenated ASCII bytes into `out`, returning the
    /// written slice.
    pub fn format_hyphenated<'a>(&self, out: &'a mut [u8; 36]) -> &'a [u8; 36] {
        let hex = b"0123456789abcdef";
        let groups: [usize; 5] = [4, 2, 2, 2, 6];
        let mut oi = 0;
        let mut bi = 0;
        for (g, &group) in groups.iter().enumerate() {
            for _ in 0..group {
                let b = self.bytes[bi];
                out[oi] = hex[(b >> 4) as usize];
                out[oi + 1] = hex[(b & 0x0F) as usize];
                oi += 2;
                bi += 1;
            }
            if g < 4 {
                out[oi] = b'-';
                oi += 1;
            }
        }
        out
    }
}

fn ascii_ieq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        let x = a[i] | 0x20;
        let y = b[i] | 0x20;
        if x != y {
            return false;
        }
        i += 1;
    }
    true
}

fn hex_val(b: u8) -> Result<u8, Error> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(Error::InvalidFormat),
    }
}

impl core::fmt::Debug for Uuid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut buf = [0u8; 36];
        let s = self.format_hyphenated(&mut buf);
        f.write_str(core::str::from_utf8(s).unwrap())
    }
}

impl core::fmt::Display for Uuid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut buf = [0u8; 36];
        let s = self.format_hyphenated(&mut buf);
        f.write_str(core::str::from_utf8(s).unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn parse_ok(s: &str) -> Uuid {
        Uuid::parse(s.as_bytes()).unwrap()
    }

    #[test]
    fn parse_roundtrip_hyphenated() {
        let u = parse_ok("123e4567-e89b-12d3-a456-426614174000");
        assert_eq!(u.version(), 1);
        let mut buf = [0u8; 36];
        let s = u.format_hyphenated(&mut buf);
        assert_eq!(s, b"123e4567-e89b-12d3-a456-426614174000");
    }

    #[test]
    fn parse_braces_and_urn() {
        let a = parse_ok("{123e4567-e89b-12d3-a456-426614174000}");
        let b = parse_ok("urn:uuid:123e4567-e89b-12d3-a456-426614174000");
        let c = parse_ok("123e4567-e89b-12d3-a456-426614174000");
        assert_eq!(a, b);
        assert_eq!(a, c);
    }

    #[test]
    fn v4_sets_version_and_variant() {
        let rnd = [0u8; 16];
        let v4 = Uuid::v4_from_random(rnd);
        assert_eq!(v4.version(), 4);
        assert_eq!(v4.as_bytes()[8] & 0xC0, 0x80);
        let mut buf = [0u8; 36];
        let s = v4.format_hyphenated(&mut buf);
        let parsed = Uuid::parse(s).unwrap();
        assert_eq!(parsed, v4);
    }

    #[test]
    fn errors() {
        assert_eq!(Uuid::parse(b"not-a-uuid"), Err(Error::InvalidFormat));
        assert_eq!(
            Uuid::parse(b"123e4567-e89b-12d3-a456-42661417400"),
            Err(Error::InvalidFormat)
        );
        assert_eq!(
            Uuid::parse(b"123e4567-e89b-12d3-a456-42661417400g"),
            Err(Error::InvalidFormat)
        );
    }

    proptest::proptest! {
        #[test]
        fn hyphenated_roundtrip(bytes in proptest::collection::vec(proptest::prelude::any::<u8>(), 16)) {
            let mut arr = [0u8; 16];
            arr.copy_from_slice(&bytes);
            let u = Uuid::from_bytes(arr);
            let mut buf = [0u8; 36];
            let s = u.format_hyphenated(&mut buf);
            let parsed = Uuid::parse(s).unwrap();
            prop_assert_eq!(parsed, u);
        }
    }
}
