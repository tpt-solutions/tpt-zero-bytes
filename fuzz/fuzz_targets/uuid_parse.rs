#![no_main]
use libfuzzer_sys::fuzz_target;
use out_zero_uuid::Uuid;

fuzz_target!(|data: &[u8]| {
    let _ = Uuid::parse(data);
});
