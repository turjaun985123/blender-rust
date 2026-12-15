//! Hashing, packing, sorting and fast-math helpers for mikktspace.
//!
//! Own-word Rust mirror of `intern/mikktspace/mikk_util.hh`
//! (SPDX: Apache-2.0, 2022-2023 Blender Authors). All constants and
//! hash multipliers verified against the original. Self-contained:
//! carries a minimal local `Float3` stand-in (see `mikk_float3.hh`).

use std::sync::atomic::{AtomicU32, Ordering};

pub const ORIGINAL_PATH: &str = "intern/mikktspace/mikk_util.hh";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";

/// pi as f32 (`M_PI_F` in the original).
pub const M_PI_F: f32 = 3.1415926535897932;

/// Minimal stand-in for `mikk::float3`, only what this file needs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// True when `|f|` exceeds the smallest positive normal float
/// (`FLT_MIN`); denormals and zero count as zero.
pub fn not_zero(f: f32) -> bool {
    f.abs() > f32::MIN_POSITIVE
}

/// Packs a 2-bit vertex index and a 30-bit face index into one word.
pub fn pack_index(face: u32, vert: u32) -> u32 {
    debug_assert_eq!(vert & 0x3, vert);
    (face << 2) | (vert & 0x3)
}

/// Inverse of [`pack_index`]: returns `(face, vert)`.
pub fn unpack_index(index: u32) -> (u32, u32) {
    (index >> 2, index & 0x3)
}

/// Fast approximate `acos` (from Cycles' fast-math header).
/// Polynomial fit, max error about 4.52e-05 over the domain;
/// input is clamped by construction, denormals are crushed.
pub fn fast_acosf(x: f32) -> f32 {
    let f = x.abs();
    let m = if f < 1.0 { 1.0 - (1.0 - f) } else { 1.0 };
    let a = (1.0 - m).sqrt()
        * (1.5707963267 + m * (-0.213300989 + m * (0.077980478 + m * -0.02164095)));
    if x < 0.0 {
        M_PI_F - a
    } else {
        a
    }
}

pub fn rotl(x: u32, k: u32) -> u32 {
    x.rotate_left(k)
}

/// Bob Jenkins' lookup3-style hash of three words, as trimmed in
/// the original: seed `0xdeadbeef + (2 << 2) + 13`, four mix rounds,
/// returns the `c` lane. All arithmetic wraps.
pub fn hash_uint3(kx: u32, ky: u32, kz: u32) -> u32 {
    let seed = 0xdeadbeefu32.wrapping_add((2 << 2) + 13);
    let (mut a, mut b, mut c) = (seed, seed, seed);
    c = c.wrapping_add(kz);
    b = b.wrapping_add(ky);
    a = a.wrapping_add(kx);
    c = (c ^ b).wrapping_sub(rotl(b, 14));
    a = (a ^ c).wrapping_sub(rotl(c, 11));
    b = (b ^ a).wrapping_sub(rotl(a, 25));
    c = (c ^ b).wrapping_sub(rotl(b, 16));
    c
}

/// Cheap multiplicative hash (classic spatial-hash primes).
pub fn hash_uint3_fast(x: u32, y: u32, z: u32) -> u32 {
    (x.wrapping_mul(73856093)) ^ (y.wrapping_mul(19349663)) ^ (z.wrapping_mul(83492791))
}

pub fn float_as_uint(v: f32) -> u32 {
    v.to_bits()
}
pub fn uint_as_float(v: u32) -> f32 {
    f32::from_bits(v)
}

pub fn hash_float3_fast(x: f32, y: f32, z: f32) -> u32 {
    hash_uint3_fast(float_as_uint(x), float_as_uint(y), float_as_uint(z))
}

/// Hash of three vectors (position, normal, texcoord of a vertex):
/// fast hash per vector, then the strong hash over the three.
pub fn hash_float3x3(x: Float3, y: Float3, z: Float3) -> u32 {
    hash_uint3(
        hash_float3_fast(x.x, x.y, x.z),
        hash_float3_fast(y.x, y.y, y.z),
        hash_float3_fast(z.x, z.y, z.z),
    )
}

