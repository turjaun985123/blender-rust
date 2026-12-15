//! Noise.cpp: classic Perlin gradient noise + turbulence (own seeded RNG).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/Noise.cpp";
pub const ORIGINAL_LINES: u32 = 271;
pub const STATUS: &str = "written-partial: Blender BLI_rng sequence (deterministic stand-in RNG used)";
pub const NOISE_B: usize = 0x100;
pub const BM: i32 = 0xff;
pub const N_OFFSET: f32 = 0x1000 as f32;
fn scurve(a: f32) -> f32 { a * a * (3.0 - 2.0 * a) }
fn lerp(t: f32, a: f32, b: f32) -> f32 { a + t * (b - a) }
fn setup(i: f32) -> (usize, usize, f32, f32) {
    let t = i + N_OFFSET;
    let u = t.floor();
    let r0 = t - u;
    let b0 = (u as i64 & BM as i64) as usize;
    (b0, (b0 + 1) & BM as usize, r0, r0 - 1.0) }
fn normalize2(v: [f32; 2]) -> [f32; 2] { let s = (v[0]*v[0] + v[1]*v[1]).sqrt();
    [v[0]/s, v[1]/s] }
fn normalize3(v: [f32; 3]) -> [f32; 3] { let s = (v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
    [v[0]/s, v[1]/s, v[2]/s] }
/// Deterministic xorshift stand-in for BLI_rng.
struct Rng(u64);
impl Rng { fn next_int(&mut self) -> u64 { let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; x } }
#[derive(Clone, Debug, PartialEq)]
pub struct Noise { pub p: Vec<i32>, pub g3: Vec<[f32; 3]>,
    pub g2: Vec<[f32; 2]>, pub g1: Vec<f32> }
impl Noise {
    pub fn new(seed: i64) -> Self {
        let mut rng = Rng((seed as u64).wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let size = NOISE_B + NOISE_B + 2;
        let mut n = Noise { p: vec![0; size], g3: vec![[0.0; 3]; size],
                            g2: vec![[0.0; 2]; size], g1: vec![0.0; size] };
        let grad = |rng: &mut Rng| ((rng.next_int() % (2 * NOISE_B as u64)) as i64
            - NOISE_B as i64) as f32 / NOISE_B as f32;
        for i in 0..NOISE_B {
            n.p[i] = i as i32;
            n.g1[i] = grad(&mut rng);
            n.g2[i] = normalize2([grad(&mut rng), grad(&mut rng)]);
            n.g3[i] = normalize3([grad(&mut rng), grad(&mut rng), grad(&mut rng)]); }
        let mut i = NOISE_B;
        while i > 1 { i -= 1;
            let j = (rng.next_int() % NOISE_B as u64) as usize;
            n.p.swap(i, j); }
        for i in 0..(NOISE_B + 2) {
            n.p[NOISE_B + i] = n.p[i]; n.g1[NOISE_B + i] = n.g1[i];
            n.g2[NOISE_B + i] = n.g2[i]; n.g3[NOISE_B + i] = n.g3[i]; }
        n }
    pub fn smooth_noise1(&self, arg: f32) -> f32 {
        let (bx0, bx1, rx0, rx1) = setup(arg);
        lerp(scurve(rx0), rx0 * self.g1[self.p[bx0] as usize],
             rx1 * self.g1[self.p[bx1] as usize]) }
    pub fn smooth_noise2(&self, vec: [f32; 2]) -> f32 {
        let (bx0, bx1, rx0, rx1) = setup(vec[0]);
        let (by0, by1, ry0, ry1) = setup(vec[1]);
        let (i, j) = (self.p[bx0] as usize, self.p[bx1] as usize);
        let at = |b: usize, rx: f32, ry: f32| rx * self.g2[b][0] + ry * self.g2[b][1];
        let a = lerp(scurve(rx0), at(self.p[i+by0] as usize, rx0, ry0),
                     at(self.p[j+by0] as usize, rx1, ry0));
        let b = lerp(scurve(rx0), at(self.p[i+by1] as usize, rx0, ry1),
                     at(self.p[j+by1] as usize, rx1, ry1));
        lerp(scurve(ry0), a, b) }
    pub fn smooth_noise3(&self, vec: [f32; 3]) -> f32 {
        let (bx0, bx1, rx0, rx1) = setup(vec[0]);
        let (by0, by1, ry0, ry1) = setup(vec[1]);
        let (bz0, bz1, rz0, rz1) = setup(vec[2]);
        let (i, j) = (self.p[bx0] as usize, self.p[bx1] as usize);
        let (b00, b10) = (self.p[i+by0] as usize, self.p[j+by0] as usize);
        let (b01, b11) = (self.p[i+by1] as usize, self.p[j+by1] as usize);
        let at = |b: usize, rx: f32, ry: f32, rz: f32|
            rx * self.g3[b][0] + ry * self.g3[b][1] + rz * self.g3[b][2];
        let (sx, sy, sz) = (scurve(rx0), scurve(ry0), scurve(rz0));
        let c = lerp(sy,
            lerp(sx, at(b00+bz0, rx0, ry0, rz0), at(b10+bz0, rx1, ry0, rz0)),
            lerp(sx, at(b01+bz0, rx0, ry1, rz0), at(b11+bz0, rx1, ry1, rz0)));
        let d = lerp(sy,
            lerp(sx, at(b00+bz1, rx0, ry0, rz1), at(b10+bz1, rx1, ry0, rz1)),
            lerp(sx, at(b01+bz1, rx0, ry1, rz1), at(b11+bz1, rx1, ry1, rz1)));
        lerp(sz, c, d) }
    pub fn turbulence1(&self, arg: f32, mut freq: f32, mut amp: f32, mut oct: u32) -> f32 {
        let mut t = 0.0;
        while oct > 0 && freq > 0.0 { t += self.smooth_noise1(freq * arg) * amp;
            freq *= 2.0; amp /= 2.0; oct -= 1; }
        t }
    pub fn turbulence2(&self, v: [f32; 2], mut freq: f32, mut amp: f32, mut oct: u32) -> f32 {
        let mut t = 0.0;
        while oct > 0 && freq > 0.0 {
            t += self.smooth_noise2([freq * v[0], freq * v[1]]) * amp;
            freq *= 2.0; amp /= 2.0; oct -= 1; }
        t }
    pub fn turbulence3(&self, v: [f32; 3], mut freq: f32, mut amp: f32, mut oct: u32) -> f32 {
        let mut t = 0.0;
        while oct > 0 && freq > 0.0 {
            t += self.smooth_noise3([freq * v[0], freq * v[1], freq * v[2]]) * amp;
            freq *= 2.0; amp /= 2.0; oct -= 1; }
        t }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let n = Noise::new(42);
        assert_eq!(n.p.len(), 514);
        assert_eq!(n.p[256], n.p[0]);
        let mut sorted: Vec<i32> = n.p[..256].to_vec(); sorted.sort();
        assert_eq!(sorted, (0..256).collect::<Vec<_>>());
        // gradient noise vanishes at lattice points
        assert!(n.smooth_noise1(3.0).abs() < 1e-6);
        assert!(n.smooth_noise2([2.0, 5.0]).abs() < 1e-6);
        assert!(n.smooth_noise3([1.0, 2.0, 3.0]).abs() < 1e-6);
        assert_eq!(n.turbulence1(1.5, 0.0, 1.0, 4), 0.0);
        assert_eq!(Noise::new(42), n); } }
