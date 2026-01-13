use criterion::{Criterion, criterion_group, criterion_main};
use std::{hash::Hasher, hint::black_box};
use xxhash_rust::xxh3::xxh3_64;
use fernhash::FernHasher;
use fxhash::FxHasher;
use ahash::AHasher;
use rand::Rng;

fn bench_hashes(c: &mut Criterion) {
    let mut rng = rand::rng();
    let data: Vec<u8> = (0..1024)
        .map(|_| rng.random())
        .collect(); // 1 kb random buffer

    c.bench_function("fernhash_1kb", |b| {
        b.iter(|| {
            let mut h = FernHasher::default();
            h.write(black_box(&data));
            h.finish()
        })
    });

    c.bench_function("fxhash_1kb", |b| {
        b.iter(|| {
            let mut h = FxHasher::default();
            h.write(black_box(&data));
            h.finish()
        });
    });

    c.bench_function("ahash_1kb", |b| {
        b.iter(|| {
            let mut h = AHasher::default();
            h.write(black_box(&data));
            h.finish()
        });
    });

    c.bench_function("xxh3_64_1kb", |b| {
        b.iter(|| {
            xxh3_64(&data)
        });
    });
}

criterion_group!(benches, bench_hashes);
criterion_main!(benches);