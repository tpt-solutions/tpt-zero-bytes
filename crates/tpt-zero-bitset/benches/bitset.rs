use criterion::{Criterion, criterion_group, criterion_main};
use tpt_zero_bitset::BitSet;

fn bench_bitset(c: &mut Criterion) {
    let mut bits = BitSet::<1024>::new();
    c.bench_function("bitset_set_test", |b| {
        b.iter(|| {
            bits.set(512);
            bits.test(512)
        })
    });
    c.bench_function("bitset_iter_set", |b| {
        let mut bits = BitSet::<1024>::new();
        for i in 0..1024 {
            bits.set(i);
        }
        b.iter(|| bits.iter_set().count())
    });
}

criterion_group!(benches, bench_bitset);
criterion_main!(benches);
