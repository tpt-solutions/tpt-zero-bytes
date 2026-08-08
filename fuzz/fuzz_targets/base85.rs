#![no_main]
use libfuzzer_sys::fuzz_target;
use tpt_zero_base85::{decode, encode};

fuzz_target!(|data: &[u8]| {
    let mut buf = [0u8; 512];
    if let Ok(s) = encode(data, &mut buf) {
        let mut out = [0u8; 512];
        let _ = decode(s.as_bytes(), &mut out);
    }
});
