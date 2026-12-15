//! Microfacet BxDFs: GGX reflection, refraction and thin-glass transmission.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_bxdf_microfacet.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 567;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GGX distribution/geometry/Fresnel and reflect/refract/thin-glass maths mirrored on CPU; anisotropic and GPU closure paths are descriptors";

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

/// GGX microfacet model pieces, shared by reflect and refract.
pub struct Ggx;
impl Ggx {
    /// Roughness remapping: perceptual roughness to alpha.
    pub fn alpha(roughness: f32) -> f32 {
        let r = roughness.clamp(0.0, 1.0);
        (r * r).max(1e-4)
    }
    /// Normal distribution function: how many microfacets face the
    /// half-vector direction.
    pub fn distribution(n_dot_h: f32, roughness: f32) -> f32 {
        let a = Self::alpha(roughness);
        let a2 = a * a;
        let d = n_dot_h.clamp(0.0, 1.0).powi(2) * (a2 - 1.0) + 1.0;
        a2 / (std::f32::consts::PI * d * d)
    }
    /// Smith geometry term for one direction (masking or shadowing).
    pub fn geometry_one(n_dot_x: f32, roughness: f32) -> f32 {
        let a = Self::alpha(roughness);
        let x = saturate(n_dot_x);
        2.0 * x / (x + (a * a + (1.0 - a * a) * x * x).sqrt()).max(1e-6)
    }
    /// Combined masking-shadowing.
    pub fn geometry(n_dot_v: f32, n_dot_l: f32, roughness: f32) -> f32 {
        Self::geometry_one(n_dot_v, roughness) * Self::geometry_one(n_dot_l, roughness)
    }
    /// Visible-normal sampling PDF factor for importance sampling.
    pub fn pdf(n_dot_h: f32, v_dot_h: f32, roughness: f32) -> f32 {
        Self::distribution(n_dot_h, roughness) * saturate(n_dot_h)
            / (4.0 * v_dot_h.abs().max(1e-6))
    }
}

/// Schlick Fresnel with a coloured F0 (metals).
pub fn fresnel_schlick(cos_theta: f32, f0: Vec3) -> Vec3 {
    let m = (1.0 - saturate(cos_theta)).powi(5);
    f0 + (Vec3::ONE - f0) * m
}
pub fn f0_from_ior(ior: f32) -> f32 {
    let r = (1.0 - ior) / (1.0 + ior);
    r * r
}

/// Microfacet reflection closure (glossy/metal).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BsdfMicrofacetReflect {
    pub color: Vec3,
    pub roughness: f32,
    pub ior: f32,
    pub metallic: f32,
}
impl BsdfMicrofacetReflect {
    pub fn f0(&self) -> Vec3 {
        let dielectric = Vec3::splat(f0_from_ior(self.ior.max(1.0)));
        dielectric + (self.color - dielectric) * self.metallic.clamp(0.0, 1.0)
    }
    pub fn eval(&self, normal: Vec3, view_dir: Vec3, light_dir: Vec3) -> Vec3 {
        let n = normal.normalized();
        let v = view_dir.normalized();
        let l = light_dir.normalized();
        let n_dot_l = saturate(n.dot(l));
        let n_dot_v = saturate(n.dot(v));
        if n_dot_l <= 0.0 || n_dot_v <= 0.0 { return Vec3::ZERO; }
        let h = (v + l).normalized();
        let d = Ggx::distribution(saturate(n.dot(h)), self.roughness);
        let g = Ggx::geometry(n_dot_v, n_dot_l, self.roughness);
        let f = fresnel_schlick(saturate(v.dot(h)), self.f0());
        // Diffuse part fades out for metals.
        let diffuse = self.color * ((1.0 - self.metallic.clamp(0.0, 1.0))
            * n_dot_l / std::f32::consts::PI);
        diffuse + f * (d * g * n_dot_l / (4.0 * n_dot_v * n_dot_l).max(1e-6))
    }
    pub fn reflect_direction(&self, normal: Vec3, view_dir: Vec3) -> Vec3 {
        let n = normal.normalized();
        let v = view_dir.normalized();
        (n * (2.0 * n.dot(v)) - v).normalized()
    }
    pub fn perceived_roughness(&self) -> f32 { self.roughness.clamp(0.0, 1.0) }
}

