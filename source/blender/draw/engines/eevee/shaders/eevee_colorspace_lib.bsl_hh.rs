//! Colour-space helpers: YCoCg, log encoding, safe colour clamping.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_colorspace_lib.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;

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

/// Scene-linear RGB to YCoCg: luma plus two chroma channels. Used
/// where chroma can be stored/filtered at lower precision than luma.
pub fn yco_cg_from_scene_linear(c: Vec3) -> Vec3 {
    Vec3::new(
        0.25 * c.x + 0.5 * c.y + 0.25 * c.z,
        0.5 * c.x - 0.5 * c.z,
        -0.25 * c.x + 0.5 * c.y - 0.25 * c.z,
    )
}
pub fn scene_linear_from_yco_cg(c: Vec3) -> Vec3 {
    Vec3::new(
        c.x + c.y - c.z,
        c.x + c.z,
        c.x - c.y - c.z,
    )
}

/// Log encoding for HDR storage in limited-precision buffers: maps
/// [0, inf) into a bounded range with roughly constant relative
/// error. Base and offset chosen so typical radiance 0..16 keeps
/// good precision.
pub fn log_from_scene_linear(c: Vec3) -> Vec3 {
    c.map(|v| (1.0 + v.max(0.0)).ln() / 16f32.ln())
}
pub fn scene_linear_from_log(c: Vec3) -> Vec3 {
    c.map(|v| (16f32.ln() * v).exp() - 1.0)
}

/// Make a colour safe for further maths: no NaN, no negatives, no
/// infinities. Shader code calls this on user/node outputs so one
/// bad value cannot poison a whole frame through accumulation.
pub fn safe_color(c: Vec3) -> Vec3 {
    c.map(|v| if v.is_finite() { v.max(0.0) } else { 0.0 })
}

/// Clamp brightness while preserving hue: scale the whole colour
/// down when its brightest channel exceeds the limit.
pub fn brightness_clamp_max(c: Vec3, max_brightness: f32) -> Vec3 {
    let c = safe_color(c);
    let peak = c.max_component();
    if peak > max_brightness && peak > 0.0 {
        c * (max_brightness / peak)
    } else {
        c
    }
}

/// Luminance (Rec. 709) of a scene-linear colour.
pub fn luminance(c: Vec3) -> f32 {
    c.x * 0.2126 + c.y * 0.7152 + c.z * 0.0722
}

/// sRGB transfer helpers for display-referred previews.
pub fn linear_to_srgb(c: Vec3) -> Vec3 {
    c.map(|v| {
        let v = v.max(0.0);
        if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
    })
}
pub fn srgb_to_linear(c: Vec3) -> Vec3 {
    c.map(|v| {
        let v = v.clamp(0.0, 1.0);
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn yco_cg_round_trip() {
        let c = Vec3::new(0.2, 0.5, 0.9);
        let back = scene_linear_from_yco_cg(yco_cg_from_scene_linear(c));
        assert!((back - c).length() < 1e-6);
    }
    #[test]
    fn log_round_trip() {
        let c = Vec3::new(0.0, 1.0, 15.0);
        let back = scene_linear_from_log(log_from_scene_linear(c));
        assert!((back - c).length() < 1e-4);
    }
    #[test]
    fn safe_and_clamp() {
        let c = safe_color(Vec3::new(f32::NAN, -1.0, f32::INFINITY));
        assert_eq!(c, Vec3::ZERO);
        let clamped = brightness_clamp_max(Vec3::new(4.0, 2.0, 1.0), 2.0);
        assert_eq!(clamped, Vec3::new(2.0, 1.0, 0.5));
    }
    #[test]
    fn srgb_round_trip() {
        let c = Vec3::new(0.1, 0.5, 0.9);
        let back = srgb_to_linear(linear_to_srgb(c));
        assert!((back - c).length() < 1e-5);
    }
}
