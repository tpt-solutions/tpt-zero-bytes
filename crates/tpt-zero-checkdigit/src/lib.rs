#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! Identifier check-digit algorithms in pure `core`: Luhn (mod 10),
//! ISBN-10 (mod 11), ISBN-13 / EAN-13 / UPC-A (mod 10, alternating
//! weights), and ISO/IEC 7064 MOD 11-2 and MOD 37-2. No heap, no
//! external dependencies.
//!
//! Each scheme exposes `compute_check_digit(data)` — returning the check
//! digit as a `u8` or `char` — and `validate(full)` — checking a complete
//! string (data + check digit) for validity.

/// Errors returned by check-digit routines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The input contained a character invalid for the scheme.
    InvalidCharacter,
    /// The input length was invalid (e.g. empty).
    InvalidLength,
}

/// Luhn (mod 10) check digit for a numeric string slice (`&[u8]`, ASCII
/// digits). Returns the single check digit (0–9).
///
/// Reference: `compute_check_digit(b"1234") == 4` (`12344` is valid).
pub fn luhn_compute_check_digit(data: &[u8]) -> Result<u8, Error> {
    if data.is_empty() {
        return Err(Error::InvalidLength);
    }
    let mut sum = 0i32;
    let mut alt = true;
    let mut i = data.len();
    while i > 0 {
        i -= 1;
        let d = digit(data[i])?;
        let mut v = d as i32;
        if alt {
            v *= 2;
            if v > 9 {
                v -= 9;
            }
        }
        sum += v;
        alt = !alt;
    }
    let cd = (10 - (sum % 10)) % 10;
    Ok(cd as u8)
}

/// Validate a complete Luhn number (including its check digit).
///
/// Reference: `luhn_validate(b"79927398713")` is `true`.
///
/// ```
/// use tpt_zero_checkdigit::{gtin_compute_check_digit, isbn10_validate, luhn_validate};
///
/// assert!(luhn_validate(b"79927398713").unwrap());
/// assert!(isbn10_validate(b"0306406152").unwrap());
/// assert_eq!(gtin_compute_check_digit(b"978030640615").unwrap(), b'7');
/// ```
pub fn luhn_validate(full: &[u8]) -> Result<bool, Error> {
    if full.is_empty() {
        return Err(Error::InvalidLength);
    }
    let cd = luhn_compute_check_digit(&full[..full.len() - 1])?;
    Ok(cd == digit(full[full.len() - 1])?)
}

/// ISBN-10 check digit (mod 11, weights 10..1, `X` for 10).
///
/// Reference: `isbn10_compute_check_digit(b"030640615") == b'2'`.
pub fn isbn10_compute_check_digit(data: &[u8]) -> Result<u8, Error> {
    if data.len() != 9 {
        return Err(Error::InvalidLength);
    }
    let mut sum = 0u32;
    for (i, &b) in data.iter().enumerate() {
        let d = digit(b)? as u32;
        sum += d * (10 - i as u32);
    }
    let cd = (11 - (sum % 11)) % 11;
    Ok(if cd == 10 { b'X' } else { b'0' + cd as u8 })
}

/// Validate a complete ISBN-10 (9 digits + check digit, where the check
/// digit may be `X`/`x`).
///
/// Reference: `isbn10_validate(b"0306406152")` is `true`.
pub fn isbn10_validate(full: &[u8]) -> Result<bool, Error> {
    if full.len() != 10 {
        return Err(Error::InvalidLength);
    }
    let data = &full[..9];
    let expected = isbn10_compute_check_digit(data)?;
    let last = full[9];
    let last = if last == b'x' { b'X' } else { last };
    Ok(last == expected)
}

/// GTIN / ISBN-13 / EAN-13 / UPC-A check digit (mod 10, weights 1 & 3
/// alternating from the right). `data` is the payload (without check digit).
///
/// Reference: `isbn13_compute_check_digit(b"978030640615") == b'7'`.
pub fn gtin_compute_check_digit(data: &[u8]) -> Result<u8, Error> {
    if data.is_empty() {
        return Err(Error::InvalidLength);
    }
    let mut sum = 0u32;
    let mut weight = 3u32;
    let mut i = data.len();
    while i > 0 {
        i -= 1;
        let d = digit(data[i])? as u32;
        sum += d * weight;
        weight = if weight == 3 { 1 } else { 3 };
    }
    let cd = (10 - (sum % 10)) % 10;
    Ok(b'0' + cd as u8)
}

/// Validate a complete GTIN/ISBN-13/EAN-13/UPC-A string (payload + check
/// digit).
///
/// Reference: `isbn13_validate(b"9780306406157")` is `true`.
pub fn gtin_validate(full: &[u8]) -> Result<bool, Error> {
    if full.is_empty() {
        return Err(Error::InvalidLength);
    }
    let data = &full[..full.len() - 1];
    let expected = gtin_compute_check_digit(data)?;
    Ok(full[full.len() - 1] == expected)
}

const MOD11_ALPHABET: &[u8; 11] = b"0123456789X";
const MOD37_ALPHABET: &[u8; 37] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ*";

