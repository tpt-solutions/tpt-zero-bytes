use tpt_zero_bloom::Bloom;

fn main() {
    let mut filter = Bloom::<1024, 4>::new();
    filter.insert(b"apple");
    filter.insert(b"banana");
    assert!(filter.contains(b"apple"));
    assert!(filter.contains(b"banana"));
    // A freshly added item is always reported present; an absent item is
    // usually reported absent (false positives are possible, as with any
    // Bloom filter).
    println!(
        "bloom: apple present = {}, banana present = {}",
        filter.contains(b"apple"),
        filter.contains(b"banana")
    );
    filter.clear();
    assert!(!filter.contains(b"apple"));
    println!(
        "bloom: cleared, apple present = {}",
        filter.contains(b"apple")
    );
}
