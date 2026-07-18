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
- [x] `out-zero-base64`: standard + URL-safe Base64 encode/decode via lookup
      tables, RFC 4648 test vectors, round-trip proptests. (`crates/out-zero-base64`)
- [x] `out-zero-hex`: zero-allocation hex encode/decode (upper/lower),
      round-trip proptests. (`crates/out-zero-hex`)
- [x] `out-zero-endian`: const-evaluable byte-order conversion (u16/u32/u64/
      u128, to/from LE/BE/NE). (`crates/out-zero-endian`)
- [x] `out-zero-varint`: LEB128 (unsigned + zigzag signed) encode/decode,
      round-trip proptests. (`crates/out-zero-varint`)
- [x] `out-zero-bytes`: safe byte-slice split/copy/compare/find utilities.
      (`crates/out-zero-bytes`)
- [x] `tpt-zero-mem`: safe no_std memory utilities incl. secure zeroing
      (one documented `unsafe` block: volatile write + compiler fence).
      (`crates/tpt-zero-mem`)
- [x] `out-zero-compact`: compact integer encoding for network payloads.
      (`crates/out-zero-compact`)
- [x] **Milestone:** all 7 crates build clean, `cargo test --workspace`
      passes for this phase, round-trip proptests pass. Workspace-wide
      `cargo fmt --all -- --check` is now clean.

## Phase 2: Integrity & hashing (7 crates)
- [x] `out-zero-crc`: CRC-8, CRC-16, CRC-32 (CRC-32/ISO-HDLC), verified
      against the standard `"123456789"` check vectors. (`crates/out-zero-crc`)
- [x] `out-zero-checksum`: Adler-32 and Fletcher-16/32, reference vectors.
      (`crates/out-zero-checksum`)
- [x] `out-zero-fnv`: FNV-1a (32/64-bit) with a `core::hash::Hasher` impl for
      no_std hash maps, reference vectors. (`crates/out-zero-fnv`)
- [x] `out-zero-siphash`: SipHash-1-3/2-4, reference vectors from the
      original paper's test suite. (`crates/out-zero-siphash`)
- [x] `out-zero-murmur`: MurmurHash3 (x86_32, x86_128), reference vectors.
      (`crates/out-zero-murmur`)
- [x] `out-zero-xxhash`: XXH32/XXH64, reference vectors (seed 0). (`crates/out-zero-xxhash`)
- [x] `out-zero-cobs`: COBS encode/decode, round-trip proptests + known
      worked examples. (`crates/out-zero-cobs`)
- [x] **Milestone:** every hash/checksum crate matches its algorithm's
      published reference vectors exactly, not just internal round-trips.

## Phase 3: Bit-level & probabilistic structures (3 crates)
- [x] `tpt-zero-bitset`: fixed-size bit array (`BitSet<N>`), set/clear/test/
      iterate. (`crates/tpt-zero-bitset`)
- [x] `out-zero-bitfield`: safe bitfield accessor macros/traits. (`crates/out-zero-bitfield`)
- [x] `tpt-zero-bloom`: fixed-size Bloom filter, self-contained internal
      hashing (no dependency on `out-zero-fnv`/`out-zero-murmur`). (`crates/tpt-zero-bloom`)
- [x] **Milestone:** bitset/bitfield/bloom operate purely on stack-allocated,
      const-sized storage — no heap, no crate interdependencies. All three
      pass `cargo test` (fmt cleanliness still pending, see Phase 1 note).

## Phase 4: Identifiers & network types (3 crates)
- [x] `out-zero-uuid`: UUID v4 (via caller-supplied random bytes; no built-in
      entropy source) + parsing/formatting (hyphenated/braces/urn) for all
      versions. (`crates/out-zero-uuid`)
- [x] `out-zero-mac`: MAC address parsing (colon/hyphen/dot forms) and
      formatting. (`crates/out-zero-mac`)
- [x] `out-zero-ip`: IPv4/IPv6 parsing, formatting, and manipulation (pure
      core, no `std::net`). (`crates/out-zero-ip`)
- [x] **Milestone:** round-trip parse→format tests for every address/UUID
      textual representation named above.

## Phase 5: crates.io release readiness
- [x] Per-crate `README.md`: one-liner, API summary, example, license
      section (mirrors `tpt-eidos` crate READMEs). All 20 crates now have one.
- [x] Root `README.md` crate table finalized with correct one-line
      descriptions matching each `Cargo.toml` `description`.
- [x] `CHANGELOG.md`: promote `[Unreleased]` to `[0.1.0]` with a dated entry
      once all 20 crates are implemented.
- [x] `cargo package --list -p <crate>` dry-run sanity check on every crate
      (correct file set, no stray files). `proptest-regressions/` excluded from
      the `out-zero-cobs` and `out-zero-mac` packages via `exclude`.
