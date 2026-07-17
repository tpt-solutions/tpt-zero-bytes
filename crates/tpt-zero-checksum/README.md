# tpt-zero-checksum

Adler-32 and Fletcher-16/32 checksums, verified against reference vectors.
`#![no_std]`, no heap allocation, no external dependencies. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `adler32(data: &[u8]) -> u32`
- `fletcher16(data: &[u8]) -> u16`
- `fletcher32(data: &[u8]) -> u32`

## Example

```rust
use tpt_zero_checksum::{adler32, fletcher16};

assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
assert_eq!(fletcher16(b"abcde"), 0xC8F0);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
