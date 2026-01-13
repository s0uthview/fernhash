use super::*;
use std::collections::{HashMap, HashSet};

#[test]
fn test_empty() {
    let seed = 42;
    let a = fernhash(&[], seed);
    let b = fernhash(&[], seed);

    assert_eq!(a, b, "empty data should produce a deterministic hash");
}

#[test]
fn test_variation() {
    let data = b"test data";
    let a = fernhash(data, 0);
    let b = fernhash(data, 1);

    assert_ne!(a, b, "different seeds must produce different hashes");
}

#[test]
fn test_consistency() {
    let data = b"some data";
    let seed = 123;
    let a = fernhash(data, seed);
    let b = fernhash(data, seed);

    assert_eq!(a, b, "hashing the same data twice must be identical");
}

#[test]
fn test_small() {
    let a = fernhash(b"hello", 0);
    let b = fernhash(b"hello", 1);
    let c = fernhash(b"hellp", 0);

    assert_ne!(a, b);
    assert_ne!(a, c);
}

#[test]
fn test_huge() {
    let data = vec![0xABu8; 10_000];
    let seed = 42;
    let hash = fernhash(&data, seed);

    assert_ne!(hash, 0, "large input should produce non-zero hash");
}

#[test]
fn test_hashmap() {
    let mut map: HashMap<&str, u64, BuildFernHasher> = HashMap::with_hasher(BuildFernHasher::new());

    map.insert("a", 1);
    map.insert("b", 2);

    assert_eq!(map.get("a"), Some(&1));
    assert_eq!(map.get("b"), Some(&2));
}

#[test]
fn test_no_collision_small() {
    let seed = 0;
    let mut seen = HashSet::new();

    for i in 0..=255u8 {
        let data = [i; 3];
        let h = fernhash(&data, seed);

        assert!(seen.insert(h), "collision detected for small set");
    }
}
