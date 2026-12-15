//! Grease Pencil RNA definitions (drawings, frames, layers, groups, masks), ported from
//! `source/blender/makesrna/intern/rna_grease_pencil.cc` (upstream commit 7d892b4e).
//!
//! The registration tables below carry the struct/property/function/enum
//! definitions of the original file: identifiers, labels, descriptions,
//! SDNA backing, ranges, defaults, update callbacks and accessor names,
//! with enum values resolved against the DNA/RNA headers. Scoped enum
//! tables that share a local name upstream are suffixed (`name#2`, ...).
//! The model section implements the accessor, update and collection
//! behaviour of the runtime half over local stand-in DNA structs.
//! Write-only phase: this file is not yet module-wired or compiled.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_grease_pencil.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 1596;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: BKE tree/attribute storage is an owned stand-in model (layer-domain attributes stored on the layer); depsgraph/notifiers returned as GpEffect values; rename uniqueness is resolved in the local model; enum tables defined in other files are referenced by name only";

/// One entry of an RNA enum item table, with the numeric value resolved
/// against the DNA/RNA headers and the original symbolic expression kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i64,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: i64,
    pub icon_expr: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Preprocessor condition guarding the item upstream, empty if none.
    pub condition: &'static str,
}

/// A named RNA enum item table defined in this file.
#[derive(Debug, Clone, Copy)]
pub struct EnumTable {
    pub name: &'static str,
    pub items: &'static [EnumItem],
}

impl EnumTable {
    pub fn by_identifier(&self, identifier: &str) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.identifier == identifier)
    }
    pub fn by_value(&self, value: i64) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.value == value)
    }
    /// Separator rows upstream carry an empty identifier.
    pub fn is_separator(item: &EnumItem) -> bool {
        item.identifier.is_empty()
    }
}

/// RNA struct registration data (name, base, label, SDNA backing).
#[derive(Debug, Clone, Copy)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub flags: &'static [&'static str],
}

/// RNA property registration data. Ranges, defaults, update notifiers and
/// accessor names are kept as the exact upstream expressions so nothing is
/// silently approximated; `range_bounds` evaluates the common bound forms.
#[derive(Debug, Clone, Copy)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub kind: &'static str,
    pub identifier: &'static str,
    /// Extra builder arguments after the identifier (array length, subtype).
    pub extra: &'static [&'static str],
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    /// Enum item table name (local or external) for enum properties.
    pub items: &'static str,
    pub struct_type: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub flags: &'static [&'static str],
}

impl PropDef {
    pub fn is_editable(&self) -> bool {
        !self.flags.iter().any(|flag| *flag == "editable(false)")
    }
    pub fn range_bounds(&self) -> Option<(f64, f64)> {
        parse_range(self.range)
    }
    pub fn soft_range_bounds(&self) -> Option<(f64, f64)> {
        parse_range(self.soft_range)
    }
    /// Clamp a numeric value into the hard range, when one is declared.
    pub fn clamp(&self, value: f64) -> f64 {
        match self.range_bounds() {
            Some((lo, hi)) => value.clamp(lo, hi),
            None => value,
        }
    }
}

/// One parameter (or return value) of an RNA function.
#[derive(Debug, Clone, Copy)]
pub struct ParamDef {
    pub kind: &'static str,
    pub identifier: &'static str,
    pub extra: &'static [&'static str],
    pub label: &'static str,
    pub description: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
    pub struct_type: &'static str,
    pub flags: &'static [&'static str],
}

impl ParamDef {
    pub fn is_return(&self) -> bool {
        self.flags.iter().any(|flag| *flag == "function_return")
    }
    pub fn is_output(&self) -> bool {
        self.flags.iter().any(|flag| *flag == "function_output")
    }
    pub fn is_required(&self) -> bool {
        self.flags.iter().any(|flag| *flag == "required")
    }
}

/// RNA function registration data.
#[derive(Debug, Clone, Copy)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub impl_name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [ParamDef],
}

impl FunctionDef {
    pub fn inputs(&self) -> Vec<&'static ParamDef> {
        self.params
            .iter()
            .filter(|param| !param.is_return() && !param.is_output())
            .collect()
    }
    pub fn return_param(&self) -> Option<&'static ParamDef> {
        self.params.iter().find(|param| param.is_return())
    }
}

/// Evaluate a `"min, max"` range expression. Handles plain numbers and the
/// bound constants used in this file; returns `None` for anything else.
pub fn parse_range(range: &str) -> Option<(f64, f64)> {
    let (lo, hi) = range.split_once(',')?;
    Some((parse_bound(lo.trim())?, parse_bound(hi.trim())?))
}

pub fn parse_bound(text: &str) -> Option<f64> {
    let (sign, rest) = match text.strip_prefix('-') {
        Some(rest) => (-1.0, rest.trim()),
        None => (1.0, text),
    };
    let magnitude = match rest {
        "FLT_MAX" => f32::MAX as f64,
        "INT_MAX" => i32::MAX as f64,
        "INT_MIN" => return Some(i32::MIN as f64),
        "FLT_EPSILON" => f32::EPSILON as f64,
        other => other.trim_end_matches(['f', 'F']).parse::<f64>().ok()?,
    };
    Some(sign * magnitude)
}

pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|def| def.name == name)
}

pub fn properties_of(struct_name: &str) -> Vec<&'static PropDef> {
    PROPERTIES
        .iter()
        .filter(|prop| prop.struct_name == struct_name)
        .collect()
}

pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES
        .iter()
        .find(|prop| prop.struct_name == struct_name && prop.identifier == identifier)
}

pub fn enum_table(name: &str) -> Option<&'static EnumTable> {
    ENUM_TABLES.iter().find(|table| table.name == name)
}

pub fn function_def(struct_name: &str, identifier: &str) -> Option<&'static FunctionDef> {
    FUNCTIONS
        .iter()
        .find(|func| func.struct_name == struct_name && func.identifier == identifier)
}


pub static STRUCTS: &[StructDef] = &[
    StructDef { name: "GreasePencilDrawing", base: "", label: "Grease Pencil Drawing", description: "A Grease Pencil drawing", sdna: "GreasePencilDrawing", flags: &[] },
    StructDef { name: "GreasePencilFrame", base: "", label: "Grease Pencil Frame", description: "A Grease Pencil keyframe", sdna: "GreasePencilFrame", flags: &[] },
    StructDef { name: "GreasePencilFrames", base: "", label: "Grease Pencil Frames", description: "Collection of Grease Pencil frames", sdna: "GreasePencilLayer", flags: &[] },
    StructDef { name: "GreasePencilLayerMask", base: "", label: "Grease Pencil Masking Layers", description: "List of Mask Layers", sdna: "GreasePencilLayerMask", flags: &[] },
    StructDef { name: "GreasePencilLayerMasks", base: "", label: "Grease Pencil Mask Layers", description: "Collection of Grease Pencil masking layers", sdna: "GreasePencilLayer", flags: &[] },
    StructDef { name: "GreasePencilTreeNode", base: "", label: "Tree Node", description: "Grease Pencil node in the layer tree. Either a layer or a group", sdna: "GreasePencilLayerTreeNode", flags: &["refine_func(\"rna_GreasePencilTreeNode_refine\")"] },
    StructDef { name: "GreasePencilLayer", base: "GreasePencilTreeNode", label: "Grease Pencil Layer", description: "Collection of related drawings", sdna: "GreasePencilLayer", flags: &["path_func(\"rna_GreasePencilLayer_path\")"] },
    StructDef { name: "GreasePencilv3Layers", base: "", label: "Grease Pencil Layers", description: "Collection of Grease Pencil layers", sdna: "GreasePencil", flags: &[] },
    StructDef { name: "GreasePencilLayerGroup", base: "GreasePencilTreeNode", label: "Grease Pencil Layer Group", description: "Group of Grease Pencil layers", sdna: "GreasePencilLayerTreeGroup", flags: &["icon(ICON_GREASEPENCIL_LAYER_GROUP)", "path_func(\"rna_GreasePencilLayerGroup_path\")"] },
    StructDef { name: "GreasePencilv3LayerGroup", base: "", label: "Grease Pencil Group", description: "Collection of Grease Pencil layers", sdna: "GreasePencil", flags: &[] },
    StructDef { name: "GreasePencil", base: "ID", label: "Grease Pencil", description: "Grease Pencil data-block", sdna: "GreasePencil", flags: &["icon(ICON_OUTLINER_DATA_GREASEPENCIL)"] },
];

