use fernhash::{FernHasher, BuildFernHasher};
use std::{collections::HashMap, hash::Hasher};
use rand::Rng;

fn main() {
    // example 1: hashing raw bytes with fernhash
    let data = b"Hello, world!";
    let mut rng = rand::rng();
    let seed = rng.random::<u64>();
    let hash = fernhash::fernhash(data, seed);
    println!("hash of {:?} with seed {seed}: {hash}", data);

    // example 2: using the Hasher trait
    let data = b"Hello, hasher!";
    let mut hasher = FernHasher::new();
    hasher.write(data);
    let hash = hasher.finish();
    println!("hash of {:?}: {hash}", data);

    // example 3: using FernHasher in a HashMap
    let mut map: HashMap<&str, u64, BuildFernHasher> =
        HashMap::with_hasher(BuildFernHasher::new());

    map.insert("apple", 100);
    map.insert("banana", 200);

    println!("value for apple: {:?}", map.get("apple"));
    println!("value for banana: {:?}", map.get("banana"));

    // example 4: deterministic hash using a fixed seed
    let a = fernhash::fernhash(b"hello", 123);
    let b = fernhash::fernhash(b"hello", 123);
    assert_eq!(a, b, "deterministic hash of fixed seed should be equal");
    println!("check: {a} == {b}");
}