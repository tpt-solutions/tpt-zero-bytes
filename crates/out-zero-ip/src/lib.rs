#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! IPv4 and IPv6 parsing, formatting, and manipulation in pure `core`.
//!
//! No `std::net`, no heap, no external dependencies. IPv6 supports the
//! `::` zero-run compression and standard textual forms.

/// A 32-bit IPv4 address stored in network (big-endian) order.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Ipv4 {
    octets: [u8; 4],
}

/// A 128-bit IPv6 address stored in network (big-endian) order.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Ipv6 {
    segments: [u16; 8],
}

/// Errors returned by address parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The input was not a valid textual address.
    InvalidFormat,
}

impl Ipv4 {
    /// Construct from four octets (big-endian).
    pub const fn new(a: u8, b: u8, c: u8, d: u8) -> Self {
        Ipv4 {
            octets: [a, b, c, d],
        }
    }

    /// Construct from a raw `u32` in network (big-endian) order.
    pub const fn from_u32(addr: u32) -> Self {
        Ipv4 {
            octets: addr.to_be_bytes(),
        }
    }

    /// Return the address as a `u32` in network (big-endian) order.
    pub const fn to_u32(&self) -> u32 {
        u32::from_be_bytes(self.octets)
    }

    /// Return the four octets.
    pub const fn octets(&self) -> [u8; 4] {
        self.octets
    }

    /// The loopback address `127.0.0.1`.
    pub const fn localhost() -> Self {
        Ipv4::new(127, 0, 0, 1)
    }

    /// Parse a dotted-decimal IPv4 address.
    ///
    /// ```
    /// use out_zero_ip::Ipv4;
    ///
    /// let a = Ipv4::parse(b"192.168.0.1").unwrap();
    /// assert_eq!(a.octets(), [192, 168, 0, 1]);
    /// ```
    pub fn parse(input: &[u8]) -> Result<Self, Error> {
        let mut octets = [0u8; 4];
        let mut part = 0u32;
        let mut dots = 0;
        let mut digits = 0;
        let mut i = 0;
        while i < input.len() {
            let b = input[i];
            match b {
                b'0'..=b'9' => {
                    part = part * 10 + (b - b'0') as u32;
                    if part > 255 {
                        return Err(Error::InvalidFormat);
                    }
                    digits += 1;
                }
                b'.' => {
                    if digits == 0 || dots == 3 {
                        return Err(Error::InvalidFormat);
                    }
                    octets[dots] = part as u8;
                    part = 0;
                    dots += 1;
                    digits = 0;
                }
                _ => return Err(Error::InvalidFormat),
            }
            i += 1;
        }
        if dots != 3 || digits == 0 {
            return Err(Error::InvalidFormat);
        }
        octets[3] = part as u8;
        Ok(Ipv4 { octets })
    }

    /// Format the address as dotted-decimal into `out` (15 bytes), returning
    /// the written slice.
    pub fn format<'a>(&self, out: &'a mut [u8; 15]) -> &'a [u8] {
        let mut oi = 0;
        for o in 0..4 {
            let mut n = self.octets[o];
            let mut buf = [0u8; 3];
            let mut len = 0;
            if n == 0 {
                buf[0] = b'0';
                len = 1;
            } else {
                while n > 0 {
                    buf[len] = b'0' + (n % 10);
                    n /= 10;
                    len += 1;
                }
            }
            while len > 0 {
                len -= 1;
                out[oi] = buf[len];
                oi += 1;
            }
            if o < 3 {
                out[oi] = b'.';
                oi += 1;
            }
        }
        &out[..oi]
    }
}

impl Ipv6 {
    /// Construct from eight 16-bit segments (big-endian).
    pub const fn new(s: [u16; 8]) -> Self {
        Ipv6 { segments: s }
    }

