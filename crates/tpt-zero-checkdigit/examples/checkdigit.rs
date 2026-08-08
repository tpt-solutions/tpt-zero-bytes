use tpt_zero_checkdigit::{gtin_compute_check_digit, isbn10_validate, luhn_validate};

fn main() {
    assert!(luhn_validate(b"79927398713").unwrap());
    assert!(isbn10_validate(b"0306406152").unwrap());
    let cd = gtin_compute_check_digit(b"978030640615").unwrap();

    println!(
        "checkdigit: Luhn(79927398713) valid = {}",
        luhn_validate(b"79927398713").unwrap()
    );
    println!(
        "checkdigit: ISBN-10(0306406152) valid = {}",
        isbn10_validate(b"0306406152").unwrap()
    );
    println!(
        "checkdigit: EAN-13 check digit for 978030640615 = {}",
        cd as char
    );
}
