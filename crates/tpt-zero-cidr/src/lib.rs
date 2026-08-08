#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Pure-`core` IPv4/IPv6 CIDR and subnet arithmetic. No `std::net`, no
//! heap, no external dependencies.
//!
//! Defines minimal address newtypes rather than depending on `out-zero-ip`,
//! per the workspace's no-cross-crate-deps rule. Reference vectors come from
//! RFC 5737 (IPv4 documentation ranges) and RFC 3849 (IPv6 documentation
//! range).

/// A 32-bit IPv4 address stored in network (big-endian) order.
#[derive(Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord)]
pub struct Ipv4 {
    octets: [u8; 4],
}

/// A 128-bit IPv6 address stored in network (big-endian) order.
#[derive(Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord, Debug)]
pub struct Ipv6 {
    bytes: [u8; 16],
}

/// Errors returned by parsing and construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The input was not a valid textual CIDR or address.
    InvalidFormat,
    /// The prefix length was out of range (0..=32 for v4, 0..=128 for v6).
    InvalidPrefix,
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
    /// Construct from a raw 16-byte array in network order.
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Ipv6 { bytes }
    }

    /// Return the address as 16 bytes in network order.
    pub const fn to_bytes(&self) -> [u8; 16] {
        self.bytes
    }
}

/// An IPv4 CIDR block `a.b.c.d/prefix`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ipv4Cidr {
    addr: Ipv4,
    prefix: u8,
}

/// An IPv6 CIDR block `ipv6/prefix`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ipv6Cidr {
    addr: Ipv6,
    prefix: u8,
}

impl Ipv4Cidr {
    /// Construct from an address and prefix length (0..=32).
    pub const fn new(addr: Ipv4, prefix: u8) -> Result<Self, Error> {
        if prefix > 32 {
            return Err(Error::InvalidPrefix);
        }
        Ok(Ipv4Cidr { addr, prefix })
    }

    /// Parse a `a.b.c.d/prefix` CIDR string.
    pub fn parse(input: &[u8]) -> Result<Self, Error> {
        let slash = input
            .iter()
            .position(|&b| b == b'/')
            .ok_or(Error::InvalidFormat)?;
        let (addr_part, prefix_part) = input.split_at(slash);
        let prefix = parse_prefix(&prefix_part[1..])?;
        if prefix > 32 {
            return Err(Error::InvalidPrefix);
        }
        let addr = parse_ipv4(addr_part)?;
        Ok(Ipv4Cidr { addr, prefix })
    }

    /// The base network address (host bits cleared).
    pub fn network(&self) -> Ipv4 {
        let mask = self.netmask_u32();
        Ipv4::from_u32(self.addr.to_u32() & mask)
    }

    /// The broadcast address (host bits set); equals [`network`] when
    /// `prefix == 32`.
    pub fn broadcast(&self) -> Ipv4 {
        let mask = self.netmask_u32();
        Ipv4::from_u32(self.addr.to_u32() | !mask)
    }

    /// The netmask as a `u32` in network order.
    pub fn netmask_u32(&self) -> u32 {
        if self.prefix == 0 {
            0
        } else {
            0xFFFF_FFFFu32 << (32 - self.prefix)
        }
    }

    /// The netmask as an `Ipv4`.
    pub fn netmask(&self) -> Ipv4 {
        Ipv4::from_u32(self.netmask_u32())
    }

    /// The prefix length.
    pub const fn prefix(&self) -> u8 {
        self.prefix
    }

    /// The address as originally supplied.
    pub const fn address(&self) -> Ipv4 {
        self.addr
    }

    /// Whether `addr` falls within this block.
    ///
    /// ```
    /// use tpt_zero_cidr::{Ipv4, Ipv4Cidr};
    ///
    /// let cidr = Ipv4Cidr::parse(b"192.0.2.0/24").unwrap();
    /// assert_eq!(cidr.network(), Ipv4::new(192, 0, 2, 0));
    /// assert!(cidr.contains(Ipv4::new(192, 0, 2, 130)));
    /// assert!(!cidr.contains(Ipv4::new(192, 0, 3, 1)));
    /// ```
    pub fn contains(&self, addr: Ipv4) -> bool {
        let mask = self.netmask_u32();
        (self.addr.to_u32() & mask) == (addr.to_u32() & mask)
    }
}

impl Ipv6Cidr {
    /// Construct from an address and prefix length (0..=128).
    pub const fn new(addr: Ipv6, prefix: u8) -> Result<Self, Error> {
        if prefix > 128 {
            return Err(Error::InvalidPrefix);
        }
        Ok(Ipv6Cidr { addr, prefix })
    }

