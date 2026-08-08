#![cfg_attr(not(test), no_std)]

//! Safe `no_std` memory utilities.
//!
//! Includes a secure zeroing routine that uses a `volatile` write plus a
//! `compiler_fence` to prevent the optimizer from eliding the wipe. This is
//! the only crate in the workspace permitted one documented `unsafe` block.

/// Fill `buf` with the value `byte`.
pub fn set(buf: &mut [u8], byte: u8) {
    buf.fill(byte);
}

/// Copy `src` into `dst` (lengths must match in caller convention; this
/// saturates to the shorter length and returns bytes copied).
pub fn copy(src: &[u8], dst: &mut [u8]) -> usize {
    let n = core::cmp::min(src.len(), dst.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

/// Compare two slices for bitwise equality.
///
/// Note: this short-circuits on the first differing byte, so it is **not**
/// constant-time and must not be used to compare secrets. Use [`ct_eq`] for
/// that.
pub fn cmp(a: &[u8], b: &[u8]) -> bool {
    a == b
}

/// Compare two slices in constant time.
///
/// Returns `true` iff the slices have equal length and equal contents. The
/// comparison never branches on secret data, so it is safe to use on keys,
/// MACs, or passwords.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    core::hint::black_box(diff) == 0
}

/// Securely zero `buf`, preventing the compiler from optimizing the write
/// away (e.g. because `buf` is never read again before going out of scope).
///
/// This uses a volatile write through a `*mut u8` together with a
/// `compiler_fence(SeqCst)` on both sides so the store is not reordered or
/// elided. It is the single permitted `unsafe` block in the workspace.
///
/// ```
/// use tpt_zero_mem::zero;
///
/// let mut secret = [0xAAu8; 4];
/// zero(&mut secret);
/// assert_eq!(secret, [0; 4]);
/// ```
pub fn zero(buf: &mut [u8]) {
    if buf.is_empty() {
        return;
    }
    // SAFETY: `buf` is a valid, non-empty mutable slice, so `buf.as_mut_ptr()`
    // is non-null and well-aligned for `u8`. We write only within `buf`'s
    // bounds. The volatile write and compiler fence prevent elision/reorder.
    unsafe {
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        let ptr = buf.as_mut_ptr();
        let len = buf.len();
        let mut i = 0;
        while i < len {
            core::ptr::write_volatile(ptr.add(i), 0);
            i += 1;
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn set_and_copy() {
        let mut buf = [1u8; 8];
        set(&mut buf, 0);
        assert_eq!(buf, [0; 8]);

        let mut dst = [0u8; 4];
        assert_eq!(copy(&[1, 2, 3, 4], &mut dst), 4);
        assert_eq!(dst, [1, 2, 3, 4]);
    }

    #[test]
    fn zero_wipes() {
        let mut secret = [0xAAu8; 16];
        zero(&mut secret);
        assert_eq!(secret, [0; 16]);
    }

    #[test]
    fn zero_empty_is_noop() {
        let mut empty: [u8; 0] = [];
        zero(&mut empty);
    }

    #[test]
    fn ct_eq_behaves_like_equality() {
        assert!(ct_eq(b"secret", b"secret"));
        assert!(!ct_eq(b"secret", b"Secret"));
        assert!(!ct_eq(b"secret", b"secrets"));
        assert!(!ct_eq(b"", b"x"));
        assert!(ct_eq(b"", b""));
    }

    proptest::proptest! {
        #[test]
        fn zero_clears_all(data in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..128)) {
            let mut buf = data.clone();
            zero(&mut buf);
            prop_assert!(buf.iter().all(|&b| b == 0));
            prop_assert_eq!(buf.len(), data.len());
        }
    }
}