/// LSD radix sort by an integer key, byte pass by byte pass,
/// ping-ponging between `data` and the equally sized scratch
/// `data2`. Stable: equal keys keep their input order. After an
/// even number of passes the result is back in `data`; the key
/// width here is fixed to the two widths the original instantiates
/// (even byte counts), so callers pick `radixsort` (u32) or
/// `radixsort_u64`. The original's bin layout (257 bins, counts
/// shifted by one, prefix over `2..256`) is preserved.
fn radixsort_impl<T: Clone>(data: &mut Vec<T>, data2: &mut Vec<T>, passes: usize, key: impl Fn(&T) -> u64) {
    debug_assert_eq!(data.len(), data2.len());
    debug_assert_eq!(passes % 2, 0);
    let mut bins = vec![[0usize; 257]; passes];
    for item in data.iter() {
        let k = key(item);
        for (pass, bin) in bins.iter_mut().enumerate() {
            bin[(((k >> (8 * pass)) & 0xff) as usize) + 1] += 1;
        }
    }
    for bin in bins.iter_mut() {
        for i in 2..256 {
            bin[i] += bin[i - 1];
        }
    }
    for pass in 0..passes {
        let shift = 8 * pass;
        for item in data.iter() {
            let pos = &mut bins[pass][((key(item) >> shift) & 0xff) as usize];
            data2[*pos] = item.clone();
            *pos += 1;
        }
        std::mem::swap(data, data2);
    }
}

pub fn radixsort<T: Clone>(data: &mut Vec<T>, data2: &mut Vec<T>, get_key: impl Fn(&T) -> u32) {
    radixsort_impl(data, data2, 4, |item| u64::from(get_key(item)));
}

pub fn radixsort_u64<T: Clone>(data: &mut Vec<T>, data2: &mut Vec<T>, get_key: impl Fn(&T) -> u64) {
    radixsort_impl(data, data2, 8, get_key);
}

/// Atomically adds `add` to a float stored as its bit pattern.
/// The C++ original reinterprets a `float*` as `atomic<uint32_t>*`
/// and CAS-loops; here the storage is honestly an `AtomicU32`
/// holding `f32::to_bits`, same loop, no unsafe.
pub fn float_add_atomic(val: &AtomicU32, add: f32) {
    loop {
        let old = val.load(Ordering::SeqCst);
        let new = float_as_uint(uint_as_float(old) + add);
        if val
            .compare_exchange_weak(old, new, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_unpack_roundtrip() {
        for (face, vert) in [(0, 0), (1, 3), (12345, 2), ((1 << 30) - 1, 1)] {
            assert_eq!(unpack_index(pack_index(face, vert)), (face, vert));
        }
        assert_eq!(pack_index(5, 2), 22);
    }

    #[test]
    fn not_zero_threshold() {
        assert!(!not_zero(0.0));
        assert!(!not_zero(f32::MIN_POSITIVE));
        assert!(!not_zero(1e-40)); // denormal counts as zero
        assert!(not_zero(1e-30));
        assert!(not_zero(-1.0));
    }

    #[test]
    fn fast_acos_close() {
        for x in [-1.0f32, -0.5, 0.0, 0.5, 0.9, 1.0] {
            assert!((fast_acosf(x) - x.acos()).abs() < 1e-4, "x={x}");
        }
        assert_eq!(fast_acosf(1.0), 0.0);
    }

    #[test]
    fn hashes_are_deterministic_and_sensitive() {
        assert_eq!(hash_uint3(1, 2, 3), hash_uint3(1, 2, 3));
        assert_ne!(hash_uint3(1, 2, 3), hash_uint3(1, 2, 4));
        assert_eq!(hash_uint3_fast(0, 0, 0), 0);
        assert_eq!(hash_uint3_fast(1, 0, 0), 73856093);
        let v = Float3 { x: 1.0, y: 2.0, z: 3.0 };
        assert_eq!(hash_float3x3(v, v, v), hash_float3x3(v, v, v));
        assert_ne!(hash_float3_fast(1.0, 0.0, 0.0), hash_float3_fast(0.0, 1.0, 0.0));
    }

    #[test]
    fn radixsort_sorts_stably() {
        let mut data: Vec<(u32, u32)> =
            vec![(3, 0), (1, 1), (3, 2), (0, 3), (u32::MAX, 4), (256, 5), (1, 6)];
        let mut scratch = vec![(0, 0); data.len()];
        radixsort(&mut data, &mut scratch, |item| item.0);
        let keys: Vec<u32> = data.iter().map(|i| i.0).collect();
        assert_eq!(keys, vec![0, 1, 1, 3, 3, 256, u32::MAX]);
        // Stability: equal keys keep input order.
        assert_eq!(data[1].1, 1);
        assert_eq!(data[2].1, 6);
        assert_eq!(data[3].1, 0);
        assert_eq!(data[4].1, 2);

        let mut wide: Vec<u64> = vec![1 << 40, 5, 1 << 40, 0];
        let mut scratch = vec![0u64; wide.len()];
        radixsort_u64(&mut wide, &mut scratch, |item| *item);
        assert_eq!(wide, vec![0, 5, 1 << 40, 1 << 40]);
    }

    #[test]
    fn atomic_add() {
        let val = AtomicU32::new(float_as_uint(1.5));
        float_add_atomic(&val, 2.25);
        assert_eq!(uint_as_float(val.load(Ordering::SeqCst)), 3.75);
    }
}
