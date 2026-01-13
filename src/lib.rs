//! # fernhash
//! fernhash is a simple, fast, non-cryptographic, SIMD-optimized hash function implemented in Rust.
//! It is suitable for hash maps, checksums, and your general data needs.
//!
//! > ⚠️ Warning! Fernhash is **not cryptographically secure**. Do
//! > not use it for passwords, signatures, or any cryptographic
//! > purposes.
//!
//! ## Features
//! - Optimized for small and large inputs
//! - On x86_64, SIMD accelerated with AVX2
//! - Support for custom seeds
//! - Implements `std::hash::Hasher` and `BuildHasher`
//! - Useful for `HashMap`/`HashSet` key hashing

mod hash;

#[cfg(test)]
mod tests;

use std::hash::{BuildHasher, Hasher};
use rand::Rng;

/// Hash a slice of bytes with a 64-bit seed.
///
/// This function selects the best possible backend:
/// - small input path for ≤ 16 bytes
/// - AVX2 when supported
/// - otherwise, scalar fallback
#[inline]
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

/// A stateful hasher implementing [`std::hash::Hasher`].
///
/// Calls to [`write`] will re-hash the input using the previous state
/// as the seed, suitable for incremental hashing. Calling [`finish`] will
/// return the hash.
/// # Example
/// ```
/// use fernhash::FernHasher;
/// use std::hash::Hasher;
///
/// let mut h = FernHasher::new();
/// h.write(b"hello");
/// h.write(b"world");
/// let hash = h.finish();
/// ```
#[derive(Clone)]
pub struct FernHasher {
    state: u64,
}

impl FernHasher {
    /// Create a new hasher with a random seed. This is suitable to
    /// avoid collision attacks.
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let seed = rng.random::<u64>();

        Self { state: seed, }
    }

    /// Create a hasher with an explicit seed. Useful for checksums and
    /// reproducible hashing.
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
    /// Hash additional bytes into the state.
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        self.state = fernhash(bytes, self.state);
    }

    /// Return the final hash value from the state.
    #[inline]
    fn finish(&self) -> u64 {
        self.state
    }
}

/// A [`BuildHasher`] for building [`FernHasher`] instances.
///
/// This can be used with `HashMap` and `HashSet`.
/// # Example
/// ```
/// use fernhash::BuildFernHasher;
/// use std::collections::HashMap;
///
/// let map: HashMap<u64, u64, BuildFernHasher> =
///     HashMap::with_hasher(BuildFernHasher::new());
/// ```
#[derive(Clone)]
pub struct BuildFernHasher {
    seed: u64,
}

impl BuildFernHasher {
    /// Create a builder with a random seed.
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let seed = rng.random::<u64>();

        Self { seed, }
    }

    /// Create a builder with an explicit seed.
    pub fn with_seed(seed: u64) -> Self {
        Self { seed, }
    }
}

impl BuildHasher for BuildFernHasher {
    type Hasher = FernHasher;

    /// Build a new [`FernHasher`] using the stored seed.
    #[inline]
    fn build_hasher(&self) -> Self::Hasher {
        FernHasher::with_seed(self.seed)
    }
}