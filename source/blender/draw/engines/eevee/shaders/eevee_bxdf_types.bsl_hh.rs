//! BxDF closure types: sample/eval results, light evaluation context.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_bxdf_types.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 137;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure interface mirrored on CPU; GPU closure packing is a descriptor";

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

/// Result of sampling a closure: a direction to trace plus the
/// throughput weight (BRDF * cosine / PDF) for that direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BsdfSample {
    pub direction: Vec3,
    pub weight: Vec3,
    pub pdf: f32,
    pub is_transmission: bool,
}
impl Default for BsdfSample {
    fn default() -> Self {
        Self { direction: Vec3::new(0.0,0.0,1.0), weight: Vec3::ZERO,
               pdf: 0.0, is_transmission: false }
    }
}
impl BsdfSample {
    pub fn is_valid(&self) -> bool {
        self.pdf > 0.0 && self.weight.is_finite() && self.direction.is_finite()
    }
}

/// Result of evaluating a closure toward a known light direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BsdfEval {
    /// BRDF value (already includes any cosine term the caller wants
    /// folded in, per closure convention).
    pub value: Vec3,
    pub pdf: f32,
}
impl BsdfEval {
    pub fn is_valid(&self) -> bool { self.pdf > 0.0 && self.value.is_finite() }
    /// Monte-Carlo estimator contribution for a light radiance.
    pub fn contribution(&self, radiance: Vec3) -> Vec3 {
        if self.pdf <= 0.0 { Vec3::ZERO } else { self.value * radiance * (1.0 / self.pdf) }
    }
}

/// Everything a closure needs to evaluate lighting at a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightEvalContext {
    pub position: Vec3,
    pub normal: Vec3,
    pub view_direction: Vec3,
    /// Thickness estimate for transmission/subsurface approximations.
    pub thickness: f32,
    pub is_transmission: bool,
}
impl Default for LightEvalContext {
    fn default() -> Self {
        Self { position: Vec3::ZERO, normal: Vec3::new(0.0,0.0,1.0),
               view_direction: Vec3::new(0.0,0.0,1.0), thickness: 0.0,
               is_transmission: false }
    }
}
impl LightEvalContext {
    pub fn n_dot_v(&self) -> f32 {
        self.normal.normalized().dot(self.view_direction.normalized()).clamp(-1.0, 1.0)
    }
    pub fn facing_ratio(&self) -> f32 { saturate(self.n_dot_v()) }
}

/// A ray spawned toward a light probe, with its throughput.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightProbeRay {
    pub origin: Vec3,
    pub direction: Vec3,
    pub weight: Vec3,
    pub max_distance: f32,
}
impl LightProbeRay {
    pub fn point_at(&self, t: f32) -> Vec3 { self.origin + self.direction * t }
    pub fn is_valid(&self) -> bool {
        self.max_distance > 0.0 && self.direction.length() > 0.0
    }
}

/// Fresnel reflectance at normal incidence from IOR, and the full
/// Schlick approximation. `f_eta` is the interface helper closures
/// share so every BxDF agrees on the same Fresnel curve.
pub fn f0_from_ior(ior: f32) -> f32 {
    let r = (1.0 - ior) / (1.0 + ior);
    r * r
}
pub fn f_eta(cos_theta: f32, ior: f32) -> f32 {
    let f0 = f0_from_ior(ior.max(1.0));
    f0 + (1.0 - f0) * (1.0 - saturate(cos_theta)).powi(5)
}
/// Exact dielectric Fresnel (unpolarised), for reference/tests.
pub fn fresnel_dielectric(cos_theta: f32, ior: f32) -> f32 {
    let cos_i = saturate(cos_theta);
    let sin2_t = (1.0 - cos_i * cos_i) / (ior * ior);
    if sin2_t >= 1.0 { return 1.0; }
    let cos_t = (1.0 - sin2_t).sqrt();
    let rs = ((cos_i - ior * cos_t) / (cos_i + ior * cos_t)).powi(2);
    let rp = ((ior * cos_i - cos_t) / (ior * cos_i + cos_t)).powi(2);
    0.5 * (rs + rp)
}

/// The closure interface every BxDF implements: sample a direction,
/// evaluate toward a direction, and report perceived roughness for
/// probe/ray decisions.
pub trait BsdfClosure {
    fn sample(&self, ctx: &LightEvalContext, rand: [f32; 2]) -> BsdfSample;
    fn eval(&self, ctx: &LightEvalContext, light_dir: Vec3) -> BsdfEval;
    fn perceived_roughness(&self) -> f32;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresnel_endpoints() {
        assert!((f_eta(1.0, 1.5) - 0.04).abs() < 1e-3);
        assert!((f_eta(0.0, 1.5) - 1.0).abs() < 1e-6);
        assert!((fresnel_dielectric(1.0, 1.5) - 0.04).abs() < 1e-3);
    }
    #[test]
    fn eval_contribution() {
        let e = BsdfEval { value: Vec3::splat(0.5), pdf: 0.25 };
        assert_eq!(e.contribution(Vec3::ONE), Vec3::splat(2.0));
        assert_eq!(BsdfEval::default().contribution(Vec3::ONE), Vec3::ZERO);
    }
}
