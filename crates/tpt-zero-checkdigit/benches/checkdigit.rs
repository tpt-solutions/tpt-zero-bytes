use criterion::{Criterion, criterion_group, criterion_main};
use tpt_zero_checkdigit::{gtin_compute_check_digit, luhn_validate};

fn bench_checkdigit(c: &mut Criterion) {
    c.bench_function("checkdigit_luhn_validate", |b| {
        b.iter(|| luhn_validate(b"79927398713"))
    });
    c.bench_function("checkdigit_gtin_compute", |b| {
        b.iter(|| gtin_compute_check_digit(b"978030640615"))
    });
}

criterion_group!(benches, bench_checkdigit);
criterion_main!(benches);
