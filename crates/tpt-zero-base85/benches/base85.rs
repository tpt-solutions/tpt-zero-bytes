use criterion::{Criterion, criterion_group, criterion_main};
use tpt_zero_base85::{decode, encode};

fn bench_base85(c: &mut Criterion) {
    let input = [0x86u8, 0x4F, 0xD2, 0x6F, 0xB5, 0x59, 0xF7, 0x5B];
    c.bench_function("base85_encode", |b| {
        b.iter(|| {
            let mut buf = [0u8; 10];
            let _ = encode(&input, &mut buf);
        })
    });
    let mut buf = [0u8; 10];
    let encoded = encode(&input, &mut buf).unwrap();
    c.bench_function("base85_decode", |b| {
        b.iter(|| {
            let mut out = [0u8; 8];
            let _ = decode(encoded.as_bytes(), &mut out);
        })
    });
}

criterion_group!(benches, bench_base85);
criterion_main!(benches);
