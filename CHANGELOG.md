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
