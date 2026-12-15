//! Closure helpers: building light-eval contexts and probe rays.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_closure.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 59;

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightEvalContext {
    pub position: Vec3,
    pub normal: Vec3,
    pub view_direction: Vec3,
    pub thickness: f32,
    pub is_transmission: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightProbeRay {
    pub origin: Vec3,
    pub direction: Vec3,
    pub weight: Vec3,
    pub roughness: f32,
}

/// Build the evaluation context for surface (reflection) closures.
/// The normal is flipped to face the viewer so closures never see a
/// back-facing normal.
pub fn light_eval_context_create(position: Vec3, normal: Vec3, view_dir: Vec3) -> LightEvalContext {
    let n = normal.normalized();
    let v = view_dir.normalized();
    let facing = if n.dot(v) < 0.0 { -n } else { n };
    LightEvalContext { position, normal: facing, view_direction: v,
                       thickness: 0.0, is_transmission: false }
}

/// Transmission context: the normal stays as authored (light enters
/// through the surface) and thickness feeds absorption estimates.
pub fn light_eval_context_create_transmission(
    position: Vec3,
    normal: Vec3,
    view_dir: Vec3,
    thickness: f32,
) -> LightEvalContext {
    LightEvalContext { position, normal: normal.normalized(),
                       view_direction: view_dir.normalized(),
                       thickness: thickness.max(0.0), is_transmission: true }
}

/// Spawn a probe ray from a closure sample, offsetting the origin
/// along the normal to avoid self-intersection acne.
pub fn bxdf_lightprobe_ray(
    ctx: &LightEvalContext,
    direction: Vec3,
    weight: Vec3,
    roughness: f32,
    bias: f32,
) -> LightProbeRay {
    LightProbeRay {
        origin: ctx.position + ctx.normal * bias.max(0.0),
        direction: direction.normalized(),
        weight,
        roughness: roughness.clamp(0.0, 1.0),
    }
}

/// Reflection direction helper shared by closures.
pub fn reflect(view_dir: Vec3, normal: Vec3) -> Vec3 {
    let v = view_dir.normalized();
    let n = normal.normalized();
    (n * (2.0 * n.dot(v)) - v).normalized()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_faces_viewer() {
        let ctx = light_eval_context_create(
            Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(ctx.normal, Vec3::new(0.0, 0.0, 1.0));
        let t = light_eval_context_create_transmission(
            Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0), 2.0);
        assert_eq!(t.normal, Vec3::new(0.0, 0.0, -1.0));
        assert!(t.is_transmission);
    }
    #[test]
    fn probe_ray_bias_and_reflect() {
        let ctx = light_eval_context_create(
            Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 1.0));
        let ray = bxdf_lightprobe_ray(&ctx, Vec3::new(0.0, 0.0, 2.0), Vec3::ONE, 0.5, 0.01);
        assert_eq!(ray.direction, Vec3::new(0.0, 0.0, 1.0));
        assert!((ray.origin.z - 0.01).abs() < 1e-6);
        assert_eq!(reflect(Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 1.0)),
                   Vec3::new(0.0, 0.0, 1.0));
    }
}
