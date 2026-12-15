//! Rust mirror of `source/blender/draw/engines/eevee/eevee_film_shared.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_film_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 163;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const FILM_PRECOMP_SAMPLE_MAX: usize = 16;
pub const FILM_PANORAMIC_SAMPLE_LEN: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum FilmWeightLayerIndex { Accumulation = 0, Distance = 1 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum PassStorageType { Color = 0, Value = 1, Cryptomatte = 2, DenoisingDepth = 3 }

/// Bitflags mirroring `PassCategory`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PassCategory(pub u32);
impl PassCategory {
    pub const DATA: Self = Self(1 << 0);
    pub const COLOR_1: Self = Self(1 << 1);
    pub const COLOR_2: Self = Self(1 << 2);
    pub const COLOR_3: Self = Self(1 << 3);
    pub const AOV: Self = Self(1 << 4);
    pub const CRYPTOMATTE: Self = Self(1 << 5);
    pub const DENOISE: Self = Self(1 << 6);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn insert(&mut self, other: Self) { self.0 |= other.0; }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}
impl core::ops::BitOr for PassCategory {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FilmSample {
    pub texel: [i32; 2],
    pub weight: f32,
    pub weight_sum_inv: f32,
}

/// Host mirror of the shared `FilmData` uniform block. Pass ids are
/// indices into the accumulation textures, -1 when disabled.
#[derive(Debug, Clone, PartialEq)]
pub struct FilmData {
    pub extent: [i32; 2],
    pub offset: [i32; 2],
    pub render_extent: [i32; 2],
    pub subpixel_offset: [f32; 2],
    pub extent_inv: [f32; 2],
    pub overscan: i32,
    pub use_history: bool,
    pub background_opacity: f32,
    pub color_len: i32,
    pub value_len: i32,
    pub mist_id: i32, pub normal_id: i32, pub position_id: i32, pub vector_id: i32,
    pub diffuse_light_id: i32, pub diffuse_color_id: i32,
    pub specular_light_id: i32, pub specular_color_id: i32,
    pub transmission_light_id: i32, pub transmission_color_id: i32,
    pub volume_light_id: i32, pub emission_id: i32, pub environment_id: i32,
    pub shadow_id: i32, pub ambient_occlusion_id: i32, pub transparent_id: i32,
    pub denoising_depth_id: i32, pub denoising_normal_id: i32,
    pub denoising_roughness_id: i32, pub denoising_diffuse_albedo_id: i32,
    pub denoising_specular_albedo_id: i32,
    pub depth_id: i32, pub combined_id: i32,
    pub display_id: i32,
    pub display_storage_type: PassStorageType,
    pub aov_color_id: i32, pub aov_color_len: i32,
    pub aov_value_id: i32, pub aov_value_len: i32,
    pub cryptomatte_object_id: i32, pub cryptomatte_asset_id: i32,
    pub cryptomatte_material_id: i32, pub cryptomatte_samples_len: i32,
    pub mist_scale: f32, pub mist_bias: f32, pub mist_exponent: f32,
    pub exposure_scale: f32,
    pub scaling_factor: i32,
    pub texture_lod_bias: f32,
    pub filter_radius: f32,
    pub samples_len: i32,
    pub samples_weight_total: f32,
    pub samples: [FilmSample; FILM_PRECOMP_SAMPLE_MAX],
}
impl Default for FilmData {
    fn default() -> Self {
        Self {
            extent: [0; 2], offset: [0; 2], render_extent: [0; 2],
            subpixel_offset: [0.0; 2], extent_inv: [0.0; 2], overscan: 0,
            use_history: false, background_opacity: 1.0,
            color_len: 0, value_len: 0,
            mist_id: -1, normal_id: -1, position_id: -1, vector_id: -1,
            diffuse_light_id: -1, diffuse_color_id: -1, specular_light_id: -1,
            specular_color_id: -1, transmission_light_id: -1,
            transmission_color_id: -1, volume_light_id: -1, emission_id: -1,
            environment_id: -1, shadow_id: -1, ambient_occlusion_id: -1,
            transparent_id: -1, denoising_depth_id: -1, denoising_normal_id: -1,
            denoising_roughness_id: -1, denoising_diffuse_albedo_id: -1,
            denoising_specular_albedo_id: -1, depth_id: -1, combined_id: -1,
            display_id: -1, display_storage_type: PassStorageType::Color,
            aov_color_id: -1, aov_color_len: 0, aov_value_id: -1, aov_value_len: 0,
            cryptomatte_object_id: -1, cryptomatte_asset_id: -1,
            cryptomatte_material_id: -1, cryptomatte_samples_len: 0,
            mist_scale: 1.0, mist_bias: 0.0, mist_exponent: 1.0,
            exposure_scale: 1.0, scaling_factor: 1, texture_lod_bias: 0.0,
            filter_radius: 1.5, samples_len: 0, samples_weight_total: 0.0,
            samples: [FilmSample::default(); FILM_PRECOMP_SAMPLE_MAX],
        }
    }
}
impl FilmData {
    /// Display-space pixel -> film-space pixel.
    pub fn display_to_film(&self, p: [i32; 2]) -> [i32; 2] {
        [p[0] + self.offset[0], p[1] + self.offset[1]]
    }
    pub fn refresh_extent_inv(&mut self) {
        for i in 0..2 {
            self.extent_inv[i] = if self.extent[i] > 0 { 1.0 / self.extent[i] as f32 } else { 0.0 };
        }
    }
}

/// Gaussian fitted to Blackman-Harris, as in the original fast path.
pub fn film_filter_weight(filter_radius: f32, sample_distance_sqr: f32) -> f32 {
    if filter_radius <= 0.0 { return 0.0; }
    let r = sample_distance_sqr / (filter_radius * filter_radius);
    let sigma = 0.284f32;
    let fac = -0.5 / (sigma * sigma);
    (fac * r).exp()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weight_falls_off() {
        assert!((film_filter_weight(1.5, 0.0) - 1.0).abs() < 1e-6);
        assert!(film_filter_weight(1.5, 2.25) < 0.01);
        assert_eq!(film_filter_weight(0.0, 0.0), 0.0);
    }
    #[test]
    fn categories_combine() {
        let c = PassCategory::COLOR_1 | PassCategory::AOV;
        assert!(c.contains(PassCategory::AOV));
        assert!(!c.contains(PassCategory::DENOISE));
    }
}