/// ISO/IEC 7064 MOD 11-2 check character for a numeric string. The check
/// character is one of `0-9` or `X`.
///
/// Uses the "pure system" recurrence `(sum * 2 + value) mod 12` over the
/// data; a full code (data + check) yields `1`.
///
/// Reference: `mod11_2_compute_check_digit(b"0794") == b'0'`.
pub fn mod11_2_compute_check_digit(data: &[u8]) -> Result<u8, Error> {
    if data.is_empty() {
        return Err(Error::InvalidLength);
    }
    let mut sum = 0u32;
    for &b in data {
        let v = digit(b)? as u32;
        sum = (sum * 2 + v) % 11;
    }
    let x = (sum * 2) % 11;
    let cd = (12 - x) % 11;
    Ok(MOD11_ALPHABET[cd as usize])
}

/// Validate a complete ISO/IEC 7064 MOD 11-2 code.
///
/// Reference: `mod11_2_validate(b"07940")` is `true`.
pub fn mod11_2_validate(full: &[u8]) -> Result<bool, Error> {
    if full.is_empty() {
        return Err(Error::InvalidLength);
    }
    let mut sum = 0u32;
    for &b in full {
        let idx = MOD11_ALPHABET
            .iter()
            .position(|&c| c == b)
            .ok_or(Error::InvalidCharacter)?;
        sum = (sum * 2 + idx as u32) % 11;
    }
    Ok(sum == 1)
}

/// ISO/IEC 7064 MOD 37-2 check character for an alphanumeric string
/// (`0-9`, `A-Z`). The check character is one of `0-9`, `A-Z`, or `*`.
///
/// Reference: `mod37_2_compute_check_digit(b"G123489654321") == b'Y'`.
pub fn mod37_2_compute_check_digit(data: &[u8]) -> Result<u8, Error> {
    if data.is_empty() {
        return Err(Error::InvalidLength);
    }
    let mut sum = 0u32;
    for &b in data {
        let idx = MOD37_ALPHABET
            .iter()
            .position(|&c| c == b)
            .ok_or(Error::InvalidCharacter)?;
        sum = (sum * 2 + idx as u32) % 37;
    }
    let x = (sum * 2) % 37;
    let cd = (38 - x) % 37;
    Ok(MOD37_ALPHABET[cd as usize])
}

/// Validate a complete ISO/IEC 7064 MOD 37-2 code.
///
/// Reference: `mod37_2_validate(b"G123489654321Y")` is `true`.
pub fn mod37_2_validate(full: &[u8]) -> Result<bool, Error> {
    if full.is_empty() {
        return Err(Error::InvalidLength);
    }
    let mut sum = 0u32;
    for &b in full {
        let idx = MOD37_ALPHABET
            .iter()
            .position(|&c| c == b)
            .ok_or(Error::InvalidCharacter)?;
        sum = (sum * 2 + idx as u32) % 37;
    }
    Ok(sum == 1)
}

fn digit(b: u8) -> Result<u8, Error> {
    if b.is_ascii_digit() {
        Ok(b - b'0')
    } else {
        Err(Error::InvalidCharacter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luhn_reference() {
        assert_eq!(luhn_compute_check_digit(b"1234").unwrap(), 4);
        assert!(luhn_validate(b"12344").unwrap());
        assert!(luhn_validate(b"79927398713").unwrap());
        assert!(!luhn_validate(b"79927398714").unwrap());
    }

    #[test]
    fn isbn10_reference() {
        assert_eq!(isbn10_compute_check_digit(b"030640615").unwrap(), b'2');
        assert!(isbn10_validate(b"0306406152").unwrap());
        assert_eq!(isbn10_compute_check_digit(b"156881111").unwrap(), b'X');
        assert!(isbn10_validate(b"156881111X").unwrap());
    }

    #[test]
    fn isbn13_reference() {
        assert_eq!(gtin_compute_check_digit(b"978030640615").unwrap(), b'7');
        assert!(gtin_validate(b"9780306406157").unwrap());
    }

    #[test]
    fn mod11_2_reference() {
        assert_eq!(mod11_2_compute_check_digit(b"0794").unwrap(), b'0');
        assert!(mod11_2_validate(b"07940").unwrap());
        assert!(!mod11_2_validate(b"07941").unwrap());
    }

    #[test]
    fn mod11_2_x_check_digit() {
        assert_eq!(mod11_2_compute_check_digit(b"079").unwrap(), b'X');
        assert!(mod11_2_validate(b"079X").unwrap());
    }

    #[test]
    fn mod37_2_reference() {
        assert_eq!(mod37_2_compute_check_digit(b"G123489654321").unwrap(), b'Y');
        assert!(mod37_2_validate(b"G123489654321Y").unwrap());
    }

    #[test]
    fn errors() {
        assert_eq!(luhn_compute_check_digit(b""), Err(Error::InvalidLength));
        assert_eq!(
            luhn_compute_check_digit(b"12a4"),
            Err(Error::InvalidCharacter)
        );
        assert_eq!(
            isbn10_compute_check_digit(b"123"),
            Err(Error::InvalidLength)
        );
        assert_eq!(
            mod37_2_compute_check_digit(b"lower"),
            Err(Error::InvalidCharacter)
        );
    }
}
