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
- [x] `git init` + first commit (local only — no remote, no push).

## Phase 1: Encoding & raw bytes (7 crates)
- [x] `tpt-zero-base64`: standard + URL-safe Base64 encode/decode via lookup
      tables, RFC 4648 test vectors, round-trip proptests. (`crates/tpt-zero-base64`)
- [x] `tpt-zero-hex`: zero-allocation hex encode/decode (upper/lower),
      round-trip proptests. (`crates/tpt-zero-hex`)
- [x] `tpt-zero-endian`: const-evaluable byte-order conversion (u16/u32/u64/
      u128, to/from LE/BE/NE). (`crates/tpt-zero-endian`)
- [x] `tpt-zero-varint`: LEB128 (unsigned + zigzag signed) encode/decode,
      round-trip proptests. (`crates/tpt-zero-varint`)
- [x] `tpt-zero-bytes`: safe byte-slice split/copy/compare/find utilities.
      (`crates/tpt-zero-bytes`)
- [x] `tpt-zero-mem`: safe no_std memory utilities incl. secure zeroing
      (one documented `unsafe` block: volatile write + compiler fence).
      (`crates/tpt-zero-mem`)
- [x] `tpt-zero-compact`: compact integer encoding for network payloads.
      (`crates/tpt-zero-compact`)
- [ ] **Milestone:** all 7 crates build clean, `cargo test --workspace`
      passes for this phase, round-trip proptests pass. All 7 `cargo test`
      clean individually, but blocked on workspace-wide
      `cargo fmt --all -- --check` (currently dirty across several crates,
      including tpt-zero-varint and tpt-zero-endian in this phase — run
      `cargo fmt --all` and recheck).

## Phase 2: Integrity & hashing (7 crates)
- [x] `tpt-zero-crc`: CRC-8, CRC-16, CRC-32 (CRC-32/ISO-HDLC), verified
      against the standard `"123456789"` check vectors. (`crates/tpt-zero-crc`)
- [x] `tpt-zero-checksum`: Adler-32 and Fletcher-16/32, reference vectors.
      (`crates/tpt-zero-checksum`)
- [ ] `tpt-zero-fnv`: FNV-1a (32/64-bit) with a `core::hash::Hasher` impl for
      no_std hash maps, reference vectors. (`crates/tpt-zero-fnv`) — implemented
      but `cargo test -p tpt-zero-fnv` fails 3/5 tests; hash values don't
      match published FNV-1a vectors, needs debugging.
- [ ] `tpt-zero-siphash`: SipHash-1-3/2-4, reference vectors from the
      original paper's test suite. (`crates/tpt-zero-siphash`) — implemented but
      `cargo test -p tpt-zero-siphash` fails 2/3 tests against the reference
      vectors, needs debugging.
- [ ] `tpt-zero-murmur`: MurmurHash3 (x86_32, x86_128), reference vectors.
      (`crates/tpt-zero-murmur`) — implemented but `cargo test -p tpt-zero-murmur`
      fails 1/3 tests against the reference vectors, needs debugging.
- [ ] `tpt-zero-xxhash`: XXH32/XXH64, reference vectors (seed 0). (`crates/tpt-zero-xxhash`)
      — implemented but `cargo test -p tpt-zero-xxhash` fails 2/3 tests
      against the reference vectors, needs debugging.
- [ ] `tpt-zero-cobs`: COBS encode/decode, round-trip proptests + known
      worked examples. (`crates/tpt-zero-cobs`) — implemented but
      `cargo test -p tpt-zero-cobs` fails a proptest round-trip case, needs
      debugging.
- [ ] **Milestone:** every hash/checksum crate matches its algorithm's
      published reference vectors exactly, not just internal round-trips.
      Blocked: fnv, siphash, murmur, xxhash, cobs all have failing tests.

## Phase 3: Bit-level & probabilistic structures (3 crates)
- [x] `tpt-zero-bitset`: fixed-size bit array (`BitSet<N>`), set/clear/test/
      iterate. (`crates/tpt-zero-bitset`)
- [x] `tpt-zero-bitfield`: safe bitfield accessor macros/traits. (`crates/tpt-zero-bitfield`)
- [x] `tpt-zero-bloom`: fixed-size Bloom filter, self-contained internal
      hashing (no dependency on `tpt-zero-fnv`/`tpt-zero-murmur`). (`crates/tpt-zero-bloom`)
- [x] **Milestone:** bitset/bitfield/bloom operate purely on stack-allocated,
      const-sized storage — no heap, no crate interdependencies. All three
      pass `cargo test` (fmt cleanliness still pending, see Phase 1 note).

## Phase 4: Identifiers & network types (3 crates)
- [x] `tpt-zero-uuid`: UUID v4 (via caller-supplied random bytes; no built-in
      entropy source) + parsing/formatting (hyphenated/braces/urn) for all
      versions. (`crates/tpt-zero-uuid`)
- [ ] `tpt-zero-mac`: MAC address parsing (colon/hyphen/dot forms) and
      formatting. (`crates/tpt-zero-mac`) — implemented but
      `cargo test -p tpt-zero-mac` fails 4/5 tests, needs debugging.
- [ ] `tpt-zero-ip`: IPv4/IPv6 parsing, formatting, and manipulation (pure
      core, no `std::net`). (`crates/tpt-zero-ip`) — implemented but
      `cargo test -p tpt-zero-ip` fails 2/7 tests, needs debugging.
- [ ] **Milestone:** round-trip parse→format tests for every address/UUID
      textual representation named above. Blocked: tpt-zero-mac, tpt-zero-ip
      have failing tests.

## Phase 5: crates.io release readiness
- [ ] Per-crate `README.md`: one-liner, API summary, example, license
      section (mirrors `tpt-eidos` crate READMEs). Only `tpt-zero-base64` has
      one so far; the other 19 crates still need theirs written.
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
