//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Preference definitions, layout structure and the complete keymap
//! table are extracted as data; bpy AddonPreferences/PropertyGroup
//! registration and keymap installation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/preferences.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 420;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy preference/keymap registration and layout drawing omitted (full preference, layout and 87-entry keymap tables plus filter logic modelled)";

/// One Principled texture-tag StringProperty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TagProperty {
    pub attribute: &'static str,
    pub name: &'static str,
    pub default: &'static str,
    pub description: &'static str,
}

/// `NWPrincipledPreferences` properties in declaration order.
pub const PRINCIPLED_TAGS: &[TagProperty] = &[
    TagProperty { attribute: "base_color", name: "Base Color",
        default: "diffuse diff albedo base col color basecolor",
        description: "Naming components for base color maps" },
    TagProperty { attribute: "metallic", name: "Metallic",
        default: "metallic metalness metal mtl",
        description: "Naming components for metalness maps" },
    TagProperty { attribute: "specular", name: "Specular",
        default: "specularity specular spec spc",
        description: "Naming components for specular maps" },
    TagProperty { attribute: "normal", name: "Normal",
        default: "normal nor nrm nrml norm",
        description: "Naming components for normal maps" },
    TagProperty { attribute: "bump", name: "Bump", default: "bump bmp",
        description: "Naming components for bump maps" },
    TagProperty { attribute: "rough", name: "Roughness",
        default: "roughness rough rgh",
        description: "Naming components for roughness maps" },
    TagProperty { attribute: "gloss", name: "Gloss",
        default: "gloss glossy glossiness",
        description: "Naming components for glossy maps" },
    TagProperty { attribute: "displacement", name: "Displacement",
        default: "displacement displace disp dsp height heightmap",
        description: "Naming components for displacement maps" },
    TagProperty { attribute: "transmission", name: "Transmission",
        default: "transmission transparency",
        description: "Naming components for transmission maps" },
    TagProperty { attribute: "emission", name: "Emission",
        default: "emission emissive emit",
        description: "Naming components for emission maps" },
    TagProperty { attribute: "alpha", name: "Alpha", default: "alpha opacity",
        description: "Naming components for alpha maps" },
    TagProperty { attribute: "ambient_occlusion", name: "Ambient Occlusion",
        default: "ao ambient occlusion",
        description: "Naming components for AO maps" },
];

/// Order the tag properties are drawn in `draw_principled_tags`
/// (panel `NW_PT_prefs_principled_tags`, closed by default, header
/// "Principled Texture Tags", separator factor 0.5).
pub const PRINCIPLED_DRAW_ORDER: &[&str] = &[
    "base_color", "metallic", "specular", "rough", "gloss", "normal",
    "bump", "displacement", "transmission", "emission", "alpha",
    "ambient_occlusion",
];

/// `merge_hide` enum: items, default and description.
pub const MERGE_HIDE_ITEMS: &[(&str, &str, &str)] = &[
    ("ALWAYS", "Always", "Always collapse the new merge nodes"),
    ("NON_SHADER", "Non-Shader", "Collapse in all cases except for shaders"),
    ("NEVER", "Never", "Never collapse the new merge nodes"),
];
pub const MERGE_HIDE_DEFAULT: &str = "NON_SHADER";
pub const MERGE_HIDE_DESCRIPTION: &str = "When merging nodes with the Ctrl+Numpad0 hotkey (and similar) specify whether to collapse them or show the full node with options expanded";
/// `merge_position` enum: items, default and description.
pub const MERGE_POSITION_ITEMS: &[(&str, &str, &str)] = &[
    ("CENTER", "Center", "Place the Mix node between the two nodes"),
    ("BOTTOM", "Bottom", "Place the Mix node at the same height as the lowest node"),
];
pub const MERGE_POSITION_DEFAULT: &str = "CENTER";
pub const MERGE_POSITION_DESCRIPTION: &str = "When merging nodes with the Ctrl+Numpad0 hotkey (and similar) specify the position of the new nodes";
/// `hotkey_list_filter` StringProperty (options TEXTEDIT_UPDATE).
pub const HOTKEY_FILTER_NAME: &str = "        Filter by Name";
pub const HOTKEY_FILTER_DESCRIPTION: &str = "Show only hotkeys that have this text in their name";

