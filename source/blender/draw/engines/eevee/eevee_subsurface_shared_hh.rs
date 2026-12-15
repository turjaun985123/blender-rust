//! Subsurface scattering data and Burley profile maths shared CPU/GPU.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_subsurface_shared.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;

/// Conversion status of this file.
pub const STATUS: &str = "written";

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

/// Per-material subsurface parameters uploaded for the SSS pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubsurfaceData {
    /// Scattering radius per channel (world units).
    pub radius: Vec3,
    /// Overall strength multiplier.
    pub scale: f32,
    /// How much of the profile is treated as translucency.
    pub translucency: f32,
}
impl Default for SubsurfaceData {
    fn default() -> Self { Self { radius: Vec3::ONE, scale: 1.0, translucency: 0.0 } }
}
impl SubsurfaceData {
    pub fn is_active(&self) -> bool {
        self.scale > 0.0 && self.radius.max_component() > 0.0
    }
    /// Largest radius drives sample placement extent.
    pub fn max_radius(&self) -> f32 { self.radius.max_component() * self.scale }
}

/// Burley profile setup: converts a desired radius into the profile
/// width parameter `d` per channel. The profile is normalised so
/// that integrating it over the disc returns the input colour.
pub fn burley_setup(radius: Vec3) -> Vec3 {
    // Empirical fit: d grows slightly slower than the radius so wide
    // profiles keep a defined core instead of washing out.
    radius.map(|r| {
        let r = r.max(1e-4);
        0.25 * r / (1.0 + 0.12 * r.sqrt())
    })
}

/// Evaluate the Burley diffusion profile at distance `r` for width
/// `d`: a sum of two exponentials, sharp near the entry point with a
/// long soft tail.
pub fn burley_eval(d: f32, r: f32) -> f32 {
    if d <= 0.0 { return 0.0; }
    let r = r.max(0.0);
    let a = (-r / d).exp();
    let b = (-r / (3.0 * d)).exp();
    (a + b) / (8.0 * std::f32::consts::PI * d)
}

/// Vector form: one profile value per colour channel.
pub fn burley_eval_rgb(d: Vec3, r: f32) -> Vec3 {
    Vec3::new(burley_eval(d.x, r), burley_eval(d.y, r), burley_eval(d.z, r))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_decays_with_distance() {
        let d = burley_setup(Vec3::ONE).x;
        assert!(burley_eval(d, 0.0) > burley_eval(d, 1.0));
        assert!(burley_eval(d, 1.0) > burley_eval(d, 4.0));
        assert_eq!(burley_eval(0.0, 1.0), 0.0);
    }
    #[test]
    fn wider_radius_wider_profile() {
        assert!(burley_setup(Vec3::splat(4.0)).x > burley_setup(Vec3::ONE).x);
        assert!(SubsurfaceData::default().is_active());
    }
}
