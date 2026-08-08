use criterion::{Criterion, criterion_group, criterion_main};
use tpt_zero_bloom::Bloom;

fn bench_bloom(c: &mut Criterion) {
    c.bench_function("bloom_insert", |b| {
        let mut bloom = Bloom::<1024, 4>::new();
        b.iter(|| bloom.insert(b"bench-input"))
    });
    c.bench_function("bloom_contains", |b| {
        let mut bloom = Bloom::<1024, 4>::new();
        bloom.insert(b"bench-input");
        b.iter(|| bloom.contains(b"bench-input"))
    });
}

criterion_group!(benches, bench_bloom);
criterion_main!(benches);
