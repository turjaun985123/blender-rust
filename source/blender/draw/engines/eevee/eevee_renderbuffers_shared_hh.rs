//! Render-pass / AOV index bookkeeping shared with shaders; -1 means the pass is disabled.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_renderbuffers_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Max AOVs (color + value); the shader-side lookup is a linear hash
/// search, which caps this number.
pub const AOV_MAX: usize = 128;

/// AOV hash table plus display selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct AovsInfoData {
    /// Four hashes per uint4 (std140 packing); color AOVs first.
    pub hash: [[u32; 4]; AOV_MAX / 4],
    pub color_len: i32,
    pub value_len: i32,
    /// AOV to display, from the start of the array; -1 = combined.
    pub display_id: i32,
    /// Displayed AOV comes from the value accumulation buffer.
    pub display_is_value: u32,
}
impl Default for AovsInfoData {
    fn default() -> Self {
        Self { hash: [[0; 4]; AOV_MAX / 4], color_len: 0, value_len: 0,
               display_id: -1, display_is_value: 0 }
    }
}
impl AovsInfoData {
    pub fn total_len(&self) -> i32 { self.color_len + self.value_len }
    /// Linear search mirroring the shader lookup; returns the slot.
    pub fn find(&self, hash: u32) -> Option<usize> {
        let n = self.total_len().max(0) as usize;
        (0..n.min(AOV_MAX)).find(|&i| self.hash[i / 4][i % 4] == hash)
    }
    pub fn set_hash(&mut self, index: usize, hash: u32) {
        if index < AOV_MAX { self.hash[index / 4][index % 4] = hash; }
    }
}

/// Layer indices of every built-in render pass inside the color/value
/// render-buffer arrays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct RenderBuffersInfoData {
    pub aovs: AovsInfoData,
    pub color_len: i32,
    pub normal_id: i32,
    pub position_id: i32,
    pub diffuse_light_id: i32,
    pub diffuse_color_id: i32,
    pub specular_light_id: i32,
    pub specular_color_id: i32,
    pub transmission_light_id: i32,
    pub transmission_color_id: i32,
    pub volume_light_id: i32,
    pub emission_id: i32,
    pub environment_id: i32,
    pub transparent_id: i32,
    pub denoising_normal_id: i32,
    pub denoising_diffuse_albedo_id: i32,
    pub denoising_specular_albedo_id: i32,
    pub value_len: i32,
    pub shadow_id: i32,
    pub ambient_occlusion_id: i32,
    pub denoising_depth_id: i32,
    pub denoising_roughness_id: i32,
    pub _pad: [i32; 3],
}
impl Default for RenderBuffersInfoData {
    fn default() -> Self {
        Self {
            aovs: AovsInfoData::default(), color_len: 0,
            normal_id: -1, position_id: -1, diffuse_light_id: -1,
            diffuse_color_id: -1, specular_light_id: -1, specular_color_id: -1,
            transmission_light_id: -1, transmission_color_id: -1,
            volume_light_id: -1, emission_id: -1, environment_id: -1,
            transparent_id: -1, denoising_normal_id: -1,
            denoising_diffuse_albedo_id: -1, denoising_specular_albedo_id: -1,
            value_len: 0, shadow_id: -1, ambient_occlusion_id: -1,
            denoising_depth_id: -1, denoising_roughness_id: -1, _pad: [0; 3],
        }
    }
}
impl RenderBuffersInfoData {
    /// Color array layers including color AOVs.
    pub fn color_array_len(&self) -> i32 { self.color_len + self.aovs.color_len }
    pub fn value_array_len(&self) -> i32 { self.value_len + self.aovs.value_len }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_disabled() {
        let d = RenderBuffersInfoData::default();
        assert_eq!(d.normal_id, -1);
        assert_eq!(d.aovs.display_id, -1);
        let mut a = AovsInfoData::default();
        a.color_len = 2; a.set_hash(1, 42);
        assert_eq!(a.find(42), Some(1));
        assert_eq!(a.find(7), None);
    }
}
