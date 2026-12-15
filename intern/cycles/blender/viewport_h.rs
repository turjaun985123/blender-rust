//! Viewport shading/film parameters captured from a 3D viewport.
//! Own-word Rust mirror over stand-in host types; no upstream code copied.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/viewport.h";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";

/// Stand-in for the host 3D-view datablock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View3d {
    pub shading_type: ShadingType,
    pub scene_world_render: bool,
    pub scene_lights_render: bool,
    pub studiolight_rot_z: f32,
    pub studiolight_intensity: f32,
    pub studiolight_background: f32,
    pub selected_studio_light_path: String,
    pub render_pass_identifier: String,
    pub show_active_pixels: bool,
}
/// Stand-in for the host screen datablock (only identity matters here).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BScreen { pub id_name: String }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShadingType { #[default] Solid, Material, Rendered }

/// Kernel pass kinds the viewport can display (subset modelled by name).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PassType {
    #[default] Combined, Depth, Normal, Albedo, Emission, Shadow,
    AmbientOcclusion, SampleCount, DenoisingNormal, DenoisingAlbedo,
}
impl PassType {
    pub fn from_identifier(id: &str) -> Option<Self> {
        Some(match id.to_ascii_lowercase().as_str() {
            "combined" => Self::Combined, "depth" => Self::Depth,
            "normal" => Self::Normal, "albedo" => Self::Albedo,
            "emission" => Self::Emission, "shadow" => Self::Shadow,
            "ao" | "ambient_occlusion" => Self::AmbientOcclusion,
            "sample_count" => Self::SampleCount,
            "denoising_normal" => Self::DenoisingNormal,
            "denoising_albedo" => Self::DenoisingAlbedo,
            _ => return None,
        })
    }
}

/// Snapshot of viewport settings that affect shader and film setup.
#[derive(Clone, Debug, PartialEq)]
pub struct BlenderViewportParameters {
    pub use_scene_world: bool,
    pub use_scene_lights: bool,
    pub studiolight_rotate_z: f32,
    pub studiolight_intensity: f32,
    pub studiolight_background_alpha: f32,
    pub studiolight_path: String,
    pub display_pass: PassType,
    pub show_active_pixels: bool,
}
impl Default for BlenderViewportParameters {
    fn default() -> Self {
        Self { use_scene_world: true, use_scene_lights: true,
            studiolight_rotate_z: 0.0, studiolight_intensity: 1.0,
            studiolight_background_alpha: 1.0, studiolight_path: String::new(),
            display_pass: PassType::Combined, show_active_pixels: false }
    }
}
impl BlenderViewportParameters {
    pub fn shader_modified(&self, other: &Self) -> bool {
        self.use_scene_world != other.use_scene_world
            || self.use_scene_lights != other.use_scene_lights
            || self.studiolight_rotate_z != other.studiolight_rotate_z
            || self.studiolight_intensity != other.studiolight_intensity
            || self.studiolight_background_alpha != other.studiolight_background_alpha
            || self.studiolight_path != other.studiolight_path
    }
    pub fn film_modified(&self, other: &Self) -> bool {
        self.display_pass != other.display_pass
            || self.show_active_pixels != other.show_active_pixels
    }
    pub fn modified(&self, other: &Self) -> bool {
        self.shader_modified(other) || self.film_modified(other)
    }
    /// A viewport-defined custom shader replaces world/lights unless both
    /// scene sources are in use.
    pub fn use_custom_shader(&self) -> bool {
        !(self.use_scene_world && self.use_scene_lights)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_use_scene() {
        let p = BlenderViewportParameters::default();
        assert!(!p.use_custom_shader() && !p.modified(&p.clone()));
    }
    #[test] fn film_change_is_not_shader_change() {
        let a = BlenderViewportParameters::default();
        let mut b = a.clone(); b.display_pass = PassType::Depth;
        assert!(b.film_modified(&a) && !b.shader_modified(&a) && b.modified(&a));
    }
}
