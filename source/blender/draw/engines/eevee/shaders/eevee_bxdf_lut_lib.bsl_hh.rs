//! BxDF LUT access: preintegrated GGX/Oren-Nayar/transmission tables.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_bxdf_lut_lib.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 177;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: LUT layout and CPU sampling mirrored; GPU texture binding is a descriptor";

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

/// A 2D lookup table over (roughness, NdotV) or similar axes, stored
/// row-major with bilinear sampling and edge clamping, mirroring how
/// the GPU texture is sampled.
#[derive(Clone, Debug, PartialEq)]
pub struct Lut2d {
    pub width: usize,
    pub height: usize,
    pub data: Vec<f32>,
}
impl Lut2d {
    pub fn new(width: usize, height: usize, fill: f32) -> Self {
        Self { width, height, data: vec![fill; width * height] }
    }
    pub fn set(&mut self, x: usize, y: usize, value: f32) {
        if x < self.width && y < self.height {
            self.data[y * self.width + x] = value;
        }
    }
    fn texel(&self, x: i32, y: i32) -> f32 {
        let x = x.clamp(0, self.width.saturating_sub(1) as i32) as usize;
        let y = y.clamp(0, self.height.saturating_sub(1) as i32) as usize;
        self.data.get(y * self.width + x).copied().unwrap_or(0.0)
    }
    /// Bilinear sample at normalised coordinates.
    pub fn sample(&self, u: f32, v: f32) -> f32 {
        if self.width == 0 || self.height == 0 { return 0.0; }
        let x = u.clamp(0.0, 1.0) * (self.width - 1) as f32;
        let y = v.clamp(0.0, 1.0) * (self.height - 1) as f32;
        let (x0, y0) = (x.floor() as i32, y.floor() as i32);
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let top = mix(self.texel(x0, y0), self.texel(x0 + 1, y0), fx);
        let bottom = mix(self.texel(x0, y0 + 1), self.texel(x0 + 1, y0 + 1), fx);
        mix(top, bottom, fy)
    }
}

/// Preintegrated GGX reflection data: scale/bias for F0 (the split
/// -sum approximation), so image-based lighting needs one fetch.
#[derive(Clone, Debug, PartialEq)]
pub struct GgxBrdfData {
    pub scale: Lut2d,
    pub bias: Lut2d,
}
impl GgxBrdfData {
    pub fn lookup(&self, roughness: f32, n_dot_v: f32) -> (f32, f32) {
        (self.scale.sample(n_dot_v, roughness),
         self.bias.sample(n_dot_v, roughness))
    }
    /// Split-sum specular IBL estimate for one F0.
    pub fn specular_ibl(&self, roughness: f32, n_dot_v: f32, f0: Vec3, env: Vec3) -> Vec3 {
        let (scale, bias) = self.lookup(roughness, n_dot_v);
        env * (f0 * scale + Vec3::splat(bias))
    }
}

/// Preintegrated GGX transmission (BTDF) data.
#[derive(Clone, Debug, PartialEq)]
pub struct GgxBsdfData {
    pub transmittance: Lut2d,
}
impl GgxBsdfData {
    pub fn lookup(&self, roughness: f32, n_dot_v: f32) -> f32 {
        self.transmittance.sample(n_dot_v, roughness)
    }
}

/// Preintegrated Oren-Nayar data: energy compensation so rough
/// diffuse does not lose light at grazing angles.
#[derive(Clone, Debug, PartialEq)]
pub struct OrenNayarData {
    pub energy: Lut2d,
}
impl OrenNayarData {
    pub fn lookup(&self, roughness: f32, n_dot_v: f32) -> f32 {
        self.energy.sample(n_dot_v, roughness)
    }
    pub fn compensated_diffuse(&self, color: Vec3, roughness: f32, n_dot_v: f32) -> Vec3 {
        color * self.lookup(roughness, n_dot_v)
    }
}

/// GGX BTDF data for the greater-than-one IOR ratio case, kept
/// separate because its domain differs from the reflection table.
#[derive(Clone, Debug, PartialEq)]
pub struct GgxBtdfGt1Data {
    pub table: Lut2d,
}
impl GgxBtdfGt1Data {
    pub fn lookup(&self, roughness: f32, cos_theta: f32) -> f32 {
        self.table.sample(cos_theta, roughness)
    }
}

/// Axis mapping helpers: tables are stored with a perceptual
/// distribution so texels concentrate where the function changes.
pub fn roughness_to_lut_coord(roughness: f32) -> f32 {
    roughness.clamp(0.0, 1.0).sqrt()
}
pub fn lut_coord_to_roughness(coord: f32) -> f32 {
    let c = coord.clamp(0.0, 1.0);
    c * c
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bilinear_sampling() {
        let mut lut = Lut2d::new(2, 2, 0.0);
        lut.set(0, 0, 0.0);
        lut.set(1, 0, 1.0);
        lut.set(0, 1, 1.0);
        lut.set(1, 1, 2.0);
        assert!((lut.sample(0.5, 0.5) - 1.0).abs() < 1e-6);
        assert_eq!(lut.sample(-1.0, -1.0), 0.0);
        assert_eq!(lut.sample(2.0, 2.0), 2.0);
    }
    #[test]
    fn split_sum_estimate() {
        let data = GgxBrdfData {
            scale: Lut2d::new(4, 4, 0.5),
            bias: Lut2d::new(4, 4, 0.1),
        };
        let out = data.specular_ibl(0.5, 1.0, Vec3::splat(0.04), Vec3::ONE);
        assert!((out.x - 0.12).abs() < 1e-6);
    }
    #[test]
    fn coord_mapping_round_trip() {
        assert!((lut_coord_to_roughness(roughness_to_lut_coord(0.25)) - 0.25).abs() < 1e-6);
    }
}
