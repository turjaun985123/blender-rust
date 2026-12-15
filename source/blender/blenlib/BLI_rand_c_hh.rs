//! C-style RNG API (upstream `BLI_rand_c.hh`; semantics from intern/rand.cc).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_rand_c.hh";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written-partial: seed_random hash-table byte approximated; threaded array Vec-backed";
#[derive(Clone, Debug)]
pub struct RandomNumberGenerator { x: u64 }
impl Default for RandomNumberGenerator { fn default() -> Self { Self::new(0) } }
impl RandomNumberGenerator {
    pub fn new(seed: u32) -> Self { let mut r = Self { x: 0 }; r.seed(seed); r }
    pub fn from_random_seed() -> Self {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        Self::new((t.as_nanos() as u64 ^ (t.as_nanos() >> 32) as u64) as u32)
    }
    pub fn seed(&mut self, seed: u32) { self.x = ((seed as u64) << 16) | 0x330e; }
    pub fn seed_random(&mut self, mut seed: u32) {
        // Upstream mixes with the noise hash table; a byte hash stands in.
        for _ in 0..3 {
            self.seed(seed.wrapping_add(hash_byte(seed)));
            seed = self.get_uint32();
        }
        self.seed(seed.wrapping_add(hash_byte(seed)));
    }
    fn step(&mut self) {
        self.x = (0x5deece66du64.wrapping_mul(self.x).wrapping_add(0xb)) & 0x0000_ffff_ffff_ffff;
    }
    pub fn get_uint32(&mut self) -> u32 { self.step(); (self.x >> 17) as u32 }
    pub fn get_int32(&mut self) -> i32 { self.step(); (self.x >> 17) as u32 as i32 }
    pub fn get_uint64(&mut self) -> u64 { ((self.get_uint32() as u64) << 32) | self.get_uint32() as u64 }
    pub fn get_int32_max(&mut self, max_exclusive: i32) -> i32 {
        assert!(max_exclusive > 0);
        self.get_int32() % max_exclusive
    }
    pub fn get_double(&mut self) -> f64 { self.get_int32() as f64 / 2_147_483_648.0 }
    pub fn get_float(&mut self) -> f32 { self.get_int32() as f32 / 2_147_483_648.0 }
    pub fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (2..values.len()).rev() {
            let j = self.get_int32_max(i as i32);
            if j >= 0 && (j as usize) != i { values.swap(i, j as usize); }
        }
    }
    pub fn get_barycentric_coordinates(&mut self) -> [f32; 3] {
        let (mut a, mut b) = (self.get_float().abs(), self.get_float().abs());
        if a + b > 1.0 { a = 1.0 - a; b = 1.0 - b; }
        [a, b, 1.0 - a - b]
    }
    pub fn round_probabilistic(&mut self, x: f32) -> i32 {
        assert!(x >= 0.0);
        x as i32 + i32::from(x.fract() > self.get_float().abs())
    }
    pub fn get_unit_float2(&mut self) -> [f32; 2] {
        let a = std::f32::consts::TAU * self.get_float();
        [a.cos(), a.sin()]
    }
    pub fn get_unit_float3(&mut self) -> [f32; 3] {
        let z = 2.0 * self.get_float().abs() - 1.0;
        let r2 = 1.0 - z * z;
        if r2 > 0.0 {
            let a = std::f32::consts::TAU * self.get_float();
            let r = r2.sqrt();
            [r * a.cos(), r * a.sin(), z]
        } else { [0.0, 0.0, 1.0] }
    }
    pub fn get_triangle_sample(&mut self, v1: [f32;2], v2: [f32;2], v3: [f32;2]) -> [f32;2] {
        let (mut u, mut v) = (self.get_float().abs(), self.get_float().abs());
        if u + v > 1.0 { u = 1.0 - u; v = 1.0 - v; }
        [v1[0] + (v2[0]-v1[0])*u + (v3[0]-v1[0])*v,
         v1[1] + (v2[1]-v1[1])*u + (v3[1]-v1[1])*v]
    }
    pub fn get_triangle_sample_3d(&mut self, v1: [f32;3], v2: [f32;3], v3: [f32;3]) -> [f32;3] {
        let (mut u, mut v) = (self.get_float().abs(), self.get_float().abs());
        if u + v > 1.0 { u = 1.0 - u; v = 1.0 - v; }
        let mut o = v1;
        for k in 0..3 { o[k] += (v2[k]-v1[k])*u + (v3[k]-v1[k])*v; }
        o
    }
    pub fn get_bytes(&mut self, bytes: &mut [u8]) {
        // Upstream copies 6 low bytes of state per step (little-endian).
        let mut i = 0;
        while i < bytes.len() {
            let src = self.x.to_le_bytes();
            let n = (bytes.len() - i).min(6);
            bytes[i..i+n].copy_from_slice(&src[..n]);
            i += n;
            if i < bytes.len() { self.step(); }
        }
    }
    pub fn skip(&mut self, n: i64) { for _ in 0..n.max(0) { self.step(); } }
}
fn hash_byte(seed: u32) -> u32 { (seed.wrapping_mul(0x9e37_79b1) >> 24) & 0xff }
pub type Rng = RandomNumberGenerator;
pub fn bli_rng_new(seed: u32) -> Rng { RandomNumberGenerator::new(seed) }
pub fn bli_rng_new_srandom(seed: u32) -> Rng { let mut r = RandomNumberGenerator::new(0); r.seed_random(seed); r }
pub fn bli_rng_seed(r: &mut Rng, seed: u32) { r.seed(seed); }
pub fn bli_rng_srandom(r: &mut Rng, seed: u32) { r.seed_random(seed); }
pub fn bli_rng_get_char_n(r: &mut Rng, bytes: &mut [u8]) { r.get_bytes(bytes); }
pub fn bli_rng_get_int(r: &mut Rng) -> i32 { r.get_int32() }
pub fn bli_rng_get_uint(r: &mut Rng) -> u32 { r.get_uint32() }
pub fn bli_rng_get_double(r: &mut Rng) -> f64 { r.get_double() }
pub fn bli_rng_get_float(r: &mut Rng) -> f32 { r.get_float() }
pub fn bli_rng_get_tri_sample_float_v2(r: &mut Rng, v1: [f32;2], v2: [f32;2], v3: [f32;2]) -> [f32;2] { r.get_triangle_sample(v1, v2, v3) }
pub fn bli_rng_shuffle_array<T>(r: &mut Rng, data: &mut [T]) {
    if data.len() <= 1 { return; }
    for i in (0..data.len()).rev() { let j = (r.get_uint32() as usize) % data.len(); data.swap(i, j); }
}
pub fn bli_rng_shuffle_bitmap(r: &mut Rng, bitmap: &mut [u32], bits_num: usize) {
    let mut bits: Vec<bool> = (0..bits_num).map(|i| bitmap[i/32] >> (i%32) & 1 == 1).collect();
    bli_rng_shuffle_array(r, &mut bits);
    for w in bitmap.iter_mut() { *w = 0; }
    for (i, &b) in bits.iter().enumerate() { if b { bitmap[i/32] |= 1 << (i%32); } }
}
pub fn bli_rng_skip(r: &mut Rng, n: i32) { r.skip(n as i64); }
pub fn bli_hash_frand(seed: u32) -> f32 { bli_rng_new(seed).get_float() }
pub fn bli_array_randomize<T>(data: &mut [T], seed: u32) { bli_rng_shuffle_array(&mut bli_rng_new(seed), data); }
pub fn bli_bitmap_randomize(bitmap: &mut [u32], bits_num: usize, seed: u32) { bli_rng_shuffle_bitmap(&mut bli_rng_new(seed), bitmap, bits_num); }
pub struct RngThreadArray { pub rngs: Vec<Rng> }
pub fn bli_rng_threaded_new(threads: usize) -> RngThreadArray {
    RngThreadArray { rngs: (0..threads.max(1)).map(|i| bli_rng_new_srandom(i as u32)).collect() }
}
pub fn bli_rng_thread_rand(arr: &mut RngThreadArray, thread: usize) -> i32 {
    let i = thread % arr.rngs.len(); arr.rngs[i].get_int32()
}
fn halton_ex(inv_prime: f64, offset: &mut f64) -> f64 {
    // Radical-inverse style Halton step (upstream offset-mutating form).
    let prime = 1.0 / inv_prime;
    let mut e = *offset; let mut h = 0.0; let mut f = inv_prime;
    while e > 0.0 { h += f * (e % prime); e = (e * inv_prime).floor(); f *= inv_prime; }
    *offset += 1.0; h
}
pub fn bli_halton_1d(prime: u32, mut offset: f64, n: i32) -> f64 {
    let mut r = 0.0; for _ in 0..n.max(0) { r = halton_ex(1.0 / prime as f64, &mut offset); } r
}
pub fn bli_halton_2d(prime: [u32;2], mut offset: [f64;2], n: i32) -> [f64;2] {
    let mut r = [0.0;2];
    for _ in 0..n.max(0) { for i in 0..2 { r[i] = halton_ex(1.0 / prime[i] as f64, &mut offset[i]); } } r
}
pub fn bli_halton_3d(prime: [u32;3], mut offset: [f64;3], n: i32) -> [f64;3] {
    let mut r = [0.0;3];
    for _ in 0..n.max(0) { for i in 0..3 { r[i] = halton_ex(1.0 / prime[i] as f64, &mut offset[i]); } } r
}
pub fn bli_hammersley_1d(mut n: u32) -> f64 {
    let (mut u, mut p) = (0.0, 0.5);
    while n != 0 { if n & 1 == 1 { u += p; } p *= 0.5; n >>= 1; } u
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn api() {
        let mut r = bli_rng_new(7);
        assert!((0.0..1.0).contains(&bli_rng_get_float(&mut r)));
        assert_eq!(bli_hammersley_1d(1), 0.5); assert_eq!(bli_hammersley_1d(2), 0.25);
        let mut bm = [0b1010u32]; bli_bitmap_randomize(&mut bm, 4, 3);
        assert_eq!(bm[0].count_ones(), 2);
        assert!((0.0..1.0).contains(&bli_halton_1d(2, 1.0, 3)));
        let mut arr = bli_rng_threaded_new(4);
        let _ = bli_rng_thread_rand(&mut arr, 2);
    }
}