    /// Construct from a raw 16-byte array in network order.
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        let mut s = [0u16; 8];
        let mut i = 0;
        while i < 8 {
            s[i] = u16::from_be_bytes([bytes[i * 2], bytes[i * 2 + 1]]);
            i += 1;
        }
        Ipv6 { segments: s }
    }

    /// Return the address as 16 bytes in network order.
    pub const fn to_bytes(&self) -> [u8; 16] {
        let mut bytes = [0u8; 16];
        let mut i = 0;
        while i < 8 {
            let b = self.segments[i].to_be_bytes();
            bytes[i * 2] = b[0];
            bytes[i * 2 + 1] = b[1];
            i += 1;
        }
        bytes
    }

    /// The loopback address `::1`.
    pub const fn localhost() -> Self {
        let mut s = [0u16; 8];
        s[7] = 1;
        Ipv6 { segments: s }
    }

    /// Parse an IPv6 address in standard or `::`-compressed textual form.
    pub fn parse(input: &[u8]) -> Result<Self, Error> {
        // Collect segments before and after an optional `::` separately, then
        // right-align the tail. `head` holds up to 8 segments seen before `::`;
        // `tail` holds those after it.
        let mut head = [0u16; 8];
        let mut head_len = 0usize;
        let mut tail = [0u16; 8];
        let mut tail_len = 0usize;
        let mut seen_double = false;
        let mut in_tail = false;

        let mut current = 0u16;
        let mut has_digit = false;
        let mut nibbles = 0u32;
        let mut i = 0usize;

        let len = input.len();
        if len == 0 {
            return Err(Error::InvalidFormat);
        }

        // Handle a leading `::`.
        if len >= 2 && input[0] == b':' && input[1] == b':' {
            seen_double = true;
            in_tail = true;
            i = 2;
        } else if input[0] == b':' {
            // A single leading colon is invalid.
            return Err(Error::InvalidFormat);
        }

        while i < len {
            let b = input[i];
            if b == b':' {
                if !has_digit {
                    // Two colons in a row => `::`.
                    if seen_double {
                        return Err(Error::InvalidFormat);
                    }
                    seen_double = true;
                    in_tail = true;
                    i += 1;
                    continue;
                }
                // Flush the accumulated segment.
                if in_tail {
                    if tail_len == 8 {
                        return Err(Error::InvalidFormat);
                    }
                    tail[tail_len] = current;
                    tail_len += 1;
                } else {
                    if head_len == 8 {
                        return Err(Error::InvalidFormat);
                    }
                    head[head_len] = current;
                    head_len += 1;
                }
                current = 0;
                has_digit = false;
                nibbles = 0;
                i += 1;
            } else {
                let v = match b {
                    b'0'..=b'9' => (b - b'0') as u16,
                    b'a'..=b'f' => (b - b'a' + 10) as u16,
                    b'A'..=b'F' => (b - b'A' + 10) as u16,
                    _ => return Err(Error::InvalidFormat),
                };
                nibbles += 1;
                if nibbles > 4 {
                    return Err(Error::InvalidFormat);
                }
                current = current * 16 + v;
                has_digit = true;
                i += 1;
            }
        }

        // A trailing single colon (not part of `::`) is invalid.
        if !has_digit {
            // The only legal way to end without a pending digit is a trailing
            // `::` (which set in_tail with no following segment).
            if !(seen_double && input[len - 1] == b':') {
                return Err(Error::InvalidFormat);
            }
        } else if in_tail {
            if tail_len == 8 {
                return Err(Error::InvalidFormat);
            }
            tail[tail_len] = current;
            tail_len += 1;
        } else {
            if head_len == 8 {
                return Err(Error::InvalidFormat);
            }
            head[head_len] = current;
            head_len += 1;
        }

        let mut segments = [0u16; 8];
        if seen_double {
            if head_len + tail_len > 7 {
                // `::` must represent at least one zero segment.
                return Err(Error::InvalidFormat);
            }
            segments[..head_len].copy_from_slice(&head[..head_len]);
            for k in 0..tail_len {
                segments[8 - tail_len + k] = tail[k];
            }
        } else {
            if head_len != 8 {
                return Err(Error::InvalidFormat);
            }
            segments.copy_from_slice(&head);
        }

        Ok(Ipv6 { segments })
    }

    /// Format the address with `::` zero-run compression into `out` (39
    /// bytes), returning the written slice.
    ///
    /// Compression follows RFC 5952: the single longest run of zero segments
    /// is elided with `::` (the first such run on ties); all other segments
    /// are written with single `:` separators, so the result is always
    /// parseable by [`Ipv6::parse`].
    pub fn format<'a>(&self, out: &'a mut [u8; 39]) -> &'a [u8] {
        let hex = b"0123456789abcdef";
        let seg = &self.segments;

        // Find the longest run of zero segments (first on ties), per RFC 5952.
        let mut run = usize::MAX;
        let mut run_len = 0usize;
        let mut i = 0usize;
        while i < 8 {
            if seg[i] == 0 {
                let mut end = i + 1;
                while end < 8 && seg[end] == 0 {
                    end += 1;
                }
                if end - i > run_len {
                    run = i;
                    run_len = end - i;
                }
                i = end;
            } else {
                i += 1;
            }
        }
        if run_len < 2 {
            run_len = 0;
            run = usize::MAX;
        }

        let mut oi = 0usize;
        let mut i = 0usize;
        while i < 8 {
            if run_len > 0 && i == run {
                out[oi] = b':';
                oi += 1;
                out[oi] = b':';
                oi += 1;
                i += run_len;
                continue;
            }
            let val = seg[i];
            let mut buf = [0u8; 4];
            let mut len = 0usize;
            let mut v = val;
            if v == 0 {
                buf[0] = b'0';
                len = 1;
            } else {
                while v > 0 {
                    buf[len] = hex[(v % 16) as usize];
                    v /= 16;
                    len += 1;
                }
            }
            while len > 0 {
                len -= 1;
                out[oi] = buf[len];
                oi += 1;
            }
            if i + 1 < 8 && !(run_len > 0 && i + 1 == run) {
                out[oi] = b':';
                oi += 1;
            }
            i += 1;
        }
        &out[..oi]
    }
}

