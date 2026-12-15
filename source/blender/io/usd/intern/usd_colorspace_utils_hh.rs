//! Rust counterpart of upstream `usd_colorspace_utils.hh`: declarations
//! for scene-linear tagging and imported-color/texture conversion.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_colorspace_utils.hh";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImageColorspace {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UsdPrim {
    pub path: String,
    pub color_space_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UsdAttribute {
    pub name: String,
    /// Colorspace computed for this attribute (authored or inherited).
    pub computed_color_space: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdShadeShader {
    pub prim_path: String,
    pub source_color_space: Option<String>,
    pub prim_color_space: Option<String>,
}

/// Interface declared by the upstream header; body in the `_cc` counterpart.
pub trait ColorspaceUtils {
    /// Interop ID of Blender's scene-linear space; empty when unknown.
    fn colorspace_scene_linear_interop_id(&self) -> String;
    fn colorspace_apply_to_prim(&self, prim: &mut UsdPrim);
    fn colorspace_attr_to_scene_linear_rgb(&self, attr: &UsdAttribute, color: &mut [f32; 3]);
    fn colorspace_attr_to_scene_linear_rgba(&self, attr: &UsdAttribute, color: &mut [f32; 4]);
    fn colorspace_attr_to_scene_linear_slice(&self, attr: &UsdAttribute, colors: &mut [[f32; 4]]);
    fn colorspace_from_image_texture(
        &self,
        image: Option<&ImageColorspace>,
        shader: &mut UsdShadeShader,
    );
    /// `is_data` marks non-color data for the `auto` fallback.
    fn colorspace_to_image_texture(
        &self,
        shader: &UsdShadeShader,
        file_input_color_space: Option<&str>,
        is_data: bool,
        image: &mut ImageColorspace,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_empty() {
        assert!(UsdPrim::default().color_space_name.is_none());
        assert!(ImageColorspace::default().name.is_empty());
    }
}