#[derive(Debug, Clone, PartialEq)]
pub struct Preferences {
    pub merge_hide: String,
    pub merge_position: String,
    pub hotkey_list_filter: String,
    /// Principled tag values keyed by attribute, seeded from defaults.
    pub principled_tags: Vec<(&'static str, String)>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self { merge_hide: MERGE_HIDE_DEFAULT.into(),
            merge_position: MERGE_POSITION_DEFAULT.into(),
            hotkey_list_filter: String::new(),
            principled_tags: PRINCIPLED_TAGS.iter()
                .map(|t| (t.attribute, t.default.to_string())).collect() }
    }
}

/// Layout structure of `draw`: merge_position, merge_hide, then boxed
/// principled-tags panel, then boxed hotkey-list panel.
pub const DRAW_STRUCTURE: &[&str] = &[
    "prop merge_position", "prop merge_hide",
    "box: panel NW_PT_prefs_principled_tags (Principled Texture Tags)",
    "box: panel NW_PT_prefs_hotkey_list (Hotkey List)",
];

/// Value assigned to a keymap item property.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropValue { Str(&'static str), Bool(bool), Float(f32) }

/// One `Hotkey` dataclass entry (frozen, slots).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hotkey {
    pub bl_idname: &'static str,
    pub label: &'static str,
    pub key: &'static str,
    pub input_mode: &'static str,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub props: &'static [(&'static str, PropValue)],
}

/// Complete `kmi_defs` table in upstream order. Menu props hold the
/// resolved `bl_idname` of the referenced interface menu class.
pub const KMI_DEFS: &[Hotkey] = &[
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Automatic)", key: "NUMPAD_0", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("MIX")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Automatic)", key: "ZERO", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("MIX")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Add)", key: "NUMPAD_PLUS", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("ADD")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Add)", key: "EQUAL", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("ADD")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Multiply)", key: "NUMPAD_ASTERIX", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("MULTIPLY")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Multiply)", key: "EIGHT", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("MULTIPLY")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Subtract)", key: "NUMPAD_MINUS", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("SUBTRACT")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Subtract)", key: "MINUS", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("SUBTRACT")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Divide)", key: "NUMPAD_SLASH", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("DIVIDE")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Divide)", key: "SLASH", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("DIVIDE")), ("merge_type", PropValue::Str("AUTO"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Less Than)", key: "COMMA", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("LESS_THAN")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Greater Than)", key: "PERIOD", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("GREATER_THAN")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Depth Combine)", key: "NUMPAD_PERIOD", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[("mode", PropValue::Str("MIX")), ("merge_type", PropValue::Str("DEPTH_COMBINE"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Alpha Over)", key: "NUMPAD_0", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("MIX")), ("merge_type", PropValue::Str("ALPHAOVER"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Alpha Over)", key: "ZERO", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("MIX")), ("merge_type", PropValue::Str("ALPHAOVER"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Color, Add)", key: "NUMPAD_PLUS", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("ADD")), ("merge_type", PropValue::Str("MIX"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Color, Add)", key: "EQUAL", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("ADD")), ("merge_type", PropValue::Str("MIX"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Color, Multiply)", key: "NUMPAD_ASTERIX", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("MULTIPLY")), ("merge_type", PropValue::Str("MIX"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Color, Multiply)", key: "EIGHT", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("MULTIPLY")), ("merge_type", PropValue::Str("MIX"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Color, Subtract)", key: "NUMPAD_MINUS", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("SUBTRACT")), ("merge_type", PropValue::Str("MIX"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Color, Subtract)", key: "MINUS", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("SUBTRACT")), ("merge_type", PropValue::Str("MIX"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Color, Divide)", key: "NUMPAD_SLASH", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("DIVIDE")), ("merge_type", PropValue::Str("MIX"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Color, Divide)", key: "SLASH", input_mode: "PRESS", ctrl: true, shift: false, alt: true, props: &[("mode", PropValue::Str("DIVIDE")), ("merge_type", PropValue::Str("MIX"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Add)", key: "NUMPAD_PLUS", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("ADD")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Add)", key: "EQUAL", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("ADD")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Multiply)", key: "NUMPAD_ASTERIX", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("MULTIPLY")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Multiply)", key: "EIGHT", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("MULTIPLY")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Subtract)", key: "NUMPAD_MINUS", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("SUBTRACT")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Subtract)", key: "MINUS", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("SUBTRACT")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Divide)", key: "NUMPAD_SLASH", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("DIVIDE")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Divide)", key: "SLASH", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("DIVIDE")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Less than)", key: "COMMA", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("LESS_THAN")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_merge_nodes", label: "Merge Nodes (Math, Greater than)", key: "PERIOD", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[("mode", PropValue::Str("GREATER_THAN")), ("merge_type", PropValue::Str("MATH"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Mix)", key: "NUMPAD_0", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("MIX")), ("operation", PropValue::Str("CURRENT"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Mix)", key: "ZERO", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("MIX")), ("operation", PropValue::Str("CURRENT"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Add)", key: "NUMPAD_PLUS", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("ADD")), ("operation", PropValue::Str("ADD"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Add)", key: "EQUAL", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("ADD")), ("operation", PropValue::Str("ADD"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Multiply)", key: "NUMPAD_ASTERIX", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("MULTIPLY")), ("operation", PropValue::Str("MULTIPLY"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Multiply)", key: "EIGHT", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("MULTIPLY")), ("operation", PropValue::Str("MULTIPLY"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Subtract)", key: "NUMPAD_MINUS", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("SUBTRACT")), ("operation", PropValue::Str("SUBTRACT"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Subtract)", key: "MINUS", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("SUBTRACT")), ("operation", PropValue::Str("SUBTRACT"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Divide)", key: "NUMPAD_SLASH", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("DIVIDE")), ("operation", PropValue::Str("DIVIDE"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Divide)", key: "SLASH", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("DIVIDE")), ("operation", PropValue::Str("DIVIDE"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Current)", key: "COMMA", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("CURRENT")), ("operation", PropValue::Str("LESS_THAN"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Current)", key: "PERIOD", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("CURRENT")), ("operation", PropValue::Str("GREATER_THAN"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Next)", key: "DOWN_ARROW", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("NEXT")), ("operation", PropValue::Str("NEXT"))] },
    Hotkey { bl_idname: "node.nw_batch_change", label: "Batch Change Blend Type (Previous)", key: "UP_ARROW", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("blend_type", PropValue::Str("PREV")), ("operation", PropValue::Str("PREV"))] },
    Hotkey { bl_idname: "node.nw_link_active_to_selected", label: "Link Active to Selected (Don't Replace Links)", key: "K", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[("replace", PropValue::Bool(false)), ("use_node_name", PropValue::Bool(false)), ("use_outputs_names", PropValue::Bool(false))] },
    Hotkey { bl_idname: "node.nw_link_active_to_selected", label: "Link Active to Selected (Replace Links)", key: "K", input_mode: "PRESS", ctrl: false, shift: true, alt: false, props: &[("replace", PropValue::Bool(true)), ("use_node_name", PropValue::Bool(false)), ("use_outputs_names", PropValue::Bool(false))] },
    Hotkey { bl_idname: "node.nw_link_active_to_selected", label: "Link Active to Selected (Don't Replace Links, Node Names)", key: "QUOTE", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[("replace", PropValue::Bool(false)), ("use_node_name", PropValue::Bool(true)), ("use_outputs_names", PropValue::Bool(false))] },
    Hotkey { bl_idname: "node.nw_link_active_to_selected", label: "Link Active to Selected (Replace Links, Node Names)", key: "QUOTE", input_mode: "PRESS", ctrl: false, shift: true, alt: false, props: &[("replace", PropValue::Bool(true)), ("use_node_name", PropValue::Bool(true)), ("use_outputs_names", PropValue::Bool(false))] },
    Hotkey { bl_idname: "node.nw_link_active_to_selected", label: "Link Active to Selected (Don't Replace Links, Output Names)", key: "SEMI_COLON", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[("replace", PropValue::Bool(false)), ("use_node_name", PropValue::Bool(false)), ("use_outputs_names", PropValue::Bool(true))] },
    Hotkey { bl_idname: "node.nw_link_active_to_selected", label: "Link Active to Selected (Replace Links, Output Names)", key: "SEMI_COLON", input_mode: "PRESS", ctrl: false, shift: true, alt: false, props: &[("replace", PropValue::Bool(true)), ("use_node_name", PropValue::Bool(false)), ("use_outputs_names", PropValue::Bool(true))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Reduce Mix Factor by 0.1", key: "LEFT_ARROW", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("option", PropValue::Float(-0.1))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Increase Mix Factor by 0.1", key: "RIGHT_ARROW", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("option", PropValue::Float(0.1))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Reduce Mix Factor by 0.01", key: "LEFT_ARROW", input_mode: "PRESS", ctrl: false, shift: true, alt: true, props: &[("option", PropValue::Float(-0.01))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Increase Mix Factor by 0.01", key: "RIGHT_ARROW", input_mode: "PRESS", ctrl: false, shift: true, alt: true, props: &[("option", PropValue::Float(0.01))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Set Mix Factor to 0.0", key: "LEFT_ARROW", input_mode: "PRESS", ctrl: true, shift: true, alt: true, props: &[("option", PropValue::Float(0.0))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Set Mix Factor to 1.0", key: "RIGHT_ARROW", input_mode: "PRESS", ctrl: true, shift: true, alt: true, props: &[("option", PropValue::Float(1.0))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Set Mix Factor to 0.0", key: "NUMPAD_0", input_mode: "PRESS", ctrl: true, shift: true, alt: true, props: &[("option", PropValue::Float(0.0))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Set Mix Factor to 0.0", key: "ZERO", input_mode: "PRESS", ctrl: true, shift: true, alt: true, props: &[("option", PropValue::Float(0.0))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Mix Factor to 1.0", key: "NUMPAD_1", input_mode: "PRESS", ctrl: true, shift: true, alt: true, props: &[("option", PropValue::Float(1.0))] },
    Hotkey { bl_idname: "node.nw_factor", label: "Set Mix Factor to 1.0", key: "ONE", input_mode: "PRESS", ctrl: true, shift: true, alt: true, props: &[("option", PropValue::Float(1.0))] },
    Hotkey { bl_idname: "node.nw_clear_label", label: "Clear Node Labels", key: "L", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("option", PropValue::Bool(false))] },
    Hotkey { bl_idname: "node.nw_modify_labels", label: "Modify Node Labels", key: "L", input_mode: "PRESS", ctrl: false, shift: true, alt: true, props: &[] },
    Hotkey { bl_idname: "node.nw_copy_label", label: "Copy label from active to selected", key: "V", input_mode: "PRESS", ctrl: false, shift: true, alt: false, props: &[("option", PropValue::Str("FROM_ACTIVE"))] },
    Hotkey { bl_idname: "node.nw_detach_outputs", label: "Detach Outputs", key: "D", input_mode: "PRESS", ctrl: false, shift: true, alt: true, props: &[] },
    Hotkey { bl_idname: "node.nw_link_out", label: "Link to Output Node", key: "O", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[] },
    Hotkey { bl_idname: "node.nw_select_parent_child", label: "Select Children", key: "RIGHT_BRACKET", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[("option", PropValue::Str("CHILD"))] },
    Hotkey { bl_idname: "node.nw_select_parent_child", label: "Select Parent", key: "LEFT_BRACKET", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[("option", PropValue::Str("PARENT"))] },
    Hotkey { bl_idname: "node.nw_add_texture", label: "Add Texture Setup", key: "T", input_mode: "PRESS", ctrl: true, shift: false, alt: false, props: &[] },
    Hotkey { bl_idname: "node.nw_add_textures_for_principled", label: "Add Principled Texture Setup", key: "T", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[] },
    Hotkey { bl_idname: "node.nw_bg_reset", label: "Reset Backdrop Image Zoom", key: "Z", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[] },
    Hotkey { bl_idname: "node.nw_del_unused", label: "Delete Unused Nodes", key: "X", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[] },
    Hotkey { bl_idname: "node.join", label: "Frame Selected Nodes", key: "P", input_mode: "PRESS", ctrl: false, shift: true, alt: false, props: &[] },
    Hotkey { bl_idname: "node.nw_swap_links", label: "Swap Links", key: "S", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[] },
    Hotkey { bl_idname: "node.nw_reload_images", label: "Reload Images", key: "R", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[] },
    Hotkey { bl_idname: "node.nw_lazy_mix", label: "Lazy Mix", key: "RIGHTMOUSE", input_mode: "PRESS", ctrl: true, shift: true, alt: false, props: &[] },
    Hotkey { bl_idname: "node.nw_lazy_connect", label: "Lazy Connect", key: "RIGHTMOUSE", input_mode: "PRESS", ctrl: false, shift: false, alt: true, props: &[("with_menu", PropValue::Bool(false))] },
    Hotkey { bl_idname: "node.nw_lazy_connect", label: "Lazy Connect with Socket Menu", key: "RIGHTMOUSE", input_mode: "PRESS", ctrl: false, shift: true, alt: true, props: &[("with_menu", PropValue::Bool(true))] },
    Hotkey { bl_idname: "node.nw_align_nodes", label: "Align Nodes", key: "EQUAL", input_mode: "PRESS", ctrl: false, shift: true, alt: false, props: &[] },
    Hotkey { bl_idname: "node.nw_reset_nodes", label: "Reset Nodes", key: "BACK_SPACE", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[] },
    Hotkey { bl_idname: "wm.call_menu", label: "Node Wrangler (Menu)", key: "W", input_mode: "PRESS", ctrl: false, shift: true, alt: false, props: &[("name", PropValue::Str("NODE_MT_nw_node_wrangler_menu"))] },
    Hotkey { bl_idname: "wm.call_menu", label: "Add Reroutes (Menu)", key: "SLASH", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[("name", PropValue::Str("NODE_MT_nw_add_reroutes_menu"))] },
    Hotkey { bl_idname: "wm.call_menu", label: "Add Reroutes (Menu)", key: "NUMPAD_SLASH", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[("name", PropValue::Str("NODE_MT_nw_add_reroutes_menu"))] },
    Hotkey { bl_idname: "wm.call_menu", label: "Link Active to Selected (Menu)", key: "BACK_SLASH", input_mode: "PRESS", ctrl: false, shift: false, alt: false, props: &[("name", PropValue::Str("NODE_MT_nw_link_active_to_selected_menu"))] },
    Hotkey { bl_idname: "wm.call_menu", label: "Copy to Selected (Menu)", key: "C", input_mode: "PRESS", ctrl: false, shift: true, alt: false, props: &[("name", PropValue::Str("NODE_MT_nw_copy_node_properties_menu"))] },
];

/// Classes registered by this module, in order.
pub const CLASSES: &[&str] = &["NWPrincipledPreferences", "NWNodeWrangler"];
/// Keymap created on register: name and space type.
pub const KEYMAP_NAME: &str = "Node Editor";
pub const KEYMAP_SPACE_TYPE: &str = "NODE_EDITOR";

/// Hotkey-list filter: case-insensitive substring of the label or its
/// translated form (`translate` supplied by the caller).
pub fn hotkey_matches_filter(hotkey: &Hotkey, filter: &str,
                             translate: &dyn Fn(&str) -> String) -> bool {
    if hotkey.label.is_empty() { return false; }
    let needle = filter.to_lowercase();
    hotkey.label.to_lowercase().contains(&needle)
        || translate(hotkey.label).to_lowercase().contains(&needle)
}

/// Display string for a hotkey in the list: modifiers prepended in
/// Shift, Alt, Ctrl order around the nice key name (so Ctrl ends up
/// outermost), matching upstream string building.
pub fn hotkey_display(hotkey: &Hotkey, nice_key: &str) -> String {
    let mut keystr = nice_key.to_string();
    if hotkey.shift { keystr = format!("Shift {}", keystr); }
    if hotkey.alt { keystr = format!("Alt {}", keystr); }
    if hotkey.ctrl { keystr = format!("Ctrl {}", keystr); }
    keystr
}

/// Register plan: register classes, clear addon keymaps, and when an
/// addon keyconfig exists create the Node Editor keymap with one item
/// per `KMI_DEFS` entry (props assigned onto item properties).
/// Unregister removes the items in order, clears the list, then
/// unregisters classes in declaration order (not reversed upstream).
pub fn register_plan(has_addon_keyconfig: bool) -> Vec<String> {
    let mut steps: Vec<String> = CLASSES.iter()
        .map(|c| format!("register_class {}", c)).collect();
    steps.push("addon_keymaps.clear()".into());
    if has_addon_keyconfig {
        steps.push(format!("keymaps.new(name='{}', space_type='{}')",
            KEYMAP_NAME, KEYMAP_SPACE_TYPE));
        for hotkey in KMI_DEFS {
            steps.push(format!("keymap_items.new({}, {}, {})",
                hotkey.bl_idname, hotkey.key, hotkey.input_mode));
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_keymap_table_present() {
        assert_eq!(KMI_DEFS.len(), 87);
        assert_eq!(KMI_DEFS[0].bl_idname, "node.nw_merge_nodes");
        assert_eq!(KMI_DEFS[0].key, "NUMPAD_0");
        assert!(KMI_DEFS.iter().any(|h| h.bl_idname == "wm.call_menu"
            && h.props.iter().any(|(_, v)| *v
                == PropValue::Str("NODE_MT_nw_node_wrangler_menu"))));
    }
    #[test]
    fn filter_and_display() {
        let hotkey = KMI_DEFS.iter().find(|h| h.label == "Lazy Connect").unwrap();
        assert!(hotkey_matches_filter(hotkey, "lazy", &|s| s.to_string()));
        assert!(!hotkey_matches_filter(hotkey, "merge", &|s| s.to_string()));
        assert_eq!(hotkey_display(hotkey, "Right Mouse"), "Alt Right Mouse");
    }
    #[test]
    fn defaults() {
        let prefs = Preferences::default();
        assert_eq!(prefs.merge_hide, "NON_SHADER");
        assert_eq!(prefs.principled_tags.len(), 12);
    }
}
