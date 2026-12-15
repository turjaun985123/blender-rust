//! Grease Pencil RNA API functions (drawings, frames, layers, groups, masks), ported from
//! `source/blender/makesrna/intern/rna_grease_pencil_api.cc` (upstream commit 7d892b4e).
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
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_grease_pencil_api.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 1216;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: BKE Grease Pencil/curves geometry storage is an owned stand-in model addressed by tree paths; depsgraph/notifiers returned as GpEffect values; unit_test_compare is structural only (full geometry comparison in BKE); enum tables defined in other files are referenced by name only";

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
    StructDef { name: "GreasePencil", base: "", label: "", description: "", sdna: "", flags: &["api:RNA_api_grease_pencil"] },
    StructDef { name: "GreasePencilLayerMasks", base: "", label: "", description: "", sdna: "", flags: &["api:RNA_api_grease_pencil_layer_masks"] },
    StructDef { name: "GreasePencilDrawing", base: "", label: "", description: "", sdna: "", flags: &["api:RNA_api_grease_pencil_drawing"] },
    StructDef { name: "GreasePencilFrames", base: "", label: "", description: "", sdna: "", flags: &["api:RNA_api_grease_pencil_frames"] },
    StructDef { name: "GreasePencilLayer", base: "", label: "", description: "", sdna: "", flags: &["api:RNA_api_grease_pencil_layer"] },
    StructDef { name: "GreasePencilv3Layers", base: "", label: "", description: "", sdna: "", flags: &["api:RNA_api_grease_pencil_layers"] },
    StructDef { name: "GreasePencilv3LayerGroup", base: "", label: "", description: "", sdna: "", flags: &["api:RNA_api_grease_pencil_layer_groups"] },
];

pub static PROPERTIES: &[PropDef] = &[
];

