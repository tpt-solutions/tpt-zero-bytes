use tpt_zero_cidr::{Ipv4, Ipv4Cidr};

fn main() {
    let cidr = Ipv4Cidr::parse(b"192.0.2.0/24").unwrap();
    assert_eq!(cidr.network(), Ipv4::new(192, 0, 2, 0));
    assert_eq!(cidr.broadcast(), Ipv4::new(192, 0, 2, 255));
    assert!(cidr.contains(Ipv4::new(192, 0, 2, 130)));
    assert!(!cidr.contains(Ipv4::new(192, 0, 3, 1)));

    println!(
        "cidr: 192.0.2.0/24 -> network {}.{}.{}.{}, broadcast {}.{}.{}.{}, contains 192.0.2.130 = {}",
        cidr.network().octets()[0],
        cidr.network().octets()[1],
        cidr.network().octets()[2],
        cidr.network().octets()[3],
        cidr.broadcast().octets()[0],
        cidr.broadcast().octets()[1],
        cidr.broadcast().octets()[2],
        cidr.broadcast().octets()[3],
        cidr.contains(Ipv4::new(192, 0, 2, 130)),
    );
}
