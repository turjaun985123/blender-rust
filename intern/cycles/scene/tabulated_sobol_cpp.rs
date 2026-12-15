//! Rust equivalent of upstream `intern/cycles/scene/tabulated_sobol.cpp`.
//! Tabulated Owen-scrambled Sobol generation in 4D: successive blocks are
//! placed in strata left empty by earlier points; per-dimension xor tables
//! permute which existing point is consulted.
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/tabulated_sobol.cpp";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
pub const XORS: [[u32; 32]; 4] = [
    [0; 32],
    [0,1,1,7,1,0x13,0x15,0x7f,1,0x103,0x105,0x70f,0x111,0x1333,0x1555,0x7fff,
     1,0x10003,0x10005,0x7000f,0x10011,0x130033,0x150055,0x7f00ff,
     0x10101,0x1030303,0x1050505,0x70f0f0f,0x1111111,0x13333333,0x15555555,0x7fffffff],
    [0,1,3,1,5,0x1f,0x2b,0x3d,0x11,0x133,0x377,0x199,0x445,0x1ccf,0x2ddb,0x366d,
     0x101,0x10303,0x30707,0x10909,0x51515,0x1f3f3f,0x2b6b6b,0x3dbdbd,
     0x101011,0x1303033,0x3707077,0x1909099,0x4515145,0x1cf3f3cf,0x2db6b6db,0x36dbdb6d],
    [0,1,0,3,0xd,0xc,5,0x4f,0x14,0xe7,0x329,0x39c,0x11,0x1033,0x44,0x30bb,
     0xd1cd,0xc2ec,0x5415,0x4fc3f,0x15054,0xe5c97,0x32e5b9,0x39725c,
     0x101,0x1000303,0x404,0x3000b0b,0xd001d1d,0xc002c2c,0x5004545,0x4f00cfcf],
];
/// Stand-in for Cycles' seeded integer hash: avalanche mix.
pub fn hash_hp_seeded_uint(seed: i32, salt: u32) -> u32 {
    let mut x = (seed as u32).wrapping_mul(0x9e37_79b9) ^ salt;
    x ^= x >> 16; x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13; x = x.wrapping_mul(0xc2b2_ae35);
    x ^ (x >> 16)
}
pub fn hash_hp_float(i: u32) -> f32 {
    (hash_hp_seeded_uint(i as i32, 0x27d4_eb2d) >> 8) as f32 * (1.0 / 16_777_216.0)
}
pub fn tabulated_sobol_generate_4d(points: &mut [Float4], rng_seed: i32) {
    let size = points.len();
    if size == 0 { return; }
    let mut rng_i = hash_hp_seeded_uint(rng_seed, 0x4460_5a73);
    let mut next = || { let v = hash_hp_float(rng_i); rng_i = rng_i.wrapping_add(1); v };
    points[0] = Float4 { x: next(), y: next(), z: next(), w: next() };
    let (mut log_n, mut n) = (0usize, 1usize);
    while n < size {
        let strata = (n * 2) as f32;
        for i in 0..n {
            if n + i >= size { break; }
            let occ = [
                (points[i ^ XORS[0][log_n] as usize].x * strata) as u32,
                (points[i ^ XORS[1][log_n] as usize].y * strata) as u32,
                (points[i ^ XORS[2][log_n] as usize].z * strata) as u32,
                (points[i ^ XORS[3][log_n] as usize].w * strata) as u32,
            ];
            points[n + i] = Float4 {
                x: ((occ[0] ^ 1) as f32 + next()) / strata,
                y: ((occ[1] ^ 1) as f32 + next()) / strata,
                z: ((occ[2] ^ 1) as f32 + next()) / strata,
                w: ((occ[3] ^ 1) as f32 + next()) / strata,
            };
        }
        log_n += 1; n *= 2;
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn stratified() {
        let mut pts = vec![Float4::default(); 64];
        tabulated_sobol_generate_4d(&mut pts, 42);
        for p in &pts { for v in [p.x,p.y,p.z,p.w] { assert!((0.0..1.0).contains(&v)); } }
        let mut s: Vec<u32> = pts.iter().map(|p| (p.x * 64.0) as u32).collect();
        s.sort_unstable(); s.dedup(); assert_eq!(s.len(), 64);
    }
    #[test] fn deterministic() {
        let (mut a, mut b) = (vec![Float4::default(); 16], vec![Float4::default(); 16]);
        tabulated_sobol_generate_4d(&mut a, 7); tabulated_sobol_generate_4d(&mut b, 7);
        assert_eq!(a, b);
    }
}
