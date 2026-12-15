//! Sheen BxDF: retroreflective fabric lobe.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_bxdf_sheen.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 122;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: sheen lobe maths mirrored on CPU; GPU closure registration is a descriptor";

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

/// Sheen closure for cloth: a retroreflective lobe that brightens at
/// grazing angles, where fibres scatter light back toward the viewer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheen {
    pub color: Vec3,
    /// Lobe width: 0 = tight rim, 1 = broad soft fuzz.
    pub roughness: f32,
}
impl Sheen {
    /// Charlie distribution: the sheen normal distribution, shaped
    /// to peak at grazing half-angles instead of at the normal.
    pub fn distribution(cos_theta_h: f32, roughness: f32) -> f32 {
        let alpha = roughness.clamp(0.01, 1.0);
        let inv_alpha = 1.0 / alpha;
        let cos2 = cos_theta_h.clamp(0.0, 1.0).powi(2);
        let sin2 = (1.0 - cos2).max(1e-6);
        (2.0 + inv_alpha) * sin2.powf(inv_alpha * 0.5)
            / (2.0 * std::f32::consts::PI)
    }
    /// Visibility term paired with the Charlie distribution
    /// (approximation that stays finite at grazing angles).
    pub fn visibility(n_dot_v: f32, n_dot_l: f32, roughness: f32) -> f32 {
        let denom = (n_dot_v + n_dot_l).max(1e-4);
        let _ = roughness;
        1.0 / (4.0 * denom)
    }
    pub fn eval(&self, normal: Vec3, view_dir: Vec3, light_dir: Vec3) -> Vec3 {
        let n = normal.normalized();
        let v = view_dir.normalized();
        let l = light_dir.normalized();
        let n_dot_l = saturate(n.dot(l));
        let n_dot_v = saturate(n.dot(v));
        if n_dot_l <= 0.0 || n_dot_v <= 0.0 { return Vec3::ZERO; }
        let h = (v + l).normalized();
        let d = Self::distribution(saturate(n.dot(h)), self.roughness);
        let vis = Self::visibility(n_dot_v, n_dot_l, self.roughness);
        self.color * (d * vis * n_dot_l)
    }
    /// Grazing factor used for the cheap forward approximation.
    pub fn grazing_factor(n_dot_v: f32) -> f32 {
        (1.0 - saturate(n_dot_v)).powi(3)
    }
    pub fn perceived_roughness(&self) -> f32 { self.roughness.clamp(0.0, 1.0) }
}

/// Alias matching the closure naming used by material code.
pub type BsdfSheen = Sheen;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sheen_brightens_at_grazing() {
        let sheen = Sheen { color: Vec3::ONE, roughness: 0.5 };
        let n = Vec3::new(0.0, 0.0, 1.0);
        let head_on = sheen.eval(n, n, n);
        let grazing = Vec3::new(0.95, 0.0, 0.31).normalized();
        let rim = sheen.eval(n, grazing, grazing);
        assert!(rim.x > head_on.x);
        assert_eq!(sheen.eval(n, n, Vec3::new(0.0, 0.0, -1.0)), Vec3::ZERO);
    }
    #[test]
    fn distribution_finite() {
        for r in [0.0, 0.5, 1.0] {
            for c in [0.0, 0.5, 1.0] {
                assert!(Sheen::distribution(c, r).is_finite());
            }
        }
        assert_eq!(Sheen::grazing_factor(1.0), 0.0);
        assert_eq!(Sheen::grazing_factor(0.0), 1.0);
    }
}
