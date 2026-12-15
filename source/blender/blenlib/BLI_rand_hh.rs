//! 48-bit LCG random generator (upstream `BLI_rand.hh`).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_rand.hh";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written-partial: seed_random hash-table byte approximated";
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
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn deterministic_and_ranges() {
        let (mut a, mut b) = (RandomNumberGenerator::new(42), RandomNumberGenerator::new(42));
        for _ in 0..100 { assert_eq!(a.get_uint32(), b.get_uint32()); }
        let mut r = RandomNumberGenerator::new(1);
        for _ in 0..1000 { let f = r.get_float(); assert!((0.0..1.0).contains(&f)); }
        let u = r.get_unit_float3();
        assert!((u.iter().map(|v| v*v).sum::<f32>() - 1.0).abs() < 1e-5);
        let mut v: Vec<i32> = (0..20).collect(); r.shuffle(&mut v); v.sort();
        assert_eq!(v, (0..20).collect::<Vec<_>>());
    }
}
