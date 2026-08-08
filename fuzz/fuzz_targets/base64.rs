#![no_main]
use libfuzzer_sys::fuzz_target;
use out_zero_base64::{decode, encode, Alphabet};

fuzz_target!(|data: &[u8]| {
    let mut buf = [0u8; 1024];
    if let Ok(s) = encode(data, Alphabet::Standard, &mut buf) {
        let mut out = [0u8; 1024];
        let _ = decode(s.as_bytes(), Alphabet::Standard, &mut out);
    }
});
