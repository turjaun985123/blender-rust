//! Volume integration data shared CPU/GPU.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_volume_shared.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;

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

/// Parameters of the froxel (frustum-voxel) volume integration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumesInfoData {
    /// Froxel grid dimensions.
    pub tex_size: (u32, u32, u32),
    /// World-space depth range the grid covers.
    pub integration_start: f32,
    pub integration_end: f32,
    /// Exponential depth distribution exponent: slices are denser
    /// near the camera where detail matters most.
    pub depth_distribution: f32,
    pub tile_size: u32,
    pub enabled: bool,
}
impl Default for VolumesInfoData {
    fn default() -> Self {
        Self { tex_size: (0, 0, 0), integration_start: 0.0, integration_end: 100.0,
               depth_distribution: 1.0, tile_size: 8, enabled: false }
    }
}
impl VolumesInfoData {
    pub fn voxel_count(&self) -> u64 {
        self.tex_size.0 as u64 * self.tex_size.1 as u64 * self.tex_size.2 as u64
    }
    pub fn depth_range(&self) -> f32 {
        (self.integration_end - self.integration_start).max(0.0)
    }
    /// Depth of slice `z` (0-based) under the exponential mapping.
    pub fn slice_depth(&self, z: u32) -> f32 {
        if self.tex_size.2 == 0 { return self.integration_start; }
        let t = (z as f32 + 0.5) / self.tex_size.2 as f32;
        self.integration_start + self.depth_range() * t.powf(self.depth_distribution.max(0.01))
    }
    /// Inverse: which slice a world depth falls into.
    pub fn depth_to_slice(&self, depth: f32) -> u32 {
        if self.tex_size.2 == 0 || self.depth_range() <= 0.0 { return 0; }
        let t = ((depth - self.integration_start) / self.depth_range()).clamp(0.0, 1.0);
        let u = t.powf(1.0 / self.depth_distribution.max(0.01));
        ((u * self.tex_size.2 as f32) as u32).min(self.tex_size.2 - 1)
    }
    /// Occupancy bitmask layers needed for the depth dimension
    /// (32 slices per layer).
    pub fn occupancy_layers(&self) -> u32 {
        self.tex_size.2.div_ceil(32)
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.enabled && self.voxel_count() == 0 {
            return Err("volumes enabled with empty grid");
        }
        if self.integration_end < self.integration_start {
            return Err("integration range inverted");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slice_depth_round_trip() {
        let v = VolumesInfoData { tex_size: (64, 36, 64), enabled: true,
                                  ..VolumesInfoData::default() };
        for z in [0, 10, 32, 63] {
            assert_eq!(v.depth_to_slice(v.slice_depth(z)), z);
        }
        assert_eq!(v.occupancy_layers(), 2);
        assert!(v.validate().is_ok());
    }
    #[test]
    fn exponential_slices_cluster_near() {
        let v = VolumesInfoData { tex_size: (1, 1, 10), depth_distribution: 2.0,
                                  ..VolumesInfoData::default() };
        let near_gap = v.slice_depth(1) - v.slice_depth(0);
        let far_gap = v.slice_depth(9) - v.slice_depth(8);
        assert!(far_gap > near_gap);
    }
}
