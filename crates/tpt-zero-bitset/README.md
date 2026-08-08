# tpt-zero-bitset

[![crates.io](https://img.shields.io/crates/v/tpt-zero-bitset.svg)](https://crates.io/crates/tpt-zero-bitset)
[![docs.rs](https://docs.rs/tpt-zero-bitset/badge.svg)](https://docs.rs/tpt-zero-bitset)
[![CI](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml/badge.svg)](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/tpt-zero-bitset.svg)](LICENSE-MIT)

A **stack-only, const-generic** fixed-size bit array `BitSet<N>` — `N` bits of
storage held entirely in a compile-time-sized array, with **no heap
allocation and no external dependencies**. Ideal for embedded state tracking,
flag sets, and allocator-free WASM.

**Why this over `bitvec` / `fixedbitset` / `bit-set`?** `bitvec` is powerful
but large and leans on `alloc`; `fixedbitset` and `bit-set` are heap-backed
(`Vec`) and need `std`/`alloc`. If you want a single-purpose, **zero-alloc,
compile-time-sized** bitset that drops onto bare metal unchanged and pulls in
no other crates, this is it. If you need a bit-*packed* (smaller) set or
runtime-resizable bit vectors, prefer `bitvec` / `fixedbitset`. Note:
`BitSet<N>` stores one `u32` per bit (`N * 4` bytes) to stay `const`-generic on
stable Rust without the `generic_const_exprs` nightly feature.

`#![no_std]`, `#![forbid(unsafe_code)]`. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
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
