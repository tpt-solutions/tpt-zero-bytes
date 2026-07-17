# tpt-zero-bytes TODO

> See `spec.txt` for the design doc. This repo is Repository 1 of the 3-repo
> TPT "zero" ecosystem; repos 2 (`tpt-zero-text`) and 3 (`tpt-zero-formal`)
> are out of scope here. All 20 crates are independent leaves — none depends
> on another crate in this workspace.

## Phase 0: Workspace & tooling
- [x] Root `Cargo.toml`: `resolver = "2"`, `members = ["crates/*"]`,
      `workspace.package` (version 0.1.0, edition 2024, rust-version 1.85,
      `license = "MIT OR Apache-2.0"`, authors, repository/homepage),
      empty `workspace.dependencies`, `proptest`/`criterion` dev-deps.
- [x] `LICENSE-MIT`, `LICENSE-APACHE`, `.gitignore`.
- [x] Root `README.md` (crate table + design principles), `CHANGELOG.md`
      (Keep a Changelog format).
- [x] `AGENTS.md` / `CLAUDE.md` documenting workspace layout and conventions.
- [x] `.github/workflows/ci.yml`: fmt, clippy `-D warnings`, `cargo test
      --workspace`, plus `thumbv6m-none-eabi` and `wasm32-unknown-unknown`
      cross-compile jobs to prove the no_std/no-alloc claim.
- [ ] `git init` + first commit (local only — no remote, no push).

## Phase 1: Encoding & raw bytes (7 crates)
- [ ] `tpt-zero-base64`: standard + URL-safe Base64 encode/decode via lookup
      tables, RFC 4648 test vectors, round-trip proptests. (`crates/zero-base64`)
- [ ] `tpt-zero-hex`: zero-allocation hex encode/decode (upper/lower),
      round-trip proptests. (`crates/zero-hex`)
- [ ] `tpt-zero-endian`: const-evaluable byte-order conversion (u16/u32/u64/
      u128, to/from LE/BE/NE). (`crates/zero-endian`)
- [ ] `tpt-zero-varint`: LEB128 (unsigned + zigzag signed) encode/decode,
      round-trip proptests. (`crates/zero-varint`)
- [ ] `tpt-zero-bytes`: safe byte-slice split/copy/compare/find utilities.
      (`crates/zero-bytes`)
- [ ] `tpt-zero-mem`: safe no_std memory utilities incl. secure zeroing
      (one documented `unsafe` block: volatile write + compiler fence).
      (`crates/zero-mem`)
- [ ] `tpt-zero-compact`: compact integer encoding for network payloads.
      (`crates/zero-compact`)
- [ ] **Milestone:** all 7 crates build clean, `cargo test --workspace`
      passes for this phase, round-trip proptests pass.

## Phase 2: Integrity & hashing (7 crates)
- [ ] `tpt-zero-crc`: CRC-8, CRC-16, CRC-32 (CRC-32/ISO-HDLC), verified
      against the standard `"123456789"` check vectors. (`crates/zero-crc`)
- [ ] `tpt-zero-checksum`: Adler-32 and Fletcher-16/32, reference vectors.
      (`crates/zero-checksum`)
- [ ] `tpt-zero-fnv`: FNV-1a (32/64-bit) with a `core::hash::Hasher` impl for
      no_std hash maps, reference vectors. (`crates/zero-fnv`)
- [ ] `tpt-zero-siphash`: SipHash-1-3/2-4, reference vectors from the
      original paper's test suite. (`crates/zero-siphash`)
- [ ] `tpt-zero-murmur`: MurmurHash3 (x86_32, x86_128), reference vectors.
      (`crates/zero-murmur`)
- [ ] `tpt-zero-xxhash`: XXH32/XXH64, reference vectors (seed 0). (`crates/zero-xxhash`)
- [ ] `tpt-zero-cobs`: COBS encode/decode, round-trip proptests + known
      worked examples. (`crates/zero-cobs`)
- [ ] **Milestone:** every hash/checksum crate matches its algorithm's
      published reference vectors exactly, not just internal round-trips.

## Phase 3: Bit-level & probabilistic structures (3 crates)
- [ ] `tpt-zero-bitset`: fixed-size bit array (`BitSet<N>`), set/clear/test/
      iterate. (`crates/zero-bitset`)
- [ ] `tpt-zero-bitfield`: safe bitfield accessor macros/traits. (`crates/zero-bitfield`)
- [ ] `tpt-zero-bloom`: fixed-size Bloom filter, self-contained internal
      hashing (no dependency on `zero-fnv`/`zero-murmur`). (`crates/zero-bloom`)
- [ ] **Milestone:** bitset/bitfield/bloom operate purely on stack-allocated,
      const-sized storage — no heap, no crate interdependencies.

## Phase 4: Identifiers & network types (3 crates)
- [ ] `tpt-zero-uuid`: UUID v4 (via caller-supplied random bytes; no built-in
      entropy source) + parsing/formatting (hyphenated/braces/urn) for all
      versions. (`crates/zero-uuid`)
- [ ] `tpt-zero-mac`: MAC address parsing (colon/hyphen/dot forms) and
      formatting. (`crates/zero-mac`)
- [ ] `tpt-zero-ip`: IPv4/IPv6 parsing, formatting, and manipulation (pure
      core, no `std::net`). (`crates/zero-ip`)
- [ ] **Milestone:** round-trip parse→format tests for every address/UUID
      textual representation named above.

## Phase 5: crates.io release readiness
- [ ] Per-crate `README.md`: one-liner, API summary, example, license
      section (mirrors `tpt-eidos` crate READMEs).
- [ ] Root `README.md` crate table finalized with correct one-line
      descriptions matching each `Cargo.toml` `description`.
- [ ] `CHANGELOG.md`: promote `[Unreleased]` to `[0.1.0]` with a dated entry
      once all 20 crates are implemented.
- [ ] `cargo package --list -p <crate>` dry-run sanity check on every crate
      (correct file set, no stray files).
- [ ] Re-check crate name availability on crates.io for all 20 names
      immediately before publishing (names were free as of workspace setup).
- [ ] **Manual, user-run step (not automated by an agent):** `cargo login`
      + `cargo publish -p <crate>` for each of the 20 crates, in an order
      that doesn't matter since there are no interdependencies.
