# tpt-zero-bytes

[![CI](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml/badge.svg)](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml)
[![docs.rs](https://img.shields.io/badge/docs.rs-tpt--zero--bytes-blue)](https://docs.rs/tpt-zero-bytes)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

**The foundational layer: pure `core`, zero allocation, maximum speed.**

23 independent, `#![no_std]`, zero-heap-allocation, zero-external-dependency
crates for byte-level encoding, integrity checking, hashing, bit manipulation,
and simple identifier/network types — for bare-metal embedded systems,
bootloaders, and strict WASM environments where `alloc` isn't available and
every CPU cycle matters.

Every crate here is independently `cargo add`-able: pulling in CRC32 support
never drags in the hashing crates, the UUID crate, or anything else. No crate
in this workspace depends on another.

## Quick start

Add a published crate to your `no_std` project:

```sh
cargo add tpt-zero-bloom
```

```rust
#![no_std]

use tpt_zero_bloom::Bloom;

let mut filter = Bloom::<1024, 4>::new();
filter.insert(b"apple");
assert!(filter.contains(b"apple"));
```

## At a glance — published crates

| Crate | Differentiator (vs the incumbent) | One-liner |
| --- | --- | --- |
| [`tpt-zero-bloom`](crates/tpt-zero-bloom) | `bloomfilter`/`fastbloom` need `alloc`; this is stack-only & const-sized | Probabilistic set membership with no heap |
| [`tpt-zero-bitset`](crates/tpt-zero-bitset) | `bitvec`/`fixedbitset` are heap-backed; this is `no_std` zero-dep | Fixed-size `BitSet<N>` alternative |
| [`tpt-zero-mem`](crates/tpt-zero-mem) | `zeroize` pulls a proc-macro crate; this is one tiny primitive | Volatile secure zeroing |
| [`tpt-zero-base85`](crates/tpt-zero-base85) | `base85`/`ascii85` are `String`/`Vec`-only; this writes into your buffer | Z85 into caller buffers |
| [`tpt-zero-cidr`](crates/tpt-zero-cidr) | `ipnet`/`cidr` build on `std::net::IpAddr`; this is pure `core` | CIDR arithmetic, no `std` |
| [`tpt-zero-checkdigit`](crates/tpt-zero-checkdigit) | `luhn`/`luhn3` are single-purpose; this bundles the family | Luhn/ISBN/EAN/ISO 7064 |

## Crates

The `tpt-zero-*` prefix marks the crates actually published to crates.io —
each has a real differentiator no mature incumbent covers in `no_std` /
no-alloc form. The `out-zero-*` prefix marks crates that stay
workspace-internal only: they duplicate a mature incumbent (or are largely
covered by `core` itself) and are not published.

### Published (`tpt-zero-*`)

| Crate | Purpose |
| --- | --- |
| [`tpt-zero-bloom`](crates/tpt-zero-bloom) | Fixed-size Bloom filter for probabilistic set membership |
| [`tpt-zero-bitset`](crates/tpt-zero-bitset) | Fixed-size, const-generic bit array; zero-dep `no_std` alternative to heap-backed `bitvec`/`fixedbitset` |
| [`tpt-zero-mem`](crates/tpt-zero-mem) | Safe, no_std memory utilities including secure (non-elidable) zeroing |
| [`tpt-zero-base85`](crates/tpt-zero-base85) | Z85 (ZeroMQ RFC 32) Base85 encoding/decoding into caller buffers |
| [`tpt-zero-cidr`](crates/tpt-zero-cidr) | Pure-core IPv4/IPv6 CIDR and subnet arithmetic (no std::net) |
| [`tpt-zero-checkdigit`](crates/tpt-zero-checkdigit) | Luhn, ISBN-10/13/EAN/UPC-A, ISO 7064 MOD 11-2/37-2 check digits |

### Internal only (`out-zero-*`)

| Crate | Purpose |
| --- | --- |
| [`out-zero-base64`](crates/out-zero-base64) | Standard and URL-safe Base64 encoding/decoding using lookup tables |
| [`out-zero-hex`](crates/out-zero-hex) | Blazing-fast, zero-allocation hexadecimal encoding and decoding |
| [`out-zero-endian`](crates/out-zero-endian) | Zero-cost, const-evaluable byte-order (endianness) conversion |
| [`out-zero-varint`](crates/out-zero-varint) | Variable-length integer (LEB128) encoding for compact payloads |
| [`out-zero-crc`](crates/out-zero-crc) | CRC8, CRC16, and CRC32 calculations for data integrity |
| [`out-zero-checksum`](crates/out-zero-checksum) | Adler-32 and Fletcher checksums |
| [`out-zero-fnv`](crates/out-zero-fnv) | FNV-1a hashing, optimized for no_std hash maps |
| [`out-zero-siphash`](crates/out-zero-siphash) | SipHash-1-3 and SipHash-2-4 for HashDoS resistance |
| [`out-zero-murmur`](crates/out-zero-murmur) | MurmurHash3 for general non-cryptographic hashing |
| [`out-zero-xxhash`](crates/out-zero-xxhash) | Pure Rust XXH32/XXH64 implementation |
| [`out-zero-cobs`](crates/out-zero-cobs) | Consistent Overhead Byte Stuffing for reliable embedded serial comms |
| [`out-zero-bitfield`](crates/out-zero-bitfield) | Compile-time or runtime safe bitfield accessors |
| [`out-zero-bytes`](crates/out-zero-bytes) | Safe byte slice manipulation utilities (split, copy, compare, find) |
| [`out-zero-uuid`](crates/out-zero-uuid) | UUID generation and parsing via pure math |
| [`out-zero-mac`](crates/out-zero-mac) | MAC address parsing and formatting |
| [`out-zero-ip`](crates/out-zero-ip) | IPv4/IPv6 address parsing and manipulation, pure core |
| [`out-zero-compact`](crates/out-zero-compact) | Compact integer encoding for network payloads (SCALE-style) |

## Design

- **`#![no_std]`, no `alloc`.** Every crate builds against `core` alone —
  verified in CI by cross-compiling to `thumbv6m-none-eabi` (bare
  Cortex-M0, no std, no allocator) and `wasm32-unknown-unknown`.
- **Zero external dependencies.** `[workspace.dependencies]` is intentionally
  empty. `dev-dependencies` (`proptest`, `criterion`) exist only for tests
  and benchmarks — they never ship in a published crate.
- **No cross-crate dependencies.** Each crate is a standalone leaf; adopt one
  without pulling in the rest of the ecosystem.
- **`#![forbid(unsafe_code)]`** in every crate except `tpt-zero-mem`, which
  needs one documented `unsafe` block for a volatile zeroing write that the
  optimizer cannot elide.

See [`spec.txt`](spec.txt) for the full ecosystem design doc and
[`TODO.md`](TODO.md) for the phased implementation roadmap.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
