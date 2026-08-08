# tpt-zero-checkdigit

One zero-dependency crate for the whole human-identifier check-digit family
in pure `core`: Luhn (mod 10), ISBN-10 (mod 11, `X` check digit), ISBN-13 /
EAN-13 / UPC-A (mod 10, alternating 1/3 weights), and ISO/IEC 7064 MOD 11-2
and MOD 37-2. Existing crates (`luhn`, `luhn3`, …) are single-purpose; this is
the bundle instead of five separate dependencies — `#![no_std]`, no heap, no
external dependencies. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

[![crates.io](https://img.shields.io/crates/v/tpt-zero-checkdigit.svg)](https://crates.io/crates/tpt-zero-checkdigit)
[![docs.rs](https://docs.rs/tpt-zero-checkdigit/badge.svg)](https://docs.rs/tpt-zero-checkdigit)
[![CI](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml/badge.svg)](https://github.com/tpt-solutions/tpt-zero-bytes/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/tpt-zero-checkdigit.svg)](LICENSE-MIT)

## API

Each scheme exposes `compute_check_digit(data)` and `validate(full)`:

- `luhn_compute_check_digit` / `luhn_validate`
- `isbn10_compute_check_digit` / `isbn10_validate`
- `gtin_compute_check_digit` (ISBN-13/EAN-13/UPC-A) / `gtin_validate`
- `mod11_2_compute_check_digit` / `mod11_2_validate`
- `mod37_2_compute_check_digit` / `mod37_2_validate`

## Example

```rust
use tpt_zero_checkdigit::{gtin_compute_check_digit, isbn10_validate, luhn_validate};

assert!(luhn_validate(b"79927398713").unwrap());
assert!(isbn10_validate(b"0306406152").unwrap());
assert_eq!(gtin_compute_check_digit(b"978030640615").unwrap(), b'7');
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
