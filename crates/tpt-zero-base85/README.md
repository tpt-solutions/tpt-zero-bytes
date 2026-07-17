# tpt-zero-base85

Z85 (ZeroMQ RFC 32) Base85 encoding/decoding into caller-supplied
buffers. `#![no_std]`, no heap allocation, no external dependencies. Part
of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `encode(input: &[u8], output: &mut [u8]) -> Result<&str, Error>`
- `decode(input: &[u8], output: &mut [u8]) -> Result<&[u8], Error>`
- `encoded_len(input_len: usize) -> usize`, `decoded_len(input_len: usize)
  -> usize` for sizing caller-owned buffers.

Z85 encodes groups of 4 input bytes into 5 output characters, so `encode`
requires an input length that is a multiple of 4.

## Example

```rust
use tpt_zero_base85::{decode, encode, encoded_len};

let input = [0x86u8, 0x4F, 0xD2, 0x6F, 0xB5, 0x59, 0xF7, 0x5B];
let mut buf = [0u8; 10];
let encoded = encode(&input, &mut buf).unwrap();
assert_eq!(encoded, "HelloWorld");

let mut out = [0u8; 8];
let decoded = decode(encoded.as_bytes(), &mut out).unwrap();
assert_eq!(decoded, &input[..]);
```

## Differentiator

`base85`, `ascii85`, and `base85-simd` all expose `String`/`Vec`-returning
APIs (std/alloc) with no `no_std` or no-alloc mode. This crate does the
opposite: it writes into buffers you own, so it runs bare-metal and on
WASM with zero allocation.

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
