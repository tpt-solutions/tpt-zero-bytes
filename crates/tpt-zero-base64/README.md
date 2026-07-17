# tpt-zero-base64

Standard and URL-safe Base64 (RFC 4648) encoding/decoding into
caller-supplied buffers. `#![no_std]`, no heap allocation, no external
dependencies. Part of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `encode(input: &[u8], alphabet: Alphabet, output: &mut [u8]) -> Result<&str, Error>`
- `decode(input: &[u8], alphabet: Alphabet, output: &mut [u8]) -> Result<&[u8], Error>`
- `encoded_len(input_len: usize) -> usize`, `decoded_len(input_len: usize) -> usize`
  for sizing caller-owned buffers.
- `Alphabet::Standard` (`+`, `/`) and `Alphabet::UrlSafe` (`-`, `_`), both
  `=`-padded per RFC 4648.

## Example

```rust
use tpt_zero_base64::{decode, encode, encoded_len, Alphabet};

let mut buf = [0u8; 8];
let encoded = encode(b"foo", Alphabet::Standard, &mut buf).unwrap();
assert_eq!(encoded, "Zm9v");

let mut out = [0u8; 3];
let decoded = decode(encoded.as_bytes(), Alphabet::Standard, &mut out).unwrap();
assert_eq!(decoded, b"foo");
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
