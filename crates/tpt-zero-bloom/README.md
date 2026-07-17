# tpt-zero-bloom

Fixed-size Bloom filter `Bloom<M, K>` for probabilistic set membership, with
`M` bits of storage and `K` hash probes. Hashing is fully self-contained (no
dependency on `tpt-zero-fnv`/`tpt-zero-murmur`), and all storage is
stack-allocated and const-sized. `#![no_std]`, no heap allocation, no external
dependencies. Part of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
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
