#![no_main]
use libfuzzer_sys::fuzz_target;
use tpt_zero_cidr::{Ipv4Cidr, Ipv6Cidr};

fuzz_target!(|data: &[u8]| {
    let _ = Ipv4Cidr::parse(data);
    let _ = Ipv6Cidr::parse(data);
});
