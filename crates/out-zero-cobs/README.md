# out-zero-cobs

Consistent Overhead Byte Stuffing (COBS) encode/decode into caller-supplied
buffers, for framing packets on byte-oriented links (e.g. embedded serial).
`#![no_std]`, no heap allocation, no external dependencies. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `encode(input: &[u8], output: &mut [u8]) -> Result<&[u8], Error>`
- `decode(input: &[u8], output: &mut [u8]) -> Result<&[u8], Error>`
- `encoded_len(input_len: usize) -> usize`,
  `decoded_len(encoded_len: usize) -> usize` for sizing caller-owned buffers.

The encoded output contains no zero bytes, so a `0x00` delimiter can be
appended to mark frame boundaries.

## Example

```rust
use out_zero_cobs::{decode, encode, encoded_len};

let data = [0x11, 0x00, 0x00, 0x22];
let mut buf = [0u8; 8];
let encoded = encode(&data, &mut buf).unwrap();

let mut out = [0u8; 4];
let decoded = decode(encoded, &mut out).unwrap();
assert_eq!(decoded, &data);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
