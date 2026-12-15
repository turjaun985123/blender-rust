//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Literal tables are extracted in full; RNA-derived enum lists
//! are named by their exact bpy source.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/utils/constants.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 138;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy RNA enum item contents (blend_types/operations/boolean_operations, KeyMapItem names) omitted as named RNA sources (all literal tables extracted in full)";

/// One render-layer output entry (`RL_entry` namedtuple).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RlEntry {
    pub render_pass: &'static str,
    pub output_name: &'static str,
    pub exr_output_name: &'static str,
    pub in_eevee: bool,
    pub in_cycles: bool,
}

/// Complete `rl_outputs` table in upstream order.
pub const RL_OUTPUTS: &[RlEntry] = &[
    RlEntry { render_pass: "use_pass_ambient_occlusion", output_name: "Ambient Occlusion", exr_output_name: "Ambient Occlusion", in_eevee: true, in_cycles: true },
    RlEntry { render_pass: "use_pass_combined", output_name: "Image", exr_output_name: "Combined", in_eevee: true, in_cycles: true },
    RlEntry { render_pass: "use_pass_diffuse_color", output_name: "Diffuse Color", exr_output_name: "Diffuse Color", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_diffuse_direct", output_name: "Diffuse Direct", exr_output_name: "Diffuse Direct", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_diffuse_indirect", output_name: "Diffuse Indirect", exr_output_name: "Diffuse Indirect", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_emit", output_name: "Emission", exr_output_name: "Emission", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_environment", output_name: "Environment", exr_output_name: "Environment", in_eevee: false, in_cycles: false },
    RlEntry { render_pass: "use_pass_glossy_color", output_name: "Glossy Color", exr_output_name: "Glossy Color", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_glossy_direct", output_name: "Glossy Direct", exr_output_name: "Glossy Direct", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_glossy_indirect", output_name: "Glossy Indirect", exr_output_name: "Glossy Indirect", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_indirect", output_name: "Indirect", exr_output_name: "Indirect", in_eevee: false, in_cycles: false },
    RlEntry { render_pass: "use_pass_material_index", output_name: "Material Index", exr_output_name: "Material Index", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_mist", output_name: "Mist", exr_output_name: "Mist", in_eevee: true, in_cycles: true },
    RlEntry { render_pass: "use_pass_normal", output_name: "Normal", exr_output_name: "Normal", in_eevee: true, in_cycles: true },
    RlEntry { render_pass: "use_pass_object_index", output_name: "Object Index", exr_output_name: "Object Index", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_shadow", output_name: "Shadow", exr_output_name: "Shadow", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_subsurface_color", output_name: "Subsurface Color", exr_output_name: "Subsurface Color", in_eevee: true, in_cycles: true },
    RlEntry { render_pass: "use_pass_subsurface_direct", output_name: "Subsurface Direct", exr_output_name: "Subsurface Direct", in_eevee: true, in_cycles: true },
    RlEntry { render_pass: "use_pass_subsurface_indirect", output_name: "Subsurface Indirect", exr_output_name: "Subsurface Indirect", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_transmission_color", output_name: "Transmission Color", exr_output_name: "Transmission Color", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_transmission_direct", output_name: "Transmission Direct", exr_output_name: "Transmission Direct", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_transmission_indirect", output_name: "Transmission Indirect", exr_output_name: "Transmission Indirect", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_uv", output_name: "UV", exr_output_name: "UV", in_eevee: true, in_cycles: true },
    RlEntry { render_pass: "use_pass_vector", output_name: "Speed", exr_output_name: "Vector", in_eevee: false, in_cycles: true },
    RlEntry { render_pass: "use_pass_z", output_name: "Z", exr_output_name: "Depth", in_eevee: true, in_cycles: true },
];

/// Enum item lists built from bpy RNA at import time upstream:
/// `blend_types` from `ShaderNodeMix.blend_type`,
/// `operations` from `ShaderNodeMath.operation`,
/// `boolean_operations` from `GeometryNodeMeshBoolean.operation`
/// (each `(identifier, name, description)` from `enum_items_static`).
/// The descriptors name the exact RNA source; contents need bpy.
pub const BLEND_TYPES_RNA: (&str, &str) = ("ShaderNodeMix", "blend_type");
pub const OPERATIONS_RNA: (&str, &str) = ("ShaderNodeMath", "operation");
pub const BOOLEAN_OPERATIONS_RNA: (&str, &str) =
    ("GeometryNodeMeshBoolean", "operation");

/// Geometry combine operations: Join and Geometry-to-Instance entries
/// (descriptions from the node types) followed by boolean operations.
pub const GEO_COMBINE_PREFIX: &[(&str, &str, &str)] = &[
    ("JOIN", "Join Geometry", "GeometryNodeJoinGeometry"),
    ("INSTANCES", "Geometry to Instance", "GeometryNodeGeometryToInstance"),
];

pub fn geo_combine_operations<'a>(boolean_operations: &[(&'a str, &'a str, &'a str)],
                                  node_description: &dyn Fn(&str) -> String)
    -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = GEO_COMBINE_PREFIX.iter()
        .map(|(id, name, node)| (id.to_string(), name.to_string(),
            node_description(node))).collect();
    out.extend(boolean_operations.iter()
        .map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())));
    out
}

