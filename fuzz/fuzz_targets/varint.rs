#![no_main]
use libfuzzer_sys::fuzz_target;
use out_zero_varint::{decode_u64, encode_u64};

fuzz_target!(|data: &[u8]| {
    let mut value = 0u64;
    for (i, &b) in data.iter().take(8).enumerate() {
        value |= (b as u64) << (i * 8);
    }
    let mut buf = [0u8; 16];
    if let Ok(w) = encode_u64(value, &mut buf) {
        let _ = decode_u64(w);
    }
    let _ = decode_u64(data);
});
