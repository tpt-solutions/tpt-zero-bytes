#![no_main]
use libfuzzer_sys::fuzz_target;
use out_zero_cobs::{decode, encode};

fuzz_target!(|data: &[u8]| {
    let mut buf = [0u8; 1024];
    if let Ok(enc) = encode(data, &mut buf) {
        let mut out = [0u8; 1024];
        let _ = decode(enc, &mut out);
    }
});
