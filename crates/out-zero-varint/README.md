# out-zero-varint

LEB128 variable-length integer encoding: unsigned (`u64`) and zigzag-signed
(`i64`), encoding into caller-supplied buffers and decoding from byte slices.
`#![no_std]`, no heap allocation, no external dependencies. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `encode_u64(value: u64, output: &mut [u8]) -> Result<&mut [u8], Error>`
- `encode_i64(value: i64, output: &mut [u8]) -> Result<&mut [u8], Error>`
- `decode_u64(input: &[u8]) -> Result<(u64, usize), Error>`
- `decode_i64(input: &[u8]) -> Result<(i64, usize), Error>`
- `encoded_len_u64(value: u64) -> usize`, `encoded_len_i64(value: i64) -> usize`
  for sizing caller-owned buffers.

Decoders return the value together with the number of bytes consumed.

## Example

```rust
use out_zero_varint::{decode_u64, encode_u64};

let mut buf = [0u8; 10];
let written = encode_u64(300, &mut buf).unwrap();
assert_eq!(written, &[0xAC, 0x02]);

let (value, consumed) = decode_u64(written).unwrap();
assert_eq!(value, 300);
assert_eq!(consumed, 2);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
