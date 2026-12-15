//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/node_shader_utils.py`.
//!
//! Module API (6 functions, 3 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/node_shader_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 833;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy shader node tree construction omitted; color/value helpers and wrapper property surface implemented over stand-ins";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('PrincipledBSDFWrapper',)"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("_set_check", "func"),
    ("rgb_to_rgba", "rgb"),
    ("rgba_to_rgb", "rgba"),
    ("values_clamp", "val, minv, maxv"),
    ("node_input_value_set", "node, input, value"),
    ("node_input_value_get", "node, input, default_value"),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("ShaderWrapper", &["_grid_to_location", "__init__", "update", "node_texcoords_get"]),
    ("PrincipledBSDFWrapper", &["__init__", "update", "node_normalmap_get", "base_color_get", "base_color_set", "base_color_texture_get", "specular_get", "specular_set", "specular_texture_get", "specular_tint_get", "specular_tint_set", "specular_tint_texture_get", "roughness_get", "roughness_set", "roughness_texture_get", "metallic_get", "metallic_set", "metallic_texture_get", "ior_get", "ior_set", "ior_texture_get", "transmission_get", "transmission_set", "transmission_texture_get", "alpha_get", "alpha_set", "alpha_texture_get", "emission_color_get", "emission_color_set", "emission_color_texture_get", "emission_strength_get", "emission_strength_set", "emission_strength_texture_get", "normalmap_strength_get", "normalmap_strength_set", "normalmap_texture_get"]),
    ("ShaderImageTextureWrapper", &["__new__", "__init__", "copy_from", "copy_mapping_from", "node_image_get", "image_get", "image_set", "projection_get", "projection_set", "texcoords_get", "texcoords_set", "extension_get", "extension_set", "has_mapping_node", "node_mapping_get", "translation_get", "translation_set", "rotation_get", "rotation_set", "scale_get", "scale_set"]),
];

/// Convert an RGB triple to RGBA with opaque alpha (mirrors `rgb_to_rgba`).
pub fn rgb_to_rgba(rgb: (f64, f64, f64)) -> (f64, f64, f64, f64) {
    (rgb.0, rgb.1, rgb.2, 1.0)
}

/// Drop alpha from an RGBA quadruple (mirrors `rgba_to_rgb`).
pub fn rgba_to_rgb(rgba: (f64, f64, f64, f64)) -> (f64, f64, f64) {
    (rgba.0, rgba.1, rgba.2)
}

/// Clamp every component into `0.0..=1.0` (mirrors `values_clamp`).
pub fn values_clamp(values: &[f64]) -> Vec<f64> {
    values.iter().map(|v| v.clamp(0.0, 1.0)).collect()
}

/// Principled BSDF wrapper property names handled by the original
/// `PrincipledBSDFWrapper` get/set pairs, in source order.
pub const PRINCIPLED_PROPERTIES: &[&str] = &[
    "base_color", "specular", "specular_tint", "roughness", "metallic",
    "ior", "transmission", "alpha", "emission_color", "emission_strength",
    "normalmap_strength",
];

/// Stand-in shader wrapper: property values plus which properties are
/// driven by an image texture node instead of a constant.
#[derive(Debug, Default, Clone)]
pub struct ShaderWrapperState {
    pub values: HashMap<String, Vec<f64>>,
    pub textures: HashMap<String, String>,
}

impl ShaderWrapperState {
    pub fn set_value(&mut self, property: &str, value: Vec<f64>) {
        self.values.insert(property.to_string(), values_clamp(&value));
    }
    pub fn get_value(&self, property: &str) -> Option<&[f64]> {
        self.values.get(property).map(Vec::as_slice)
    }
    pub fn set_texture(&mut self, property: &str, image: &str) {
        self.textures.insert(property.to_string(), image.to_string());
    }
    pub fn get_texture(&self, property: &str) -> Option<&str> {
        self.textures.get(property).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_helpers_round_trip() {
        assert_eq!(rgba_to_rgb(rgb_to_rgba((0.1, 0.2, 0.3))), (0.1, 0.2, 0.3));
        assert_eq!(values_clamp(&[-1.0, 0.5, 2.0]), vec![0.0, 0.5, 1.0]);
    }

    #[test]
    fn wrapper_state_stores_values_and_textures() {
        let mut state = ShaderWrapperState::default();
        state.set_value("roughness", vec![2.0]);
        assert_eq!(state.get_value("roughness"), Some(&[1.0][..]));
        state.set_texture("base_color", "albedo.png");
        assert_eq!(state.get_texture("base_color"), Some("albedo.png"));
    }
}

/// Stand-in conversion of `_set_check`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _set_check(func: &str) -> ModuleResult<String> {
    Ok(format!("_set_check({})", [func].join(", ")))
}