    /// Parse an `ipv6/prefix` CIDR string.
    pub fn parse(input: &[u8]) -> Result<Self, Error> {
        let slash = input
            .iter()
            .position(|&b| b == b'/')
            .ok_or(Error::InvalidFormat)?;
        let (addr_part, prefix_part) = input.split_at(slash);
        let prefix = parse_prefix(&prefix_part[1..])?;
        if prefix > 128 {
            return Err(Error::InvalidPrefix);
        }
        let addr = parse_ipv6(addr_part)?;
        Ok(Ipv6Cidr { addr, prefix })
    }

    /// The base network address (host bits cleared).
    pub fn network(&self) -> Ipv6 {
        let mut bytes = self.addr.to_bytes();
        let mut bits = self.prefix;
        let mut i = 0;
        while bits >= 8 {
            i += 1;
            bits -= 8;
        }
        if i < 16 && bits > 0 {
            let mask: u8 = 0xFF << (8 - bits);
            bytes[i] &= mask;
            i += 1;
        }
        while i < 16 {
            bytes[i] = 0;
            i += 1;
        }
        Ipv6::from_bytes(bytes)
    }

    /// The prefix length.
    pub const fn prefix(&self) -> u8 {
        self.prefix
    }

    /// The address as originally supplied.
    pub const fn address(&self) -> Ipv6 {
        self.addr
    }

    /// Whether `addr` falls within this block.
    pub fn contains(&self, addr: Ipv6) -> bool {
        let network = self.network().to_bytes();
        let target = addr.to_bytes();
        let mut bits = self.prefix;
        let mut i = 0;
        while bits >= 8 {
            if network[i] != target[i] {
                return false;
            }
            i += 1;
            bits -= 8;
        }
        if bits > 0 {
            let mask: u8 = 0xFF << (8 - bits);
            if network[i] & mask != target[i] & mask {
                return false;
            }
        }
        true
    }
}

fn parse_prefix(s: &[u8]) -> Result<u8, Error> {
    if s.is_empty() {
        return Err(Error::InvalidFormat);
    }
    let mut v: u32 = 0;
    for &b in s {
        if !b.is_ascii_digit() {
            return Err(Error::InvalidFormat);
        }
        v = v * 10 + (b - b'0') as u32;
        if v > 255 {
            return Err(Error::InvalidPrefix);
        }
    }
    Ok(v as u8)
}

