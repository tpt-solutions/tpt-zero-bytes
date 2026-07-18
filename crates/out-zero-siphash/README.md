# out-zero-siphash

SipHash-2-4 and SipHash-1-3 keyed hashing, verified against the reference test
suite. Useful as a HashDoS-resistant hasher. `#![no_std]`, no heap allocation,
no external dependencies. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `siphash24(key: &[u8; 16], data: &[u8]) -> u64`
- `siphash13(key: &[u8; 16], data: &[u8]) -> u64`
- `SipHash::new(key, c, d)` with incremental `update(&mut self, &[u8])` and
  `digest(&self) -> u64` for streaming input with arbitrary `c`/`d` rounds.

## Example

```rust
use out_zero_siphash::siphash24;

let key = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
];
assert_eq!(siphash24(&key, b""), 0x726F_DB47_DD0E_0E31);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