/// Navigation entries appended for batch-change enums.
pub const NAVS: &[(&str, &str, &str)] = &[
    ("CURRENT", "Current", "Leave at current state"),
    ("NEXT", "Next", "Next blend type/operation"),
    ("PREV", "Prev", "Previous blend type/operation"),
];

/// Lazy-connect outline colour sets: name to (outer, inner, circle)
/// RGBA colours, in upstream definition order.
pub const DRAW_COLOR_SETS: &[(&str, [[f32; 4]; 3])] = &[
    ("red_white", [[1.0, 1.0, 1.0, 0.7], [1.0, 0.0, 0.0, 0.7], [0.8, 0.2, 0.2, 1.0]]),
    ("green", [[0.0, 0.0, 0.0, 1.0], [0.38, 0.77, 0.38, 1.0], [0.38, 0.77, 0.38, 1.0]]),
    ("yellow", [[0.0, 0.0, 0.0, 1.0], [0.77, 0.77, 0.16, 1.0], [0.77, 0.77, 0.16, 1.0]]),
    ("purple", [[0.0, 0.0, 0.0, 1.0], [0.38, 0.38, 0.77, 1.0], [0.38, 0.38, 0.77, 1.0]]),
    ("grey", [[0.0, 0.0, 0.0, 1.0], [0.63, 0.63, 0.63, 1.0], [0.63, 0.63, 0.63, 1.0]]),
    ("black", [[1.0, 1.0, 1.0, 0.7], [0.0, 0.0, 0.0, 0.7], [0.2, 0.2, 0.2, 1.0]]),
];

pub fn draw_color_set(name: &str) -> Option<[[f32; 4]; 3]> {
    DRAW_COLOR_SETS.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

/// `get_texture_node_types` list, complete and in order.
pub const TEXTURE_NODE_TYPES: &[&str] = &[
    "ShaderNodeTexBrick",
    "ShaderNodeTexChecker",
    "ShaderNodeTexEnvironment",
    "ShaderNodeTexGabor",
    "ShaderNodeTexGradient",
    "ShaderNodeTexIES",
    "ShaderNodeTexImage",
    "ShaderNodeTexMagic",
    "ShaderNodeTexMusgrave",
    "ShaderNodeTexNoise",
    "ShaderNodeTexSky",
    "ShaderNodeTexVoronoi",
    "ShaderNodeTexWave",
    "ShaderNodeTexWhiteNoise",
];

pub fn get_texture_node_types() -> Vec<&'static str> { TEXTURE_NODE_TYPES.to_vec() }

/// `nice_hotkey_name`: look the identifier up in the KeyMapItem `type`
/// enum names (supplied by caller, from bpy RNA); fall back to
/// title-casing the identifier with underscores as spaces.
pub fn nice_hotkey_name(punc: &str, enum_names: &[(&str, &str)]) -> String {
    if let Some((_, name)) = enum_names.iter().find(|(id, _)| *id == punc) {
        return name.to_string();
    }
    punc.replace('_', " ").split(' ')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>()
                    + &chars.as_str().to_lowercase(),
                None => String::new(),
            }
        }).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_complete() {
        assert_eq!(RL_OUTPUTS.len(), 25);
        assert_eq!(RL_OUTPUTS[1].output_name, "Image");
        assert_eq!(RL_OUTPUTS[1].exr_output_name, "Combined");
        assert_eq!(TEXTURE_NODE_TYPES.len(), 14);
        assert_eq!(DRAW_COLOR_SETS.len(), 6);
        assert_eq!(NAVS.len(), 3);
    }
    #[test]
    fn nice_name_fallback_title_cases() {
        assert_eq!(nice_hotkey_name("NUMPAD_0", &[]), "Numpad 0");
        assert_eq!(nice_hotkey_name("LEFTMOUSE", &[("LEFTMOUSE", "Left Mouse")]),
            "Left Mouse");
    }
}
