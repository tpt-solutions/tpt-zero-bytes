# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Phase 7: 3 new crates filling gaps identified in the current no_std
  ecosystem, each against a `std`- or `alloc`-locked incumbent —
  `tpt-zero-base85` (Z85/ZeroMQ RFC 32 encoding), `tpt-zero-cidr`
  (pure-`core` IPv4/IPv6 CIDR and subnet arithmetic), and
  `tpt-zero-checkdigit` (Luhn, ISBN-10/13, EAN/UPC-A, and ISO/IEC 7064
  MOD 11-2/37-2 check-digit algorithms).
- `tpt-zero-mem::ct_eq`: a constant-time slice comparison for secrets
  (keys, MACs, passwords), complementing the existing non-constant-time
  `cmp`.

### Added (Phase 9 — adoption, DX, hardening)
- Published-crate READMEs (`tpt-zero-bloom`, `tpt-zero-bitset`,
  `tpt-zero-mem`, `tpt-zero-base85`, `tpt-zero-cidr`, `tpt-zero-checkdigit`)
  now lead with their differentiator and an explicit "vs the incumbent" note;
  crates.io / docs.rs / CI / license badges were added to the root README and
  each published-crate README; the root README gained a Quick start section
  and an at-a-glance table of the 6 published crates.
- One runnable `examples/*.rs` per published crate, runnable via
  `cargo run --example <name> -p <crate>`.
- Working rustdoc `///` doctests added to every crate's `src/lib.rs`
  (previously zero crates had a non-`ignore` doctest).
- CI: an MSRV job pinned to `1.85.0`, a `cargo-semver-checks` job scoped to
  the 6 published crates (active once a `0.1.0` baseline is published), and a
  Criterion benchmark job with benches for `tpt-zero-bloom`,
  `tpt-zero-bitset`, `tpt-zero-base85`, and `tpt-zero-checkdigit`.
- `cargo-fuzz` targets for the 9 untrusted-input parsers (`out-zero-ip`,
  `tpt-zero-cidr`, `out-zero-mac`, `out-zero-uuid`, `tpt-zero-base85`,
  `out-zero-varint`, `out-zero-cobs`, `out-zero-base64`, `out-zero-hex`).
- Contributor scaffolding: `CONTRIBUTING.md`, bug-report and new-crate-proposal
  issue templates, a pull-request template, and `CODE_OF_CONDUCT.md`
  (Contributor Covenant 2.1).

### Changed
- Finalized the publish strategy and made the crate prefix itself the
  signal: the 6 crates with a real no_std/no-alloc differentiator keep the
  `tpt-zero-*` prefix and are the publish set (`tpt-zero-bloom`,
  `tpt-zero-bitset`, `tpt-zero-mem`, `tpt-zero-base85`, `tpt-zero-cidr`,
  `tpt-zero-checkdigit`). The other 17 crates, which duplicate mature
  incumbents or are largely covered by `core` itself, were renamed from
  `tpt-zero-*` to `out-zero-*` (directory, `Cargo.toml` package name, and
  README) to make their internal-only, unpublished status visible at a
  glance: `out-zero-base64`, `out-zero-hex`, `out-zero-endian`,
  `out-zero-varint`, `out-zero-bytes`, `out-zero-compact`, `out-zero-crc`,
  `out-zero-checksum`, `out-zero-fnv`, `out-zero-siphash`,
  `out-zero-murmur`, `out-zero-xxhash`, `out-zero-cobs`,
  `out-zero-bitfield`, `out-zero-uuid`, `out-zero-mac`, `out-zero-ip`.

### Fixed
- `out-zero-ip`: `Ipv6::format` no longer emits an invalid double `::`.
  Compression now follows RFC 5952 — the single longest run of zero
  segments is elided (first on ties) — and the result always round-trips
  through `Ipv6::parse`.
- `tpt-zero-bloom`: documented that `Bloom<M, K>` stores `M` *bytes*
  (`M * 8` bits), not `M` bits as previously stated; `insert`/`contains`
  no longer panic (divide-by-zero) when `M == 0`.
- `tpt-zero-bitset`: corrected the README/workspace docs — `BitSet<N>`
  stores one `u32` per bit (`N * 4` bytes) to stay `const`-generic on
  stable Rust; it is a dependency-free `no_std` alternative to heap-backed
  `bitvec`/`fixedbitset`, not a smaller/packed one.
- `tpt-zero-base85`: `encoded_len`/`decoded_len` docs no longer claim to
  panic; they floor-divide and the encode/decode functions themselves
  reject mis-sized inputs.
- `out-zero-murmur`: `murmur3_x86_128` now matches the canonical
  MurmurHash3_x86_128 (Austin Appleby's SMHasher `MurmurHash3.cpp`). Fixed
  two wrong constants: `C2_128` was `0xAB0E_6599` (should be `0xAB0E_9789`)
  and the `h2` body-mix constant was `0x0BCA_A747` (should be
  `0x0BCC_C9FD`). Verified against an independent canonical-constant
   implementation for empty, sub-block, and multi-block inputs.
- `out-zero-murmur`: corrected the `murmur3_x86_128` empty-input reference
  test vector for seed `123` (it was mis-transcribed; the `Hello, world!`
  and 43-byte fox vectors already matched canonical output). The
  implementation itself already matched canonical MurmurHash3_x86_128.
- `out-zero-checksum`: corrected the doc-comment reference values to match
  the implementation — `adler32("Wikipedia")` is `0x11E6_0398`,
  `fletcher16("abcde")` is `0xC8F0`, and `fletcher32` of the 8-byte input is
  `0x1E28_1014`.

## [0.1.0] - 2026-07-17

### Added
- Initial release of the `tpt-zero-bytes` workspace: 20 `#![no_std]`,
  zero-alloc, zero-dependency crates for encoding, integrity checking,
  hashing, bit manipulation, and identifier/network types.
- Encoding & raw bytes: `tpt-zero-base64`, `tpt-zero-hex`, `tpt-zero-endian`,
  `tpt-zero-varint`, `tpt-zero-bytes`, `tpt-zero-mem`, `tpt-zero-compact`.
- Integrity & hashing: `tpt-zero-crc`, `tpt-zero-checksum`, `tpt-zero-fnv`,
  `tpt-zero-siphash`, `tpt-zero-murmur`, `tpt-zero-xxhash`, `tpt-zero-cobs`.
- Bit-level & probabilistic structures: `tpt-zero-bitset`,
  `tpt-zero-bitfield`, `tpt-zero-bloom`.
- Identifiers & network types: `tpt-zero-uuid`, `tpt-zero-mac`, `tpt-zero-ip`.