- [x] Re-check crate name availability on crates.io for all 20 names
      immediately before publishing (all 20 names confirmed AVAILABLE / 404
      via the crates.io API — re-verify again right before `cargo publish`).
## Phase 6: Publish strategy (finalized)

Only crates with a real public differentiator (strict `#![no_std]` + no-alloc
+ zero-dep, filling a gap no mature incumbent covers) are published. The
remaining 17 crates stay internal-only — they duplicate mature incumbents
(base64, uuid, xxhash, fnv, crc, siphash, murmur, …) or are largely covered
by `core` itself (endian, ip). They still build/test in the workspace and can
be consumed internally via git/path; publish later only if a concrete need
appears.

The naming prefix itself is now the publish signal: **`tpt-zero-*`** = one of
the 6 published crates; **`out-zero-*`** = internal-only, never published.
All 17 keep-internal crates were renamed from `tpt-zero-*` to `out-zero-*`
accordingly (directories, `Cargo.toml` `name`, and READMEs) — see
`CHANGELOG.md`.

- [x] **Publish (public):** the 6 differentiated crates —
      - [x] `tpt-zero-bloom` — stack-only, const-sized `Bloom<M, K>`; the
            alloc-free niche `bloomfilter`/`fastbloom` don't fill.
      - [x] `tpt-zero-bitset` — stack-only, const-generic `BitSet<N>`;
            lighter than `bitvec`, no-alloc unlike `fixedbitset`/`bit-set`.
      - [x] `tpt-zero-mem` — minimal secure zeroing with one documented
            `unsafe`; no-dep alternative to `zeroize`.
      - [x] `tpt-zero-base85` — Z85 into caller buffers; `base85`/`ascii85`/
            `base85-simd` are all `String`/`Vec`-only.
      - [x] `tpt-zero-cidr` — pure-`core` CIDR/subnet arithmetic; `ipnet`/
            `cidr`/`cidr-utils`/`ipnetwork` all build on `std::net::IpAddr`.
      - [x] `tpt-zero-checkdigit` — Luhn/ISBN/EAN/UPC/ISO 7064 bundled in one
            zero-dep crate; `luhn`/`luhn3` are single-purpose only.
- [x] **Keep internal, renamed to `out-zero-*` (do NOT publish):** the other
      17 crates — `out-zero-base64`, `out-zero-hex`, `out-zero-endian`,
      `out-zero-varint`, `out-zero-bytes`, `out-zero-compact`, `out-zero-crc`,
      `out-zero-checksum`, `out-zero-fnv`, `out-zero-siphash`,
      `out-zero-murmur`, `out-zero-xxhash`, `out-zero-cobs`,
      `out-zero-bitfield`, `out-zero-uuid`, `out-zero-mac`, `out-zero-ip`.
- [ ] Each published crate's README leads with the differentiator and an
      explicit "vs the incumbent" note.
- [ ] **Manual, user-run step (not automated by an agent):** `cargo login`
      + `cargo publish -p <crate>` for the 6 crates above (order doesn't
      matter — no interdependencies).

## Phase 7: New differentiated crates (research-identified gaps)

Identified by auditing the current (mid-2026) no_std ecosystem for niches,
within this repo's scope, where the mature incumbent is `std`- or
`alloc`-locked with no clean `no_std` + zero-alloc + zero-dep alternative —
the same test that justified publishing bloom/bitset/mem.

- [x] `tpt-zero-base85`: Z85 (ZeroMQ RFC 32) encode/decode via lookup
       tables into caller-supplied buffers, reference vectors from the Z85
       spec. `base85`, `ascii85`, and `base85-simd` are all `String`/`Vec`
       (std/alloc) APIs with no no_std or no-alloc mode. (`crates/tpt-zero-base85`)
- [x] `tpt-zero-cidr`: pure-`core` IPv4/IPv6 CIDR and subnet arithmetic
       (network/broadcast address, netmask, prefix containment), with its
       own minimal address newtypes — no dependency on `out-zero-ip`, per
       the no-cross-crate-deps rule. Reference vectors from RFC 5737 (IPv4
       documentation ranges) and RFC 3849 (IPv6 documentation range).
       `ipnet`, `cidr`, `cidr-utils`, and `ipnetwork` all build on
       `std::net::IpAddr`. (`crates/tpt-zero-cidr`)
- [x] `tpt-zero-checkdigit`: bundles Luhn, ISBN-10, ISBN-13/EAN-13/UPC-A,
       and ISO/IEC 7064 MOD 11-2 / MOD 37-2 check-digit algorithms in one
       zero-dep crate (existing `luhn`/`luhn3` are single-purpose), each
       verified against its published reference test numbers. (`crates/tpt-zero-checkdigit`)
- [x] **Milestone:** all 3 crates build clean, pass reference-vector tests
       (not just round-trips), and cross-compile against
       `thumbv6m-none-eabi` / `wasm32-unknown-unknown` like the rest of the
       workspace.