fn parse_ipv4(input: &[u8]) -> Result<Ipv4, Error> {
    let mut octets = [0u8; 4];
    let mut part: u32 = 0;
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

fn parse_ipv6(input: &[u8]) -> Result<Ipv6, Error> {
    let mut head = [0u16; 8];
    let mut head_len = 0usize;
    let mut tail = [0u16; 8];
    let mut tail_len = 0usize;
    let mut seen_double = false;
    let mut in_tail = false;
    let mut current = 0u16;
    let mut has_digit = false;
    let mut nibbles = 0u32;
    let len = input.len();
    if len == 0 {
        return Err(Error::InvalidFormat);
    }
    let mut i = 0usize;
    if len >= 2 && input[0] == b':' && input[1] == b':' {
        seen_double = true;
        in_tail = true;
        i = 2;
    } else if input[0] == b':' {
        return Err(Error::InvalidFormat);
    }
    while i < len {
        let b = input[i];
        if b == b':' {
            if !has_digit {
                if seen_double {
                    return Err(Error::InvalidFormat);
                }
                seen_double = true;
                in_tail = true;
                i += 1;
                continue;
            }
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
    if !has_digit {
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
    let mut bytes = [0u8; 16];
    if seen_double {
        if head_len + tail_len > 7 {
            return Err(Error::InvalidFormat);
        }
        for k in 0..head_len {
            let b = head[k].to_be_bytes();
            bytes[k * 2] = b[0];
            bytes[k * 2 + 1] = b[1];
        }
        for (k, item) in tail.iter().enumerate().take(tail_len) {
            let b = item.to_be_bytes();
            let idx = 8 - tail_len + k;
            bytes[idx * 2] = b[0];
            bytes[idx * 2 + 1] = b[1];
        }
    } else {
        if head_len != 8 {
            return Err(Error::InvalidFormat);
        }
        for k in 0..8 {
            let b = head[k].to_be_bytes();
            bytes[k * 2] = b[0];
            bytes[k * 2 + 1] = b[1];
        }
    }
    Ok(Ipv6 { bytes })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc5737_doc_range_v4() {
        let cidr = Ipv4Cidr::parse(b"192.0.2.0/24").unwrap();
        assert_eq!(cidr.prefix(), 24);
        assert_eq!(cidr.network().octets(), [192, 0, 2, 0]);
        assert_eq!(cidr.broadcast().octets(), [192, 0, 2, 255]);
        assert_eq!(cidr.netmask().octets(), [255, 255, 255, 0]);
        assert!(cidr.contains(Ipv4::new(192, 0, 2, 130)));
        assert!(!cidr.contains(Ipv4::new(192, 0, 3, 1)));
    }

    #[test]
    fn v4_prefix_variants() {
        let cidr = Ipv4Cidr::parse(b"10.0.0.0/8").unwrap();
        assert_eq!(cidr.network().octets(), [10, 0, 0, 0]);
        assert_eq!(cidr.broadcast().octets(), [10, 255, 255, 255]);
        assert!(cidr.contains(Ipv4::new(10, 1, 2, 3)));
        assert!(!cidr.contains(Ipv4::new(11, 0, 0, 0)));

        let host = Ipv4Cidr::parse(b"192.168.1.5/32").unwrap();
        assert_eq!(host.network().octets(), [192, 168, 1, 5]);
        assert_eq!(host.broadcast().octets(), [192, 168, 1, 5]);
        assert!(host.contains(Ipv4::new(192, 168, 1, 5)));
        assert!(!host.contains(Ipv4::new(192, 168, 1, 6)));

        let all = Ipv4Cidr::parse(b"0.0.0.0/0").unwrap();
        assert_eq!(all.netmask().octets(), [0, 0, 0, 0]);
        assert!(all.contains(Ipv4::new(255, 255, 255, 255)));
    }

    #[test]
    fn v4_errors() {
        assert_eq!(Ipv4Cidr::parse(b"10.0.0.0"), Err(Error::InvalidFormat));
        assert_eq!(Ipv4Cidr::parse(b"10.0.0.0/33"), Err(Error::InvalidPrefix));
        assert_eq!(Ipv4Cidr::parse(b"256.0.0.0/24"), Err(Error::InvalidFormat));
        assert_eq!(
            Ipv4Cidr::new(Ipv4::new(0, 0, 0, 0), 33),
            Err(Error::InvalidPrefix)
        );
    }

    #[test]
    fn rfc3849_doc_range_v6() {
        let cidr = Ipv6Cidr::parse(b"2001:db8::/32").unwrap();
        assert_eq!(cidr.prefix(), 32);
        let net = cidr.network();
        let net_bytes = net.to_bytes();
        assert_eq!(&net_bytes[..2], &[0x20, 0x01]);
        assert!(cidr.contains(Ipv6::from_bytes([
            0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x42
        ])));
        assert!(!cidr.contains(Ipv6::from_bytes([
            0x20, 0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
        ])));
    }

    #[test]
    fn v6_prefix_and_contains() {
        let cidr = Ipv6Cidr::parse(b"2001:db8:abcd::/48").unwrap();
        let net = cidr.network().to_bytes();
        assert_eq!(net[2], 0x0d);
        assert_eq!(net[3], 0xb8);
        assert!(cidr.contains(Ipv6::from_bytes([
            0x20, 0x01, 0x0d, 0xb8, 0xab, 0xcd, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1
        ])));
        assert!(!cidr.contains(Ipv6::from_bytes([
            0x20, 0x01, 0x0d, 0xb9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1
        ])));

        let all = Ipv6Cidr::parse(b"::/0").unwrap();
        assert!(all.contains(Ipv6::from_bytes([0xff; 16])));

        let host = Ipv6Cidr::parse(b"fe80::1/128").unwrap();
        assert!(host.contains(Ipv6::from_bytes([
            0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1
        ])));
        assert!(!host.contains(Ipv6::from_bytes([
            0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2
        ])));
    }

    #[test]
    fn v6_errors() {
        assert_eq!(Ipv6Cidr::parse(b"2001:db8::"), Err(Error::InvalidFormat));
        assert_eq!(
            Ipv6Cidr::parse(b"2001:db8::/129"),
            Err(Error::InvalidPrefix)
        );
        assert_eq!(
            Ipv6Cidr::new(Ipv6::from_bytes([0; 16]), 129),
            Err(Error::InvalidPrefix)
        );
    }
}
