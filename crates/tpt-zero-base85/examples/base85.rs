use tpt_zero_base85::{decode, encode, encoded_len};

fn main() {
    let input = [0x86u8, 0x4F, 0xD2, 0x6F, 0xB5, 0x59, 0xF7, 0x5B];
    let mut buf = [0u8; 10];
    let encoded = encode(&input, &mut buf).unwrap();
    println!("base85: {encoded}");
    assert_eq!(encoded, "HelloWorld");

    let mut out = [0u8; 8];
    let decoded = decode(encoded.as_bytes(), &mut out).unwrap();
    assert_eq!(decoded, &input[..]);
    println!(
        "base85: round-trip OK ({} encoded bytes)",
        encoded_len(input.len())
    );
}
