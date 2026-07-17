# CLAUDE.md

This file mirrors AGENTS.md for coding agents that read CLAUDE.md. See AGENTS.md
for the authoritative workspace documentation.

tpt-zero-bytes: 20 independent `#![no_std]`, zero-alloc, zero-external-dep
crates (encoding, checksums, hashing, bit manipulation, identifiers/network
types) under `crates/`. No crate depends on another crate in this workspace.

Conventions: `#![forbid(unsafe_code)]` everywhere except `tpt-zero-mem`. Keep
`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
warnings`, and `cargo test --workspace` clean before finishing. Hash/checksum
crates must pass published reference test vectors, not just round-trips.