pub static PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "GreasePencilDrawing", kind: "enum", identifier: "type", extra: &[], label: "Type", description: "Drawing type", sdna: "sdna:base.type", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_drawing_type_items", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["editable(false)"] },
    PropDef { struct_name: "GreasePencilDrawing", kind: "int", identifier: "user_count", extra: &[], label: "User Count", description: "The number of keyframes this drawing is used by", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "\"rna_Drawing_user_count_get\"", flags: &["editable(false)"] },
    PropDef { struct_name: "GreasePencilDrawing", kind: "collection", identifier: "curve_offsets", extra: &[], label: "Curve Offsets", description: "Offset indices of the first point of each curve", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "IntAttributeValue", update: "\"rna_grease_pencil_update\"", funcs: "\"rna_GreasePencilDrawing_curve_offset_data_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_GreasePencilDrawing_curve_offset_data_length\", \"rna_GreasePencilDrawing_curve_offset_data_lookup_int\"", flags: &["override_ignore", "editable(false)"] },
    PropDef { struct_name: "GreasePencilFrame", kind: "pointer", identifier: "drawing", extra: &[], label: "Drawing", description: "A Grease Pencil drawing", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilDrawing", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "\"rna_Frame_drawing_get\", \"rna_Frame_drawing_set\"", flags: &["editable"] },
    PropDef { struct_name: "GreasePencilFrame", kind: "int", identifier: "frame_number", extra: &[], label: "Frame Number", description: "The frame number in the scene", sdna: "", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "\"rna_Frame_frame_number_get\"", flags: &["editable(false)"] },
    PropDef { struct_name: "GreasePencilFrame", kind: "bool", identifier: "select", extra: &[], label: "Select", description: "Frame Selection in the Dope Sheet", sdna: "sdna:flag:GP_FRAME_SELECTED", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilFrame", kind: "enum", identifier: "keyframe_type", extra: &[], label: "Keyframe Type", description: "Type of keyframe", sdna: "sdna:type", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_keyframe_type_items", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)"] },
    PropDef { struct_name: "GreasePencilLayerMask", kind: "string", identifier: "name", extra: &[], label: "Layer", description: "Mask layer name", sdna: "sdna:layer_name", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA | NA_RENAME", funcs: "\"rna_grease_pencil_layer_mask_name_get\", \"rna_grease_pencil_layer_mask_name_length\", \"rna_grease_pencil_layer_mask_name_set\"", flags: &["editable_func(\"rna_ID_owner_editable_if_in_bmain\")", "name_property", "animatable(false)"] },
    PropDef { struct_name: "GreasePencilLayerMask", kind: "bool", identifier: "hide", extra: &[], label: "Hide", description: "Set mask Visibility", sdna: "sdna:flag:GP_LAYER_MASK_HIDE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["icon(ICON_HIDE_OFF, -1)"] },
    PropDef { struct_name: "GreasePencilLayerMask", kind: "bool", identifier: "invert", extra: &[], label: "Invert", description: "Invert mask", sdna: "sdna:flag:GP_LAYER_MASK_INVERT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["icon(ICON_SELECT_INTERSECT, 1)"] },
    PropDef { struct_name: "GreasePencilLayerMasks", kind: "int", identifier: "active_mask_index", extra: &["PROP_UNSIGNED"], label: "Active Layer Mask Index", description: "Active index in layer mask array", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_grease_pencil_active_mask_index_get\", \"rna_grease_pencil_active_mask_index_set\", \"rna_grease_pencil_active_mask_index_range\"", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "string", identifier: "name", extra: &[], label: "Name", description: "The name of the tree node", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA | NA_RENAME, \"rna_grease_pencil_update\"", funcs: "\"rna_GreasePencilTreeNode_name_get\", \"rna_GreasePencilTreeNode_name_length\", \"rna_GreasePencilTreeNode_name_set\"", flags: &["editable_func(\"rna_ID_owner_editable_if_in_bmain\")", "name_property"] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "bool", identifier: "hide", extra: &[], label: "Hide", description: "Set tree node visibility", sdna: "sdna:flag:GP_LAYER_TREE_NODE_HIDE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["icon(ICON_HIDE_OFF, -1)"] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "bool", identifier: "lock", extra: &[], label: "Locked", description: "Protect tree node from editing", sdna: "sdna:flag:GP_LAYER_TREE_NODE_LOCKED", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["icon(ICON_UNLOCKED, 1)"] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "bool", identifier: "select", extra: &[], label: "Select", description: "Tree node is selected", sdna: "sdna:flag:GP_LAYER_TREE_NODE_SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "bool", identifier: "use_onion_skinning", extra: &[], label: "Onion Skinning", description: "Display onion skins before and after the current frame", sdna: "sdna_negative:flag:GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["icon(ICON_ONIONSKIN_OFF, 1)"] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "bool", identifier: "use_masks", extra: &[], label: "Use Masks", description: "The visibility of drawings in this tree node is affected by the layers in the masks list", sdna: "sdna_negative:flag:GP_LAYER_TREE_NODE_HIDE_MASKS", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["icon(ICON_CLIPUV_HLT, -1)"] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "float_array", identifier: "channel_color", extra: &["3", "PROP_COLOR"], label: "Channel Color", description: "Color of the channel in the dope sheet", sdna: "sdna:color", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | NA_EDITED", funcs: "", flags: &["editable_func(\"rna_GreasePencilTreeNode_channel_color_editable\")"] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "pointer", identifier: "next_node", extra: &[], label: "Next Node", description: "The layer tree node after (i.e. above) this one", sdna: "sdna:next", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilTreeNode", update: "", funcs: "", flags: &["editable(false)", "animatable(false)", "override_no_comparison"] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "pointer", identifier: "prev_node", extra: &[], label: "Previous Node", description: "The layer tree node before (i.e. below) this one", sdna: "sdna:prev", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilTreeNode", update: "", funcs: "", flags: &["editable(false)", "animatable(false)", "override_no_comparison"] },
    PropDef { struct_name: "GreasePencilTreeNode", kind: "pointer", identifier: "parent_group", extra: &[], label: "Parent Layer Group", description: "The parent group of this layer tree node", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilLayerGroup", update: "", funcs: "\"rna_GreasePencilTreeNode_parent_layer_group_get\"", flags: &["editable(false)", "animatable(false)", "override_no_comparison"] },
    PropDef { struct_name: "GreasePencilLayer", kind: "collection", identifier: "frames", extra: &[], label: "Frames", description: "Grease Pencil frames", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilFrame", update: "", funcs: "\"rna_GreasePencilLayer_frames_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_GreasePencilLayer_frames_get\", \"rna_GreasePencilLayer_frames_length\", \"rna_GreasePencilLayer_frames_lookup_int\"", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "collection", identifier: "mask_layers", extra: &[], label: "Masks", description: "List of Masking Layers", sdna: "sdna:masks", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilLayerMask", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "bool", identifier: "lock_frame", extra: &[], label: "Frame Locked", description: "Lock current frame displayed by layer", sdna: "sdna_struct:GreasePencilLayerTreeNode:flag:GP_LAYER_TREE_NODE_MUTE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["icon(ICON_UNLOCKED, 1)", "animatable(false)"] },
    PropDef { struct_name: "GreasePencilLayer", kind: "float", identifier: "opacity", extra: &["PROP_FACTOR"], label: "Opacity", description: "Layer Opacity", sdna: "sdna_struct:GreasePencilLayer:opacity", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "float_array", identifier: "tint_color", extra: &["3", "PROP_COLOR"], label: "Tint Color", description: "Color for tinting stroke colors", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "\"rna_GreasePencilLayer_tint_color_get\", \"rna_GreasePencilLayer_tint_color_set\"", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "float", identifier: "tint_factor", extra: &["PROP_FACTOR"], label: "Tint Factor", description: "Factor of tinting color", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "\"rna_GreasePencilLayer_tint_factor_get\", \"rna_GreasePencilLayer_tint_factor_set\"", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "float", identifier: "radius_offset", extra: &["PROP_TRANSLATION"], label: "Radius Offset", description: "Radius change to apply to current strokes", sdna: "", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", step: "1", precision: "RNA_TRANSLATION_PREC_DEFAULT", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "\"rna_GreasePencilLayer_radius_offset_get\", \"rna_GreasePencilLayer_radius_offset_set\"", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "bool", identifier: "use_lights", extra: &[], label: "Use Lights", description: "Enable the use of lights on stroke and fill materials", sdna: "sdna_struct:GreasePencilLayerTreeNode:flag:GP_LAYER_TREE_NODE_USE_LIGHTS", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "int", identifier: "pass_index", extra: &["PROP_UNSIGNED"], label: "Pass Index", description: "Identifier that can be used with some modifiers to restrict their influence to only certain layers", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "\"rna_GreasePencilLayer_pass_index_get\", \"rna_GreasePencilLayer_pass_index_set\"", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "pointer", identifier: "parent", extra: &[], label: "Parent", description: "Parent object", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "Object", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_dependency_update\"", funcs: "nullptr, \"rna_GreasePencilLayer_parent_set\"", flags: &["editable", "id_self_check", "overridable_library"] },
    PropDef { struct_name: "GreasePencilLayer", kind: "string", identifier: "parent_bone", extra: &[], label: "Parent Bone", description: "Name of parent bone. Only used when the parent object is an armature.", sdna: "sdna:parsubstr", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_dependency_update\"", funcs: "nullptr, nullptr, \"rna_GreasePencilLayer_bone_set\"", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "float_array", identifier: "translation", extra: &["3", "PROP_TRANSLATION"], label: "Translation", description: "Translation of the layer", sdna: "sdna:translation", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", step: "1", precision: "RNA_TRANSLATION_PREC_DEFAULT", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "float_array", identifier: "rotation", extra: &["3", "PROP_EULER"], label: "Rotation", description: "Euler rotation of the layer", sdna: "sdna:rotation", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", step: "1", precision: "RNA_TRANSLATION_PREC_DEFAULT", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "float_array", identifier: "scale", extra: &["3", "PROP_XYZ"], label: "Scale", description: "Scale of the layer", sdna: "sdna:scale", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", step: "1", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "string", identifier: "viewlayer_render", extra: &[], label: "ViewLayer", description: "Only include Layer in this View Layer render output (leave blank to include always)", sdna: "sdna:viewlayername", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "bool", identifier: "use_viewlayer_masks", extra: &[], label: "Use Masks in Render", description: "Include the mask layers when rendering the view-layer", sdna: "sdna_negative_struct:GreasePencilLayerTreeNode:flag:GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "enum", identifier: "blend_mode", extra: &[], label: "Blend Mode", description: "Blend mode", sdna: "sdna:blend_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_layer_blend_modes_items", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencilLayer", kind: "bool", identifier: "ignore_locked_materials", extra: &[], label: "Ignore Material Locking", description: "Allow editing strokes even if they use locked materials", sdna: "sdna_struct:GreasePencilLayerTreeNode:flag:GP_LAYER_TREE_NODE_IGNORE_LOCKED_MATERIALS", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilLayer", kind: "float_array", identifier: "matrix_local", extra: &["{4, 4}", "PROP_MATRIX"], label: "Local Matrix", description: "Local transformation matrix of the layer", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "\"rna_GreasePencilLayer_matrix_local_get\"", flags: &["editable(false)"] },
    PropDef { struct_name: "GreasePencilLayer", kind: "float_array", identifier: "matrix_parent_inverse", extra: &["{4, 4}", "PROP_MATRIX"], label: "Inverse Parent Matrix", description: "Inverse of layer's parent transformation matrix", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_GreasePencilLayer_matrix_parent_inverse_get\"", flags: &["editable(false)"] },
    PropDef { struct_name: "GreasePencilv3Layers", kind: "pointer", identifier: "active", extra: &[], label: "Active Layer", description: "Active Grease Pencil layer", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilLayer", update: "NC_GPENCIL | ND_DATA | NA_SELECTED", funcs: "\"rna_GreasePencil_active_layer_get\", \"rna_GreasePencil_active_layer_set\"", flags: &["editable"] },
    PropDef { struct_name: "GreasePencilLayerGroup", kind: "bool", identifier: "is_expanded", extra: &[], label: "Expanded", description: "The layer group is expanded in the UI", sdna: "sdna_struct:GreasePencilLayerTreeNode:flag:GP_LAYER_TREE_NODE_EXPANDED", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "nullptr, \"rna_GreasePencilLayerGroup_is_expanded_set\"", flags: &["library_editable", "overridable_library"] },
    PropDef { struct_name: "GreasePencilLayerGroup", kind: "enum", identifier: "color_tag", extra: &[], label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "enum_layergroup_color_items", struct_type: "", update: "", funcs: "\"rna_group_color_tag_get\", \"rna_group_color_tag_set\"", flags: &[] },
    PropDef { struct_name: "GreasePencilLayerGroup", kind: "collection", identifier: "children", extra: &[], label: "Children", description: "The direct children of this layer group. Ordered by stack order, meaning the first child is the bottom most child in the layer tree.", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilTreeNode", update: "", funcs: "\"rna_GreasePencilLayerGroup_children_begin\", \"rna_GreasePencilLayerGroup_children_next\", nullptr, \"rna_GreasePencilLayerGroup_children_get\", \"rna_GreasePencilLayerGroup_children_length\", \"rna_GreasePencilLayerGroup_children_lookup_int\"", flags: &[] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "pointer", identifier: "active", extra: &[], label: "Active Layer Group", description: "Active Grease Pencil layer group", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilLayerGroup", update: "NC_GPENCIL | ND_DATA | NA_SELECTED", funcs: "\"rna_GreasePencil_active_group_get\", \"rna_GreasePencil_active_group_set\"", flags: &["editable"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "int", identifier: "ghost_before_range", extra: &[], label: "Frames Before", description: "Maximum number of frames to show before current frame (0 = don't show any frames before current)", sdna: "sdna:onion_skinning_settings.num_frames_before", range: "0, 120", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "int", identifier: "ghost_after_range", extra: &[], label: "Frames After", description: "Maximum number of frames to show after current frame (0 = don't show any frames after current)", sdna: "sdna:onion_skinning_settings.num_frames_after", range: "0, 120", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "bool", identifier: "use_ghost_custom_colors", extra: &[], label: "Use Custom Ghost Colors", description: "Use custom colors for ghost frames", sdna: "sdna:onion_skinning_settings.flag:GP_ONION_SKINNING_USE_CUSTOM_COLORS", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "float_array", identifier: "before_color", extra: &["3", "PROP_COLOR"], label: "Before Color", description: "Base color for ghosts before the active frame", sdna: "sdna:onion_skinning_settings.color_before", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_SCREEN | NC_SCENE | ND_TOOLSETTINGS | ND_DATA | NC_GPENCIL, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "float_array", identifier: "after_color", extra: &["3", "PROP_COLOR"], label: "After Color", description: "Base color for ghosts after the active frame", sdna: "sdna:onion_skinning_settings.color_after", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_SCREEN | NC_SCENE | ND_TOOLSETTINGS | ND_DATA | NC_GPENCIL, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "enum", identifier: "onion_mode", extra: &[], label: "Mode", description: "Mode to display frames", sdna: "sdna:onion_skinning_settings.mode", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_enum_onion_modes_items", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "enum", identifier: "onion_keyframe_type", extra: &[], label: "Filter by Type", description: "Type of keyframe (for filtering)", sdna: "sdna:onion_skinning_settings.filter", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_enum_onion_keyframe_type_items", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "bool", identifier: "use_onion_fade", extra: &[], label: "Fade", description: "Display onion keyframes with a fade in color transparency", sdna: "sdna:onion_skinning_settings.flag:GP_ONION_SKINNING_USE_FADE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "bool", identifier: "use_onion_loop", extra: &[], label: "Show Start Frame", description: "Display onion keyframes for looping animations", sdna: "sdna:onion_skinning_settings.flag:GP_ONION_SKINNING_SHOW_LOOP", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencilv3LayerGroup", kind: "float", identifier: "onion_factor", extra: &[], label: "Onion Opacity", description: "Change fade opacity of displayed onion frames", sdna: "sdna:onion_skinning_settings.opacity", range: "0.0, 1.0f", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "GreasePencil", kind: "collection", identifier: "materials", extra: &[], label: "Materials", description: "", sdna: "sdna:material_array:material_array_num", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "Material", update: "", funcs: "nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, \"rna_IDMaterials_assign_int\"", flags: &["srna(\"IDMaterials\")"] },
    PropDef { struct_name: "GreasePencil", kind: "collection", identifier: "layers", extra: &[], label: "Layers", description: "Grease Pencil layers", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilLayer", update: "", funcs: "\"rna_iterator_grease_pencil_layers_begin\", \"rna_iterator_grease_pencil_layers_next\", nullptr, \"rna_iterator_grease_pencil_layers_get\", \"rna_iterator_grease_pencil_layers_length\", nullptr, nullptr", flags: &[] },
    PropDef { struct_name: "GreasePencil", kind: "collection", identifier: "layer_groups", extra: &[], label: "Layer Groups", description: "Grease Pencil layer groups", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilLayerGroup", update: "", funcs: "\"rna_iterator_grease_pencil_layer_groups_begin\", \"rna_iterator_grease_pencil_layer_groups_next\", nullptr, \"rna_iterator_grease_pencil_layer_groups_get\", \"rna_iterator_grease_pencil_layer_groups_length\", nullptr, nullptr", flags: &[] },
    PropDef { struct_name: "GreasePencil", kind: "collection", identifier: "root_nodes", extra: &[], label: "Root Nodes", description: "The root nodes of the layer tree. Ordered by stack order, meaning the first node is the bottom most node in the layer tree.", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "GreasePencilTreeNode", update: "", funcs: "\"rna_iterator_grease_pencil_root_nodes_begin\", \"rna_iterator_grease_pencil_root_nodes_next\", nullptr, \"rna_iterator_grease_pencil_root_nodes_get\", \"rna_iterator_grease_pencil_root_nodes_length\"", flags: &[] },
    PropDef { struct_name: "GreasePencil", kind: "bool", identifier: "use_autolock_layers", extra: &[], label: "Auto-Lock Layers", description: "Automatically lock all layers except the active one to avoid accidental changes", sdna: "sdna:flag:GREASE_PENCIL_AUTOLOCK_LAYERS", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_autolock\"", funcs: "", flags: &[] },
    PropDef { struct_name: "GreasePencil", kind: "enum", identifier: "stroke_depth_order", extra: &[], label: "Stroke Depth Order", description: "Defines how the strokes are ordered in 3D space (for objects not displayed 'In Front')", sdna: "sdna_bitflag:flag", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_stroke_depth_order_items", struct_type: "", update: "NC_GPENCIL | ND_DATA, \"rna_grease_pencil_update\"", funcs: "", flags: &[] },
];

pub static FUNCTIONS: &[FunctionDef] = &[
];

pub static ENUM_TABLES: &[EnumTable] = &[
    EnumTable { name: "rna_enum_stroke_depth_order_items", items: &[EnumItem { value: 0, value_expr: "0", identifier: "2D", icon: 0, icon_expr: "0", name: "2D Layers", description: "Display strokes using Grease Pencil layer order and stroke order to define depth", condition: "" }, EnumItem { value: 4, value_expr: "GREASE_PENCIL_STROKE_ORDER_3D", identifier: "3D", icon: 0, icon_expr: "0", name: "3D Location", description: "Display strokes using real 3D position in 3D space", condition: "" }] },
    EnumTable { name: "rna_enum_drawing_type_items", items: &[EnumItem { value: 0, value_expr: "GP_DRAWING", identifier: "DRAWING", icon: 0, icon_expr: "0", name: "Drawing", description: "", condition: "" }, EnumItem { value: 1, value_expr: "GP_DRAWING_REFERENCE", identifier: "REFERENCE", icon: 0, icon_expr: "0", name: "Reference", description: "", condition: "" }] },
    EnumTable { name: "rna_enum_keyframe_type_items", items: &[EnumItem { value: 0, value_expr: "BEZT_KEYTYPE_KEYFRAME", identifier: "KEYFRAME", icon: 622, icon_expr: "ICON_KEYTYPE_KEYFRAME_VEC", name: "Keyframe", description: "Normal keyframe, e.g. for key poses", condition: "" }, EnumItem { value: 2, value_expr: "BEZT_KEYTYPE_BREAKDOWN", identifier: "BREAKDOWN", icon: 623, icon_expr: "ICON_KEYTYPE_BREAKDOWN_VEC", name: "Breakdown", description: "A breakdown pose, e.g. for transitions between key poses", condition: "" }, EnumItem { value: 4, value_expr: "BEZT_KEYTYPE_MOVEHOLD", identifier: "MOVING_HOLD", icon: 626, icon_expr: "ICON_KEYTYPE_MOVING_HOLD_VEC", name: "Moving Hold", description: "A keyframe that is part of a moving hold", condition: "" }, EnumItem { value: 1, value_expr: "BEZT_KEYTYPE_EXTREME", identifier: "EXTREME", icon: 624, icon_expr: "ICON_KEYTYPE_EXTREME_VEC", name: "Extreme", description: "An 'extreme' pose, or some other purpose as needed", condition: "" }, EnumItem { value: 3, value_expr: "BEZT_KEYTYPE_JITTER", identifier: "JITTER", icon: 625, icon_expr: "ICON_KEYTYPE_JITTER_VEC", name: "Jitter", description: "A filler or baked keyframe for keying on ones, or some other purpose as needed", condition: "" }, EnumItem { value: 5, value_expr: "BEZT_KEYTYPE_GENERATED", identifier: "GENERATED", icon: 627, icon_expr: "ICON_KEYTYPE_GENERATED_VEC", name: "Generated", description: "A key generated automatically by a tool, not manually created", condition: "" }] },
    EnumTable { name: "rna_enum_layer_blend_modes_items", items: &[EnumItem { value: 0, value_expr: "GP_LAYER_BLEND_NONE", identifier: "REGULAR", icon: 0, icon_expr: "0", name: "Regular", description: "", condition: "" }, EnumItem { value: 1, value_expr: "GP_LAYER_BLEND_HARDLIGHT", identifier: "HARDLIGHT", icon: 0, icon_expr: "0", name: "Hard Light", description: "", condition: "" }, EnumItem { value: 2, value_expr: "GP_LAYER_BLEND_ADD", identifier: "ADD", icon: 0, icon_expr: "0", name: "Add", description: "", condition: "" }, EnumItem { value: 3, value_expr: "GP_LAYER_BLEND_SUBTRACT", identifier: "SUBTRACT", icon: 0, icon_expr: "0", name: "Subtract", description: "", condition: "" }, EnumItem { value: 4, value_expr: "GP_LAYER_BLEND_MULTIPLY", identifier: "MULTIPLY", icon: 0, icon_expr: "0", name: "Multiply", description: "", condition: "" }, EnumItem { value: 5, value_expr: "GP_LAYER_BLEND_DIVIDE", identifier: "DIVIDE", icon: 0, icon_expr: "0", name: "Divide", description: "", condition: "" }] },
    EnumTable { name: "enum_layergroup_color_items", items: &[EnumItem { value: -1, value_expr: "LAYERGROUP_COLOR_NONE", identifier: "NONE", icon: 118, icon_expr: "ICON_X", name: "Reset color tag", description: "", condition: "" }, EnumItem { value: 0, value_expr: "LAYERGROUP_COLOR_01", identifier: "COLOR1", icon: 665, icon_expr: "ICON_LAYERGROUP_COLOR_01", name: "Color tag 1", description: "", condition: "" }, EnumItem { value: 1, value_expr: "LAYERGROUP_COLOR_02", identifier: "COLOR2", icon: 666, icon_expr: "ICON_LAYERGROUP_COLOR_02", name: "Color tag 2", description: "", condition: "" }, EnumItem { value: 2, value_expr: "LAYERGROUP_COLOR_03", identifier: "COLOR3", icon: 667, icon_expr: "ICON_LAYERGROUP_COLOR_03", name: "Color tag 3", description: "", condition: "" }, EnumItem { value: 3, value_expr: "LAYERGROUP_COLOR_04", identifier: "COLOR4", icon: 668, icon_expr: "ICON_LAYERGROUP_COLOR_04", name: "Color tag 4", description: "", condition: "" }, EnumItem { value: 4, value_expr: "LAYERGROUP_COLOR_05", identifier: "COLOR5", icon: 669, icon_expr: "ICON_LAYERGROUP_COLOR_05", name: "Color tag 5", description: "", condition: "" }, EnumItem { value: 5, value_expr: "LAYERGROUP_COLOR_06", identifier: "COLOR6", icon: 670, icon_expr: "ICON_LAYERGROUP_COLOR_06", name: "Color tag 6", description: "", condition: "" }, EnumItem { value: 6, value_expr: "LAYERGROUP_COLOR_07", identifier: "COLOR7", icon: 671, icon_expr: "ICON_LAYERGROUP_COLOR_07", name: "Color tag 7", description: "", condition: "" }, EnumItem { value: 7, value_expr: "LAYERGROUP_COLOR_08", identifier: "COLOR8", icon: 672, icon_expr: "ICON_LAYERGROUP_COLOR_08", name: "Color tag 8", description: "", condition: "" }] },
    EnumTable { name: "prop_enum_onion_modes_items", items: &[EnumItem { value: 0, value_expr: "GP_ONION_SKINNING_MODE_ABSOLUTE", identifier: "ABSOLUTE", icon: 0, icon_expr: "0", name: "Frames", description: "Frames in absolute range of the scene frame", condition: "" }, EnumItem { value: 1, value_expr: "GP_ONION_SKINNING_MODE_RELATIVE", identifier: "RELATIVE", icon: 0, icon_expr: "0", name: "Keyframes", description: "Frames in relative range of the Grease Pencil keyframes", condition: "" }, EnumItem { value: 2, value_expr: "GP_ONION_SKINNING_MODE_SELECTED", identifier: "SELECTED", icon: 0, icon_expr: "0", name: "Selected", description: "Only selected keyframes", condition: "" }] },
    EnumTable { name: "prop_enum_onion_keyframe_type_items", items: &[EnumItem { value: 31, value_expr: "GREASE_PENCIL_ONION_SKINNING_FILTER_ALL", identifier: "ALL", icon: 0, icon_expr: "0", name: "All", description: "Include all Keyframe types", condition: "" }, EnumItem { value: 1, value_expr: "GP_ONION_SKINNING_FILTER_KEYTYPE_KEYFRAME", identifier: "KEYFRAME", icon: 622, icon_expr: "ICON_KEYTYPE_KEYFRAME_VEC", name: "Keyframe", description: "Normal keyframe, e.g. for key poses", condition: "" }, EnumItem { value: 4, value_expr: "GP_ONION_SKINNING_FILTER_KEYTYPE_BREAKDOWN", identifier: "BREAKDOWN", icon: 623, icon_expr: "ICON_KEYTYPE_BREAKDOWN_VEC", name: "Breakdown", description: "A breakdown pose, e.g. for transitions between key poses", condition: "" }, EnumItem { value: 16, value_expr: "GP_ONION_SKINNING_FILTER_KEYTYPE_MOVEHOLD", identifier: "MOVING_HOLD", icon: 626, icon_expr: "ICON_KEYTYPE_MOVING_HOLD_VEC", name: "Moving Hold", description: "A keyframe that is part of a moving hold", condition: "" }, EnumItem { value: 2, value_expr: "GP_ONION_SKINNING_FILTER_KEYTYPE_EXTREME", identifier: "EXTREME", icon: 624, icon_expr: "ICON_KEYTYPE_EXTREME_VEC", name: "Extreme", description: "An 'extreme' pose, or some other purpose as needed", condition: "" }, EnumItem { value: 8, value_expr: "GP_ONION_SKINNING_FILTER_KEYTYPE_JITTER", identifier: "JITTER", icon: 625, icon_expr: "ICON_KEYTYPE_JITTER_VEC", name: "Jitter", description: "A filler or baked keyframe for keying on ones, or some other purpose as needed", condition: "" }, EnumItem { value: 5, value_expr: "BEZT_KEYTYPE_GENERATED", identifier: "GENERATED", icon: 627, icon_expr: "ICON_KEYTYPE_GENERATED_VEC", name: "Generated", description: "A key generated automatically by a tool, not manually created", condition: "" }] },
];


// ---------------------------------------------------------------------------
// Local stand-in model for the Grease Pencil data this file exposes, plus
// the accessor / iterator / path logic of the runtime half. Pointer
// identity upstream becomes tree paths and drawing indices here; depsgraph
// tags and notifiers become returned `GpEffect` values. Layer-domain
// attributes (pass index, tint, radius offset) live on the layer in this
// model instead of in a separate attribute store.
// ---------------------------------------------------------------------------

use std::collections::BTreeMap;

pub const GP_LAYER_TREE_LEAF: i32 = 0;
pub const GP_LAYER_TREE_GROUP: i32 = 1;
pub const GREASE_PENCIL_AUTOLOCK_LAYERS: i32 = 1 << 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpEffect {
    TagGeometry,
    RelationsUpdate,
    Notifier(&'static str),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drawing {
    pub curve_sizes: Vec<i32>,
    pub user_count: i32,
    pub type_: i32,
}

impl Drawing {
    pub fn curve_num(&self) -> usize {
        self.curve_sizes.len()
    }
    /// `curve_offsets` length: zero curves expose an empty collection.
    pub fn curve_offset_data_length(&self) -> usize {
        if self.curve_sizes.is_empty() {
            0
        } else {
            self.curve_sizes.len() + 1
        }
    }
    pub fn curve_offsets(&self) -> Vec<i32> {
        let mut offsets = Vec::with_capacity(self.curve_offset_data_length());
        if self.curve_sizes.is_empty() {
            return offsets;
        }
        let mut total = 0;
        offsets.push(0);
        for size in &self.curve_sizes {
            total += *size;
            offsets.push(total);
        }
        offsets
    }
    pub fn curve_offset_lookup(&self, index: i32) -> Option<i32> {
        if self.curve_sizes.is_empty() || index < 0 {
            return None;
        }
        self.curve_offsets().get(index as usize).copied()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Frame {
    pub drawing_index: usize,
    pub keyframe_type: i32,
    pub is_end: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayerMask {
    pub layer_name: Option<String>,
    pub invert: bool,
}

impl LayerMask {
    pub fn name_get(&self) -> &str {
        self.layer_name.as_deref().unwrap_or("")
    }
    pub fn name_length(&self) -> usize {
        self.name_get().len()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub name: String,
    pub frames: BTreeMap<i32, Frame>,
    pub masks: Vec<LayerMask>,
    pub active_mask_index: i32,
    pub locked: bool,
    pub hide: bool,
    pub opacity: f32,
    pub pass_index: i32,
    /// RGB plus tint factor in the alpha channel, as upstream stores it.
    pub tint_color: [f32; 4],
    pub radius_offset: f32,
    pub parent_name: Option<String>,
    pub parent_bone_name: String,
    pub local_transform: [f32; 16],
    pub parent_inverse: [f32; 16],
}

impl Default for Layer {
    fn default() -> Self {
        let mut identity = [0.0; 16];
        identity[0] = 1.0;
        identity[5] = 1.0;
        identity[10] = 1.0;
        identity[15] = 1.0;
        Self {
            name: String::new(),
            frames: BTreeMap::new(),
            masks: Vec::new(),
            active_mask_index: 0,
            locked: false,
            hide: false,
            opacity: 1.0,
            pass_index: 0,
            tint_color: [0.0; 4],
            radius_offset: 0.0,
            parent_name: None,
            parent_bone_name: String::new(),
            local_transform: identity,
            parent_inverse: identity,
        }
    }
}

impl Layer {
    pub fn sorted_keys(&self) -> Vec<i32> {
        self.frames.keys().copied().collect()
    }
    pub fn frames_length(&self) -> usize {
        self.frames.len()
    }
    /// Index lookup goes through the sorted frame numbers.
    pub fn frames_lookup_int(&self, index: i32) -> Option<(i32, &Frame)> {
        if index < 0 {
            return None;
        }
        let key = *self.sorted_keys().get(index as usize)?;
        self.frames.get(&key).map(|frame| (key, frame))
    }
    pub fn active_mask_index_range(&self) -> (i32, i32) {
        (0, (self.masks.len() as i32 - 1).max(0))
    }
    /// Pass index is clamped to be non-negative on write.
    pub fn pass_index_set(&mut self, value: i32) {
        self.pass_index = value.max(0);
    }
    pub fn tint_color_get(&self) -> [f32; 3] {
        [self.tint_color[0], self.tint_color[1], self.tint_color[2]]
    }
    pub fn tint_color_set(&mut self, values: [f32; 3]) {
        self.tint_color[0] = values[0];
        self.tint_color[1] = values[1];
        self.tint_color[2] = values[2];
    }
    pub fn tint_factor_get(&self) -> f32 {
        self.tint_color[3]
    }
    pub fn tint_factor_set(&mut self, value: f32) {
        self.tint_color[3] = value;
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayerGroup {
    pub name: String,
    pub children: Vec<Node>,
    pub expanded: bool,
    pub color_tag: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Layer(Layer),
    Group(LayerGroup),
}

impl Node {
    pub fn name(&self) -> &str {
        match self {
            Node::Layer(layer) => &layer.name,
            Node::Group(group) => &group.name,
        }
    }
    pub fn name_mut(&mut self) -> &mut String {
        match self {
            Node::Layer(layer) => &mut layer.name,
            Node::Group(group) => &mut group.name,
        }
    }
    pub fn is_group(&self) -> bool {
        matches!(self, Node::Group(_))
    }
    pub fn tree_type(&self) -> i32 {
        if self.is_group() {
            GP_LAYER_TREE_GROUP
        } else {
            GP_LAYER_TREE_LEAF
        }
    }
}

/// `rna_GreasePencilTreeNode_refine`.
pub fn tree_node_refine(node: &Node) -> &'static str {
    match node.tree_type() {
        GP_LAYER_TREE_LEAF => "GreasePencilLayer",
        GP_LAYER_TREE_GROUP => "GreasePencilLayerGroup",
        _ => "UnknownType",
    }
}

pub fn escape_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

/// `layers["Name"]` / `layer_groups["Name"]` style RNA path for a node.
pub fn tree_node_name_path(node: &Node, prefix: &str) -> String {
    format!("{prefix}[\"{}\"]", escape_name(node.name()))
}

/// Channel colours are editable only when the user preference enables them.
pub fn channel_color_editable(show_channel_group_colors: bool) -> (bool, &'static str) {
    if show_channel_group_colors {
        (true, "")
    } else {
        (false, "Channel colors are disabled in Animation Preferences")
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GreasePencil {
    pub flag: i32,
    pub root: LayerGroup,
    pub drawings: Vec<Drawing>,
    pub active_layer_name: Option<String>,
    pub active_group_name: Option<String>,
}

impl GreasePencil {
    pub fn update_effects() -> Vec<GpEffect> {
        vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GPENCIL|NA_EDITED")]
    }
    pub fn dependency_update_effects() -> Vec<GpEffect> {
        vec![
            GpEffect::TagGeometry,
            GpEffect::RelationsUpdate,
            GpEffect::Notifier("NC_GPENCIL|NA_EDITED"),
        ]
    }

    fn collect_layers<'a>(children: &'a [Node], layers: &mut Vec<&'a Layer>) {
        for node in children {
            match node {
                Node::Layer(layer) => layers.push(layer),
                Node::Group(group) => Self::collect_layers(&group.children, layers),
            }
        }
    }
    fn collect_layers_mut<'a>(children: &'a mut [Node], layers: &mut Vec<&'a mut Layer>) {
        for node in children {
            match node {
                Node::Layer(layer) => layers.push(layer),
                Node::Group(group) => Self::collect_layers_mut(&mut group.children, layers),
            }
        }
    }
    fn collect_groups<'a>(children: &'a [Node], groups: &mut Vec<&'a LayerGroup>) {
        for node in children {
            if let Node::Group(group) = node {
                groups.push(group);
                Self::collect_groups(&group.children, groups);
            }
        }
    }

    /// Flattened layer iteration (`layers` collection), tree order.
    pub fn layers(&self) -> Vec<&Layer> {
        let mut layers = Vec::new();
        Self::collect_layers(&self.root.children, &mut layers);
        layers
    }
    pub fn layers_length(&self) -> usize {
        self.layers().len()
    }
    /// Flattened group iteration (`layer_groups` collection), tree order.
    pub fn layer_groups(&self) -> Vec<&LayerGroup> {
        let mut groups = Vec::new();
        Self::collect_groups(&self.root.children, &mut groups);
        groups
    }
    pub fn layer_groups_length(&self) -> usize {
        self.layer_groups().len()
    }
    /// Direct children of the hidden root group (`root_nodes` collection).
    pub fn root_nodes(&self) -> &[Node] {
        &self.root.children
    }
    pub fn root_nodes_length(&self) -> usize {
        self.root.children.len()
    }

    pub fn find_node_by_name(&self, name: &str) -> Option<&Node> {
        fn search<'a>(children: &'a [Node], name: &str) -> Option<&'a Node> {
            for node in children {
                if node.name() == name {
                    return Some(node);
                }
                if let Node::Group(group) = node {
                    if let Some(found) = search(&group.children, name) {
                        return Some(found);
                    }
                }
            }
            None
        }
        search(&self.root.children, name)
    }

    fn node_names(&self) -> Vec<String> {
        fn collect(children: &[Node], names: &mut Vec<String>) {
            for node in children {
                names.push(node.name().to_string());
                if let Node::Group(group) = node {
                    collect(&group.children, names);
                }
            }
        }
        let mut names = Vec::new();
        collect(&self.root.children, &mut names);
        names
    }

    /// Rename a node, keeping names unique across the tree and updating
    /// mask references and the active-node names that pointed at it.
    pub fn rename_node(&mut self, old_name: &str, new_name: &str) -> Option<String> {
        if self.find_node_by_name(old_name).is_none() {
            return None;
        }
        let names = self.node_names();
        let mut unique = new_name.to_string();
        if unique != old_name && names.iter().any(|name| name == &unique) {
            for suffix in 1..1000 {
                let candidate = format!("{new_name}.{suffix:03}");
                if !names.iter().any(|name| name == &candidate) {
                    unique = candidate;
                    break;
                }
            }
        }
        fn rename_in(children: &mut [Node], old_name: &str, unique: &str) {
            for node in children {
                if node.name() == old_name {
                    *node.name_mut() = unique.to_string();
                }
                if let Node::Group(group) = node {
                    rename_in(&mut group.children, old_name, unique);
                }
            }
        }
        rename_in(&mut self.root.children, old_name, &unique);
        let mut layers = Vec::new();
        Self::collect_layers_mut(&mut self.root.children, &mut layers);
        for layer in layers {
            for mask in &mut layer.masks {
                if mask.layer_name.as_deref() == Some(old_name) {
                    mask.layer_name = Some(unique.clone());
                }
            }
        }
        if self.active_layer_name.as_deref() == Some(old_name) {
            self.active_layer_name = Some(unique.clone());
        }
        if self.active_group_name.as_deref() == Some(old_name) {
            self.active_group_name = Some(unique.clone());
        }
        Some(unique)
    }

    /// Autolock: with the flag set, every layer except the active one is
    /// locked; without it, all layers are unlocked.
    pub fn autolock_update(&mut self) -> Vec<GpEffect> {
        let autolock = self.flag & GREASE_PENCIL_AUTOLOCK_LAYERS != 0;
        let active = self.active_layer_name.clone();
        let mut layers = Vec::new();
        Self::collect_layers_mut(&mut self.root.children, &mut layers);
        for layer in layers {
            layer.locked = autolock && active.as_deref() != Some(layer.name.as_str());
        }
        Self::update_effects()
    }

    /// Locate the layer and frame number owning a frame, identified here by
    /// layer name plus frame number (pointer identity upstream).
    pub fn find_layer_of_frame(&self, layer_name: &str, frame_number: i32) -> Option<(&Layer, i32)> {
        self.layers()
            .into_iter()
            .find(|layer| layer.name == layer_name && layer.frames.contains_key(&frame_number))
            .map(|layer| (layer, frame_number))
    }

    /// Drawing shown by a frame; end-marker frames expose none.
    pub fn frame_drawing_get(&self, layer_name: &str, frame_number: i32) -> Option<usize> {
        let (layer, _) = self.find_layer_of_frame(layer_name, frame_number)?;
        let frame = layer.frames.get(&frame_number)?;
        if frame.is_end {
            return None;
        }
        Some(frame.drawing_index)
    }

    /// Replace a frame's drawing contents with a copy of the source, or
    /// clear it when the source is `None`.
    pub fn frame_drawing_set(
        &mut self,
        layer_name: &str,
        frame_number: i32,
        source_drawing: Option<usize>,
    ) -> bool {
        let Some(target_index) = self.frame_drawing_get(layer_name, frame_number) else {
            return false;
        };
        match source_drawing {
            Some(source_index) => {
                let copied = self.drawings[source_index].clone();
                self.drawings[target_index] = copied;
            }
            None => {
                self.drawings[target_index] = Drawing::default();
            }
        }
        true
    }

    /// Mask name setter renames the referenced layer itself.
    pub fn layer_mask_name_set(
        &mut self,
        layer_name: &str,
        mask_index: usize,
        value: &str,
    ) -> bool {
        let old_name = {
            let Some(layer) = self.layers().into_iter().find(|layer| layer.name == layer_name)
            else {
                return false;
            };
            match layer.masks.get(mask_index) {
                Some(mask) => mask.name_get().to_string(),
                None => return false,
            }
        };
        if old_name.is_empty() {
            return false;
        }
        self.rename_node(&old_name, value).is_some()
    }

    /// Parent group name of a node; root-level nodes report none.
    pub fn parent_layer_group_name(&self, node_name: &str) -> Option<String> {
        fn search(children: &[Node], node_name: &str, parent: Option<&str>) -> Option<Option<String>> {
            for node in children {
                if node.name() == node_name {
                    return Some(parent.map(str::to_string));
                }
                if let Node::Group(group) = node {
                    if let Some(found) = search(&group.children, node_name, Some(&group.name)) {
                        return Some(found);
                    }
                }
            }
            None
        }
        search(&self.root.children, node_name, None).flatten()
    }

    pub fn active_layer_get(&self) -> Option<&Layer> {
        let active = self.active_layer_name.as_deref()?;
        self.layers().into_iter().find(|layer| layer.name == active)
    }
    pub fn active_layer_set(&mut self, layer_name: Option<&str>) -> Vec<GpEffect> {
        self.active_layer_name = layer_name.map(str::to_string);
        vec![GpEffect::Notifier("NC_GPENCIL|NA_EDITED|NA_SELECTED")]
    }
    pub fn active_group_get(&self) -> Option<&LayerGroup> {
        let active = self.active_group_name.as_deref()?;
        self.layer_groups().into_iter().find(|group| group.name == active)
    }
    /// Only group nodes can become the active group.
    pub fn active_group_set(&mut self, node_name: &str) -> Vec<GpEffect> {
        match self.find_node_by_name(node_name) {
            Some(Node::Group(_)) => {
                self.active_group_name = Some(node_name.to_string());
                vec![GpEffect::Notifier("NC_GPENCIL|NA_EDITED|NA_SELECTED")]
            }
            _ => Vec::new(),
        }
    }

    /// Children of a group by name (`children` collection).
    pub fn group_children(&self, group_name: &str) -> Option<&[Node]> {
        self.layer_groups()
            .into_iter()
            .find(|group| group.name == group_name)
            .map(|group| group.children.as_slice())
    }
    pub fn group_children_length(&self, group_name: &str) -> usize {
        self.group_children(group_name).map_or(0, <[Node]>::len)
    }
    pub fn group_children_lookup(&self, group_name: &str, index: i32) -> Option<&Node> {
        if index < 0 {
            return None;
        }
        self.group_children(group_name)?.get(index as usize)
    }
    pub fn group_is_expanded_set(&mut self, group_name: &str, value: bool) {
        fn set_in(children: &mut [Node], group_name: &str, value: bool) {
            for node in children {
                if let Node::Group(group) = node {
                    if group.name == group_name {
                        group.expanded = value;
                    }
                    set_in(&mut group.children, group_name, value);
                }
            }
        }
        set_in(&mut self.root.children, group_name, value);
    }

    pub fn group_color_tag_get(&self, group_name: &str) -> Option<i32> {
        self.layer_groups()
            .into_iter()
            .find(|group| group.name == group_name)
            .map(|group| group.color_tag)
    }
    pub fn group_color_tag_set(&mut self, group_name: &str, value: i32) -> Vec<GpEffect> {
        fn set_in(children: &mut [Node], group_name: &str, value: i32) {
            for node in children {
                if let Node::Group(group) = node {
                    if group.name == group_name {
                        group.color_tag = value;
                    }
                    set_in(&mut group.children, group_name, value);
                }
            }
        }
        set_in(&mut self.root.children, group_name, value);
        vec![GpEffect::Notifier("NC_GPENCIL|ND_DATA|NA_SELECTED")]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> GreasePencil {
        let mut layer = Layer { name: "Lines".to_string(), ..Layer::default() };
        layer.frames.insert(1, Frame { drawing_index: 0, keyframe_type: 0, is_end: false });
        layer.frames.insert(10, Frame { drawing_index: 1, keyframe_type: 0, is_end: false });
        layer.masks.push(LayerMask { layer_name: Some("Mask".to_string()), invert: false });
        let mask_layer = Layer { name: "Mask".to_string(), ..Layer::default() };
        GreasePencil {
            root: LayerGroup {
                children: vec![Node::Layer(layer), Node::Layer(mask_layer)],
                ..LayerGroup::default()
            },
            drawings: vec![
                Drawing { curve_sizes: vec![3, 2], user_count: 1, type_: 0 },
                Drawing::default(),
            ],
            active_layer_name: Some("Lines".to_string()),
            ..GreasePencil::default()
        }
    }

    #[test]
    fn registration_tables_are_populated() {
        assert_eq!(STRUCTS.len(), 11);
        assert!(property("GreasePencilLayer", "frames").is_some());
        assert!(property("GreasePencil", "layers").is_some());
        assert!(enum_table("enum_layergroup_color_items").is_some());
    }

    #[test]
    fn drawing_offsets() {
        let drawing = Drawing { curve_sizes: vec![3, 2], ..Drawing::default() };
        assert_eq!(drawing.curve_offset_data_length(), 3);
        assert_eq!(drawing.curve_offsets(), vec![0, 3, 5]);
        assert_eq!(drawing.curve_offset_lookup(2), Some(5));
        assert_eq!(drawing.curve_offset_lookup(3), None);
        assert_eq!(Drawing::default().curve_offset_data_length(), 0);
    }

    #[test]
    fn frames_lookup_and_drawing_access() {
        let gp = sample();
        let layer = gp.active_layer_get().unwrap();
        assert_eq!(layer.frames_length(), 2);
        assert_eq!(layer.frames_lookup_int(1).unwrap().0, 10);
        assert_eq!(layer.active_mask_index_range(), (0, 0));
        assert_eq!(gp.frame_drawing_get("Lines", 10), Some(1));
        assert_eq!(gp.layers_length(), 2);
        assert_eq!(gp.root_nodes_length(), 2);
    }

    #[test]
    fn rename_updates_masks_and_active() {
        let mut gp = sample();
        gp.rename_node("Mask", "Lines").unwrap();
        // "Lines" was taken, so the mask layer gets a unique suffix and the
        // mask reference follows it.
        let layer = gp.active_layer_get().unwrap();
        assert_eq!(layer.masks[0].name_get(), "Lines.001");
        gp.rename_node("Lines", "Ink").unwrap();
        assert_eq!(gp.active_layer_name.as_deref(), Some("Ink"));
        assert_eq!(tree_node_name_path(gp.find_node_by_name("Ink").unwrap(), "layers"), "layers[\"Ink\"]");
    }

    #[test]
    fn autolock_and_layer_attributes() {
        let mut gp = sample();
        gp.flag |= GREASE_PENCIL_AUTOLOCK_LAYERS;
        gp.autolock_update();
        assert!(!gp.active_layer_get().unwrap().locked);
        assert!(gp.layers()[1].locked);
        let mut layer = Layer::default();
        layer.pass_index_set(-3);
        assert_eq!(layer.pass_index, 0);
        layer.tint_color_set([1.0, 0.5, 0.0]);
        layer.tint_factor_set(0.25);
        assert_eq!(layer.tint_color_get(), [1.0, 0.5, 0.0]);
        assert_eq!(layer.tint_factor_get(), 0.25);
    }

    #[test]
    fn refine_and_channel_color() {
        assert_eq!(tree_node_refine(&Node::Layer(Layer::default())), "GreasePencilLayer");
        assert_eq!(tree_node_refine(&Node::Group(LayerGroup::default())), "GreasePencilLayerGroup");
        assert!(channel_color_editable(true).0);
        assert!(!channel_color_editable(false).0);
    }
}
