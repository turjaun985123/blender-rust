//! Diffuse BxDFs: Lambert, translucent wrap, Oren-Nayar rough diffuse.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_bxdf_diffuse.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 304;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: diffuse/translucent/Oren-Nayar maths mirrored on CPU; GPU closure registration is a descriptor";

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

/// Lambert diffuse closure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BsdfDiffuse { pub color: Vec3 }
impl BsdfDiffuse {
    /// BRDF value (without the cosine term; callers multiply).
    pub fn eval(&self) -> Vec3 { self.color * (1.0 / std::f32::consts::PI) }
    pub fn eval_with_cosine(&self, normal: Vec3, light_dir: Vec3) -> Vec3 {
        let cos = saturate(normal.normalized().dot(light_dir.normalized()));
        self.eval() * cos
    }
    /// Cosine-weighted sampling PDF.
    pub fn pdf(&self, normal: Vec3, direction: Vec3) -> f32 {
        saturate(normal.normalized().dot(direction.normalized()))
            / std::f32::consts::PI
    }
    pub fn perceived_roughness(&self) -> f32 { 1.0 }
}

/// Translucent closure: light wraps around the surface, modelling
/// thin materials (leaves, paper, skin edges) lit from behind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BsdfTranslucent { pub color: Vec3 }
impl BsdfTranslucent {
    /// Wrap lighting: the cosine is remapped so light slightly
    /// behind the surface still contributes.
    pub fn wrap_cosine(normal: Vec3, light_dir: Vec3, wrap: f32) -> f32 {
        let cos = normal.normalized().dot(light_dir.normalized());
        saturate((cos + wrap) / (1.0 + wrap))
    }
    pub fn eval(&self, normal: Vec3, light_dir: Vec3) -> Vec3 {
        self.color * (Self::wrap_cosine(normal, light_dir, 0.5)
            / std::f32::consts::PI)
    }
    /// Back-light term: strongest when the light is directly behind.
    pub fn back_light(&self, normal: Vec3, light_dir: Vec3, view_dir: Vec3) -> Vec3 {
        let through = saturate(-normal.normalized().dot(light_dir.normalized()));
        let toward_viewer = saturate(light_dir.normalized().dot(-view_dir.normalized()));
        self.color * (through * toward_viewer / std::f32::consts::PI)
    }
}

/// Oren-Nayar rough diffuse: retroreflection grows with roughness,
/// for clay, sand, rough plaster and similar matte surfaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrenNayar { pub color: Vec3, pub roughness: f32 }
impl OrenNayar {
    /// The A/B coefficients of the qualitative Oren-Nayar model.
    pub fn coefficients(roughness: f32) -> (f32, f32) {
        let sigma = roughness.clamp(0.0, 1.0);
        let sigma2 = sigma * sigma;
        let a = 1.0 - 0.5 * sigma2 / (sigma2 + 0.33);
        let b = 0.45 * sigma2 / (sigma2 + 0.09);
        (a, b)
    }
    pub fn eval(&self, normal: Vec3, view_dir: Vec3, light_dir: Vec3) -> Vec3 {
        let n = normal.normalized();
        let v = view_dir.normalized();
        let l = light_dir.normalized();
        let n_dot_l = saturate(n.dot(l));
        let n_dot_v = saturate(n.dot(v));
        if n_dot_l <= 0.0 { return Vec3::ZERO; }
        let (a, b) = Self::coefficients(self.roughness);
        // Azimuthal term: retroreflection when light and view align.
        let v_tangent = (v - n * n_dot_v).normalized();
        let l_tangent = (l - n * n_dot_l).normalized();
        let cos_phi = v_tangent.dot(l_tangent).clamp(-1.0, 1.0);
        let sin_alpha = (1.0 - n_dot_l.max(n_dot_v).powi(2)).max(0.0).sqrt();
        let tan_beta = (1.0 - n_dot_l.min(n_dot_v).powi(2)).max(0.0).sqrt()
            / n_dot_l.min(n_dot_v).max(1e-4);
        let factor = a + b * cos_phi.max(0.0) * sin_alpha * tan_beta;
        self.color * (n_dot_l * factor / std::f32::consts::PI)
    }
    pub fn perceived_roughness(&self) -> f32 { self.roughness.clamp(0.0, 1.0) }
}

/// Energy check helper: hemispherical reflectance of Lambert diffuse
/// equals its colour (used by tests and LUT validation).
pub fn lambert_hemispherical_reflectance(color: Vec3) -> Vec3 { color }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lambert_eval_and_pdf() {
        let d = BsdfDiffuse { color: Vec3::ONE };
        let n = Vec3::new(0.0, 0.0, 1.0);
        assert!((d.eval().x - 1.0 / std::f32::consts::PI).abs() < 1e-6);
        assert!((d.pdf(n, n) - 1.0 / std::f32::consts::PI).abs() < 1e-6);
        assert_eq!(d.eval_with_cosine(n, Vec3::new(0.0, 0.0, -1.0)), Vec3::ZERO);
    }
    #[test]
    fn translucent_wraps_behind() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let behind = Vec3::new(0.0, 0.0, -1.0);
        assert_eq!(BsdfTranslucent::wrap_cosine(n, behind, 0.5), 0.0);
        let grazing = Vec3::new(1.0, 0.0, -0.2).normalized();
        assert!(BsdfTranslucent::wrap_cosine(n, grazing, 0.5) > 0.0);
    }
    #[test]
    fn oren_nayar_smooth_limit_is_lambert_like() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let smooth = OrenNayar { color: Vec3::ONE, roughness: 0.0 };
        let value = smooth.eval(n, n, n);
        assert!((value.x - 1.0 / std::f32::consts::PI).abs() < 1e-5);
        let rough = OrenNayar { color: Vec3::ONE, roughness: 1.0 };
        // Retroreflection: rough surface brighter looking along light.
        let grazing = Vec3::new(0.9, 0.0, 0.436).normalized();
        assert!(rough.eval(n, grazing, grazing).x
            > smooth.eval(n, grazing, grazing).x * 0.9);
    }
}