pub static FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "GreasePencil", identifier: "unit_test_compare", impl_name: "rna_GreasePencil_unit_test_compare", description: "", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "grease_pencil", extra: &[], label: "", description: "Grease Pencil to compare to", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencil", flags: &[] }, ParamDef { kind: "float", identifier: "threshold", extra: &["PROP_FACTOR"], label: "Threshold", description: "Comparison tolerance threshold", range: "0.0f, FLT_MAX", soft_range: "", default_value: "FLT_EPSILON * 60", items: "", struct_type: "", flags: &["step(1)"] }, ParamDef { kind: "string", identifier: "result", extra: &[], label: "Return value", description: "String description of result of comparison", range: "", soft_range: "", default_value: "nothing", items: "", struct_type: "", flags: &["maxlength(64)", "function_return"] }] },
    FunctionDef { struct_name: "GreasePencilLayerMasks", identifier: "add", impl_name: "rna_grease_pencil_layer_mask_add", description: "Add an existing layer as a mask to this layer", flags: &["use_reports"], params: &[ParamDef { kind: "pointer", identifier: "layer", extra: &[], label: "", description: "Layer to add as a mask", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayer", flags: &["never_null", "required"] }, ParamDef { kind: "pointer", identifier: "mask", extra: &[], label: "", description: "The mask entry referencing the layer", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerMask", flags: &["never_null", "function_return"] }] },
    FunctionDef { struct_name: "GreasePencilLayerMasks", identifier: "remove", impl_name: "rna_grease_pencil_layer_mask_remove", description: "Remove a mask from the layer", flags: &["use_reports"], params: &[ParamDef { kind: "pointer", identifier: "mask", extra: &[], label: "", description: "Mask to remove", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerMask", flags: &["never_null", "required", "rna_pointer"] }] },
    FunctionDef { struct_name: "GreasePencilDrawing", identifier: "add_strokes", impl_name: "rna_GreasePencilDrawing_add_curves", description: "Add new strokes with provided sizes at the end", flags: &["use_self_id", "use_reports"], params: &[ParamDef { kind: "int_array", identifier: "sizes", extra: &["1"], label: "Sizes", description: "The number of points in each stroke", range: "1, INT_MAX", soft_range: "1, 10000", default_value: "", items: "", struct_type: "", flags: &["dynamic", "required"] }] },
    FunctionDef { struct_name: "GreasePencilDrawing", identifier: "remove_strokes", impl_name: "rna_GreasePencilDrawing_remove_curves", description: "Remove all strokes. If indices are provided, remove only the strokes with the given indices.", flags: &["use_self_id", "use_reports"], params: &[ParamDef { kind: "int_array", identifier: "indices", extra: &["1"], label: "Indices", description: "The indices of the strokes to remove", range: "0, INT_MAX", soft_range: "0, 10000", default_value: "", items: "", struct_type: "", flags: &["dynamic"] }] },
    FunctionDef { struct_name: "GreasePencilDrawing", identifier: "resize_strokes", impl_name: "rna_GreasePencilDrawing_resize_curves", description: "Resize all existing strokes. If indices are provided, resize only the strokes with the given indices. If the new size for a stroke is smaller, the stroke is trimmed. If the new size for a stroke is larger, the new end values are default initialized.", flags: &["use_self_id", "use_reports"], params: &[ParamDef { kind: "int_array", identifier: "sizes", extra: &["1"], label: "Sizes", description: "The number of points in each stroke", range: "1, INT_MAX", soft_range: "1, 10000", default_value: "", items: "", struct_type: "", flags: &["dynamic", "required"] }, ParamDef { kind: "int_array", identifier: "indices", extra: &["1"], label: "Indices", description: "The indices of the stroke to resize", range: "0, INT_MAX", soft_range: "0, 10000", default_value: "", items: "", struct_type: "", flags: &["dynamic"] }] },
    FunctionDef { struct_name: "GreasePencilDrawing", identifier: "reorder_strokes", impl_name: "rna_GreasePencilDrawing_reorder_curves", description: "Reorder the strokes by the new indices.", flags: &["use_self_id", "use_reports"], params: &[ParamDef { kind: "int_array", identifier: "new_indices", extra: &["1"], label: "New indices", description: "The new index for each of the strokes", range: "0, INT_MAX", soft_range: "0, 10000", default_value: "", items: "", struct_type: "", flags: &["dynamic", "required"] }] },
    FunctionDef { struct_name: "GreasePencilDrawing", identifier: "set_types", impl_name: "rna_GreasePencilDrawing_set_types", description: "Set the curve type. If indices are provided, set only the types with the given curve indices.", flags: &["use_self_id", "use_reports"], params: &[ParamDef { kind: "enum", identifier: "type", extra: &[], label: "Type", description: "", range: "", soft_range: "", default_value: "CURVE_TYPE_CATMULL_ROM", items: "rna_enum_curves_type_items", struct_type: "", flags: &[] }, ParamDef { kind: "int_array", identifier: "indices", extra: &["1"], label: "Indices", description: "The indices of the curves to resize", range: "0, INT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["dynamic"] }] },
    FunctionDef { struct_name: "GreasePencilDrawing", identifier: "tag_positions_changed", impl_name: "rna_GreasePencilDrawing_tag_positions_changed", description: "Indicate that the positions of points in the drawing have changed", flags: &[], params: &[] },
    FunctionDef { struct_name: "GreasePencilDrawing", identifier: "vertex_group_assign", impl_name: "rna_GreasePencilDrawing_vertex_group_assign", description: "Assign points to vertex group", flags: &["use_self_id", "use_reports"], params: &[ParamDef { kind: "string", identifier: "vgroup_name", extra: &[], label: "Vertex Group Name", description: "Name of the vertex group", range: "", soft_range: "", default_value: "Group", items: "", struct_type: "", flags: &["maxlength(MAX_NAME)", "required"] }, ParamDef { kind: "int_array", identifier: "indices_ptr", extra: &["1"], label: "Indices", description: "The point indices to assign the weight to", range: "", soft_range: "0, 0", default_value: "", items: "", struct_type: "", flags: &["dynamic", "required"] }, ParamDef { kind: "float", identifier: "weight", extra: &[], label: "", description: "Vertex weight", range: "0.0f, 1.0f", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["step(1)", "required"] }] },
    FunctionDef { struct_name: "GreasePencilDrawing", identifier: "vertex_group_remove", impl_name: "rna_GreasePencilDrawing_vertex_group_remove", description: "Remove points from vertex group", flags: &["use_self_id", "use_reports"], params: &[ParamDef { kind: "string", identifier: "vgroup_name", extra: &[], label: "Vertex Group Name", description: "Name of the vertex group", range: "", soft_range: "", default_value: "Group", items: "", struct_type: "", flags: &["maxlength(MAX_NAME)", "required"] }, ParamDef { kind: "int_array", identifier: "indices_ptr", extra: &["1"], label: "Indices", description: "The point indices to remove from the vertex group", range: "", soft_range: "0, 0", default_value: "", items: "", struct_type: "", flags: &["dynamic", "required"] }] },
    FunctionDef { struct_name: "GreasePencilDrawing", identifier: "set_vertex_weights", impl_name: "rna_GreasePencilDrawing_set_vertex_weights", description: "Set the weights of vertices in a grease pencil drawing", flags: &["use_self_id", "use_reports"], params: &[ParamDef { kind: "string", identifier: "vertex_group_name", extra: &[], label: "Vertex Group Name", description: "Name of the vertex group", range: "", soft_range: "", default_value: "Group", items: "", struct_type: "", flags: &["maxlength(MAX_NAME)", "required"] }, ParamDef { kind: "int_array", identifier: "indices", extra: &["1"], label: "Indices", description: "The point indices in the vertex group to modify", range: "", soft_range: "0, 0", default_value: "", items: "", struct_type: "", flags: &["dynamic", "required"] }, ParamDef { kind: "float_array", identifier: "weights", extra: &["1"], label: "Weights", description: "The weight for each corresponding index in the indices array", range: "0.0f, 1.0f", soft_range: "0, 0", default_value: "", items: "", struct_type: "", flags: &["dynamic", "step(1)", "required"] }, ParamDef { kind: "enum", identifier: "assign_mode", extra: &[], label: "", description: "", range: "", soft_range: "", default_value: "", items: "assign_mode_items", struct_type: "", flags: &[] }] },
    FunctionDef { struct_name: "GreasePencilFrames", identifier: "new", impl_name: "rna_Frames_frame_new", description: "Add a new Grease Pencil frame", flags: &["use_reports", "use_self_id"], params: &[ParamDef { kind: "int", identifier: "frame_number", extra: &[], label: "Frame Number", description: "The frame on which the drawing appears", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "1", items: "", struct_type: "", flags: &["required"] }, ParamDef { kind: "pointer", identifier: "frame", extra: &[], label: "", description: "The newly created frame", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilFrame", flags: &["never_null", "function_return"] }] },
    FunctionDef { struct_name: "GreasePencilFrames", identifier: "remove", impl_name: "rna_Frames_frame_remove", description: "Remove a Grease Pencil frame", flags: &["use_reports", "use_self_id"], params: &[ParamDef { kind: "int", identifier: "frame_number", extra: &[], label: "Frame Number", description: "The frame number of the frame to remove", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "1", items: "", struct_type: "", flags: &["required"] }] },
    FunctionDef { struct_name: "GreasePencilFrames", identifier: "copy", impl_name: "rna_Frames_frame_copy", description: "Copy a Grease Pencil frame", flags: &["use_reports", "use_self_id"], params: &[ParamDef { kind: "int", identifier: "from_frame_number", extra: &[], label: "Source Frame Number", description: "The frame number of the source frame", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "1", items: "", struct_type: "", flags: &["required"] }, ParamDef { kind: "int", identifier: "to_frame_number", extra: &[], label: "Frame Number of Copy", description: "The frame number to copy the frame to", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "2", items: "", struct_type: "", flags: &["required"] }, ParamDef { kind: "bool", identifier: "instance_drawing", extra: &[], label: "Instance Drawing", description: "Let the copied frame use the same drawing as the source", range: "", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "pointer", identifier: "copy", extra: &[], label: "", description: "The newly copied frame", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilFrame", flags: &["function_return"] }] },
    FunctionDef { struct_name: "GreasePencilFrames", identifier: "move", impl_name: "rna_Frames_frame_move", description: "Move a Grease Pencil frame", flags: &["use_reports", "use_self_id"], params: &[ParamDef { kind: "int", identifier: "from_frame_number", extra: &[], label: "Source Frame Number", description: "The frame number of the source frame", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "1", items: "", struct_type: "", flags: &["required"] }, ParamDef { kind: "int", identifier: "to_frame_number", extra: &[], label: "Target Frame Number", description: "The frame number to move the frame to", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "2", items: "", struct_type: "", flags: &["required"] }, ParamDef { kind: "pointer", identifier: "moved", extra: &[], label: "", description: "The moved frame", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilFrame", flags: &["function_return"] }] },
    FunctionDef { struct_name: "GreasePencilLayer", identifier: "get_frame_at", impl_name: "rna_GreasePencilLayer_get_frame_at", description: "Get the frame at given frame number", flags: &[], params: &[ParamDef { kind: "int", identifier: "frame_number", extra: &[], label: "Frame Number", description: "", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "1", items: "", struct_type: "", flags: &["required"] }, ParamDef { kind: "pointer", identifier: "frame", extra: &[], label: "Frame", description: "", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilFrame", flags: &["function_return"] }] },
    FunctionDef { struct_name: "GreasePencilLayer", identifier: "current_frame", impl_name: "rna_GreasePencilLayer_current_frame", description: "The Grease Pencil frame at the current scene time on this layer", flags: &["use_context"], params: &[ParamDef { kind: "pointer", identifier: "frame", extra: &[], label: "", description: "", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilFrame", flags: &["function_return"] }] },
    FunctionDef { struct_name: "GreasePencilv3Layers", identifier: "new", impl_name: "rna_GreasePencil_layer_new", description: "Add a new Grease Pencil layer", flags: &[], params: &[ParamDef { kind: "string", identifier: "name", extra: &[], label: "Name", description: "Name of the layer", range: "", soft_range: "", default_value: "GreasePencilLayer", items: "", struct_type: "", flags: &["maxlength(MAX_NAME)", "required"] }, ParamDef { kind: "bool", identifier: "set_active", extra: &[], label: "Set Active", description: "Set the newly created layer as the active layer", range: "", soft_range: "", default_value: "true", items: "", struct_type: "", flags: &[] }, ParamDef { kind: "pointer", identifier: "layer_group", extra: &[], label: "", description: "The layer group the new layer will be created in (use None for the main stack)", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["rna_pointer"] }, ParamDef { kind: "pointer", identifier: "layer", extra: &[], label: "", description: "The newly created layer", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayer", flags: &["never_null", "function_return"] }] },
    FunctionDef { struct_name: "GreasePencilv3Layers", identifier: "remove", impl_name: "rna_GreasePencil_layer_remove", description: "Remove a Grease Pencil layer", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer", extra: &[], label: "", description: "The layer to remove", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayer", flags: &["never_null", "required", "rna_pointer_ref"] }] },
    FunctionDef { struct_name: "GreasePencilv3Layers", identifier: "move", impl_name: "rna_GreasePencil_layer_move", description: "Move a Grease Pencil layer in the layer group or main stack", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer", extra: &[], label: "", description: "The layer to move", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayer", flags: &["never_null", "required", "rna_pointer_ref"] }, ParamDef { kind: "enum", identifier: "type", extra: &[], label: "", description: "Direction of movement", range: "", soft_range: "", default_value: "1", items: "rna_enum_tree_node_move_type_items", struct_type: "", flags: &["required"] }] },
    FunctionDef { struct_name: "GreasePencilv3Layers", identifier: "move_top", impl_name: "rna_GreasePencil_layer_move_top", description: "Move a Grease Pencil layer to the top of the layer group or main stack", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer", extra: &[], label: "", description: "The layer to move", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayer", flags: &["never_null", "required", "rna_pointer_ref"] }] },
    FunctionDef { struct_name: "GreasePencilv3Layers", identifier: "move_bottom", impl_name: "rna_GreasePencil_layer_move_bottom", description: "Move a Grease Pencil layer to the bottom of the layer group or main stack", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer", extra: &[], label: "", description: "The layer to move", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayer", flags: &["never_null", "required", "rna_pointer_ref"] }] },
    FunctionDef { struct_name: "GreasePencilv3Layers", identifier: "move_to_layer_group", impl_name: "rna_GreasePencil_layer_move_to_layer_group", description: "Move a Grease Pencil layer into a layer group", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer", extra: &[], label: "", description: "The layer to move", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayer", flags: &["never_null", "required", "rna_pointer_ref"] }, ParamDef { kind: "pointer", identifier: "layer_group", extra: &[], label: "", description: "The layer group the layer will be moved into (use None for the main stack)", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["required", "rna_pointer_ref"] }] },
    FunctionDef { struct_name: "GreasePencilv3LayerGroup", identifier: "new", impl_name: "rna_GreasePencil_layer_group_new", description: "Add a new Grease Pencil layer group", flags: &[], params: &[ParamDef { kind: "string", identifier: "name", extra: &[], label: "Name", description: "Name of the layer group", range: "", soft_range: "", default_value: "GreasePencilLayerGroup", items: "", struct_type: "", flags: &["maxlength(MAX_NAME)", "required"] }, ParamDef { kind: "pointer", identifier: "parent_group", extra: &[], label: "", description: "The parent layer group the new group will be created in (use None for the main stack)", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["rna_pointer"] }, ParamDef { kind: "pointer", identifier: "layer_group", extra: &[], label: "", description: "The newly created layer group", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["never_null", "rna_pointer", "function_return"] }] },
    FunctionDef { struct_name: "GreasePencilv3LayerGroup", identifier: "remove", impl_name: "rna_GreasePencil_layer_group_remove", description: "Remove a new Grease Pencil layer group", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer_group", extra: &[], label: "", description: "The layer group to remove", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["never_null", "required", "rna_pointer_ref"] }, ParamDef { kind: "bool", identifier: "keep_children", extra: &[], label: "", description: "Keep the children nodes of the group and only delete the group itself", range: "", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }] },
    FunctionDef { struct_name: "GreasePencilv3LayerGroup", identifier: "move", impl_name: "rna_GreasePencil_layer_group_move", description: "Move a layer group in the parent layer group or main stack", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer_group", extra: &[], label: "", description: "The layer group to move", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["never_null", "required", "rna_pointer_ref"] }, ParamDef { kind: "enum", identifier: "type", extra: &[], label: "", description: "Direction of movement", range: "", soft_range: "", default_value: "1", items: "rna_enum_tree_node_move_type_items", struct_type: "", flags: &["required"] }] },
    FunctionDef { struct_name: "GreasePencilv3LayerGroup", identifier: "move_top", impl_name: "rna_GreasePencil_layer_group_move_top", description: "Move a layer group to the top of the parent layer group or main stack", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer_group", extra: &[], label: "", description: "The layer group to move", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["never_null", "required", "rna_pointer_ref"] }] },
    FunctionDef { struct_name: "GreasePencilv3LayerGroup", identifier: "move_bottom", impl_name: "rna_GreasePencil_layer_group_move_bottom", description: "Move a layer group to the bottom of the parent layer group or main stack", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer_group", extra: &[], label: "", description: "The layer group to move", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["never_null", "required", "rna_pointer_ref"] }] },
    FunctionDef { struct_name: "GreasePencilv3LayerGroup", identifier: "move_to_layer_group", impl_name: "rna_GreasePencil_layer_group_move_to_layer_group", description: "Move a layer group into a parent layer group", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "layer_group", extra: &[], label: "", description: "The layer group to move", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["never_null", "required", "rna_pointer_ref"] }, ParamDef { kind: "pointer", identifier: "parent_group", extra: &[], label: "", description: "The parent layer group the layer group will be moved into (use None for the main stack)", range: "", soft_range: "", default_value: "", items: "", struct_type: "GreasePencilLayerGroup", flags: &["required", "rna_pointer_ref"] }] },
];

pub static ENUM_TABLES: &[EnumTable] = &[
    EnumTable { name: "rna_enum_tree_node_move_type_items", items: &[EnumItem { value: -1, value_expr: "-1", identifier: "DOWN", icon: 0, icon_expr: "0", name: "Down", description: "", condition: "" }, EnumItem { value: 1, value_expr: "1", identifier: "UP", icon: 0, icon_expr: "0", name: "Up", description: "", condition: "" }] },
    EnumTable { name: "assign_mode_items", items: &[EnumItem { value: 1, value_expr: "WEIGHT_REPLACE", identifier: "REPLACE", icon: 0, icon_expr: "0", name: "Replace", description: "Replace", condition: "" }, EnumItem { value: 2, value_expr: "WEIGHT_ADD", identifier: "ADD", icon: 0, icon_expr: "0", name: "Add", description: "Add", condition: "" }, EnumItem { value: 3, value_expr: "WEIGHT_SUBTRACT", identifier: "SUBTRACT", icon: 0, icon_expr: "0", name: "Subtract", description: "Subtract", condition: "" }] },
];


// ---------------------------------------------------------------------------
// Local stand-in model for the Grease Pencil data this API file operates
// on, plus the drawing / frame / layer / group / mask operations of the
// runtime half. Pointer identity upstream becomes tree paths (`&[usize]`
// child indices from the root group) here; depsgraph tags and notifiers
// become returned `GpEffect` values, and report-list errors become
// `Result::Err` strings carrying the upstream message text.
// ---------------------------------------------------------------------------

use std::collections::BTreeMap;

pub const CURVE_TYPE_POLY: i32 = 1;
pub const BEZT_KEYTYPE_KEYFRAME: i32 = 0;
pub const DG_LOCK_WEIGHT: i32 = 1;
pub const WEIGHT_REPLACE: i32 = 1;
pub const WEIGHT_ADD: i32 = 2;
pub const WEIGHT_SUBTRACT: i32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpEffect {
    TagGeometry,
    Notifier(&'static str),
    Warning(String),
}

/// One drawing: curve sizes/types plus per-point deform weights.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drawing {
    pub curve_sizes: Vec<i32>,
    pub curve_types: Vec<i32>,
    /// Per point, `(vertex-group index, weight)` pairs.
    pub deform_verts: Vec<Vec<(i32, f32)>>,
    pub vertex_group_names: Vec<String>,
    pub topology_changed: bool,
    pub positions_changed: bool,
}

impl Drawing {
    pub fn points_num(&self) -> usize {
        self.curve_sizes.iter().map(|size| (*size).max(0) as usize).sum()
    }

    fn sync_deform_verts(&mut self) {
        self.deform_verts.resize_with(self.points_num(), Vec::new);
    }

    /// `add_strokes`: append curves of the given sizes, defaulting the new
    /// curves to poly type. Sizes must be positive.
    pub fn add_curves(&mut self, sizes: &[i32]) -> Result<(), String> {
        if sizes.iter().any(|size| *size < 1) {
            return Err("Curve sizes must be at least 1".to_string());
        }
        self.curve_sizes.extend_from_slice(sizes);
        self.curve_types.resize(self.curve_sizes.len(), CURVE_TYPE_POLY);
        for type_ in self.curve_types.iter_mut().rev().take(sizes.len()) {
            *type_ = CURVE_TYPE_POLY;
        }
        self.sync_deform_verts();
        self.topology_changed = true;
        Ok(())
    }

    /// `remove_strokes`: empty index list removes every stroke.
    pub fn remove_curves(&mut self, indices: &[i32]) -> Result<(), String> {
        if indices.is_empty() {
            self.curve_sizes.clear();
            self.curve_types.clear();
            self.deform_verts.clear();
            self.topology_changed = true;
            return Ok(());
        }
        let mut sorted: Vec<usize> = Vec::new();
        for index in indices {
            if *index < 0 || *index as usize >= self.curve_sizes.len() {
                return Err("Curve index out of range".to_string());
            }
            sorted.push(*index as usize);
        }
        sorted.sort_unstable();
        sorted.dedup();
        // Point ranges of removed curves, computed before removal.
        let offsets = self.curve_offsets();
        let mut removed_points: Vec<bool> = vec![false; self.points_num()];
        for index in &sorted {
            for point in offsets[*index]..offsets[*index + 1] {
                removed_points[point as usize] = true;
            }
        }
        let mut point = 0;
        self.deform_verts.retain(|_| {
            let keep = !removed_points[point];
            point += 1;
            keep
        });
        for index in sorted.iter().rev() {
            self.curve_sizes.remove(*index);
            self.curve_types.remove(*index);
        }
        self.topology_changed = true;
        Ok(())
    }

    /// `resize_strokes`: with no indices every stroke is resized; the size
    /// list must then match the stroke count.
    pub fn resize_curves(&mut self, sizes: &[i32], indices: &[i32]) -> Result<(), String> {
        if sizes.iter().any(|size| *size < 1) {
            return Err("Curve sizes must be at least 1".to_string());
        }
        let targets: Vec<usize> = if indices.is_empty() {
            if sizes.len() != self.curve_sizes.len() {
                return Err("Sizes must match the number of strokes".to_string());
            }
            (0..self.curve_sizes.len()).collect()
        } else {
            if sizes.len() != indices.len() {
                return Err("Sizes and indices must have the same lengths".to_string());
            }
            let mut targets = Vec::new();
            for index in indices {
                if *index < 0 || *index as usize >= self.curve_sizes.len() {
                    return Err("Curve index out of range".to_string());
                }
                targets.push(*index as usize);
            }
            targets
        };
        for (target, size) in targets.iter().zip(sizes.iter()) {
            self.curve_sizes[*target] = *size;
        }
        self.sync_deform_verts();
        self.topology_changed = true;
        Ok(())
    }

    /// `reorder_strokes`: `indices` is the new order of existing strokes.
    pub fn reorder_curves(&mut self, indices: &[i32]) -> Result<(), String> {
        if indices.len() != self.curve_sizes.len() {
            return Err("Reorder indices must match the number of strokes".to_string());
        }
        let mut seen = vec![false; self.curve_sizes.len()];
        for index in indices {
            if *index < 0 || *index as usize >= self.curve_sizes.len() || seen[*index as usize] {
                return Err("Reorder indices must be a permutation of the strokes".to_string());
            }
            seen[*index as usize] = true;
        }
        let offsets = self.curve_offsets();
        let old_sizes = self.curve_sizes.clone();
        let old_types = self.curve_types.clone();
        let old_deform = self.deform_verts.clone();
        self.curve_sizes.clear();
        self.curve_types.clear();
        self.deform_verts.clear();
        for index in indices {
            let index = *index as usize;
            self.curve_sizes.push(old_sizes[index]);
            self.curve_types.push(old_types[index]);
            for point in offsets[index]..offsets[index + 1] {
                self.deform_verts.push(old_deform[point as usize].clone());
            }
        }
        self.topology_changed = true;
        Ok(())
    }

    /// `set_types`: empty index list sets every stroke.
    pub fn set_types(&mut self, type_: i32, indices: &[i32]) -> Result<(), String> {
        if indices.is_empty() {
            for curve_type in &mut self.curve_types {
                *curve_type = type_;
            }
            return Ok(());
        }
        for index in indices {
            if *index < 0 || *index as usize >= self.curve_types.len() {
                return Err("Curve index out of range".to_string());
            }
            self.curve_types[*index as usize] = type_;
        }
        Ok(())
    }

    pub fn tag_positions_changed(&mut self) {
        self.positions_changed = true;
    }

    pub fn curve_offsets(&self) -> Vec<i32> {
        let mut offsets = Vec::with_capacity(self.curve_sizes.len() + 1);
        let mut total = 0;
        offsets.push(0);
        for size in &self.curve_sizes {
            total += *size;
            offsets.push(total);
        }
        offsets
    }

    fn ensure_vertex_group(&mut self, name: &str) -> i32 {
        if let Some(index) = self.vertex_group_names.iter().position(|group| group == name) {
            return index as i32;
        }
        self.vertex_group_names.push(name.to_string());
        (self.vertex_group_names.len() - 1) as i32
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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layer {
    pub name: String,
    pub frames: BTreeMap<i32, Frame>,
    pub masks: Vec<LayerMask>,
    pub active_mask_index: i32,
    pub locked: bool,
}

impl Layer {
    /// Active frame at a frame number: latest key at or before it that is
    /// not an end marker.
    pub fn frame_at(&self, frame_number: i32) -> Option<(i32, &Frame)> {
        self.frames
            .range(..=frame_number)
            .rev()
            .find(|(_, frame)| !frame.is_end)
            .map(|(key, frame)| (*key, frame))
    }
    pub fn sorted_keys(&self) -> Vec<i32> {
        self.frames.keys().copied().collect()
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
    pub fn is_group(&self) -> bool {
        matches!(self, Node::Group(_))
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VertexGroup {
    pub name: String,
    pub flag: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GreasePencil {
    /// User count; update tags are skipped for importer-owned data (`us == 0`).
    pub user_count: i32,
    pub root: LayerGroup,
    pub drawings: Vec<Drawing>,
    pub vertex_groups: Vec<VertexGroup>,
    pub active_layer_name: Option<String>,
}

impl GreasePencil {
    fn drawing_effects(&self) -> Vec<GpEffect> {
        if self.user_count > 0 {
            vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GEOM|ND_DATA")]
        } else {
            Vec::new()
        }
    }

    fn children_of_mut<'a>(root: &'a mut LayerGroup, path: &[usize]) -> Option<&'a mut Vec<Node>> {
        let mut group = root;
        for index in path {
            match group.children.get_mut(*index)? {
                Node::Group(child) => group = child,
                Node::Layer(_) => return None,
            }
        }
        Some(&mut group.children)
    }

    pub fn node_at(&self, path: &[usize]) -> Option<&Node> {
        let mut children = &self.root.children;
        let mut node = None;
        for index in path {
            node = children.get(*index);
            match node {
                Some(Node::Group(group)) => children = &group.children,
                _ => return node,
            }
        }
        node
    }

    pub fn layer_at_mut(&mut self, path: &[usize]) -> Option<&mut Layer> {
        let (last, parents) = path.split_last()?;
        let children = Self::children_of_mut(&mut self.root, parents)?;
        match children.get_mut(*last)? {
            Node::Layer(layer) => Some(layer),
            Node::Group(_) => None,
        }
    }

    pub fn find_layer_path(&self, name: &str) -> Option<Vec<usize>> {
        fn search(children: &[Node], name: &str, prefix: &mut Vec<usize>) -> Option<Vec<usize>> {
            for (index, node) in children.iter().enumerate() {
                prefix.push(index);
                match node {
                    Node::Layer(layer) if layer.name == name => return Some(prefix.clone()),
                    Node::Group(group) => {
                        if let Some(found) = search(&group.children, name, prefix) {
                            return Some(found);
                        }
                    }
                    _ => {}
                }
                prefix.pop();
            }
            None
        }
        search(&self.root.children, name, &mut Vec::new())
    }

    pub fn find_group_path(&self, name: &str) -> Option<Vec<usize>> {
        fn search(children: &[Node], name: &str, prefix: &mut Vec<usize>) -> Option<Vec<usize>> {
            for (index, node) in children.iter().enumerate() {
                prefix.push(index);
                if let Node::Group(group) = node {
                    if group.name == name {
                        return Some(prefix.clone());
                    }
                    if let Some(found) = search(&group.children, name, prefix) {
                        return Some(found);
                    }
                }
                prefix.pop();
            }
            None
        }
        search(&self.root.children, name, &mut Vec::new())
    }

    fn unique_node_name(&self, name: &str) -> String {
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
        if !names.iter().any(|existing| existing == name) {
            return name.to_string();
        }
        for suffix in 1..1000 {
            let candidate = format!("{name}.{suffix:03}");
            if !names.iter().any(|existing| existing == &candidate) {
                return candidate;
            }
        }
        name.to_string()
    }

    // -- Drawing operations -------------------------------------------------

    pub fn drawing_add_curves(
        &mut self,
        drawing_index: usize,
        sizes: &[i32],
    ) -> Result<Vec<GpEffect>, String> {
        self.drawings[drawing_index].add_curves(sizes)?;
        Ok(self.drawing_effects())
    }
    pub fn drawing_remove_curves(
        &mut self,
        drawing_index: usize,
        indices: &[i32],
    ) -> Result<Vec<GpEffect>, String> {
        self.drawings[drawing_index].remove_curves(indices)?;
        Ok(self.drawing_effects())
    }
    pub fn drawing_resize_curves(
        &mut self,
        drawing_index: usize,
        sizes: &[i32],
        indices: &[i32],
    ) -> Result<Vec<GpEffect>, String> {
        self.drawings[drawing_index].resize_curves(sizes, indices)?;
        Ok(self.drawing_effects())
    }
    pub fn drawing_reorder_curves(
        &mut self,
        drawing_index: usize,
        indices: &[i32],
    ) -> Result<Vec<GpEffect>, String> {
        self.drawings[drawing_index].reorder_curves(indices)?;
        Ok(self.drawing_effects())
    }
    pub fn drawing_set_types(
        &mut self,
        drawing_index: usize,
        type_: i32,
        indices: &[i32],
    ) -> Result<Vec<GpEffect>, String> {
        self.drawings[drawing_index].set_types(type_, indices)?;
        Ok(self.drawing_effects())
    }

    fn vertex_group_locked(&self, name: &str) -> Option<bool> {
        self.vertex_groups
            .iter()
            .find(|group| group.name == name)
            .map(|group| group.flag & DG_LOCK_WEIGHT != 0)
    }

    /// Assign a weight to the given points; unknown groups are ignored and
    /// locked groups are an error, as upstream.
    pub fn drawing_vertex_group_assign(
        &mut self,
        drawing_index: usize,
        vgroup_name: &str,
        indices: &[i32],
        weight: f32,
    ) -> Result<Vec<GpEffect>, String> {
        match self.vertex_group_locked(vgroup_name) {
            None => return Ok(Vec::new()),
            Some(true) => return Err("Vertex Group is locked".to_string()),
            Some(false) => {}
        }
        let drawing = &mut self.drawings[drawing_index];
        let def_nr = drawing.ensure_vertex_group(vgroup_name);
        for index in indices {
            if *index >= 0 && (*index as usize) < drawing.deform_verts.len() {
                let weights = &mut drawing.deform_verts[*index as usize];
                if let Some(entry) = weights.iter_mut().find(|(group, _)| *group == def_nr) {
                    entry.1 = weight;
                } else {
                    weights.push((def_nr, weight));
                }
            }
        }
        Ok(vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    pub fn drawing_vertex_group_remove(
        &mut self,
        drawing_index: usize,
        vgroup_name: &str,
        indices: &[i32],
    ) -> Result<Vec<GpEffect>, String> {
        match self.vertex_group_locked(vgroup_name) {
            None => return Ok(Vec::new()),
            Some(true) => return Err("Vertex Group is locked".to_string()),
            Some(false) => {}
        }
        let drawing = &mut self.drawings[drawing_index];
        let Some(def_nr) = drawing
            .vertex_group_names
            .iter()
            .position(|name| name == vgroup_name)
            .map(|index| index as i32)
        else {
            return Ok(Vec::new());
        };
        for index in indices {
            if *index >= 0 && (*index as usize) < drawing.deform_verts.len() {
                drawing.deform_verts[*index as usize].retain(|(group, _)| *group != def_nr);
            }
        }
        Ok(vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    /// Bulk weight assignment with the upstream validation order: matching
    /// lengths, sorted unique indices, existing unlocked group, in-range
    /// indices; then replace/add/subtract clamped to 0..1.
    pub fn drawing_set_vertex_weights(
        &mut self,
        drawing_index: usize,
        vertex_group_name: &str,
        indices: &[i32],
        weights: &[f32],
        assign_mode: i32,
    ) -> Result<Vec<GpEffect>, String> {
        if indices.len() != weights.len() {
            return Err("Indices and weights must have the same lengths".to_string());
        }
        if !indices.windows(2).all(|pair| pair[0] <= pair[1]) {
            return Err("Indices must be sorted in ascending order".to_string());
        }
        if indices.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err("Indices cannot have duplicates".to_string());
        }
        match self.vertex_group_locked(vertex_group_name) {
            None => {
                return Err(format!("Vertex Group \"{vertex_group_name}\" does not exist"));
            }
            Some(true) => {
                return Err(format!("Vertex Group \"{vertex_group_name}\" is locked"));
            }
            Some(false) => {}
        }
        let drawing = &mut self.drawings[drawing_index];
        let def_nr = drawing.ensure_vertex_group(vertex_group_name);
        if indices
            .iter()
            .any(|index| *index < 0 || *index as usize >= drawing.deform_verts.len())
        {
            return Err("Indices must be in range".to_string());
        }
        for (index, weight) in indices.iter().zip(weights.iter()) {
            let entries = &mut drawing.deform_verts[*index as usize];
            if let Some(entry) = entries.iter_mut().find(|(group, _)| *group == def_nr) {
                match assign_mode {
                    WEIGHT_REPLACE => entry.1 = *weight,
                    WEIGHT_ADD => entry.1 += *weight,
                    WEIGHT_SUBTRACT => entry.1 -= *weight,
                    _ => {}
                }
                entry.1 = entry.1.clamp(0.0, 1.0);
            } else if assign_mode == WEIGHT_REPLACE || assign_mode == WEIGHT_ADD {
                entries.push((def_nr, weight.clamp(0.0, 1.0)));
            }
            // Subtracting from a point outside the group does nothing.
        }
        Ok(vec![
            GpEffect::Notifier("NC_GEOM|ND_VERTEX_GROUP"),
            GpEffect::TagGeometry,
        ])
    }

    // -- Frame operations ---------------------------------------------------

    pub fn frames_frame_new(
        &mut self,
        layer_path: &[usize],
        frame_number: i32,
    ) -> Result<Vec<GpEffect>, String> {
        let drawing_index = self.drawings.len();
        let layer = self.layer_at_mut(layer_path).ok_or("Layer doesn't exist")?;
        if layer.frames.contains_key(&frame_number) {
            return Err(format!("Frame already exists on frame number {frame_number}"));
        }
        layer.frames.insert(
            frame_number,
            Frame { drawing_index, keyframe_type: BEZT_KEYTYPE_KEYFRAME, is_end: false },
        );
        self.drawings.push(Drawing::default());
        Ok(vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    pub fn frames_frame_remove(
        &mut self,
        layer_path: &[usize],
        frame_number: i32,
    ) -> Result<Vec<GpEffect>, String> {
        let layer = self.layer_at_mut(layer_path).ok_or("Layer doesn't exist")?;
        if layer.frames.remove(&frame_number).is_none() {
            return Err(format!("Frame does not exist on frame number {frame_number}"));
        }
        Ok(vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    pub fn frames_frame_copy(
        &mut self,
        layer_path: &[usize],
        from_frame_number: i32,
        to_frame_number: i32,
        instance_drawing: bool,
    ) -> Result<Vec<GpEffect>, String> {
        let source_frame = {
            let layer = self.layer_at_mut(layer_path).ok_or("Layer doesn't exist")?;
            let Some(source) = layer.frames.get(&from_frame_number).cloned() else {
                return Err(format!("Frame does not exist on frame number {from_frame_number}"));
            };
            if layer.frames.contains_key(&to_frame_number) {
                return Err(format!("Frame already exists on frame number {to_frame_number}"));
            }
            source
        };
        let copied_drawing = if instance_drawing {
            None
        } else {
            Some(self.drawings[source_frame.drawing_index].clone())
        };
        let drawing_index = match copied_drawing {
            Some(drawing) => {
                self.drawings.push(drawing);
                self.drawings.len() - 1
            }
            None => source_frame.drawing_index,
        };
        let layer = self.layer_at_mut(layer_path).ok_or("Layer doesn't exist")?;
        layer.frames.insert(to_frame_number, Frame { drawing_index, ..source_frame });
        Ok(vec![GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    /// Move is copy-with-instancing followed by removal of the source.
    pub fn frames_frame_move(
        &mut self,
        layer_path: &[usize],
        from_frame_number: i32,
        to_frame_number: i32,
    ) -> Result<Vec<GpEffect>, String> {
        self.frames_frame_copy(layer_path, from_frame_number, to_frame_number, true)?;
        let layer = self.layer_at_mut(layer_path).ok_or("Layer doesn't exist")?;
        layer.frames.remove(&from_frame_number);
        Ok(vec![GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    // -- Layer / group tree operations --------------------------------------

    /// Add a layer to the root or to the group at `group_path`.
    pub fn layer_new(
        &mut self,
        name: &str,
        set_active: bool,
        group_path: Option<&[usize]>,
    ) -> Vec<usize> {
        let unique = self.unique_node_name(name);
        let parent_path: Vec<usize> = group_path.map_or_else(Vec::new, <[usize]>::to_vec);
        let children = Self::children_of_mut(&mut self.root, &parent_path)
            .expect("group path must address a group");
        children.push(Node::Layer(Layer { name: unique.clone(), ..Layer::default() }));
        let mut path = parent_path;
        path.push(children.len() - 1);
        if set_active {
            self.active_layer_name = Some(unique);
        }
        path
    }

    pub fn layer_remove(&mut self, layer_path: &[usize]) -> Result<Vec<GpEffect>, String> {
        self.remove_node(layer_path)?;
        Ok(vec![
            GpEffect::TagGeometry,
            GpEffect::Notifier("NC_GPENCIL|ND_DATA|NA_SELECTED"),
        ])
    }

    fn remove_node(&mut self, path: &[usize]) -> Result<Node, String> {
        let (last, parents) = path.split_last().ok_or("Node doesn't exist")?;
        let children = Self::children_of_mut(&mut self.root, parents).ok_or("Node doesn't exist")?;
        if *last >= children.len() {
            return Err("Node doesn't exist".to_string());
        }
        Ok(children.remove(*last))
    }

    /// Direction -1 moves down (towards the start), +1 moves up; 0 is a no-op.
    pub fn node_move(&mut self, path: &[usize], direction: i32) -> Result<Vec<GpEffect>, String> {
        if direction == 0 {
            return Ok(Vec::new());
        }
        let (last, parents) = path.split_last().ok_or("Node doesn't exist")?;
        let children = Self::children_of_mut(&mut self.root, parents).ok_or("Node doesn't exist")?;
        if *last >= children.len() {
            return Err("Node doesn't exist".to_string());
        }
        match direction {
            -1 if *last > 0 => children.swap(*last, *last - 1),
            1 if *last + 1 < children.len() => children.swap(*last, *last + 1),
            _ => {}
        }
        Ok(vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    pub fn node_move_top(&mut self, path: &[usize]) -> Result<Vec<GpEffect>, String> {
        let (last, parents) = path.split_last().ok_or("Node doesn't exist")?;
        let children = Self::children_of_mut(&mut self.root, parents).ok_or("Node doesn't exist")?;
        if *last >= children.len() {
            return Err("Node doesn't exist".to_string());
        }
        let node = children.remove(*last);
        children.push(node);
        Ok(vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    pub fn node_move_bottom(&mut self, path: &[usize]) -> Result<Vec<GpEffect>, String> {
        let (last, parents) = path.split_last().ok_or("Node doesn't exist")?;
        let children = Self::children_of_mut(&mut self.root, parents).ok_or("Node doesn't exist")?;
        if *last >= children.len() {
            return Err("Node doesn't exist".to_string());
        }
        let node = children.remove(*last);
        children.insert(0, node);
        Ok(vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    /// Move a node into another group (root when `group_path` is `None`).
    pub fn node_move_to_layer_group(
        &mut self,
        path: &[usize],
        group_path: Option<&[usize]>,
    ) -> Result<Vec<GpEffect>, String> {
        // Resolve the destination by name first: removing the node can
        // shift the indices of the path that addressed the group.
        let group_name = group_path.and_then(|path| self.node_at(path)).map(|node| node.name().to_string());
        let node = self.remove_node(path)?;
        let parent_path: Vec<usize> = match &group_name {
            Some(name) => self.find_group_path(name).unwrap_or_default(),
            None => Vec::new(),
        };
        match Self::children_of_mut(&mut self.root, &parent_path) {
            Some(children) => children.push(node),
            None => {
                // Restore at the root rather than losing the node.
                self.root.children.push(node);
                return Err("Layer group doesn't exist".to_string());
            }
        }
        Ok(vec![GpEffect::TagGeometry, GpEffect::Notifier("NC_GPENCIL|NA_EDITED")])
    }

    pub fn layer_group_new(
        &mut self,
        name: &str,
        parent_group_path: Option<&[usize]>,
    ) -> Vec<usize> {
        let unique = self.unique_node_name(name);
        let parent_path: Vec<usize> = parent_group_path.map_or_else(Vec::new, <[usize]>::to_vec);
        let children = Self::children_of_mut(&mut self.root, &parent_path)
            .expect("parent path must address a group");
        children.push(Node::Group(LayerGroup { name: unique, expanded: true, ..LayerGroup::default() }));
        let mut path = parent_path;
        path.push(children.len() - 1);
        path
    }

    /// Remove a group; with `keep_children` its children move to its parent.
    pub fn layer_group_remove(
        &mut self,
        group_path: &[usize],
        keep_children: bool,
    ) -> Result<Vec<GpEffect>, String> {
        let (last, parents) = group_path.split_last().ok_or("Layer group doesn't exist")?;
        let children = Self::children_of_mut(&mut self.root, parents)
            .ok_or("Layer group doesn't exist")?;
        if *last >= children.len() {
            return Err("Layer group doesn't exist".to_string());
        }
        let node = children.remove(*last);
        if keep_children {
            if let Node::Group(group) = node {
                let children = Self::children_of_mut(&mut self.root, parents)
                    .ok_or("Layer group doesn't exist")?;
                for (offset, child) in group.children.into_iter().enumerate() {
                    children.insert(*last + offset, child);
                }
            }
        }
        Ok(vec![
            GpEffect::TagGeometry,
            GpEffect::Notifier("NC_GPENCIL|ND_DATA|NA_SELECTED"),
        ])
    }

    // -- Layer masks ----------------------------------------------------------

    /// Add a mask referencing `mask_layer_name`; duplicates warn and return
    /// the existing mask index.
    pub fn layer_mask_add(
        &mut self,
        layer_path: &[usize],
        mask_layer_name: Option<&str>,
    ) -> Result<(usize, Vec<GpEffect>), String> {
        if self.node_at(layer_path).is_none() {
            return Err("Layer doesn't exist".to_string());
        }
        let Some(mask_layer_name) = mask_layer_name else {
            return Err("Mask layer doesn't exist".to_string());
        };
        let layer = self.layer_at_mut(layer_path).ok_or("Layer doesn't exist")?;
        if let Some(index) = layer
            .masks
            .iter()
            .position(|mask| mask.layer_name.as_deref() == Some(mask_layer_name))
        {
            return Ok((
                index,
                vec![GpEffect::Warning(format!("Layer '{mask_layer_name}' is already masked"))],
            ));
        }
        layer.masks.push(LayerMask { layer_name: Some(mask_layer_name.to_string()), invert: false });
        Ok((
            layer.masks.len() - 1,
            vec![GpEffect::Notifier("NC_GPENCIL|ND_DATA|NA_SELECTED")],
        ))
    }

    pub fn layer_mask_remove(
        &mut self,
        layer_path: &[usize],
        mask_index: usize,
    ) -> Result<Vec<GpEffect>, String> {
        let layer = self.layer_at_mut(layer_path).ok_or("Layer doesn't exist")?;
        if mask_index >= layer.masks.len() {
            return Err("Mask not found in layer".to_string());
        }
        layer.masks.remove(mask_index);
        Ok(vec![GpEffect::Notifier("NC_GPENCIL|ND_DATA|NA_SELECTED")])
    }
}

/// `unit_test_compare`: structural comparison of two Grease Pencil data
/// blocks. Full geometry comparison (positions, attributes) needs the
/// geometry runtime and is named in STATUS.
pub fn unit_test_compare(a: &GreasePencil, b: &GreasePencil, _threshold: f32) -> String {
    fn layer_names(children: &[Node], names: &mut Vec<String>) {
        for node in children {
            match node {
                Node::Layer(layer) => names.push(layer.name.clone()),
                Node::Group(group) => layer_names(&group.children, names),
            }
        }
    }
    let (mut names_a, mut names_b) = (Vec::new(), Vec::new());
    layer_names(&a.root.children, &mut names_a);
    layer_names(&b.root.children, &mut names_b);
    if names_a != names_b {
        return format!("Layer names differ: {names_a:?} vs {names_b:?}");
    }
    if a.drawings.len() != b.drawings.len() {
        return format!("Drawing counts differ: {} vs {}", a.drawings.len(), b.drawings.len());
    }
    for (index, (drawing_a, drawing_b)) in a.drawings.iter().zip(b.drawings.iter()).enumerate() {
        if drawing_a.curve_sizes != drawing_b.curve_sizes {
            return format!("Drawing {index} curve sizes differ");
        }
        if drawing_a.curve_types != drawing_b.curve_types {
            return format!("Drawing {index} curve types differ");
        }
    }
    "Same".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_tables_are_populated() {
        assert!(function_def("GreasePencilDrawing", "add_strokes").is_some());
        assert!(function_def("GreasePencilv3Layers", "new").is_some());
        let func = function_def("GreasePencilDrawing", "set_vertex_weights").unwrap();
        assert!(func.params.iter().any(|param| param.identifier == "assign_mode"));
    }

    #[test]
    fn drawing_curve_operations() {
        let mut drawing = Drawing::default();
        drawing.add_curves(&[3, 2]).unwrap();
        assert_eq!(drawing.curve_types, vec![CURVE_TYPE_POLY, CURVE_TYPE_POLY]);
        assert_eq!(drawing.points_num(), 5);
        drawing.resize_curves(&[4], &[0]).unwrap();
        assert_eq!(drawing.curve_sizes, vec![4, 2]);
        drawing.reorder_curves(&[1, 0]).unwrap();
        assert_eq!(drawing.curve_sizes, vec![2, 4]);
        drawing.set_types(7, &[1]).unwrap();
        assert_eq!(drawing.curve_types[1], 7);
        drawing.remove_curves(&[0]).unwrap();
        assert_eq!(drawing.curve_sizes, vec![4]);
        drawing.remove_curves(&[]).unwrap();
        assert!(drawing.curve_sizes.is_empty());
        assert!(drawing.add_curves(&[0]).is_err());
    }

    #[test]
    fn vertex_weights_validation_and_modes() {
        let mut gp = GreasePencil { user_count: 1, ..GreasePencil::default() };
        gp.vertex_groups.push(VertexGroup { name: "Group".to_string(), flag: 0 });
        gp.drawings.push(Drawing::default());
        gp.drawing_add_curves(0, &[3]).unwrap();
        assert!(gp.drawing_set_vertex_weights(0, "Group", &[1, 0], &[0.5, 0.5], WEIGHT_REPLACE).is_err());
        assert!(gp.drawing_set_vertex_weights(0, "Missing", &[0], &[0.5], WEIGHT_REPLACE).is_err());
        gp.drawing_set_vertex_weights(0, "Group", &[0, 2], &[0.5, 2.0], WEIGHT_REPLACE).unwrap();
        assert_eq!(gp.drawings[0].deform_verts[2][0].1, 1.0);
        gp.drawing_set_vertex_weights(0, "Group", &[0], &[0.25], WEIGHT_SUBTRACT).unwrap();
        assert_eq!(gp.drawings[0].deform_verts[0][0].1, 0.25);
        gp.vertex_groups[0].flag = DG_LOCK_WEIGHT;
        assert!(gp.drawing_vertex_group_assign(0, "Group", &[0], 1.0).is_err());
    }

    #[test]
    fn frames_and_layers() {
        let mut gp = GreasePencil { user_count: 1, ..GreasePencil::default() };
        let layer = gp.layer_new("Lines", true, None);
        assert_eq!(gp.active_layer_name.as_deref(), Some("Lines"));
        gp.frames_frame_new(&layer, 1).unwrap();
        assert!(gp.frames_frame_new(&layer, 1).is_err());
        gp.frames_frame_copy(&layer, 1, 10, false).unwrap();
        gp.frames_frame_move(&layer, 10, 20).unwrap();
        let layer_ref = match gp.node_at(&layer).unwrap() {
            Node::Layer(layer) => layer,
            Node::Group(_) => panic!("layer expected"),
        };
        assert_eq!(layer_ref.frame_at(15).unwrap().0, 1);
        assert_eq!(layer_ref.frame_at(25).unwrap().0, 20);
        gp.frames_frame_remove(&layer, 20).unwrap();
        assert!(gp.frames_frame_remove(&layer, 20).is_err());
    }

    #[test]
    fn tree_moves_and_masks() {
        let mut gp = GreasePencil { user_count: 1, ..GreasePencil::default() };
        let first = gp.layer_new("A", false, None);
        gp.layer_new("B", false, None);
        let group = gp.layer_group_new("Group", None);
        gp.node_move_to_layer_group(&first, Some(&group)).unwrap();
        // After removing A, B is at 0 and Group at 1; A is inside Group.
        assert_eq!(gp.node_at(&[1, 0]).unwrap().name(), "A");
        let (mask_index, _) = gp.layer_mask_add(&[0], Some("A")).unwrap();
        let (again, effects) = gp.layer_mask_add(&[0], Some("A")).unwrap();
        assert_eq!(mask_index, again);
        assert!(matches!(effects[0], GpEffect::Warning(_)));
        gp.layer_mask_remove(&[0], mask_index).unwrap();
        gp.layer_group_remove(&[1], true).unwrap();
        assert!(gp.find_layer_path("A").is_some());
    }

    #[test]
    fn unit_test_compare_same() {
        let gp = GreasePencil::default();
        assert_eq!(unit_test_compare(&gp, &gp.clone(), 0.001), "Same");
    }
}
