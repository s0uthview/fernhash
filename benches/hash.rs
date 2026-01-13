use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use fernhash::fernhash;

fn bench_small(c: &mut Criterion) {
    let data = b"hello";
    let seed = 42u64;

    c.bench_function("fernhash_small", |b| {
        b.iter(|| {
            fernhash(black_box(data), black_box(seed))
        });
    });
}

fn bench_medium(c: &mut Criterion) {
    let data = vec![0u8; 1024]; // 1 kb
    let seed = 123u64;

    c.bench_function("fernhash_medium", |b| {
        b.iter(|| {
            fernhash(black_box(&data), black_box(seed))
        });
    });
}

fn bench_large(c: &mut Criterion) {
    let data = vec![42u8; 16_384]; // 16 kb
    let seed = 999u64;

    c.bench_function("fernhash_large", |b| {
        b.iter(|| {
            fernhash(black_box(&data), black_box(seed))
        });
    });
}

fn bench_repeated(c: &mut Criterion) {
    let data = vec![0xABu8; 10_000]; // repeated pattern
    let seed = 0u64;

    c.bench_function("fernhash_repeated", |b| {
        b.iter(|| {
            fernhash(black_box(&data), black_box(seed))
        });
    });
}

criterion_group!(
    benches,
    bench_small,
    bench_medium,
    bench_large,
    bench_repeated,
);
criterion_main!(benches);