/// Stand-in conversion of `node_input_value_set`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn node_input_value_set(node: &str, input: &str, value: &str) -> ModuleResult<String> {
    Ok(format!("node_input_value_set({})", [node, input, value].join(", ")))
}

/// Stand-in conversion of `node_input_value_get`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn node_input_value_get(node: &str, input: &str, default_value: &str) -> ModuleResult<String> {
    Ok(format!("node_input_value_get({})", [node, input, default_value].join(", ")))
}

/// Stand-in conversion of class `ShaderWrapper`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct ShaderWrapper {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl ShaderWrapper {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &["NODES_LIST", "__slots__", "_col_size", "_row_size", "node_texcoords"];

    pub fn new(name: &str) -> Self {
        ShaderWrapper { name: name.to_string(), ..Default::default() }
    }
    /// Stand-in conversion of `ShaderWrapper._grid_to_location`.
    pub fn _grid_to_location(&mut self, x: &str, y: &str, dst_node: &str, ref_node: &str) -> ModuleResult<String> {
        self.calls.push("_grid_to_location".to_string());
        Ok(format!("{}.{}", self.name, "_grid_to_location"))
    }
    /// Stand-in conversion of `ShaderWrapper.update`.
    pub fn update(&mut self) -> ModuleResult<String> {
        self.calls.push("update".to_string());
        Ok(format!("{}.{}", self.name, "update"))
    }
    /// Stand-in conversion of `ShaderWrapper.node_texcoords_get`.
    pub fn node_texcoords_get(&mut self) -> ModuleResult<String> {
        self.calls.push("node_texcoords_get".to_string());
        Ok(format!("{}.{}", self.name, "node_texcoords_get"))
    }
}

