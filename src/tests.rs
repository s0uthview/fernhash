use super::*;
use std::collections::HashMap;

#[test]
fn test_small() {
    let h1 = fernhash(b"hello", 0);
    let h2 = fernhash(b"hello", 1);
    let h3 = fernhash(b"hellp", 0);

    assert_ne!(h1, h2);
    assert_ne!(h1, h3);
}

#[test]
fn test_large() {
    let expected: u64 = 0xc8e6e7b98fbc396f;
    let data = vec![42u8; 1024];
    let seed = 123u64;
    let hash = fernhash(&data, seed);

    assert_eq!(
        hash, expected,
        "hash of 1k buffer did not match expected value"
    );
}

#[test]
fn test_hashmap() {
    let mut map: HashMap<&str, u64, BuildFernHasher> = HashMap::with_hasher(BuildFernHasher::new());

    map.insert("a", 1);
    map.insert("b", 2);

    assert_eq!(map.get("a"), Some(&1));
    assert_eq!(map.get("b"), Some(&2));
}
