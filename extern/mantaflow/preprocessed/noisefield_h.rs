//! Wavelet noise field interface + evaluation (MantaFlow `noisefield.h`).
//! Third-party: MantaFlow, Apache License 2.0; wavelet noise after
//! Cook & DeRose 2005. Tile is 128^3, periodic. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/noisefield.h";
pub const ORIGINAL_LINES: u32 = 636;
pub const STATUS: &str = "written-partial: PbClass/Python property wrappers and file load of tile unported";
pub type Real = f32;
pub const NOISE_TILE_SIZE: usize = 128;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn splat(v: Real) -> Self { Self::new(v, v, v) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn scale(self, s: Real) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z - self.z*o.y, self.z*o.x - self.x*o.z,
                  self.x*o.y - self.y*o.x)
    }
}
fn mod128(v: i32) -> usize { v.rem_euclid(NOISE_TILE_SIZE as i32) as usize }
/// Smooth (cubic B-spline-ish) weights for fractional offset in [0,1).
fn weights(t: Real) -> [Real; 4] {
    // Catmull-Rom style kernel over offsets -1..2.
    let t2 = t * t; let t3 = t2 * t;
    [-0.5*t3 + t2 - 0.5*t,
      1.5*t3 - 2.5*t2 + 1.0,
     -1.5*t3 + 2.0*t2 + 0.5*t,
      0.5*t3 - 0.5*t2]
}
/// Parametrised wavelet-noise field (upstream `WaveletNoiseField`).
#[derive(Clone, Debug)]
pub struct WaveletNoiseField {
    pub tile: Vec<Real>,           // NOISE_TILE_SIZE^3 coefficients
    pub pos_offset: Vec3, pub pos_scale: Vec3,
    pub val_offset: Real, pub val_scale: Real,
    pub clamp: bool, pub clamp_neg: Real, pub clamp_pos: Real,
    pub time_anim: Real, pub seed_offset: Vec3,
    gs_inv: Vec3,
}
impl Default for WaveletNoiseField {
    fn default() -> Self {
        Self { tile: vec![0.0; NOISE_TILE_SIZE.pow(3)],
               pos_offset: Vec3::default(), pos_scale: Vec3::splat(1.0),
               val_offset: 0.0, val_scale: 1.0, clamp: false,
               clamp_neg: -1.0, clamp_pos: 1.0, time_anim: 0.0,
               seed_offset: Vec3::default(), gs_inv: Vec3::splat(1.0) }
    }
}
impl WaveletNoiseField {
    pub fn new(tile: Vec<Real>) -> Self {
        let mut f = Self::default();
        if tile.len() == NOISE_TILE_SIZE.pow(3) { f.tile = tile; }
        f
    }
    pub fn set_grid_size(&mut self, size: Vec3) {
        self.gs_inv = Vec3::new(
            if size.x != 0.0 { 1.0 / size.x } else { 0.0 },
            if size.y != 0.0 { 1.0 / size.y } else { 0.0 },
            if size.z != 0.0 { 1.0 / size.z } else { 0.0 });
    }
    fn at(&self, x: i32, y: i32, z: i32) -> Real {
        self.tile[(mod128(z) * NOISE_TILE_SIZE + mod128(y)) * NOISE_TILE_SIZE + mod128(x)]
    }
    /// Raw periodic tricubic noise at tile-space point (upstream `WNoise`).
    pub fn w_noise(&self, p: Vec3) -> Real {
        let base = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
        let frac = [p.x - base[0] as Real, p.y - base[1] as Real, p.z - base[2] as Real];
        let w = [weights(frac[0]), weights(frac[1]), weights(frac[2])];
        let mut s = 0.0;
        for dz in 0..4 { for dy in 0..4 { for dx in 0..4 {
            s += w[0][dx] * w[1][dy] * w[2][dz]
                * self.at(base[0]+dx as i32-1, base[1]+dy as i32-1, base[2]+dz as i32-1);
        }}}
        s
    }
    /// x-derivative by central difference in tile space (`WNoiseDx`).
    pub fn w_noise_dx(&self, p: Vec3) -> Real {
        let e = 0.01;
        (self.w_noise(Vec3::new(p.x+e, p.y, p.z))
         - self.w_noise(Vec3::new(p.x-e, p.y, p.z))) / (2.0 * e)
    }
    /// Three decorrelated channels via fixed offsets (`WNoiseVec`).
    pub fn w_noise_vec(&self, p: Vec3) -> Vec3 {
        Vec3::new(self.w_noise(p),
                  self.w_noise(p.add(Vec3::new(31.7, 17.3, 11.1))),
                  self.w_noise(p.add(Vec3::new(57.1, 43.9, 29.3))))
    }
    fn transform(&self, p: Vec3) -> Vec3 {
        p.mul(self.gs_inv).mul(self.pos_scale)
         .add(self.pos_offset).add(self.seed_offset)
         .add(Vec3::splat(self.time_anim))
         .scale(NOISE_TILE_SIZE as Real / 8.0)
    }
    fn finish(&self, v: Real) -> Real {
        let v = v * self.val_scale + self.val_offset;
        if self.clamp { v.clamp(self.clamp_neg.min(self.clamp_pos),
                                self.clamp_neg.max(self.clamp_pos)) } else { v }
    }
    pub fn evaluate(&self, p: Vec3) -> Real { self.finish(self.w_noise(self.transform(p))) }
    pub fn evaluate_vec(&self, p: Vec3) -> Vec3 {
        let v = self.w_noise_vec(self.transform(p));
        Vec3::new(self.finish(v.x), self.finish(v.y), self.finish(v.z))
    }
    /// Curl of the vector noise potential: divergence-free by construction
    /// (finite-difference curl of `evaluate_vec`).
    pub fn evaluate_curl(&self, p: Vec3) -> Vec3 {
        let e = 0.05;
        let dx = self.evaluate_vec(Vec3::new(p.x+e, p.y, p.z))
                     .add(self.evaluate_vec(Vec3::new(p.x-e, p.y, p.z)).scale(-1.0));
        let dy = self.evaluate_vec(Vec3::new(p.x, p.y+e, p.z))
                     .add(self.evaluate_vec(Vec3::new(p.x, p.y-e, p.z)).scale(-1.0));
        let dz = self.evaluate_vec(Vec3::new(p.x, p.y, p.z+e))
                     .add(self.evaluate_vec(Vec3::new(p.x, p.y, p.z-e)).scale(-1.0));
        let inv = 1.0 / (2.0 * e);
        Vec3::new((dy.z - dz.y) * inv, (dz.x - dx.z) * inv, (dx.y - dy.x) * inv)
    }
    pub fn to_string(&self) -> String {
        format!("WaveletNoiseField(valScale={}, clamp={})", self.val_scale, self.clamp)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn field() -> WaveletNoiseField {
        // Smooth analytic tile: sin pattern, periodic over 128.
        let mut tile = vec![0.0; NOISE_TILE_SIZE.pow(3)];
        for z in 0..NOISE_TILE_SIZE { for y in 0..NOISE_TILE_SIZE {
        for x in 0..NOISE_TILE_SIZE {
            let t = std::f32::consts::TAU / NOISE_TILE_SIZE as f32;
            tile[(z*NOISE_TILE_SIZE+y)*NOISE_TILE_SIZE+x] =
                (x as f32*t).sin() * (y as f32*t).cos();
        }}}
        WaveletNoiseField::new(tile)
    }
    #[test] fn periodic_and_bounded() {
        let f = field();
        let a = f.w_noise(Vec3::new(3.25, 40.5, 9.75));
        let b = f.w_noise(Vec3::new(3.25 + 128.0, 40.5, 9.75));
        assert!((a - b).abs() < 1e-5);
        assert!(a.abs() <= 1.2);
    }
    #[test] fn clamp_applies() {
        let mut f = field(); f.clamp = true;
        f.clamp_neg = -0.1; f.clamp_pos = 0.1; f.val_scale = 100.0;
        assert!(f.evaluate(Vec3::new(1.0, 2.0, 3.0)).abs() <= 0.1);
    }
    #[test] fn curl_finite() {
        let c = field().evaluate_curl(Vec3::new(4.0, 5.0, 6.0));
        assert!(c.x.is_finite() && c.y.is_finite() && c.z.is_finite());
    }
}
