# out-zero-endian

Const-evaluable byte-order (endianness) conversion for `u16`, `u32`, `u64`,
and `u128`. Every function is a `const fn`, so conversions can happen at
compile time. `#![no_std]`, no heap allocation, no external dependencies. Part
of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

For each width there is a module (`u16`, `u32`, `u64`, `u128`) exposing:

- `to_le(x) -> [u8; N]`, `to_be(x) -> [u8; N]`, `to_ne(x) -> [u8; N]`
- `from_le(b) -> uN`, `from_be(b) -> uN`, `from_ne(b) -> uN`

## Example

```rust
use out_zero_endian::u32;

const BYTES: [u8; 4] = u32::to_be(0x0102_0304);
assert_eq!(BYTES, [0x01, 0x02, 0x03, 0x04]);
assert_eq!(u32::from_be(BYTES), 0x0102_0304);
assert_eq!(u32::to_le(0x0102_0304), [0x04, 0x03, 0x02, 0x01]);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
