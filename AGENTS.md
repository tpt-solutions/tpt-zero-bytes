# AGENTS.md — tpt-zero-bytes

tpt-zero-bytes is the foundational layer of the TPT "zero" crate ecosystem:
20 independent, `#![no_std]`, zero-heap-allocation, zero-external-dependency
crates for byte-level encoding, integrity checking, hashing, bit manipulation,
and simple identifier/network types. Target audience is embedded engineers,
kernel/bootloader developers, and strict-WASM developers who cannot use
`alloc` or pull in typical crates.io dependency trees.

Repos 2 (`tpt-zero-text`) and 3 (`tpt-zero-formal`) are separate sibling
workspaces; this repo does not depend on them and is not in scope when
working here.

## Workspace layout

```
spec.txt                 design doc (the original 3-repo ecosystem spec)
TODO.md                  phased roadmap (source of truth for tasks)
crates/
  zero-base64/  zero-hex/  zero-endian/  zero-varint/     encoding & raw bytes
  zero-bytes/  zero-mem/  zero-compact/
  zero-crc/  zero-checksum/  zero-fnv/  zero-siphash/     integrity & hashing
  zero-murmur/  zero-xxhash/  zero-cobs/
  zero-bitset/  zero-bitfield/  zero-bloom/                bit-level & probabilistic
  zero-uuid/  zero-mac/  zero-ip/                          identifiers & network
```

Each crate directory drops only the `tpt-` prefix (`crates/zero-base64`); the
crates.io package name keeps the full prefix (`tpt-zero-base64`).

## Conventions

- `#![no_std]` in every crate, with `#![forbid(unsafe_code)]` except
  `tpt-zero-mem`, which needs one documented `unsafe` block for a volatile
  zeroing write (`core::ptr::write_volatile` + `compiler_fence`).
- **No crate depends on any other crate in this workspace.** Each is
  independently installable — that is the point of the bedrock layer.
- Zero external production dependencies (`[workspace.dependencies]` is
  intentionally empty). `dev-dependencies` may use `proptest`/`criterion`
  for tests/benches only — these never ship in a published crate.
- Correctness for hash/checksum crates is anchored against each algorithm's
  published reference test vectors, not just round-trip tests.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace` must be clean.
- CI also cross-compiles every crate against `thumbv6m-none-eabi` and
  `wasm32-unknown-unknown` to prove the no_std/no-alloc claim, not just
  assert it via the attribute.
- Do not add comments to code unless asked.
- New crates: add to root `Cargo.toml` (`members = ["crates/*"]` already
  picks them up automatically) and to `TODO.md`.
