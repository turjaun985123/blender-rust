//! Sampling dimensions of the low-discrepancy sequence and the depth-of-field web pattern counts, shared with shaders.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_sampling_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 87;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One decorrelated random dimension per use site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum SamplingDimension {
    FilterU = 0, FilterV = 1, LensU = 2, LensV = 3, Time = 4,
    ShadowU = 5, ShadowV = 6, ShadowW = 7, ShadowX = 8, ShadowY = 9,
    Closure = 10, Lightprobe = 11, Transparency = 12,
    SssU = 13, SssV = 14,
    RaytraceU = 15, RaytraceV = 16, RaytraceW = 17, RaytraceX = 18,
    AoU = 19, AoV = 20, AoW = 21, CurvesU = 22,
    VolumeU = 23, VolumeV = 24, VolumeW = 25,
    ShadowI = 26, ShadowJ = 27, ShadowK = 28,
    GbufferU = 29, GbufferV = 30, GbufferW = 31,
    FilmU = 32, PanoramicU = 33, PanoramicV = 34,
}
impl SamplingDimension {
    pub const ALL: [Self; 35] = [
        Self::FilterU, Self::FilterV, Self::LensU, Self::LensV, Self::Time,
        Self::ShadowU, Self::ShadowV, Self::ShadowW, Self::ShadowX, Self::ShadowY,
        Self::Closure, Self::Lightprobe, Self::Transparency, Self::SssU, Self::SssV,
        Self::RaytraceU, Self::RaytraceV, Self::RaytraceW, Self::RaytraceX,
        Self::AoU, Self::AoV, Self::AoW, Self::CurvesU,
        Self::VolumeU, Self::VolumeV, Self::VolumeW,
        Self::ShadowI, Self::ShadowJ, Self::ShadowK,
        Self::GbufferU, Self::GbufferV, Self::GbufferW,
        Self::FilmU, Self::PanoramicU, Self::PanoramicV,
    ];
    pub fn index(self) -> usize { self as usize }
}

/// Array capacity: covers every dimension, multiple of 4.
pub const SAMPLING_DIMENSION_COUNT: usize = 36;

/// Per-sample random values in [0, 1). Storage-buffer resident upstream
/// because of the scalar array.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct SamplingData {
    pub dimensions: [f32; SAMPLING_DIMENSION_COUNT],
}
impl Default for SamplingData {
    fn default() -> Self { Self { dimensions: [0.0; SAMPLING_DIMENSION_COUNT] } }
}
impl SamplingData {
    pub fn get(&self, dim: SamplingDimension) -> f32 { self.dimensions[dim.index()] }
    pub fn set(&mut self, dim: SamplingDimension, value: f32) {
        self.dimensions[dim.index()] = value;
    }
    pub fn get2(&self, start: SamplingDimension) -> [f32; 2] {
        [self.dimensions[start.index()], self.dimensions[start.index() + 1]]
    }
    pub fn get3(&self, start: SamplingDimension) -> [f32; 3] {
        let i = start.index();
        [self.dimensions[i], self.dimensions[i + 1], self.dimensions[i + 2]]
    }
    pub fn all_in_unit_range(&self) -> bool {
        self.dimensions.iter().all(|v| *v >= 0.0 && *v < 1.0)
    }
}

/// Total samples in a web pattern of the given density / ring count.
pub fn sampling_web_sample_count_get(web_density: i32, ring_count: i32) -> i32 {
    ((ring_count * ring_count + ring_count) / 2) * web_density + 1
}
/// Lowest ring count containing at least `sample_count` samples
/// (inversion of the count formula, positive root).
pub fn sampling_web_ring_count_get(web_density: i32, sample_count: i32) -> i32 {
    let x = 2.0 * (sample_count as f32 - 1.0) / web_density as f32;
    let discriminant = 1.0 + 4.0 * x;
    (0.5 * (discriminant.sqrt() - 1.0)).ceil() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_counts_round_trip() {
        assert_eq!(SAMPLING_DIMENSION_COUNT % 4, 0);
        assert!(SamplingDimension::ALL.len() <= SAMPLING_DIMENSION_COUNT);
        for rings in 0..8 {
            let count = sampling_web_sample_count_get(6, rings);
            assert_eq!(sampling_web_ring_count_get(6, count), rings);
        }
        assert_eq!(sampling_web_sample_count_get(6, 6), 127);
    }
}
