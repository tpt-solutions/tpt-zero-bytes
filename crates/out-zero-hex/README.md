# out-zero-hex

Zero-allocation hexadecimal encoding/decoding into caller-supplied buffers,
with upper- and lower-case output. `#![no_std]`, no heap allocation, no
external dependencies. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `encode(input: &[u8], case: Case, output: &mut [u8]) -> Result<&str, Error>`
- `decode(input: &[u8], output: &mut [u8]) -> Result<&[u8], Error>`
- `encoded_len(input_len: usize) -> usize`, `decoded_len(input_len: usize) -> usize`
  for sizing caller-owned buffers.
- `Case::Lower` and `Case::Upper` select the output alphabet; decoding accepts
  either case.

## Example

```rust
use out_zero_hex::{decode, encode, Case};

let mut buf = [0u8; 6];
let s = encode(b"abc", Case::Lower, &mut buf).unwrap();
assert_eq!(s, "616263");

let mut out = [0u8; 3];
let bytes = decode(s.as_bytes(), &mut out).unwrap();
assert_eq!(bytes, b"abc");
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
