//! Rust mirror of `engines/eevee/eevee_ambient_occlusion.hh`.
//! Ground-truth ambient occlusion (GTAO): horizon-angle scan, then
//! occlusion evaluated per-lobe at shading time. CPU-mirror descriptors.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_ambient_occlusion.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 57;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Shared AO uniform data (`AOData`, from raytrace shared header).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AoData {
    pub lod_factor_ao: f32,
    pub lod_factor: f32,
    pub angle_bias: f32,
    pub thickness_near: f32,
    pub pixel_size: [f32; 2],
    pub distance: f32,
    pub gi_distance: f32,
}

impl Default for AoData {
    fn default() -> Self {
        Self { lod_factor_ao: 0.0, lod_factor: 0.0, angle_bias: 1.0,
            thickness_near: 0.0, pixel_size: [0.0, 0.0],
            distance: 0.0, gi_distance: 0.0 }
    }
}

/// Pass descriptor (`PassSimple render_pass_ps_ = {"AO Render Pass"}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassDesc { pub name: &'static str }

pub const RENDER_PASS: PassDesc = PassDesc { name: "AO Render Pass" };
pub const DUMMY_TEXTURE_NAME: &str = "dummy_tx";

/// `AmbientOcclusion` state (instance reference replaced by data owned
/// here; the pass/texture members become descriptors).
#[derive(Debug, Clone)]
pub struct AmbientOcclusion {
    pub render_pass_enabled: bool,
    pub ray_count: i32,
    pub step_count: i32,
    pub data: AoData,
    pub render_pass: PassDesc,
    /// 1x1 SFLOAT_16 dummy texture ensured in init.
    pub dummy_texture_extent: [i32; 2],
}

impl Default for AmbientOcclusion {
    fn default() -> Self {
        Self { render_pass_enabled: false, ray_count: 0, step_count: 0,
            data: AoData::default(), render_pass: RENDER_PASS,
            dummy_texture_extent: [0, 0] }
    }
}

impl AmbientOcclusion {
    pub fn new(data: AoData) -> Self {
        Self { data, ..Self::default() }
    }
    pub fn render_pass_enabled(&self) -> bool { self.render_pass_enabled }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let ao = AmbientOcclusion::default();
        assert!(!ao.render_pass_enabled());
        assert_eq!(ao.render_pass.name, "AO Render Pass");
        assert_eq!(ao.data.angle_bias, 1.0);
    }
}
