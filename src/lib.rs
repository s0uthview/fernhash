mod hash;

use std::hash::{BuildHasher, Hasher};
use rand::Rng;

pub fn fernhash(data: &[u8], seed: u64) -> u64 {
    if data.len() <= 16 {
        return hash::small(data, seed);
    }

    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            unsafe {
                return hash::avx2(data, seed);
            }
        }
    }

    hash::large_scalar(data, seed)
}

#[derive(Clone)]
pub struct FernHasher {
    state: u64,
}

impl FernHasher {
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let seed = rng.random::<u64>();

        Self { state: seed, }
    }

    pub fn with_seed(seed: u64) -> Self {
        Self { state: seed, }
    }
}

impl Default for FernHasher {
    fn default() -> Self {
        FernHasher::new()
    }
}

impl Hasher for FernHasher {
    fn write(&mut self, bytes: &[u8]) {
        self.state = fernhash(bytes, self.state);
    }

    fn finish(&self) -> u64 {
        self.state
    }
}

#[derive(Clone)]
pub struct BuildFernHasher {
    seed: u64,
}

impl BuildFernHasher {
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let seed = rng.random::<u64>();

        Self { seed, }
    }

    pub fn with_seed(seed: u64) -> Self {
        Self { seed, }
    }
}

impl BuildHasher for BuildFernHasher {
    type Hasher = FernHasher;

    fn build_hasher(&self) -> Self::Hasher {
        FernHasher::with_seed(self.seed)
    }
}

#[cfg(test)]
mod tests {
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

        assert_eq!(hash, expected, "hash of 1k buffer did not match expected value");
    }

    #[test]
    fn test_hashmap() {
        let mut map: HashMap<&str, u64, BuildFernHasher> = HashMap::with_hasher(BuildFernHasher::new());

        map.insert("a", 1);
        map.insert("b", 2);

        assert_eq!(map.get("a"), Some(&1));
        assert_eq!(map.get("b"), Some(&2));
    }
}