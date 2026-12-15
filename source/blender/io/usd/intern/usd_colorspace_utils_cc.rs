//! Rust counterpart of upstream `usd_colorspace_utils.cc`.
//!
//! The OCIO color-management calls are modeled by a small registry of
//! named colorspaces, each with an interop ID and a to-scene-linear
//! transform. The decision logic (when to convert, which token wins,
//! which role name to assign) follows the upstream implementation.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_colorspace_utils.cc";
pub const ORIGINAL_LINES: u32 = 189;
pub const STATUS: &str =
    "written-partial: OCIO transforms substituted by registry stand-ins (exact sRGB curve, identity for linear/data)";

use std::collections::HashMap;

pub const TOKEN_SOURCE_COLOR_SPACE: &str = "sourceColorSpace";
pub const TOKEN_AUTO: &str = "auto";
pub const TOKEN_SRGB: &str = "sRGB";
pub const TOKEN_DATA: &str = "data";
pub const TOKEN_RAW: &str = "raw";
pub const TOKEN_RAW_UPPER: &str = "RAW";

/// One registered colorspace.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorSpace {
    pub name: String,
    pub interop_id: String,
    pub is_scene_linear: bool,
    pub is_data: bool,
    pub is_srgb: bool,
    /// Per-channel transform into scene linear.
    pub to_scene_linear: fn(f32) -> f32,
}

fn identity(v: f32) -> f32 {
    v
}

/// sRGB electro-optical transfer function (exact piecewise curve).
fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Stand-in for the OCIO config Blender queries.
#[derive(Debug, Clone)]
pub struct ColorManagement {
    spaces: HashMap<String, ColorSpace>,
    pub scene_linear_name: String,
    pub data_name: String,
    pub default_byte_name: String,
    pub srgb_name: String,
}

impl Default for ColorManagement {
    fn default() -> Self {
        let mut cm = Self {
            spaces: HashMap::new(),
            scene_linear_name: "Linear Rec.709".into(),
            data_name: "Non-Color".into(),
            default_byte_name: "sRGB".into(),
            srgb_name: "sRGB".into(),
        };
        cm.register(ColorSpace {
            name: "Linear Rec.709".into(),
            interop_id: "lin_rec709_scene".into(),
            is_scene_linear: true,
            is_data: false,
            is_srgb: false,
            to_scene_linear: identity,
        });
        cm.register(ColorSpace {
            name: "Non-Color".into(),
            interop_id: String::new(),
            is_scene_linear: false,
            is_data: true,
            is_srgb: false,
            to_scene_linear: identity,
        });
        cm.register(ColorSpace {
            name: "sRGB".into(),
            interop_id: "srgb_rec709_scene".into(),
            is_scene_linear: false,
            is_data: false,
            is_srgb: true,
            to_scene_linear: srgb_to_linear,
        });
        cm
    }
}

