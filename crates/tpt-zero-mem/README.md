# tpt-zero-mem

[![crates.io](https://img.shields.io/crates/v/tpt-zero-mem.svg)](https://crates.io/crates/tpt-zero-mem)
[![docs.rs](https://docs.rs/tpt-zero-mem/badge.svg)](https://docs.rs/tpt-zero-mem)
[![CI](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml/badge.svg)](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/tpt-zero-mem.svg)](LICENSE-MIT)

Minimal, safe `no_std` memory utilities — including **secure (non-elidable)
zeroing** for wiping sensitive data — with **no heap allocation and no
external dependencies**. This is the only crate in the workspace that contains
a single, documented `unsafe` block: a volatile write plus a compiler fence
that guarantees `zero` is not optimized away.

**Why this over `zeroize`?** `zeroize` is the well-established choice and does
far more (traits, derives, drop-guards) — but it pulls in a proc-macro derive
crate and a broader API surface. If all you need is a tiny, dependency-free
"volatile-zero this buffer" primitive for an allocator-free target, this crate
is deliberately smaller. For rich `Zeroize`/`ZeroizeOnDrop` ergonomics, prefer
`zeroize`.

`#![no_std]`. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `set(buf: &mut [u8], byte: u8)` — fill a buffer with a byte value.
- `copy(src: &[u8], dst: &mut [u8]) -> usize` — copy up to `min(src, dst)` bytes.
- `cmp(a: &[u8], b: &[u8]) -> bool` — byte-slice equality.
- `zero(buf: &mut [u8])` — securely zero a buffer (volatile write + fence),
  suitable for wiping sensitive data.

## Example

```rust
use tpt_zero_mem::{copy, set, zero};

let mut secret = [1u8, 2, 3, 4];
set(&mut secret, 0xFF);
assert_eq!(secret, [0xFF; 4]);

let mut dst = [0u8; 4];
assert_eq!(copy(&[9, 8, 7, 6], &mut dst), 4);

zero(&mut secret);
assert_eq!(secret, [0u8; 4]);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
