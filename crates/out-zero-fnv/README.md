# out-zero-fnv

FNV-1a hashing (32-bit and 64-bit), plus a `core::hash::Hasher` implementation
so FNV-1a can back `no_std` hash maps. Verified against the published FNV
reference vectors. `#![no_std]`, no heap allocation, no external dependencies.
Part of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `fnv1a_32(data: &[u8]) -> u32`
- `fnv1a_64(data: &[u8]) -> u64`
- `FnvHasher` implementing `core::hash::Hasher` (64-bit).
- `FnvBuildHasher` (a `BuildHasherDefault<FnvHasher>`) for use as a hash-map
  hasher builder.

## Example

```rust
use core::hash::Hasher;
use out_zero_fnv::{fnv1a_64, FnvHasher};

assert_eq!(fnv1a_64(b"a"), 0xAF63_DC4C_8601_EC8C);

let mut h = FnvHasher::new();
h.write(b"a");
assert_eq!(h.finish(), fnv1a_64(b"a"));
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
