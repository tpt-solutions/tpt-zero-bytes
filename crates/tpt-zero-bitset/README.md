# tpt-zero-bitset

Fixed-size bit array `BitSet<N>` backed entirely by stack-allocated,
const-sized storage. `#![no_std]`, no heap allocation, no external
dependencies. Part of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `BitSet::<N>::new()` — a cleared bit array holding `N` bits.
- `set(bit)`, `clear(bit)`, `toggle(bit)`, `test(bit) -> bool`.
- `count() -> usize`, `is_empty() -> bool`, `reset()`.
- `iter_set() -> impl Iterator<Item = usize>` over the indices of set bits.

## Example

```rust
use tpt_zero_bitset::BitSet;

let mut bits = BitSet::<128>::new();
bits.set(3);
bits.set(64);
assert!(bits.test(3));
assert_eq!(bits.count(), 2);

let mut it = bits.iter_set();
assert_eq!(it.next(), Some(3));
assert_eq!(it.next(), Some(64));
assert_eq!(it.next(), None);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
