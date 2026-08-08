# tpt-zero-bloom

[![crates.io](https://img.shields.io/crates/v/tpt-zero-bloom.svg)](https://crates.io/crates/tpt-zero-bloom)
[![docs.rs](https://docs.rs/tpt-zero-bloom/badge.svg)](https://docs.rs/tpt-zero-bloom)
[![CI](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml/badge.svg)](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/tpt-zero-bloom.svg)](LICENSE-MIT)

A **stack-only, const-sized** Bloom filter `Bloom<M, K>` (`M` bits of storage,
`K` hash probes) for probabilistic set membership — with **no heap allocation,
no external dependencies, and self-contained hashing**. The entire filter lives
in a fixed-size array whose dimensions are compile-time const generics, so it
works on bare-metal, in interrupt handlers, and in strict WASM where `alloc`
isn't available.

**Why this over `bloomfilter` / `bloom` / `fastbloom`?** Those are excellent
but require `std` or `alloc` (their storage is a heap `Vec`/bitvec). If you
need a Bloom filter with **zero allocation and a size fixed at compile time**,
that gap is exactly what this crate fills. If you're on `std`/`alloc` and want
runtime-sized filters or advanced tuning, prefer those crates instead.

`#![no_std]`, `#![forbid(unsafe_code)]`. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `Bloom::<M, K>::new()` — an empty filter with `M` bits and `K` probes.
- `insert(item: &[u8])` — add an element.
- `contains(item: &[u8]) -> bool` — test membership (no false negatives;
  false positives possible, as with any Bloom filter).
- `clear()` — reset all bits.

## Example

```rust
use tpt_zero_bloom::Bloom;

let mut filter = Bloom::<1024, 4>::new();
filter.insert(b"apple");
filter.insert(b"banana");

assert!(filter.contains(b"apple"));
assert!(!filter.contains(b"cherry")); // may be a false positive in general
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
