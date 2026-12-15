//! Hydra Storm property groups: every RNA property definition as data,
//! plus value storage with the declared defaults and clamping.
//! SPDX-License-Identifier: Apache-2.0
pub const ORIGINAL_PATH: &str = "scripts/addons_core/hydra_storm/properties.py";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written-partial: bpy PropertyGroup/PointerProperty registration on Scene is a caller responsibility";

/// The pointer attached to the host type by `Properties.register`.
pub const POINTER_NAME: &str = "hydra_storm";
pub const POINTER_UI_NAME: &str = "Hydra Storm";
pub const POINTER_DESCRIPTION: &str = "Hydra Storm properties";
/// `SceneProperties.type` is `bpy.types.Scene`.
pub const HOST_TYPE: &str = "Scene";
pub const REGISTER_CLASSES: &[&str] = &["RenderProperties", "SceneProperties"];
/// Pointer properties of `SceneProperties`, both of type RenderProperties.
pub const SCENE_POINTERS: &[(&str, &str)] = &[("final", "RenderProperties"), ("viewport", "RenderProperties")];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropKind { Int, Bool, Float }
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str, pub name: &'static str,
    pub description: &'static str, pub kind: PropKind,
    pub default_f64: f64, pub min: Option<f64>, pub max: Option<f64>,
}
pub const RENDER_PROPERTIES: &[PropertyDef] = &[
    PropertyDef { identifier: "max_lights", name: "Max Lights",
        description: "Limit maximum number of lights", kind: PropKind::Int,
        default_f64: 16.0, min: Some(0.0), max: Some(16.0) },
    PropertyDef { identifier: "use_tiny_prim_culling", name: "Tiny Prim Culling",
        description: "Hide small geometry primitives to improve performance", kind: PropKind::Bool,
        default_f64: 0.0, min: None, max: None },
    PropertyDef { identifier: "volume_raymarching_step_size", name: "Volume Raymarching Step Size",
        description: "Step size when raymarching volume", kind: PropKind::Float,
        default_f64: 1.0, min: None, max: None },
    PropertyDef { identifier: "volume_raymarching_step_size_lighting", name: "Volume Raymarching Step Size Lighting",
        description: "Step size when raymarching volume for lighting computation", kind: PropKind::Float,
        default_f64: 10.0, min: None, max: None },
    PropertyDef { identifier: "volume_max_texture_memory_per_field", name: "Max Texture Memory Per Field",
        description: "Maximum memory for a volume field texture in Mb (unless overridden by field prim)",
        kind: PropKind::Float, default_f64: 128.0, min: None, max: None },
];

pub fn property_def(identifier: &str) -> Option<&'static PropertyDef> {
    RENDER_PROPERTIES.iter().find(|p| p.identifier == identifier)
}

/// Value storage for one RenderProperties instance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderProperties {
    pub max_lights: i32,
    pub use_tiny_prim_culling: bool,
    pub volume_raymarching_step_size: f64,
    pub volume_raymarching_step_size_lighting: f64,
    pub volume_max_texture_memory_per_field: f64,
}
impl Default for RenderProperties {
    fn default() -> Self {
        Self { max_lights: 16, use_tiny_prim_culling: false,
               volume_raymarching_step_size: 1.0,
               volume_raymarching_step_size_lighting: 10.0,
               volume_max_texture_memory_per_field: 128.0 }
    }
}
impl RenderProperties {
    /// Set by identifier with RNA-style clamping to declared min/max;
    /// returns false for an unknown identifier.
    pub fn set(&mut self, identifier: &str, value: f64) -> bool {
        let Some(def) = property_def(identifier) else { return false };
        let mut v = value;
        if let Some(min) = def.min { v = v.max(min); }
        if let Some(max) = def.max { v = v.min(max); }
        match identifier {
            "max_lights" => self.max_lights = v as i32,
            "use_tiny_prim_culling" => self.use_tiny_prim_culling = v != 0.0,
            "volume_raymarching_step_size" => self.volume_raymarching_step_size = v,
            "volume_raymarching_step_size_lighting" => self.volume_raymarching_step_size_lighting = v,
            "volume_max_texture_memory_per_field" => self.volume_max_texture_memory_per_field = v,
            _ => return false,
        }
        true
    }
    pub fn get(&self, identifier: &str) -> Option<f64> {
        Some(match identifier {
            "max_lights" => self.max_lights as f64,
            "use_tiny_prim_culling" => if self.use_tiny_prim_culling { 1.0 } else { 0.0 },
            "volume_raymarching_step_size" => self.volume_raymarching_step_size,
            "volume_raymarching_step_size_lighting" => self.volume_raymarching_step_size_lighting,
            "volume_max_texture_memory_per_field" => self.volume_max_texture_memory_per_field,
            _ => return None,
        })
    }
}

/// `SceneProperties`: separate final/viewport groups on the scene.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SceneProperties {
    pub final_: RenderProperties,
    pub viewport: RenderProperties,
}
impl SceneProperties {
    pub fn group_mut(&mut self, name: &str) -> Option<&mut RenderProperties> {
        match name { "final" => Some(&mut self.final_), "viewport" => Some(&mut self.viewport), _ => None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_clamping() {
        let mut p = RenderProperties::default();
        assert_eq!(p.max_lights, 16);
        assert!(p.set("max_lights", 99.0));
        assert_eq!(p.max_lights, 16);
        assert!(p.set("max_lights", -3.0));
        assert_eq!(p.max_lights, 0);
        assert!(!p.set("nope", 1.0));
        assert_eq!(RENDER_PROPERTIES.len(), 5);
    }
}