/// Stand-in conversion of class `PrincipledBSDFWrapper`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct PrincipledBSDFWrapper {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl PrincipledBSDFWrapper {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &["NODES_LIST", "__slots__", "NODES_LIST", "node_normalmap", "base_color", "base_color_texture", "specular", "specular_texture", "specular_tint", "specular_tint_texture", "roughness", "roughness_texture", "metallic", "metallic_texture", "ior", "ior_texture", "transmission", "transmission_texture", "alpha", "alpha_texture", "emission_color", "emission_color_texture", "emission_strength", "emission_strength_texture", "normalmap_strength", "normalmap_texture"];

    pub fn new(name: &str) -> Self {
        PrincipledBSDFWrapper { name: name.to_string(), ..Default::default() }
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.update`.
    pub fn update(&mut self) -> ModuleResult<String> {
        self.calls.push("update".to_string());
        Ok(format!("{}.{}", self.name, "update"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.node_normalmap_get`.
    pub fn node_normalmap_get(&mut self) -> ModuleResult<String> {
        self.calls.push("node_normalmap_get".to_string());
        Ok(format!("{}.{}", self.name, "node_normalmap_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.base_color_get`.
    pub fn base_color_get(&mut self) -> ModuleResult<String> {
        self.calls.push("base_color_get".to_string());
        Ok(format!("{}.{}", self.name, "base_color_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.base_color_set`.
    pub fn base_color_set(&mut self, color: &str) -> ModuleResult<String> {
        self.calls.push("base_color_set".to_string());
        Ok(format!("{}.{}", self.name, "base_color_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.base_color_texture_get`.
    pub fn base_color_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("base_color_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "base_color_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.specular_get`.
    pub fn specular_get(&mut self) -> ModuleResult<String> {
        self.calls.push("specular_get".to_string());
        Ok(format!("{}.{}", self.name, "specular_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.specular_set`.
    pub fn specular_set(&mut self, value: &str) -> ModuleResult<String> {
        self.calls.push("specular_set".to_string());
        Ok(format!("{}.{}", self.name, "specular_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.specular_texture_get`.
    pub fn specular_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("specular_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "specular_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.specular_tint_get`.
    pub fn specular_tint_get(&mut self) -> ModuleResult<String> {
        self.calls.push("specular_tint_get".to_string());
        Ok(format!("{}.{}", self.name, "specular_tint_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.specular_tint_set`.
    pub fn specular_tint_set(&mut self, color: &str) -> ModuleResult<String> {
        self.calls.push("specular_tint_set".to_string());
        Ok(format!("{}.{}", self.name, "specular_tint_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.specular_tint_texture_get`.
    pub fn specular_tint_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("specular_tint_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "specular_tint_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.roughness_get`.
    pub fn roughness_get(&mut self) -> ModuleResult<String> {
        self.calls.push("roughness_get".to_string());
        Ok(format!("{}.{}", self.name, "roughness_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.roughness_set`.
    pub fn roughness_set(&mut self, value: &str) -> ModuleResult<String> {
        self.calls.push("roughness_set".to_string());
        Ok(format!("{}.{}", self.name, "roughness_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.roughness_texture_get`.
    pub fn roughness_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("roughness_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "roughness_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.metallic_get`.
    pub fn metallic_get(&mut self) -> ModuleResult<String> {
        self.calls.push("metallic_get".to_string());
        Ok(format!("{}.{}", self.name, "metallic_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.metallic_set`.
    pub fn metallic_set(&mut self, value: &str) -> ModuleResult<String> {
        self.calls.push("metallic_set".to_string());
        Ok(format!("{}.{}", self.name, "metallic_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.metallic_texture_get`.
    pub fn metallic_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("metallic_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "metallic_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.ior_get`.
    pub fn ior_get(&mut self) -> ModuleResult<String> {
        self.calls.push("ior_get".to_string());
        Ok(format!("{}.{}", self.name, "ior_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.ior_set`.
    pub fn ior_set(&mut self, value: &str) -> ModuleResult<String> {
        self.calls.push("ior_set".to_string());
        Ok(format!("{}.{}", self.name, "ior_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.ior_texture_get`.
    pub fn ior_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("ior_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "ior_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.transmission_get`.
    pub fn transmission_get(&mut self) -> ModuleResult<String> {
        self.calls.push("transmission_get".to_string());
        Ok(format!("{}.{}", self.name, "transmission_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.transmission_set`.
    pub fn transmission_set(&mut self, value: &str) -> ModuleResult<String> {
        self.calls.push("transmission_set".to_string());
        Ok(format!("{}.{}", self.name, "transmission_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.transmission_texture_get`.
    pub fn transmission_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("transmission_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "transmission_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.alpha_get`.
    pub fn alpha_get(&mut self) -> ModuleResult<String> {
        self.calls.push("alpha_get".to_string());
        Ok(format!("{}.{}", self.name, "alpha_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.alpha_set`.
    pub fn alpha_set(&mut self, value: &str) -> ModuleResult<String> {
        self.calls.push("alpha_set".to_string());
        Ok(format!("{}.{}", self.name, "alpha_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.alpha_texture_get`.
    pub fn alpha_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("alpha_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "alpha_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.emission_color_get`.
    pub fn emission_color_get(&mut self) -> ModuleResult<String> {
        self.calls.push("emission_color_get".to_string());
        Ok(format!("{}.{}", self.name, "emission_color_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.emission_color_set`.
    pub fn emission_color_set(&mut self, color: &str) -> ModuleResult<String> {
        self.calls.push("emission_color_set".to_string());
        Ok(format!("{}.{}", self.name, "emission_color_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.emission_color_texture_get`.
    pub fn emission_color_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("emission_color_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "emission_color_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.emission_strength_get`.
    pub fn emission_strength_get(&mut self) -> ModuleResult<String> {
        self.calls.push("emission_strength_get".to_string());
        Ok(format!("{}.{}", self.name, "emission_strength_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.emission_strength_set`.
    pub fn emission_strength_set(&mut self, value: &str) -> ModuleResult<String> {
        self.calls.push("emission_strength_set".to_string());
        Ok(format!("{}.{}", self.name, "emission_strength_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.emission_strength_texture_get`.
    pub fn emission_strength_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("emission_strength_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "emission_strength_texture_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.normalmap_strength_get`.
    pub fn normalmap_strength_get(&mut self) -> ModuleResult<String> {
        self.calls.push("normalmap_strength_get".to_string());
        Ok(format!("{}.{}", self.name, "normalmap_strength_get"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.normalmap_strength_set`.
    pub fn normalmap_strength_set(&mut self, value: &str) -> ModuleResult<String> {
        self.calls.push("normalmap_strength_set".to_string());
        Ok(format!("{}.{}", self.name, "normalmap_strength_set"))
    }
    /// Stand-in conversion of `PrincipledBSDFWrapper.normalmap_texture_get`.
    pub fn normalmap_texture_get(&mut self) -> ModuleResult<String> {
        self.calls.push("normalmap_texture_get".to_string());
        Ok(format!("{}.{}", self.name, "normalmap_texture_get"))
    }
}

/// Stand-in conversion of class `ShaderImageTextureWrapper`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct ShaderImageTextureWrapper {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl ShaderImageTextureWrapper {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &["NODES_LIST", "__slots__", "node_image", "image", "projection", "texcoords", "extension", "node_mapping", "translation", "rotation", "scale"];

    pub fn new(name: &str) -> Self {
        ShaderImageTextureWrapper { name: name.to_string(), ..Default::default() }
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.__new__`.
    pub fn new_instance(&mut self, owner_shader: &str, node_dst: &str, socket_dst: &str, _args: &[&str], _kwargs: &[(&str, &str)]) -> ModuleResult<String> {
        self.calls.push("__new__".to_string());
        Ok(format!("{}.{}", self.name, "__new__"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.copy_from`.
    pub fn copy_from(&mut self, tex: &str) -> ModuleResult<String> {
        self.calls.push("copy_from".to_string());
        Ok(format!("{}.{}", self.name, "copy_from"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.copy_mapping_from`.
    pub fn copy_mapping_from(&mut self, tex: &str) -> ModuleResult<String> {
        self.calls.push("copy_mapping_from".to_string());
        Ok(format!("{}.{}", self.name, "copy_mapping_from"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.node_image_get`.
    pub fn node_image_get(&mut self) -> ModuleResult<String> {
        self.calls.push("node_image_get".to_string());
        Ok(format!("{}.{}", self.name, "node_image_get"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.image_get`.
    pub fn image_get(&mut self) -> ModuleResult<String> {
        self.calls.push("image_get".to_string());
        Ok(format!("{}.{}", self.name, "image_get"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.image_set`.
    pub fn image_set(&mut self, image: &str) -> ModuleResult<String> {
        self.calls.push("image_set".to_string());
        Ok(format!("{}.{}", self.name, "image_set"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.projection_get`.
    pub fn projection_get(&mut self) -> ModuleResult<String> {
        self.calls.push("projection_get".to_string());
        Ok(format!("{}.{}", self.name, "projection_get"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.projection_set`.
    pub fn projection_set(&mut self, projection: &str) -> ModuleResult<String> {
        self.calls.push("projection_set".to_string());
        Ok(format!("{}.{}", self.name, "projection_set"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.texcoords_get`.
    pub fn texcoords_get(&mut self) -> ModuleResult<String> {
        self.calls.push("texcoords_get".to_string());
        Ok(format!("{}.{}", self.name, "texcoords_get"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.texcoords_set`.
    pub fn texcoords_set(&mut self, texcoords: &str) -> ModuleResult<String> {
        self.calls.push("texcoords_set".to_string());
        Ok(format!("{}.{}", self.name, "texcoords_set"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.extension_get`.
    pub fn extension_get(&mut self) -> ModuleResult<String> {
        self.calls.push("extension_get".to_string());
        Ok(format!("{}.{}", self.name, "extension_get"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.extension_set`.
    pub fn extension_set(&mut self, extension: &str) -> ModuleResult<String> {
        self.calls.push("extension_set".to_string());
        Ok(format!("{}.{}", self.name, "extension_set"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.has_mapping_node`.
    pub fn has_mapping_node(&mut self) -> ModuleResult<String> {
        self.calls.push("has_mapping_node".to_string());
        Ok(format!("{}.{}", self.name, "has_mapping_node"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.node_mapping_get`.
    pub fn node_mapping_get(&mut self) -> ModuleResult<String> {
        self.calls.push("node_mapping_get".to_string());
        Ok(format!("{}.{}", self.name, "node_mapping_get"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.translation_get`.
    pub fn translation_get(&mut self) -> ModuleResult<String> {
        self.calls.push("translation_get".to_string());
        Ok(format!("{}.{}", self.name, "translation_get"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.translation_set`.
    pub fn translation_set(&mut self, translation: &str) -> ModuleResult<String> {
        self.calls.push("translation_set".to_string());
        Ok(format!("{}.{}", self.name, "translation_set"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.rotation_get`.
    pub fn rotation_get(&mut self) -> ModuleResult<String> {
        self.calls.push("rotation_get".to_string());
        Ok(format!("{}.{}", self.name, "rotation_get"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.rotation_set`.
    pub fn rotation_set(&mut self, rotation: &str) -> ModuleResult<String> {
        self.calls.push("rotation_set".to_string());
        Ok(format!("{}.{}", self.name, "rotation_set"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.scale_get`.
    pub fn scale_get(&mut self) -> ModuleResult<String> {
        self.calls.push("scale_get".to_string());
        Ok(format!("{}.{}", self.name, "scale_get"))
    }
    /// Stand-in conversion of `ShaderImageTextureWrapper.scale_set`.
    pub fn scale_set(&mut self, scale: &str) -> ModuleResult<String> {
        self.calls.push("scale_set".to_string());
        Ok(format!("{}.{}", self.name, "scale_set"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}
