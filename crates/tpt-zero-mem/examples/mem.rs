use tpt_zero_mem::{copy, set, zero};

fn main() {
    let mut secret = [1u8, 2, 3, 4];
    set(&mut secret, 0xFF);
    assert_eq!(secret, [0xFF; 4]);

    let mut dst = [0u8; 4];
    assert_eq!(copy(&[9, 8, 7, 6], &mut dst), 4);
    assert_eq!(dst, [9, 8, 7, 6]);

    zero(&mut secret);
    assert_eq!(secret, [0u8; 4]);

    println!("mem: set/fill, copy, and secure zero all behave as expected");
}