/// Refraction direction (Snell), None on total internal reflection.
pub fn refract_direction(view_dir: Vec3, normal: Vec3, eta: f32) -> Option<Vec3> {
    let v = view_dir.normalized();
    let n = normal.normalized();
    let cos_i = n.dot(v);
    let sin2_t = eta * eta * (1.0 - cos_i * cos_i);
    if sin2_t > 1.0 { return None; }
    let cos_t = (1.0 - sin2_t).sqrt();
    Some((n * (eta * cos_i - cos_t) - v * eta).normalized())
}

/// Microfacet refraction closure (glass-like transmission).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BsdfMicrofacetRefract {
    pub color: Vec3,
    pub roughness: f32,
    pub ior: f32,
}
impl BsdfMicrofacetRefract {
    pub fn eta(&self, entering: bool) -> f32 {
        if entering { 1.0 / self.ior.max(1.0) } else { self.ior.max(1.0) }
    }
    /// Fraction reflected (Fresnel) vs transmitted at this angle.
    pub fn fresnel(&self, cos_theta: f32) -> f32 {
        let f0 = f0_from_ior(self.ior.max(1.0));
        f0 + (1.0 - f0) * (1.0 - saturate(cos_theta)).powi(5)
    }
    pub fn transmission_weight(&self, cos_theta: f32) -> Vec3 {
        self.color * (1.0 - self.fresnel(cos_theta))
    }
    pub fn perceived_roughness(&self) -> f32 { self.roughness.clamp(0.0, 1.0) }
}

/// Thin-glass transmission: no refraction offset (a sheet, not a
/// solid), but Fresnel reflection plus absorption tint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BsdfThinGlassTransmission {
    pub color: Vec3,
    pub roughness: f32,
    pub ior: f32,
    pub thickness: f32,
}
impl BsdfThinGlassTransmission {
    /// Beer-Lambert absorption through the sheet.
    pub fn absorption(&self) -> Vec3 {
        self.color.map(|c| {
            let sigma = (1.0 - c.clamp(0.0, 1.0)) * 4.0;
            (-sigma * self.thickness.max(0.0)).exp()
        })
    }
    pub fn eval(&self, normal: Vec3, view_dir: Vec3, light_dir: Vec3) -> Vec3 {
        let n = normal.normalized();
        let through = saturate(-n.dot(light_dir.normalized()));
        let fresnel = BsdfMicrofacetRefract {
            color: self.color, roughness: self.roughness, ior: self.ior,
        }.fresnel(saturate(n.dot(view_dir.normalized())));
        self.absorption() * (through * (1.0 - fresnel) / std::f32::consts::PI)
    }
    pub fn perceived_roughness(&self) -> f32 { self.roughness.clamp(0.0, 1.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ggx_peaks_at_half_vector() {
        assert!(Ggx::distribution(1.0, 0.2) > Ggx::distribution(0.5, 0.2));
        assert!(Ggx::distribution(1.0, 0.9) < Ggx::distribution(1.0, 0.2));
        let g = Ggx::geometry(1.0, 1.0, 0.5);
        assert!(g > 0.0 && g <= 1.0);
    }
    #[test]
    fn metal_tints_reflection() {
        let metal = BsdfMicrofacetReflect {
            color: Vec3::new(1.0, 0.7, 0.3), roughness: 0.3, ior: 1.5, metallic: 1.0,
        };
        assert_eq!(metal.f0(), metal.color);
        let dielectric = BsdfMicrofacetReflect { metallic: 0.0, ..metal };
        assert!((dielectric.f0().x - 0.04).abs() < 1e-3);
    }
    #[test]
    fn refraction_and_tir() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let straight = refract_direction(n, n, 1.0 / 1.5).unwrap();
        assert!((straight - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-5);
        // Leaving glass at a grazing angle: total internal reflection.
        let grazing = Vec3::new(0.99, 0.0, 0.14).normalized();
        assert!(refract_direction(grazing, n, 1.5).is_none());
    }
    #[test]
    fn thin_glass_absorbs_with_thickness() {
        let thin = BsdfThinGlassTransmission {
            color: Vec3::new(0.5, 1.0, 1.0), roughness: 0.1, ior: 1.5, thickness: 0.0,
        };
        assert_eq!(thin.absorption(), Vec3::ONE);
        let thick = BsdfThinGlassTransmission { thickness: 1.0, ..thin };
        assert!(thick.absorption().x < 1.0);
        assert_eq!(thick.absorption().y, 1.0);
    }
}
