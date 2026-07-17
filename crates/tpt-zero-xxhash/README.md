# tpt-zero-xxhash

Pure-Rust implementation of the xxHash non-cryptographic hash family — `xxh32`
(32-bit) and `xxh64` (64-bit), each taking a seed. `#![no_std]`, no heap
allocation, no external dependencies. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `xxh32(data: &[u8], seed: u32) -> u32`
- `xxh64(data: &[u8], seed: u64) -> u64`

Both are single-shot (one-pass) hashes verified against the published xxHash
reference vectors.

## Example

```rust
use tpt_zero_xxhash::{xxh32, xxh64};

assert_eq!(xxh32(b"", 0), 0x02cc_5d05);
assert_eq!(xxh64(b"", 0), 0xef46_db37_51d8_e999);

let _h = xxh64(b"hello world", 0);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
