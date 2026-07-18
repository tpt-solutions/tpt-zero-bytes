# out-zero-ip

IPv4 and IPv6 address parsing, formatting, and manipulation implemented purely
on `core` — no `std::net`. `#![no_std]`, no heap allocation, no external
dependencies. Part of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `Ipv4`: `new(a, b, c, d)`, `from_u32`, `to_u32`, `octets`, `localhost`,
  `parse(&[u8]) -> Result<Ipv4, Error>`, `format(&mut [u8; 15]) -> &[u8]`,
  plus `Display`/`Debug`.
- `Ipv6`: `new([u16; 8])`, `from_bytes([u8; 16])`, `to_bytes`, `localhost`,
  `parse(&[u8]) -> Result<Ipv6, Error>`, `format(&mut [u8; 39]) -> &[u8]`,
  plus `Display`/`Debug` (with `::` zero-run compression).

## Example

```rust
use out_zero_ip::{Ipv4, Ipv6};

let v4 = Ipv4::parse(b"192.168.1.1").unwrap();
assert_eq!(v4.octets(), [192, 168, 1, 1]);
let mut buf = [0u8; 15];
assert_eq!(v4.format(&mut buf), b"192.168.1.1");

let v6 = Ipv6::parse(b"2001:db8::1").unwrap();
let mut buf6 = [0u8; 39];
assert_eq!(v6.format(&mut buf6), b"2001:db8::1");
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
