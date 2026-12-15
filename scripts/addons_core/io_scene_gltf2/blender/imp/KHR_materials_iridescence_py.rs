//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_materials_iridescence import: defaults, factor texture with
//! animation-pointer mix forcing, thickness texture mix graph.
//! Modelled as values + node plan; bpy creation is the omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/imp/KHR_materials_iridescence.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 140;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy node creation omitted (defaults, pointer-animation detection and thickness graph plan modelled as data)";

pub const EXTENSION: &str = "KHR_materials_iridescence";
/// GLTF_IRIDESCENCE_IOR default.
pub const DEFAULT_IOR: f32 = 1.3;
pub const DEFAULT_FACTOR: f32 = 0.0;
pub const DEFAULT_THICKNESS_MAX: f32 = 400.0;
pub const DEFAULT_THICKNESS_MIN: f32 = 100.0;

#[derive(Debug, Clone, PartialEq)]
pub struct IridescenceExt {
    pub factor: f32,
    pub thickness_maximum: f32,
    pub thickness_minimum: f32,
    pub ior: f32,
    pub has_factor_texture: bool,
    pub has_thickness_texture: bool,
}

impl Default for IridescenceExt {
    fn default() -> Self {
        IridescenceExt {
            factor: DEFAULT_FACTOR,
            thickness_maximum: DEFAULT_THICKNESS_MAX,
            thickness_minimum: DEFAULT_THICKNESS_MIN,
            ior: DEFAULT_IOR,
            has_factor_texture: false,
            has_thickness_texture: false,
        }
    }
}

/// Entry gate: factor + both thickness sockets required (IOR
/// socket is not gated in the original), extension must exist.
pub fn should_run(
    factor_socket: bool,
    thickness_max_socket: bool,
    thickness_min_socket: bool,
    extension_present: bool,
) -> bool {
    factor_socket && thickness_max_socket && thickness_min_socket && extension_present
}

/// Scalar outcome when neither texture is present.
#[derive(Debug, Clone, PartialEq)]
pub struct ScalarOutcome {
    pub factor: f32,
    pub thickness_maximum: f32,
    pub thickness_minimum: f32,
    pub ior: f32,
    pub socket_infos: Vec<&'static str>,
}

pub fn scalar_outcome(ext: &IridescenceExt) -> Option<ScalarOutcome> {
    if ext.has_factor_texture || ext.has_thickness_texture {
        return None;
    }
    Some(ScalarOutcome {
        factor: ext.factor,
        thickness_maximum: ext.thickness_maximum,
        thickness_minimum: ext.thickness_minimum,
        ior: ext.ior,
        socket_infos: vec![
            "Iridescence IOR",
            "Iridescence Thickness Maximum",
            "Iridescence Thickness Minimum",
            "Iridescence Factor",
        ],
    })
}

/// Force the factor mix node when KHR_animation_pointer animates
/// iridescenceFactor: pointer must be exactly
/// /materials/<i>/extensions/KHR_materials_iridescence/iridescenceFactor.
pub fn force_factor_mix(extensions_used: &[&str], channel_pointers: &[&str]) -> bool {
    if !extensions_used.contains(&"KHR_animation_pointer") {
        return false;
    }
    channel_pointers.iter().any(|p| {
        let tab: Vec<&str> = p.split('/').collect();
        tab.len() == 6
            && tab[1] == "materials"
            && tab[3] == "extensions"
            && tab[4] == "KHR_materials_iridescence"
            && tab[5] == "iridescenceFactor"
    })
}

/// Factor texture call parameters (red channel).
#[derive(Debug, Clone, PartialEq)]
pub struct FactorTexturePlan {
    pub label: &'static str,
    pub channel: u32,
    pub force_mix_node: bool,
    pub socket_infos: Vec<&'static str>,
}

pub fn factor_texture_plan(force_mix: bool) -> FactorTexturePlan {
    FactorTexturePlan {
        label: "Iridescence",
        channel: 0,
        force_mix_node: force_mix,
        socket_infos: vec!["Iridescence Factor", "Iridescence Texture"],
    }
}

/// Thickness graph plan: Mix(min, max) driven by texture green.
#[derive(Debug, Clone, PartialEq)]
pub struct ThicknessGraph {
    /// (id, node type, label, location)
    pub nodes: Vec<(&'static str, &'static str, Option<&'static str>, (i32, i32))>,
    pub links: Vec<(&'static str, &'static str, &'static str, &'static str)>,
    pub texture_label: &'static str,
    pub texture_location: (i32, i32),
    pub min_value: f32,
    pub max_value: f32,
    pub socket_infos: Vec<&'static str>,
}

pub fn thickness_graph(ext: &IridescenceExt, location: (i32, i32)) -> ThicknessGraph {
    let (x, y) = location;
    ThicknessGraph {
        nodes: vec![
            ("mix", "ShaderNodeMix", Some("Iridescence Thickness"), (x - 180, y - 300)),
            ("separate", "ShaderNodeSeparateColor", None, (x - 360, y - 300)),
            ("value_min", "ShaderNodeValue", Some("Iridescence Thickness Minimum"), (x - 360, y - 500)),
            ("value_max", "ShaderNodeValue", Some("Iridescence Thickness Maximum"), (x - 360, y - 600)),
        ],
        links: vec![
            ("mix", "0", "thickness_maximum_socket", "in"),
            // Green channel drives the mix factor.
            ("separate", "1", "mix", "0"),
            ("texture", "Color", "separate", "0"),
            ("value_min", "0", "mix", "2"),
            ("value_min", "0", "thickness_minimum_socket", "in"),
            ("value_max", "0", "mix", "3"),
        ],
        texture_label: "IRIDESCENCE THICKNESS",
        texture_location: (x - 540, y - 600),
        min_value: ext.thickness_minimum,
        max_value: ext.thickness_maximum,
        socket_infos: vec![
            "Iridescence Thickness Texture",
            "Iridescence Thickness Minimum",
            "Iridescence Thickness Maximum",
        ],
    }
}

/// Thickness interpolation the graph computes.
pub fn thickness_at(ext: &IridescenceExt, green: f32) -> f32 {
    ext.thickness_minimum + green * (ext.thickness_maximum - ext.thickness_minimum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_force_mix() {
        let ext = IridescenceExt::default();
        assert_eq!(scalar_outcome(&ext).unwrap().ior, 1.3);
        assert!(force_factor_mix(
            &["KHR_animation_pointer"],
            &["/materials/0/extensions/KHR_materials_iridescence/iridescenceFactor"]
        ));
        assert!(!force_factor_mix(&[], &["/materials/0/extensions/KHR_materials_iridescence/iridescenceFactor"]));
        assert_eq!(thickness_at(&ext, 0.5), 250.0);
    }
}
