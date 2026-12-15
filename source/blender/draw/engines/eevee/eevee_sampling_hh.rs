//! Sampling state: sample counts, interactive/static accumulation, clamp/scale queries and distribution samplers.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_sampling.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 282;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Sampling dimensions (mirror of the shared header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SamplingDimension {
    FilterU = 0, FilterV = 1, LensU = 2, LensV = 3, Time = 4,
    ShadowU = 5, ShadowV = 6, ShadowW = 7, ShadowX = 8, ShadowY = 9,
    Closure = 10, Lightprobe = 11, Transparency = 12,
    SssU = 13, SssV = 14, RaytraceU = 15, RaytraceV = 16,
    RaytraceW = 17, RaytraceX = 18, AoU = 19, AoV = 20, AoW = 21,
    CurvesU = 22, VolumeU = 23, VolumeV = 24, VolumeW = 25,
    ShadowI = 26, ShadowJ = 27, ShadowK = 28,
    GbufferU = 29, GbufferV = 30, GbufferW = 31,
    FilmU = 32, PanoramicU = 33, PanoramicV = 34,
}
impl SamplingDimension { pub fn index(self) -> usize { self as usize } }
pub const SAMPLING_DIMENSION_COUNT: usize = 36;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SamplingData { pub dimensions: [f32; SAMPLING_DIMENSION_COUNT] }
impl Default for SamplingData {
    fn default() -> Self { Self { dimensions: [0.0; SAMPLING_DIMENSION_COUNT] } }
}

/// Clamp/scale uniform data queried by the module.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClampData {
    pub sun_threshold: f32,
    pub surface_direct: f32,
    pub surface_indirect: f32,
    pub volume_direct: f32,
    pub volume_indirect: f32,
    pub direct_scale: f32,
    pub indirect_scale: f32,
}
impl Default for ClampData {
    fn default() -> Self {
        Self { sun_threshold: Sampling::UNCLAMPED_MAX,
               surface_direct: Sampling::UNCLAMPED_MAX,
               surface_indirect: Sampling::UNCLAMPED_MAX,
               volume_direct: Sampling::UNCLAMPED_MAX,
               volume_indirect: Sampling::UNCLAMPED_MAX,
               direct_scale: 1.0, indirect_scale: 1.0 }
    }
}

#[derive(Clone, Debug)]
pub struct Sampling {
    pub sample: u64,
    pub sample_count: u64,
    pub dof_ring_count: u64,
    pub dof_sample_count: u64,
    pub motion_blur_steps: u64,
    pub viewport_sample: i64,
    pub reset: bool,
    pub interactive_mode: bool,
    pub time_limit: f32,
    pub start_render_time: f32,
    pub current_time: f32,
    pub use_custom_pixel_jitter_sample: bool,
    pub custom_pixel_jitter_sample: [f32; 2],
    pub data: SamplingData,
    pub clamp_data: ClampData,
}
impl Default for Sampling {
    fn default() -> Self {
        Self { sample: 0, sample_count: 64, dof_ring_count: 0,
               dof_sample_count: 1, motion_blur_steps: 1, viewport_sample: 0,
               reset: false, interactive_mode: false, time_limit: 0.0,
               start_render_time: 0.0, current_time: 0.0,
               use_custom_pixel_jitter_sample: false,
               custom_pixel_jitter_sample: [0.0; 2],
               data: SamplingData::default(), clamp_data: ClampData::default() }
    }
}
impl Sampling {
    /// Samples in the first ring of jittered depth of field.
    pub const DOF_WEB_DENSITY: u64 = 6;
    /// Viewport infinite-rendering sample count.
    pub const INFINITE_SAMPLE_COUNT: u64 = 0x00FF_FFFF;
    pub const INTERACTIVE_SAMPLE_AA: u64 = 8;
    pub const INTERACTIVE_SAMPLE_RAYTRACE: u64 = 32;
    pub const INTERACTIVE_SAMPLE_VOLUME: u64 = 32;
    pub const INTERACTIVE_SAMPLE_MAX: u64 = Self::INTERACTIVE_SAMPLE_AA
        * Self::INTERACTIVE_SAMPLE_RAYTRACE
        * Self::INTERACTIVE_SAMPLE_VOLUME;
    pub const UNCLAMPED_MAX: f32 = 1e20;
    /// Samples before static accumulation takes over from interactive.
    pub const INTERACTIVE_MODE_THRESHOLD: i64 = 3;