impl core::fmt::Debug for Ipv4 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut buf = [0u8; 15];
        f.write_str(core::str::from_utf8(self.format(&mut buf)).unwrap())
    }
}

impl core::fmt::Display for Ipv4 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut buf = [0u8; 15];
        f.write_str(core::str::from_utf8(self.format(&mut buf)).unwrap())
    }
}

impl core::fmt::Debug for Ipv6 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut buf = [0u8; 39];
        f.write_str(core::str::from_utf8(self.format(&mut buf)).unwrap())
    }
}

impl core::fmt::Display for Ipv6 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut buf = [0u8; 39];
        f.write_str(core::str::from_utf8(self.format(&mut buf)).unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn ipv4_parse_format() {
        let a = Ipv4::parse(b"192.168.0.1").unwrap();
        assert_eq!(a.octets(), [192, 168, 0, 1]);
        assert_eq!(a.to_u32(), 0xC0A8_0001);
        let mut buf = [0u8; 15];
        assert_eq!(a.format(&mut buf), b"192.168.0.1");
        assert_eq!(Ipv4::from_u32(0xC0A8_0001), a);
    }

    #[test]
    fn ipv4_localhost() {
        assert_eq!(Ipv4::localhost().octets(), [127, 0, 0, 1]);
    }

    #[test]
    fn ipv4_errors() {
        assert_eq!(Ipv4::parse(b"256.0.0.1"), Err(Error::InvalidFormat));
        assert_eq!(Ipv4::parse(b"1.2.3"), Err(Error::InvalidFormat));
        assert_eq!(Ipv4::parse(b"1.2.3.4.5"), Err(Error::InvalidFormat));
    }

    #[test]
    fn ipv6_parse_format_expanded() {
        let a = Ipv6::parse(b"2001:0db8:0000:0000:0000:0000:0000:0001").unwrap();
        let mut buf = [0u8; 39];
        let s = a.format(&mut buf);
        assert_eq!(s, b"2001:db8::1");
    }

    #[test]
    fn ipv6_compressed_roundtrip() {
        let cases: &[&[u8]] = &[
            b"::1",
            b"::",
            b"fe80::1",
            b"2001:db8::ff00:42:8329",
            b"1:2:3:4:5:6:7:8",
        ];
        for &c in cases {
            let p = Ipv6::parse(c).unwrap();
            let mut buf = [0u8; 39];
            let s = p.format(&mut buf);
            let reparsed = Ipv6::parse(s).unwrap();
            assert_eq!(
                reparsed,
                p,
                "case {} -> {}",
                core::str::from_utf8(c).unwrap(),
                core::str::from_utf8(s).unwrap()
            );
        }
    }

    #[test]
    fn ipv6_bytes_roundtrip() {
        let bytes = [0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        let a = Ipv6::from_bytes(bytes);
        assert_eq!(a.to_bytes(), bytes);
    }

    #[test]
    fn ipv6_format_examples() {
        let cases: &[(&[u16; 8], &[u8])] = &[
            (&[0, 0, 0, 0, 0, 0, 0, 1], b"::1"),
            (&[0, 0, 0, 0, 0, 0, 0, 0], b"::"),
            (&[0xfe80, 0, 0, 0, 0, 0, 0, 1], b"fe80::1"),
            (
                &[0x2001, 0x0db8, 0, 0, 0, 0xff00, 0x0042, 0x8329],
                b"2001:db8::ff00:42:8329",
            ),
            (&[1, 2, 3, 4, 5, 6, 7, 8], b"1:2:3:4:5:6:7:8"),
        ];
        for &(segs, expected) in cases {
            let a = Ipv6::new(*segs);
            let mut buf = [0u8; 39];
            assert_eq!(
                a.format(&mut buf),
                expected,
                "expected {}",
                core::str::from_utf8(expected).unwrap()
            );
        }
    }

    #[test]
    fn ipv6_format_longest_run_and_no_double_colon() {
        // Two zero runs: the longest (segments 3..7, length 4) is elided, not
        // the shorter one (segments 0..1, length 2). Exactly one "::" appears
        // and the result round-trips.
        let a = Ipv6::new([0, 0, 1, 0, 0, 0, 0, 1]);
        let mut buf = [0u8; 39];
        let s = a.format(&mut buf);
        let text = core::str::from_utf8(s).unwrap();
        assert_eq!(text, "0:0:1::1");
        assert_eq!(s.iter().filter(|&&b| b == b':').count(), 4);
        assert_eq!(Ipv6::parse(s).unwrap(), a);

        // Leading zero run of length 4 is elided.
        let a = Ipv6::new([0, 0, 0, 0, 1, 0, 0, 1]);
        let s = a.format(&mut buf);
        assert_eq!(core::str::from_utf8(s).unwrap(), "::1:0:0:1");

        let all = Ipv6::from_bytes([0; 16]);
        let s = all.format(&mut buf);
        assert_eq!(core::str::from_utf8(s).unwrap(), "::");
        assert_eq!(Ipv6::parse(s).unwrap(), all);

        let leading = Ipv6::from_bytes([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
        let s = leading.format(&mut buf);
        assert_eq!(core::str::from_utf8(s).unwrap(), "::1");
        assert_eq!(Ipv6::parse(s).unwrap(), leading);
    }

    #[test]
    fn ipv6_errors() {
        let bad: &[&[u8]] = &[
            b"",
            b":1",
            b"1:2:3:4:5:6:7",
            b"1:2:3:4:5:6:7:8:9",
            b"1::2::3",
            b"12345::1",
            b"gggg::1",
            b"1:2:3:4:5:6:7:8:",
        ];
        for &c in bad {
            assert_eq!(
                Ipv6::parse(c),
                Err(Error::InvalidFormat),
                "should reject {}",
                core::str::from_utf8(c).unwrap_or("<non-utf8>")
            );
        }
    }

    proptest::proptest! {
        #[test]
        fn ipv4_equivalent_u32(o in proptest::prelude::any::<u32>()) {
            let a = Ipv4::from_u32(o);
            prop_assert_eq!(a.to_u32(), o);
            let mut buf = [0u8; 15];
            let parsed = Ipv4::parse(a.format(&mut buf)).unwrap();
            prop_assert_eq!(parsed, a);
        }

        #[test]
        fn ipv6_format_parse_roundtrip(bytes in proptest::collection::vec(proptest::prelude::any::<u8>(), 16)) {
            let mut arr = [0u8; 16];
            arr.copy_from_slice(&bytes);
            let a = Ipv6::from_bytes(arr);
            let mut buf = [0u8; 39];
            let s = a.format(&mut buf);
            let parsed = Ipv6::parse(s).unwrap();
            prop_assert_eq!(parsed, a);
        }
    }
}
