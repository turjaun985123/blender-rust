//! Construction of viewport parameters from host shading settings.
//! Own-word Rust mirror over stand-ins; RNA access is modelled by plain
//! fields on the view stand-in, mirroring what the property reads yield.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/viewport.cpp";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShadingType { #[default] Solid, Material, Rendered }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PassType {
    #[default] Combined, Depth, Normal, Albedo, Emission, Shadow,
    AmbientOcclusion, SampleCount, DenoisingNormal, DenoisingAlbedo,
}
impl PassType {
    /// Pass identifiers come from a Python enum whose numbering does not
    /// match the kernel, so lookup is by lower-cased name.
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
/// Host view stand-in: fields are the values property access would return.
#[derive(Clone, Debug, Default)]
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
#[derive(Clone, Debug, Default)]
pub struct BScreen { pub id_name: String }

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
    /// Capture from a viewport. Without a view, defaults stand. Shading
    /// values are only honoured in rendered shading mode; otherwise the
    /// defaults mimic a normal render. Studio-light values are only read
    /// when the scene world is not used.
    pub fn from_viewport(_screen: Option<&BScreen>, view: Option<&View3d>,
                         use_developer_ui: bool) -> Self {
        let mut p = Self::default();
        let Some(v) = view else { return p };
        if v.shading_type == ShadingType::Rendered {
            p.use_scene_world = v.scene_world_render;
            p.use_scene_lights = v.scene_lights_render;
            if !p.use_scene_world {
                p.studiolight_rotate_z = v.studiolight_rot_z;
                p.studiolight_intensity = v.studiolight_intensity;
                p.studiolight_background_alpha = v.studiolight_background;
                p.studiolight_path = v.selected_studio_light_path.clone();
            }
        }
        if !v.render_pass_identifier.is_empty() {
            if let Some(pass) = PassType::from_identifier(&v.render_pass_identifier) {
                p.display_pass = pass;
            }
        }
        if use_developer_ui { p.show_active_pixels = v.show_active_pixels; }
        p
    }
    pub fn shader_modified(&self, o: &Self) -> bool {
        self.use_scene_world != o.use_scene_world
            || self.use_scene_lights != o.use_scene_lights
            || self.studiolight_rotate_z != o.studiolight_rotate_z
            || self.studiolight_intensity != o.studiolight_intensity
            || self.studiolight_background_alpha != o.studiolight_background_alpha
            || self.studiolight_path != o.studiolight_path
    }
    pub fn film_modified(&self, o: &Self) -> bool {
        self.display_pass != o.display_pass || self.show_active_pixels != o.show_active_pixels
    }
    pub fn modified(&self, o: &Self) -> bool { self.shader_modified(o) || self.film_modified(o) }
    pub fn use_custom_shader(&self) -> bool { !(self.use_scene_world && self.use_scene_lights) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn no_view_gives_defaults() {
        assert_eq!(BlenderViewportParameters::from_viewport(None, None, true),
                   BlenderViewportParameters::default());
    }
    #[test] fn solid_shading_ignores_studio_light() {
        let v = View3d { scene_world_render: false, studiolight_intensity: 3.0,
            render_pass_identifier: "Depth".into(), ..Default::default() };
        let p = BlenderViewportParameters::from_viewport(None, Some(&v), false);
        assert!(p.use_scene_world && p.display_pass == PassType::Depth);
    }
    #[test] fn rendered_without_world_reads_studio_light() {
        let v = View3d { shading_type: ShadingType::Rendered, scene_lights_render: true,
            studiolight_intensity: 2.5, selected_studio_light_path: "studio.exr".into(),
            show_active_pixels: true, ..Default::default() };
        let p = BlenderViewportParameters::from_viewport(None, Some(&v), true);
        assert!(p.use_custom_shader() && p.studiolight_intensity == 2.5 && p.show_active_pixels);
    }
}