    pub fn rng_get(&self, dim: SamplingDimension) -> f32 {
        self.data.dimensions[dim.index()]
    }
    pub fn rng_2d_get(&self, start: SamplingDimension) -> [f32; 2] {
        let i = start.index();
        [self.data.dimensions[i], self.data.dimensions[i + 1]]
    }
    pub fn rng_3d_get(&self, start: SamplingDimension) -> [f32; 3] {
        let i = start.index();
        [self.data.dimensions[i], self.data.dimensions[i + 1],
         self.data.dimensions[i + 2]]
    }
    pub fn check_time_limit_reached(&self) -> bool {
        self.time_limit > 0.0 && self.sample > 0 && self.viewport_sample > 0
            && self.current_time - self.start_render_time >= self.time_limit
    }
    pub fn finished(&self) -> bool {
        self.sample >= self.sample_count || self.check_time_limit_reached()
    }
    pub fn finished_viewport(&self) -> bool {
        (self.viewport_sample as u64 >= self.sample_count
            && !self.interactive_mode)
            || self.check_time_limit_reached()
    }
    pub fn use_clamp_direct(&self) -> bool {
        self.clamp_data.surface_direct != Self::UNCLAMPED_MAX
    }
    pub fn use_clamp_indirect(&self) -> bool {
        self.clamp_data.surface_indirect != Self::UNCLAMPED_MAX
    }
    pub fn use_direct_scale(&self) -> bool {
        self.clamp_data.direct_scale != 1.0
    }
    pub fn use_indirect_scale(&self) -> bool {
        self.clamp_data.indirect_scale != 1.0
    }
    /// New motion-blur step: sync must run again.
    pub fn do_render_sync(&self) -> bool {
        let per_step = self.sample_count / self.motion_blur_steps.max(1);
        per_step > 0 && self.sample % per_step == 0
    }
    pub fn dof_ring_count_get(&self) -> u64 { self.dof_ring_count }
    pub fn dof_sample_count_get(&self) -> u64 { self.dof_sample_count }
}

/// Special ball distribution: orthogonal projections are (close to)
/// uniform discs. `rand` components in [0, 1].
pub fn sample_ball(rand: [f32; 3]) -> [f32; 3] {
    let z = rand[0] * 2.0 - 1.0;
    let r = (1.0 - z * z).max(0.0).sqrt();
    let omega = rand[1] * 2.0 * std::f32::consts::PI;
    let scale = rand[2].sqrt().sqrt();
    [r * omega.cos() * scale, r * omega.sin() * scale, z * scale]
}
/// Uniform disc distribution.
pub fn sample_disk(rand: [f32; 2]) -> [f32; 2] {
    let omega = rand[1] * 2.0 * std::f32::consts::PI;
    let r = rand[0].sqrt();
    [r * omega.cos(), r * omega.sin()]
}
/// Uniform Z-positive hemisphere.
pub fn sample_hemisphere(rand: [f32; 2]) -> [f32; 3] {
    let omega = rand[1] * 2.0 * std::f32::consts::PI;
    let cos_theta = rand[0];
    let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
    [sin_theta * omega.cos(), sin_theta * omega.sin(), cos_theta]
}
/// Uniform sphere.
pub fn sample_sphere(rand: [f32; 2]) -> [f32; 3] {
    let omega = rand[1] * 2.0 * std::f32::consts::PI;
    let cos_theta = rand[0] * 2.0 - 1.0;
    let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
    [sin_theta * omega.cos(), sin_theta * omega.sin(), cos_theta]
}
/// Uniform disc via Fibonacci spiral, randomly rotated.
pub fn sample_spiral(rand: [f32; 2]) -> [f32; 2] {
    let mut omega = 4.0 * std::f32::consts::PI
        * (1.0 + 5.0f32.sqrt()) * rand[0];
    omega += rand[1] * 2.0 * std::f32::consts::PI;
    let r = rand[0].sqrt();
    [r * omega.cos(), r * omega.sin()]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distributions_and_state() {
        let s = sample_sphere([0.5, 0.0]);
        assert!((s[0] - 1.0).abs() < 1e-6 && s[2].abs() < 1e-6);
        assert_eq!(sample_disk([0.0, 0.25]), [0.0, 0.0]);
        let h = sample_hemisphere([1.0, 0.0]);
        assert!((h[2] - 1.0).abs() < 1e-6);
        let mut sampling = Sampling::default();
        sampling.sample_count = 8;
        sampling.motion_blur_steps = 2;
        sampling.sample = 4;
        assert!(sampling.do_render_sync());
        assert!(!sampling.use_clamp_direct());
        sampling.clamp_data.direct_scale = 2.0;
        assert!(sampling.use_direct_scale());
    }
}
