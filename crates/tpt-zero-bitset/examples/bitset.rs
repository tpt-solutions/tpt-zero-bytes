use tpt_zero_bitset::BitSet;

fn main() {
    let mut bits = BitSet::<128>::new();
    bits.set(3);
    bits.set(64);
    assert!(bits.test(3));
    assert!(bits.test(64));
    assert_eq!(bits.count(), 2);

    print!("bitset: {} bits set, at indices", bits.count());
    for i in bits.iter_set() {
        print!(" {i}");
    }
    println!();

    bits.clear(3);
    assert!(!bits.test(3));
    assert!(bits.test(64));
    println!("bitset: after clearing bit 3, count = {}", bits.count());
}
