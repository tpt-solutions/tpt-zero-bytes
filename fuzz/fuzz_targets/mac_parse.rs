#![no_main]
use libfuzzer_sys::fuzz_target;
use out_zero_mac::Mac;

fuzz_target!(|data: &[u8]| {
    let _ = Mac::parse(data);
});
