# tpt-zero-murmur

MurmurHash3 (x86_32 and x86_128) non-cryptographic hashing, verified against
reference vectors. `#![no_std]`, no heap allocation, no external dependencies.
Part of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `murmur3_x86_32(data: &[u8], seed: u32) -> u32`
- `murmur3_x86_128(data: &[u8], seed: u32) -> [u32; 4]` — the four 32-bit lanes
  matching the reference C `uint32_t hash[4]` output.

## Example

```rust
use tpt_zero_murmur::murmur3_x86_32;

assert_eq!(murmur3_x86_32(b"", 0), 0);
assert_eq!(murmur3_x86_32(b"abc", 0), 0xB3DD_93FA);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
