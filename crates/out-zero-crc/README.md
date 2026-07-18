# out-zero-crc

CRC-8, CRC-16, and CRC-32 (CRC-32/ISO-HDLC) checksums via compile-time lookup
tables. Verified against the standard `"123456789"` check vectors. `#![no_std]`,
no heap allocation, no external dependencies. Part of the
[`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `crc8(data: &[u8]) -> u8`
- `crc16(data: &[u8]) -> u16`
- `crc32(data: &[u8]) -> u32` (CRC-32/ISO-HDLC, the zlib/PNG polynomial)

## Example

```rust
use out_zero_crc::crc32;

assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
