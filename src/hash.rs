use std::ptr;

#[inline(always)]
fn mix(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x
}

#[inline(always)]
pub fn small(data: &[u8], seed: u64) -> u64 {
    let mut hash = seed ^ (data.len() as u64);

    unsafe {
        let ptr = data.as_ptr();

        if data.len() >= 8 {
            let a = ptr::read_unaligned(ptr as *const u64);
            let b = ptr::read_unaligned(ptr.add(data.len() - 8) as *const u64);

            hash ^= mix(a);
            hash = hash.wrapping_mul(0xa0761d6478bd642f);
            hash ^= mix(b);
        } else if data.len() > 0 {
            let mut t = 0u64;
            std::ptr::copy_nonoverlapping(ptr, &mut t as *mut u64 as *mut u8, data.len());

            hash ^= mix(t);
        }
    }

    mix(hash)
}

pub fn large_scalar(data: &[u8], seed: u64) -> u64 {
    let mut a0 = seed ^ 0xa0761d6478bd642f;
    let mut a1 = seed ^ 0xe7037ed1a0b428db;
    let mut a2 = seed ^ 0x8ebc6af09c88c6e3;
    let mut a3 = seed ^ 0x589965cc75374cc3;

    let len = data.len();

    let mut i = 0;

    unsafe {
        let ptr = data.as_ptr();
        let end = ptr.add(len);

        while ptr.add(i + 32) <= end {
            let p0 = ptr::read_unaligned(ptr.add(i) as *const u64);
            let p1 = ptr::read_unaligned(ptr.add(i + 8) as *const u64);
            let p2 = ptr::read_unaligned(ptr.add(i + 16) as *const u64);
            let p3 = ptr::read_unaligned(ptr.add(i + 24) as *const u64);

            a0 = a0.wrapping_add(mix(p0));
            a1 ^= mix(p1);
            a2 = a2.wrapping_add(mix(p2));
            a3 ^= mix(p3);

            i += 32;
        }

        while i + 8 <= len {
            let p = ptr::read_unaligned(ptr.add(i) as *const u64);
            a0 = a0.wrapping_add(mix(p));

            i += 8;
        }

        if i < len {
            let mut t = 0u64;
            std::ptr::copy_nonoverlapping(ptr.add(i), &mut t as *mut u64 as *mut u8, len - i);

            a0 ^= mix(t);
        }
    }

    mix(a0 ^ a1 ^ a2 ^ a3)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn avx2(data: &[u8], seed: u64) -> u64 {
    use std::arch::x86_64::*;

    const A0_INIT: i64 = 0xa0761d6478bd642f_u64 as i64;
    const A1_INIT: i64 = 0xe7037ed1a0b428db_u64 as i64;
    const A2_INIT: i64 = 0x8ebc6af09c88c6e3_u64 as i64;
    const A3_INIT: i64 = 0x589965cc75374cc3_u64 as i64;

    let mut a0 = _mm256_set1_epi64x(seed as i64 ^ A0_INIT);
    let mut a1 = _mm256_set1_epi64x(seed as i64 ^ A1_INIT);
    let mut a2 = _mm256_set1_epi64x(seed as i64 ^ A2_INIT);
    let mut a3 = _mm256_set1_epi64x(seed as i64 ^ A3_INIT);

    let len = data.len();
    let mut i = 0;
    let ptr = data.as_ptr();

    while i + 32 <= len {
        let vec = unsafe { _mm256_loadu_si256(ptr.add(i) as *const __m256i) };

        a0 = _mm256_add_epi64(a0, vec);
        a1 = _mm256_xor_si256(a1, vec);
        a2 = _mm256_add_epi64(a2, vec);
        a3 = _mm256_xor_si256(a3, vec);

        i += 32;
    }

    let mut t0 = 0u64;
    let mut t1 = 0u64;
    let mut t2 = 0u64;
    let mut t3 = 0u64;

    for j in i..len {
        let b = unsafe { *ptr.add(j) as u64 };

        match (j - i) % 4 {
            0 => t0 |= b << (8 * ((j - i) / 4)),
            1 => t1 |= b << (8 * ((j - i) / 4)),
            2 => t2 |= b << (8 * ((j - i) / 4)),
            3 => t3 |= b << (8 * ((j - i) / 4)),
            _ => unreachable!(),
        }
    }

    let tvec = _mm256_set_epi64x(t3 as i64, t2 as i64, t1 as i64, t0 as i64);
    a0 = _mm256_add_epi64(a0, tvec);

    let acc = _mm256_xor_si256(_mm256_xor_si256(a0, a1), _mm256_xor_si256(a2, a3));
    let arr: [i64; 4] = unsafe { std::mem::transmute(acc) };

    let mut hash = 0u64;

    for &v in arr.iter() {
        hash ^= mix(v as u64);
    }

    hash
}