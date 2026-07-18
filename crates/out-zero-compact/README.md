# out-zero-compact

Compact integer encoding for network payloads: a single unsigned integer is
serialized using a small variable-length scheme, into caller-supplied buffers.
`#![no_std]`, no heap allocation, no external dependencies. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `encode(value: u64, output: &mut [u8]) -> Result<&mut [u8], Error>`
- `decode(input: &[u8]) -> Result<(u64, usize), Error>` — returns the value and
  the number of bytes consumed.
- `encoded_len(value: u64) -> usize` for sizing caller-owned buffers.

## Example

```rust
use out_zero_compact::{decode, encode, encoded_len};

let mut buf = [0u8; encoded_len(1000)];
let written = encode(1000, &mut buf).unwrap();

let (value, consumed) = decode(written).unwrap();
assert_eq!(value, 1000);
assert_eq!(consumed, written.len());
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
