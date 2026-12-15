//! Subsurface implementation: Burley sample placement and profile PDF.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_subsurface.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 212;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Burley sampling maths mirrored; GPU gather over the diffuse buffer is a descriptor";

/// Small 3-vector stand-in shared by the CPU mirrors in this file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-8 { self * (1.0/l) } else { Self::ZERO }
    }
    pub fn map(self, f: impl Fn(f32)->f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn clamp(self, lo: f32, hi: f32) -> Self { self.map(|v| v.clamp(lo, hi)) }
    pub fn max_component(self) -> f32 { self.x.max(self.y).max(self.z) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)} }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)} }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)} }
impl std::ops::Mul<Vec3> for Vec3 { type Output=Self; fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)} }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self{self*-1.0} }
pub fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b-a)*t }

/// Burley profile width for a unit radius, the reference the sample
/// placement is built against.
pub fn reference_d() -> f32 { burley_setup(Vec3::ONE).x }
pub fn burley_setup(radius: Vec3) -> Vec3 {
    radius.map(|r| { let r = r.max(1e-4); 0.25 * r / (1.0 + 0.12 * r.sqrt()) })
}
pub fn burley_eval(d: f32, r: f32) -> f32 {
    if d <= 0.0 { return 0.0; }
    let r = r.max(0.0);
    ((-r / d).exp() + (-r / (3.0 * d)).exp()) / (8.0 * std::f32::consts::PI * d)
}

/// Inverse-CDF sample of the Burley profile: given a uniform variate
/// `u` in [0,1], return the radius. Solved by a few Newton steps on
/// the analytic CDF, which is monotone and well behaved.
pub fn burley_sample(d: f32, u: f32) -> f32 {
    if d <= 0.0 { return 0.0; }
    let u = u.clamp(0.0, 0.999_999);
    // CDF of the two-exponential profile (normalised).
    let cdf = |r: f32| -> f32 {
        1.0 - 0.25 * (-r / d).exp() - 0.75 * (-r / (3.0 * d)).exp()
            - 0.25 * (r / d) * (-r / d).exp()
            - 0.25 * (r / d) * (-r / (3.0 * d)).exp()
    };
    let mut r = d * (1.0 + 3.0 * u);
    for _ in 0..8 {
        let f = cdf(r) - u;
        let pdf = burley_pdf(d, r);
        if pdf <= 1e-8 { break; }
        let step = f / pdf;
        r = (r - step).max(0.0);
        if step.abs() < 1e-5 { break; }
    }
    r
}

/// Probability density of the radial distribution (profile times the
/// circumference factor), used for sample weights.
pub fn burley_pdf(d: f32, r: f32) -> f32 {
    if d <= 0.0 { return 0.0; }
    2.0 * std::f32::consts::PI * r.max(0.0) * burley_eval(d, r)
}

/// One placed sample: polar coordinates plus gather weight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SampleLocation { pub angle: f32, pub radius: f32, pub weight: f32 }

/// Precompute sample locations: stratified radii through the inverse
/// CDF, golden-angle rotation to avoid directional artefacts, and a
/// random rotation offset so repeated frames can jitter the pattern.
pub fn precompute_samples_location(
    sample_len: usize,
    rand_u: f32,
    rand_v: f32,
) -> Vec<SampleLocation> {
    if sample_len == 0 { return Vec::new(); }
    let d = reference_d();
    let golden = std::f32::consts::PI * (3.0 - 5f32.sqrt());
    let mut samples: Vec<SampleLocation> = (0..sample_len).map(|i| {
        let x = (rand_v.fract().abs() + i as f32) / sample_len as f32;
        let r = burley_sample(d, x);
        let angle = golden * i as f32 + rand_u * std::f32::consts::TAU;
        // Weight compensates the PDF so dense centre samples do not
        // dominate the gather.
        let pdf = burley_pdf(d, r).max(1e-6);
        SampleLocation { angle, radius: r, weight: burley_eval(d, r) / pdf }
    }).collect();
    let total: f32 = samples.iter().map(|s| s.weight).sum();
    if total > 0.0 {
        for s in &mut samples { s.weight /= total; }
    }
    samples
}

/// Gather estimate on the CPU: weighted sum of neighbouring diffuse
/// values, the mirror of what the GPU pass computes per pixel.
pub fn gather_estimate(samples: &[SampleLocation], values: &[Vec3]) -> Vec3 {
    let mut acc = Vec3::ZERO;
    for (s, v) in samples.iter().zip(values.iter()) {
        acc = acc + *v * s.weight;
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_radius_grows_with_u() {
        let d = reference_d();
        assert!(burley_sample(d, 0.9) > burley_sample(d, 0.1));
        assert!(burley_sample(d, 0.0) >= 0.0);
    }
    #[test]
    fn placed_samples_are_normalised() {
        let s = precompute_samples_location(32, 0.25, 0.5);
        assert_eq!(s.len(), 32);
        let total: f32 = s.iter().map(|x| x.weight).sum();
        assert!((total - 1.0).abs() < 1e-5);
        assert!(precompute_samples_location(0, 0.0, 0.0).is_empty());
    }
    #[test]
    fn gather_of_constant_is_constant() {
        let s = precompute_samples_location(16, 0.0, 0.0);
        let values = vec![Vec3::splat(0.5); 16];
        let out = gather_estimate(&s, &values);
        assert!((out.x - 0.5).abs() < 1e-5);
    }
}
