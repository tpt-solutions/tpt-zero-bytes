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
- [x] **Milestone:** all 7 crates build clean, `cargo test --workspace`
      passes for this phase, round-trip proptests pass. Workspace-wide
      `cargo fmt --all -- --check` is now clean.

## Phase 2: Integrity & hashing (7 crates)
- [x] `tpt-zero-crc`: CRC-8, CRC-16, CRC-32 (CRC-32/ISO-HDLC), verified
      against the standard `"123456789"` check vectors. (`crates/tpt-zero-crc`)
- [x] `tpt-zero-checksum`: Adler-32 and Fletcher-16/32, reference vectors.
      (`crates/tpt-zero-checksum`)
- [x] `tpt-zero-fnv`: FNV-1a (32/64-bit) with a `core::hash::Hasher` impl for
      no_std hash maps, reference vectors. (`crates/tpt-zero-fnv`)
- [x] `tpt-zero-siphash`: SipHash-1-3/2-4, reference vectors from the
      original paper's test suite. (`crates/tpt-zero-siphash`)
- [x] `tpt-zero-murmur`: MurmurHash3 (x86_32, x86_128), reference vectors.
      (`crates/tpt-zero-murmur`)
- [x] `tpt-zero-xxhash`: XXH32/XXH64, reference vectors (seed 0). (`crates/tpt-zero-xxhash`)
- [x] `tpt-zero-cobs`: COBS encode/decode, round-trip proptests + known
      worked examples. (`crates/tpt-zero-cobs`)
- [x] **Milestone:** every hash/checksum crate matches its algorithm's
      published reference vectors exactly, not just internal round-trips.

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
- [x] `tpt-zero-mac`: MAC address parsing (colon/hyphen/dot forms) and
      formatting. (`crates/tpt-zero-mac`)
- [x] `tpt-zero-ip`: IPv4/IPv6 parsing, formatting, and manipulation (pure
      core, no `std::net`). (`crates/tpt-zero-ip`)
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
      the `tpt-zero-cobs` and `tpt-zero-mac` packages via `exclude`.
- [x] Re-check crate name availability on crates.io for all 20 names
      immediately before publishing (all 20 names confirmed AVAILABLE / 404
      via the crates.io API — re-verify again right before `cargo publish`).
## Phase 6: Publish strategy (decided)

Only crates with a real public differentiator (strict `#![no_std]` + no-alloc
+ zero-dep + const-generic stack storage) are published for now. The remaining
17 crates stay internal-only — they duplicate mature incumbents (base64, uuid,
xxhash, fnv, crc, siphash, murmur, …) or are largely covered by `core` itself
(endian, ip). They still build/test in the workspace and can be consumed
internally via git/path; publish later only if a concrete need appears.

- [ ] **Publish (public):** the 3 differentiated crates only —
      - [ ] `tpt-zero-bloom` — stack-only, const-sized `Bloom<M, K>`; the
            alloc-free niche `bloomfilter`/`fastbloom` don't fill.
      - [ ] `tpt-zero-bitset` — stack-only, const-generic `BitSet<N>`;
            lighter than `bitvec`, no-alloc unlike `fixedbitset`/`bit-set`.
      - [ ] `tpt-zero-mem` — minimal secure zeroing with one documented
            `unsafe`; no-dep alternative to `zeroize`.
- [ ] **Keep internal (do NOT publish for now):** the other 17 crates
      (base64, hex, endian, varint, bytes, compact, crc, checksum, fnv,
      siphash, murmur, xxhash, cobs, bitfield, uuid, mac, ip).
- [ ] Each Tier-1 README leads with the differentiator and an explicit
      "vs the incumbent" note.
- [ ] **Manual, user-run step (not automated by an agent):** `cargo login`
      + `cargo publish -p <crate>` for `tpt-zero-bloom`, `tpt-zero-bitset`,
      and `tpt-zero-mem` (order doesn't matter — no interdependencies).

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
       own minimal address newtypes — no dependency on `tpt-zero-ip`, per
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