impl ColorManagement {
    pub fn register(&mut self, space: ColorSpace) {
        self.spaces.insert(space.name.clone(), space);
    }
    pub fn space_named(&self, name: &str) -> Option<&ColorSpace> {
        self.spaces.get(name)
    }
    pub fn role_name(&self, role: ColorRole) -> &str {
        match role {
            ColorRole::SceneLinear => &self.scene_linear_name,
            ColorRole::Data => &self.data_name,
            ColorRole::DefaultByte => &self.default_byte_name,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorRole {
    SceneLinear,
    Data,
    DefaultByte,
}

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
    pub computed_color_space: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdShadeShader {
    pub prim_path: String,
    pub valid: bool,
    pub source_color_space: Option<String>,
    pub prim_color_space: Option<String>,
}

/// Interop ID tagging exported stages; empty when the scene-linear space
/// has none.
pub fn colorspace_scene_linear_interop_id(cm: &ColorManagement) -> String {
    let name = cm.role_name(ColorRole::SceneLinear);
    match cm.space_named(name) {
        Some(space) => space.interop_id.clone(),
        None => String::new(),
    }
}

/// Tag a prim with the scene-linear colorspace.
pub fn colorspace_apply_to_prim(cm: &ColorManagement, prim: &mut UsdPrim) {
    let interop_id = colorspace_scene_linear_interop_id(cm);
    if interop_id.is_empty() {
        return;
    }
    prim.color_space_name = Some(interop_id);
}

/// Colorspace to convert from, or `None` when no conversion applies
/// (unknown, already scene-linear, or data).
fn colorspace_from_attr<'a>(cm: &'a ColorManagement, attr: &UsdAttribute) -> Option<&'a ColorSpace> {
    let name = attr.computed_color_space.as_deref()?;
    if name.is_empty() {
        return None;
    }
    let space = cm.space_named(name)?;
    if space.is_scene_linear || space.is_data {
        return None;
    }
    Some(space)
}

pub fn colorspace_attr_to_scene_linear_rgb(
    cm: &ColorManagement,
    attr: &UsdAttribute,
    color: &mut [f32; 3],
) {
    if let Some(space) = colorspace_from_attr(cm, attr) {
        for channel in color.iter_mut() {
            *channel = (space.to_scene_linear)(*channel);
        }
    }
}

pub fn colorspace_attr_to_scene_linear_rgba(
    cm: &ColorManagement,
    attr: &UsdAttribute,
    color: &mut [f32; 4],
) {
    if let Some(space) = colorspace_from_attr(cm, attr) {
        for channel in color.iter_mut().take(3) {
            *channel = (space.to_scene_linear)(*channel);
        }
    }
}

pub fn colorspace_attr_to_scene_linear_slice(
    cm: &ColorManagement,
    attr: &UsdAttribute,
    colors: &mut [[f32; 4]],
) {
    if colors.is_empty() {
        return;
    }
    if let Some(space) = colorspace_from_attr(cm, attr) {
        for color in colors.iter_mut() {
            for channel in color.iter_mut().take(3) {
                *channel = (space.to_scene_linear)(*channel);
            }
        }
    }
}

fn get_source_color_space(shader: &UsdShadeShader) -> Option<String> {
    if !shader.valid {
        return None;
    }
    shader.source_color_space.clone().filter(|s| !s.is_empty())
}

/// Set a Blender image's colorspace from an imported texture shader.
/// Resolution order: `sourceColorSpace` input, file attribute colorspace,
/// prim ColorSpaceAPI, then `auto`.
pub fn colorspace_to_image_texture(
    cm: &ColorManagement,
    shader: &UsdShadeShader,
    file_input_color_space: Option<&str>,
    is_data: bool,
    image: &mut ImageColorspace,
) {
    let color_space = get_source_color_space(shader)
        .or_else(|| file_input_color_space.filter(|s| !s.is_empty()).map(str::to_string))
        .or_else(|| shader.prim_color_space.clone().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| TOKEN_AUTO.to_string());

    if color_space == TOKEN_AUTO {
        let role = if is_data { ColorRole::Data } else { ColorRole::DefaultByte };
        image.name = cm.role_name(role).to_string();
    } else if color_space == TOKEN_SRGB {
        image.name = cm.srgb_name.clone();
    } else if [TOKEN_DATA, TOKEN_RAW_UPPER, TOKEN_RAW].contains(&color_space.as_str()) {
        // Non-compliant assets use several spellings; all mean data.
        image.name = cm.role_name(ColorRole::Data).to_string();
    } else if let Some(space) = cm.space_named(&color_space) {
        image.name = space.name.clone();
    }
}

/// Write an image's colorspace onto an exported texture shader: the
/// legacy `sourceColorSpace` token for data/sRGB, plus the ColorSpaceAPI
/// interop ID when the space has one.
pub fn colorspace_from_image_texture(
    cm: &ColorManagement,
    image: Option<&ImageColorspace>,
    shader: &mut UsdShadeShader,
) {
    let Some(image) = image else { return };
    let Some(space) = cm.space_named(&image.name) else {
        // Unknown name: upstream still checks data/sRGB by name; with no
        // registered space there is nothing to write.
        return;
    };
    if space.is_data {
        shader.source_color_space = Some(TOKEN_RAW.to_string());
    } else if space.is_srgb {
        shader.source_color_space = Some(TOKEN_SRGB.to_string());
    }
    if !space.interop_id.is_empty() {
        shader.prim_color_space = Some(space.interop_id.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attr(space: &str) -> UsdAttribute {
        UsdAttribute { name: "color".into(), computed_color_space: Some(space.into()) }
    }

    #[test]
    fn srgb_converts_linear_and_data_do_not() {
        let cm = ColorManagement::default();
        let mut color = [0.5, 0.5, 0.5];
        colorspace_attr_to_scene_linear_rgb(&cm, &attr("sRGB"), &mut color);
        assert!((color[0] - 0.2140).abs() < 0.001);
        let mut linear = [0.5, 0.5, 0.5];
        colorspace_attr_to_scene_linear_rgb(&cm, &attr("Linear Rec.709"), &mut linear);
        assert_eq!(linear, [0.5, 0.5, 0.5]);
        let mut data = [0.5, 0.5, 0.5, 0.25];
        colorspace_attr_to_scene_linear_rgba(&cm, &attr("Non-Color"), &mut data);
        assert_eq!(data, [0.5, 0.5, 0.5, 0.25]);
    }

    #[test]
    fn prim_tagging_and_image_tokens() {
        let cm = ColorManagement::default();
        let mut prim = UsdPrim::default();
        colorspace_apply_to_prim(&cm, &mut prim);
        assert_eq!(prim.color_space_name.as_deref(), Some("lin_rec709_scene"));

        let mut image = ImageColorspace::default();
        let shader = UsdShadeShader {
            valid: true,
            source_color_space: Some("RAW".into()),
            ..Default::default()
        };
        colorspace_to_image_texture(&cm, &shader, None, false, &mut image);
        assert_eq!(image.name, "Non-Color");

        // No authored token anywhere: auto, data role for data textures.
        let empty = UsdShadeShader { valid: true, ..Default::default() };
        colorspace_to_image_texture(&cm, &empty, None, true, &mut image);
        assert_eq!(image.name, "Non-Color");
        colorspace_to_image_texture(&cm, &empty, None, false, &mut image);
        assert_eq!(image.name, "sRGB");

        let mut out = UsdShadeShader { valid: true, ..Default::default() };
        colorspace_from_image_texture(
            &cm,
            Some(&ImageColorspace { name: "Non-Color".into() }),
            &mut out,
        );
        assert_eq!(out.source_color_space.as_deref(), Some("raw"));
        assert!(out.prim_color_space.is_none());
    }
}
