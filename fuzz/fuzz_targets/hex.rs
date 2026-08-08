#![no_main]
use libfuzzer_sys::fuzz_target;
use out_zero_hex::{decode, encode, Case};

fuzz_target!(|data: &[u8]| {
    let mut buf = [0u8; 1024];
    if let Ok(s) = encode(data, Case::Lower, &mut buf) {
        let mut out = [0u8; 1024];
        let _ = decode(s.as_bytes(), &mut out);
    }
});
