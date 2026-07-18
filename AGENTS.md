# AGENTS.md — tpt-zero-bytes

tpt-zero-bytes is the foundational layer of the TPT "zero" crate ecosystem:
23 independent, `#![no_std]`, zero-heap-allocation, zero-external-dependency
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
  out-zero-base64/  out-zero-hex/  out-zero-endian/  out-zero-varint/     encoding & raw bytes
  out-zero-bytes/  tpt-zero-mem/  out-zero-compact/
  out-zero-crc/  out-zero-checksum/  out-zero-fnv/  out-zero-siphash/     integrity & hashing
  out-zero-murmur/  out-zero-xxhash/  out-zero-cobs/
  tpt-zero-bitset/  out-zero-bitfield/  tpt-zero-bloom/                  bit-level & probabilistic
  out-zero-uuid/  out-zero-mac/  out-zero-ip/                            identifiers & network
  tpt-zero-base85/  tpt-zero-cidr/  tpt-zero-checkdigit/                 Phase 7: encoding/network/ID gaps
```

Each crate directory name matches its crates.io package name exactly
(`crates/tpt-zero-bloom` → `tpt-zero-bloom`). The prefix itself is the
publish signal: **`tpt-zero-*`** (6 crates: `bloom`, `bitset`, `mem`,
`base85`, `cidr`, `checkdigit`) are the ones actually published to
crates.io — each has a real no_std/no-alloc differentiator. **`out-zero-*`**
(the other 17) are workspace-internal only and never published — they
duplicate a mature incumbent or are largely covered by `core` itself. See
`TODO.md` Phase 6 for the full rationale per crate.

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
