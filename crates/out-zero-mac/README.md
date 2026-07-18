# out-zero-mac

MAC (EUI-48) address parsing and formatting across the common textual forms —
colon (`aa:bb:cc:dd:ee:ff`), hyphen (`aa-bb-cc-dd-ee-ff`), and Cisco dot
(`aabb.ccdd.eeff`). `#![no_std]`, no heap allocation, no external
dependencies. Part of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `Mac::from_octets([u8; 6])`, `Mac::broadcast()`, `octets() -> [u8; 6]`.
- `Mac::parse(&[u8]) -> Result<Mac, Error>` accepts colon, hyphen, and dot
  forms.
- `format_sep(sep: u8, &mut [u8; 17]) -> &[u8; 17]` for colon/hyphen output.
- `format_dot(&mut [u8; 14]) -> &[u8; 14]` for Cisco dotted output.
- `Display`/`Debug` (colon form).

## Example

```rust
use out_zero_mac::Mac;

let mac = Mac::parse(b"aa:bb:cc:dd:ee:ff").unwrap();
assert_eq!(mac.octets(), [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]);

let mut buf = [0u8; 17];
assert_eq!(mac.format_sep(b'-', &mut buf), b"aa-bb-cc-dd-ee-ff");

let mut dot = [0u8; 14];
assert_eq!(mac.format_dot(&mut dot), b"aabb.ccdd.eeff");
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
