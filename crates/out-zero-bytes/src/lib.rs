#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Safe byte-slice utilities: split, copy, compare, and find.
//!
//! No heap allocation, no external dependencies. All functions operate on
//! slices of `u8` and return sub-slices or counts rather than owning
//! buffers.

/// Split `data` at the first occurrence of `sep`.
///
/// Returns `(before, Some(after))` if found, or `(data, None)` if `sep` is
/// not present. `after` excludes the separator.
pub fn split_once(data: &[u8], sep: u8) -> (&[u8], Option<&[u8]>) {
    match find(data, sep) {
        Some(i) => (&data[..i], Some(&data[i + 1..])),
        None => (data, None),
    }
}

/// Split `data` at the last occurrence of `sep`.
///
/// Returns `(before, Some(after))` if found, or `(data, None)` if `sep` is
/// not present. `after` excludes the separator.
pub fn rsplit_once(data: &[u8], sep: u8) -> (&[u8], Option<&[u8]>) {
    match rfind(data, sep) {
        Some(i) => (&data[..i], Some(&data[i + 1..])),
        None => (data, None),
    }
}

/// Find the first index of `needle` in `haystack`, or `None`.
pub fn find(haystack: &[u8], needle: u8) -> Option<usize> {
    haystack.iter().position(|&b| b == needle)
}

/// Find the last index of `needle` in `haystack`, or `None`.
pub fn rfind(haystack: &[u8], needle: u8) -> Option<usize> {
    haystack.iter().rposition(|&b| b == needle)
}

/// Count occurrences of `needle` in `haystack`.
pub fn count(haystack: &[u8], needle: u8) -> usize {
    haystack.iter().filter(|&&b| b == needle).count()
}

/// Returns `true` if `haystack` starts with `prefix`.
pub fn starts_with(haystack: &[u8], prefix: &[u8]) -> bool {
    haystack.len() >= prefix.len() && &haystack[..prefix.len()] == prefix
}

/// Returns `true` if `haystack` ends with `suffix`.
pub fn ends_with(haystack: &[u8], suffix: &[u8]) -> bool {
    haystack.len() >= suffix.len() && &haystack[haystack.len() - suffix.len()..] == suffix
}

/// Compare two slices for equality (constant-time-ish, but not hardened).
pub fn equal(a: &[u8], b: &[u8]) -> bool {
    a == b
}

/// Copy `src` into `dst` starting at `dst_offset`, returning the number of
/// bytes copied (saturating at `dst` capacity).
pub fn copy_into(src: &[u8], dst: &mut [u8], dst_offset: usize) -> usize {
    let Some(tail) = dst.get_mut(dst_offset..) else {
        return 0;
    };
    let n = core::cmp::min(src.len(), tail.len());
    tail[..n].copy_from_slice(&src[..n]);
    n
}

/// Trim leading and trailing ASCII whitespace from `data`.
pub fn trim(data: &[u8]) -> &[u8] {
    let start = data
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(data.len());
    if start == data.len() {
        return &data[..0];
    }
    let end = data
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map(|i| i + 1)
        .unwrap_or(data.len());
    &data[start..end]
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn split_and_rsplit() {
        assert_eq!(split_once(b"a:b:c", b':'), (&b"a"[..], Some(&b"b:c"[..])));
        assert_eq!(split_once(b"abc", b':'), (&b"abc"[..], None));
        assert_eq!(rsplit_once(b"a:b:c", b':'), (&b"a:b"[..], Some(&b"c"[..])));
    }

    #[test]
    fn find_and_count() {
        assert_eq!(find(b"abcabc", b'c'), Some(2));
        assert_eq!(rfind(b"abcabc", b'c'), Some(5));
        assert_eq!(count(b"abcabc", b'b'), 2);
        assert_eq!(find(b"abc", b'z'), None);
    }

    #[test]
    fn prefixes_suffixes() {
        assert!(starts_with(b"hello", b"he"));
        assert!(!starts_with(b"hi", b"hello"));
        assert!(ends_with(b"hello", b"lo"));
        assert!(!ends_with(b"hi", b"hello"));
    }

    #[test]
    fn copy_and_trim() {
        let mut dst = [0u8; 10];
        assert_eq!(copy_into(b"abc", &mut dst, 2), 3);
        assert_eq!(&dst[2..5], b"abc");

        let mut dst = [0u8; 2];
        assert_eq!(copy_into(b"abc", &mut dst, 0), 2);
        assert_eq!(&dst[..], b"ab");

        assert_eq!(trim(b"  \t\nhi  "), b"hi");
        assert_eq!(trim(b"   "), b"");
    }

    proptest::proptest! {
        #[test]
        fn split_roundtrip(data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..64),
                           sep in proptest::prelude::any::<u8>()) {
            let (head, tail) = split_once(&data, sep);
            match tail {
                Some(t) => {
                    let mut joined = head.to_vec();
                    joined.push(sep);
                    joined.extend_from_slice(t);
                    prop_assert_eq!(&joined[..], &data[..]);
                }
                None => prop_assert_eq!(head, &data[..]),
            }
        }

        #[test]
        fn copy_saturates(src in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..32),
                          off in 0..16usize) {
            let mut dst = [0u8; 16];
            let n = copy_into(&src, &mut dst, off);
            let max = dst.len().saturating_sub(off);
            prop_assert!(n <= core::cmp::min(src.len(), max));
        }
    }
}
