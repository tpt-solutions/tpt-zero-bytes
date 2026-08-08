# tpt-zero-cidr

Pure-`core` IPv4/IPv6 CIDR and subnet arithmetic: parse `a.b.c.d/prefix`
and `ipv6/prefix`, then compute `network()`, `broadcast()` (v4),
`netmask()`, `contains(addr)`, with prefix-length validation (0–32 /
0–128). `#![no_std]`, no `std::net`, no heap, no external dependencies.

The mature incumbents (`ipnet`, `cidr`, `cidr-utils`, `ipnetwork`) all build
on `std::net::IpAddr` — none is usable in a bare-metal `no_std` target. This
crate's arithmetic is pure `core` and allocation-free: it defines its own
minimal address newtypes (`Ipv4` / `Ipv6`) rather than depending on
`out-zero-ip`, per the workspace's no-cross-crate-deps rule. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

[![crates.io](https://img.shields.io/crates/v/tpt-zero-cidr.svg)](https://crates.io/crates/tpt-zero-cidr)
[![docs.rs](https://docs.rs/tpt-zero-cidr/badge.svg)](https://docs.rs/tpt-zero-cidr)
[![CI](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml/badge.svg)](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/tpt-zero-cidr.svg)](LICENSE-MIT)

## API

- `Ipv4Cidr::parse(b"192.0.2.0/24")`, `.network()`, `.broadcast()`,
  `.netmask()`, `.contains(addr)`, `.prefix()`, `.address()`
- `Ipv6Cidr::parse(b"2001:db8::/32")`, `.network()`, `.contains(addr)`,
  `.prefix()`, `.address()`

## Example

```rust
use tpt_zero_cidr::{Ipv4, Ipv4Cidr};

let cidr = Ipv4Cidr::parse(b"192.0.2.0/24").unwrap();
assert_eq!(cidr.network(), Ipv4::new(192, 0, 2, 0));
assert_eq!(cidr.broadcast(), Ipv4::new(192, 0, 2, 255));
assert!(cidr.contains(Ipv4::new(192, 0, 2, 130)));
assert!(!cidr.contains(Ipv4::new(192, 0, 3, 1)));
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
