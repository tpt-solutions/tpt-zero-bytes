# Contributing to tpt-zero-bytes

Thanks for your interest in contributing! This document describes the local
development loop and how to add a new crate following the workspace's
naming and publish conventions.

## Workspace layout

Every crate lives in `crates/<name>/` and is an **independent leaf**: no crate
depends on another crate in this workspace. Each crate is:

- `#![no_std]` (except where a single, documented `unsafe` block is needed),
- free of external *production* dependencies, and
- free of heap allocation unless explicitly noted.

`[workspace.dependencies]` is intentionally empty for production deps;
`proptest` and `criterion` are available only as `dev-dependencies`.

## Local dev loop

```sh
# Check formatting (must be clean)
cargo fmt --all -- --check

# Lint, treating warnings as errors (matches CI RUSTFLAGS=-D warnings)
cargo clippy --workspace --all-targets -- -D warnings

# Run all tests, including doctests
cargo test --workspace

# Cross-compile to bare-metal / WASM to prove the no_std / no-alloc claim
cargo build --workspace --target thumbv6m-none-eabi
cargo build --workspace --target wasm32-unknown-unknown
```

Run `cargo test --doc` to exercise the rustdoc examples, and
`cargo run --example <name> -p <crate>` to run a published crate's example.

## Naming & publish convention (`tpt-zero-*` vs `out-zero-*`)

This is the publish signal:

- **`tpt-zero-*`** — published to crates.io. A crate gets this prefix only if
  it has a real differentiator: a strict `#![no_std]` + no-alloc + zero-dep
  implementation that fills a gap no mature incumbent covers (e.g.
  `tpt-zero-bloom`, `tpt-zero-bitset`, `tpt-zero-mem`, `tpt-zero-base85`,
  `tpt-zero-cidr`, `tpt-zero-checkdigit`).
- **`out-zero-*`** — internal only. Used for crates that duplicate a mature
  incumbent (base64, uuid, xxhash, fnv, crc, siphash, murmur, …) or are
  largely covered by `core` itself (endian, ip). They build and test in the
  workspace but are never published.

When renaming or adding a crate, update **all three** of: the directory name,
the `Cargo.toml` `name` field, and the crate README header. Keep the
published-crate READMEs leading with their differentiator and an explicit
"vs the incumbent" note.

## Adding a new crate

1. Create `crates/<name>/` with `Cargo.toml`, `src/lib.rs`, and a `README.md`.
2. Add `name = "<name>"` and, if published, `readme = "README.md"`.
3. Honor the publishing rule above when choosing the `tpt-` / `out-` prefix.
4. Add a working `///` rustdoc doctest to `src/lib.rs`.
5. Verify `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
   -- -D warnings`, and `cargo test --workspace` all pass before opening a PR.

## Fuzzing

Untrusted-input parsers have `cargo-fuzz` targets under `fuzz/` (requires a
nightly toolchain):

```sh
cargo +nightly fuzz run ip_parse
```
