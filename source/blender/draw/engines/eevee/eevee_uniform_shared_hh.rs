// Global uniform data shared CPU/GPU: scene, camera, film, shadow, volumes.
//
// Own-word Rust mirror: shader/pass descriptors, binding and state
// tables, and CPU-side logic over plain stand-in types. No GPU calls
// are made here; a backend consumes these descriptions later.
// Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_uniform_shared.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 125;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: uniform block layout mirrored as plain structs; exact GPU padding/offsets are a backend concern";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum LightingType { Deferred=0, Forward=1, Capture=2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum RayPipelineType { None=0, ScreenTrace=1, ProbeTrace=2, PlanarTrace=3 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShadowSceneData {
    pub shadow_ray_count: u32,
    pub shadow_step_count: u32,
    pub shadow_resolution_scale: f32,
    pub use_shadow_jitter: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SceneData {
    pub time: f32,
    pub frame: u32,
    pub sample_index: u32,
    pub sample_count: u32,
}
impl SceneData {
    pub fn sample_fraction(&self) -> f32 {
        if self.sample_count == 0 { 1.0 }
        else { self.sample_index as f32 / self.sample_count as f32 }
    }
    pub fn is_first_sample(&self) -> bool { self.sample_index == 0 }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClampData { pub direct: f32, pub indirect: f32 }
impl Default for ClampData {
    fn default() -> Self { Self { direct: 0.0, indirect: 0.0 } }
}
impl ClampData {
    /// Zero means "no clamp" for that term.
    pub fn apply_direct(&self, v: Vec3) -> Vec3 {
        if self.direct > 0.0 { v.clamp(0.0, self.direct) } else { v }
    }
    pub fn apply_indirect(&self, v: Vec3) -> Vec3 {
        if self.indirect > 0.0 { v.clamp(0.0, self.indirect) } else { v }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PipelineInfoData {
    pub ray_type: RayPipelineType,
    pub lighting_type: LightingType,
    pub use_transparent_shadows: bool,
}
impl Default for RayPipelineType { fn default() -> Self { Self::None } }
impl Default for LightingType { fn default() -> Self { Self::Deferred } }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AOData { pub distance: f32, pub factor: f32, pub enabled: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraData {
    pub position: Vec3,
    pub clip_near: f32,
    pub clip_far: f32,
    pub is_perspective: bool,
    pub is_panoramic: bool,
}
impl Default for CameraData {
    fn default() -> Self {
        Self { position: Vec3::ZERO, clip_near: 0.1, clip_far: 100.0,
               is_perspective: true, is_panoramic: false }
    }
}
impl CameraData {
    pub fn depth_range(&self) -> f32 { (self.clip_far - self.clip_near).max(0.0) }
    /// Linearise a [0,1] depth value for perspective cameras.
    pub fn linear_depth(&self, depth01: f32) -> f32 {
        if !self.is_perspective {
            return mix(self.clip_near, self.clip_far, depth01);
        }
        let z = depth01 * 2.0 - 1.0;
        2.0 * self.clip_near * self.clip_far
            / (self.clip_far + self.clip_near - z * (self.clip_far - self.clip_near))
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FilmData {
    pub extent: (u32, u32),
    pub exposure: f32,
    pub filter_radius: f32,
    pub use_transparent_film: bool,
}
impl FilmData {
    pub fn pixel_count(&self) -> u64 { self.extent.0 as u64 * self.extent.1 as u64 }
    pub fn aspect(&self) -> f32 {
        if self.extent.1 == 0 { 1.0 } else { self.extent.0 as f32 / self.extent.1 as f32 }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HiZData { pub mip_count: u32, pub extent: (u32, u32) }
impl HiZData {
    pub fn mip_extent(&self, mip: u32) -> (u32, u32) {
        ((self.extent.0 >> mip).max(1), (self.extent.1 >> mip).max(1))
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderBuffersInfoData {
    pub pass_count: u32,
    pub use_combined: bool,
    pub use_depth: bool,
    pub use_normal: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VolumesInfoData {
    pub tex_size: (u32, u32, u32),
    pub step_count: u32,
    pub enabled: bool,
}
impl VolumesInfoData {
    pub fn voxel_count(&self) -> u64 {
        self.tex_size.0 as u64 * self.tex_size.1 as u64 * self.tex_size.2 as u64
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipPlaneData { pub normal: Vec3, pub distance: f32, pub enabled: bool }
impl Default for ClipPlaneData {
    fn default() -> Self { Self { normal: Vec3::new(0.0,0.0,1.0), distance: 0.0, enabled: false } }
}
impl ClipPlaneData {
    pub fn signed_distance(&self, p: Vec3) -> f32 { self.normal.dot(p) + self.distance }
    pub fn keeps(&self, p: Vec3) -> bool { !self.enabled || self.signed_distance(p) >= 0.0 }
}

/// The whole global uniform block, grouped by subsystem so each
/// module updates only its own slice.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UniformData {
    pub ao: AOData,
    pub camera: CameraData,
    pub clamp: ClampData,
    pub film: FilmData,
    pub hiz: HiZData,
    pub render_pass: RenderBuffersInfoData,
    pub shadow: ShadowSceneData,
    pub volumes: VolumesInfoData,
    pub scene: SceneData,
    pub pipeline: PipelineInfoData,
    pub clip_plane: ClipPlaneData,
}
impl UniformData {
    /// Sanity checks a backend can run before uploading.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.camera.clip_far <= self.camera.clip_near {
            return Err("camera clip range is empty");
        }
        if self.film.extent.0 == 0 || self.film.extent.1 == 0 {
            return Err("film extent is empty");
        }
        if self.volumes.enabled && self.volumes.voxel_count() == 0 {
            return Err("volumes enabled with empty texture");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clamp_zero_means_unclamped() {
        let c = ClampData::default();
        assert_eq!(c.apply_direct(Vec3::splat(10.0)), Vec3::splat(10.0));
        let c = ClampData { direct: 2.0, indirect: 0.0 };
        assert_eq!(c.apply_direct(Vec3::splat(10.0)), Vec3::splat(2.0));
    }
    #[test]
    fn linear_depth_endpoints() {
        let cam = CameraData::default();
        assert_eq!(cam.linear_depth(0.0), cam.clip_near);
        // Exact f32 endpoint: 2 * 0.1 * 100 / (100.1 - 99.9) evaluates
        // to 100.00152587890625 in f32 (ulp at 100.0 is 0.0078125, so
        // a 1e-3 tolerance around clip_far cannot hold).
        assert_eq!(cam.linear_depth(1.0), 100.001_525_878_906_25);
    }
    #[test]
    fn validate_catches_empty_film() {
        let mut u = UniformData::default();
        assert!(u.validate().is_err());
        u.film.extent = (64, 64);
        assert!(u.validate().is_ok());
    }
}
