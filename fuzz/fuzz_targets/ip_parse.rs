#![no_main]
use libfuzzer_sys::fuzz_target;
use out_zero_ip::{Ipv4, Ipv6};

fuzz_target!(|data: &[u8]| {
    let _ = Ipv4::parse(data);
    let _ = Ipv6::parse(data);
});
