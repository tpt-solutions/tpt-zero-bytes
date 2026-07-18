# out-zero-uuid

UUID parsing, formatting, and v4 construction from caller-supplied random
bytes (no built-in entropy source). Parsing accepts the hyphenated, brace, and
URN (`urn:uuid:`) textual forms. `#![no_std]`, no heap allocation, no external
dependencies. Part of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `Uuid::nil()`, `Uuid::from_bytes([u8; 16])`, `as_bytes() -> &[u8; 16]`.
- `Uuid::v4_from_random([u8; 16])` — build a v4 UUID from caller entropy,
  setting the version and variant bits.
- `version() -> u8`.
- `Uuid::parse(&[u8]) -> Result<Uuid, Error>` — accepts hyphenated, brace,
  and `urn:uuid:` forms.
- `format_hyphenated(&mut [u8; 36]) -> &[u8; 36]`, plus `Display`/`Debug`.

## Example

```rust
use out_zero_uuid::Uuid;

let u = Uuid::parse(b"123e4567-e89b-12d3-a456-426614174000").unwrap();
let mut buf = [0u8; 36];
assert_eq!(u.format_hyphenated(&mut buf), b"123e4567-e89b-12d3-a456-426614174000");

// Brace and URN forms parse to the same value.
assert_eq!(Uuid::parse(b"{123e4567-e89b-12d3-a456-426614174000}").unwrap(), u);
assert_eq!(Uuid::parse(b"urn:uuid:123e4567-e89b-12d3-a456-426614174000").unwrap(), u);

// v4 from caller-supplied random bytes.
let v4 = Uuid::v4_from_random([0x42; 16]);
assert_eq!(v4.version(), 4);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
