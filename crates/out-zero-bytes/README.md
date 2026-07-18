# out-zero-bytes

Safe byte-slice utilities: splitting, searching, comparison, and copying.
`#![no_std]`, no heap allocation, no external dependencies, no `unsafe`. Part
of the [`tpt-zero-bytes`](https://github.com/tpt-solutions/tpt-zero-bytes)
foundational layer.

## API

- `split_once(data, sep) -> (&[u8], Option<&[u8]>)`,
  `rsplit_once(data, sep) -> (&[u8], Option<&[u8]>)`
- `find(haystack, needle) -> Option<usize>`,
  `rfind(haystack, needle) -> Option<usize>`, `count(haystack, needle) -> usize`
- `starts_with(haystack, prefix) -> bool`, `ends_with(haystack, suffix) -> bool`
- `equal(a, b) -> bool`
- `copy_into(src, dst, dst_offset) -> usize`
- `trim(data) -> &[u8]` (strips leading/trailing ASCII whitespace)

## Example

```rust
use out_zero_bytes::{find, split_once, trim};

assert_eq!(find(b"hello", b'l'), Some(2));
assert_eq!(split_once(b"key=value", b'='), (&b"key"[..], Some(&b"value"[..])));
assert_eq!(trim(b"  hi \n"), b"hi");
```

## License

Licensed under either of Apache-2.0 or MIT at your option. See the
[workspace README](https://github.com/tpt-solutions/tpt-zero-bytes) for details.
