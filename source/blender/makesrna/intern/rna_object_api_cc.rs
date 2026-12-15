//! Object RNA API functions: definitions (33 functions with parameters,
//! ranges, defaults and enum tables) plus the runtime callbacks —
//! view-layer select/hide/visibility/local-view, matrix space conversion
//! with validation, shape-key list operations, crazy-space displacement,
//! and ray-cast / closest-point over a triangle mesh.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_object_api.cc";
pub const ORIGINAL_LINES: usize = 1381;
pub const STATUS: &str = "written-partial: depsgraph evaluation, evaluated mesh/curve creation, camera parameter computation, edit-mode loading and notifier/tagging side effects need the kernel; checks, flag logic and geometry math are ported";

/// One entry of an RNA enum item table. `value` is resolved from the
/// DNA/RNA headers; `value_symbol` keeps the original constant name so the
/// mapping stays auditable. Separator/heading rows use value -1/-2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i64,
    pub value_symbol: &'static str,
    pub identifier: &'static str,
    pub icon_symbol: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// A named enum item table defined in this file.
#[derive(Clone, Copy, Debug)]
pub struct EnumTable {
    pub name: &'static str,
    pub defined_in: &'static str,
    pub items: &'static [EnumItem],
}

impl EnumTable {
    pub fn find_by_identifier(&self, identifier: &str) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.identifier == identifier)
    }
    pub fn find_by_value(&self, value: i64) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.value == value && !item.identifier.is_empty())
    }
    /// Real (non-separator, non-heading) items only.
    pub fn real_items(&self) -> impl Iterator<Item = &'static EnumItem> {
        self.items.iter().filter(|item| !item.identifier.is_empty())
    }
}

/// Look up an enum table defined in this file by its C++ variable name.
pub fn enum_table(name: &str) -> Option<&'static EnumTable> {
    ENUM_TABLES.iter().find(|table| table.name == name)
}

/// Filter enum items the way the runtime item callbacks do: keep the items
/// whose value passes `supported`, preserving table order.
pub fn filter_enum_items(
    items: &[EnumItem],
    supported: impl Fn(&EnumItem) -> bool,
) -> Vec<EnumItem> {
    items.iter().copied().filter(|item| supported(item)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    FloatArray,
    IntArray,
    BoolArray,
    String,
    Enum,
    EnumFlag,
    Pointer,
    Collection,
}

/// Metadata for one RNA property (or one function parameter): identifier,
/// kind, SDNA backing field, label/description, enum table, hard/soft
/// ranges, default, update callback, accessor callbacks, and the full
/// builder chain as (method, arguments) pairs so no flag is lost.
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub kind: PropKind,
    /// Extra `add_*` arguments (array dimensions, subtype, ...), verbatim.
    pub extra_args: &'static str,
    pub sdna: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub struct_type: Option<&'static str>,
    pub enum_items: Option<&'static str>,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub default_value: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub chain: &'static [(&'static str, &'static str)],
}

impl PropertyDef {
    pub fn has_chain_method(&self, method: &str) -> bool {
        self.chain.iter().any(|(name, _)| *name == method)
    }
    pub fn chain_arg(&self, method: &str) -> Option<&'static str> {
        self.chain.iter().find(|(name, _)| *name == method).map(|(_, arg)| *arg)
    }
    pub fn is_required(&self) -> bool {
        self.has_chain_method("required")
    }
    pub fn is_output(&self) -> bool {
        self.has_chain_method("function_output") || self.has_chain_method("output")
    }
    pub fn is_return(&self) -> bool {
        self.has_chain_method("function_return")
    }
    /// Clamp a numeric value to the hard range, as RNA does on assignment.
    pub fn clamp_f64(&self, value: f64) -> f64 {
        match self.range {
            Some((lo, hi)) => value.clamp(lo.min(hi), lo.max(hi)),
            None => value,
        }
    }
    pub fn clamp_i64(&self, value: i64) -> i64 {
        self.clamp_f64(value as f64) as i64
    }
}

/// One RNA function: identifier, C callback name, description, builder
/// chain (use_context/use_reports/...) and its parameters.
#[derive(Clone, Copy, Debug)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub chain: &'static [(&'static str, &'static str)],
    pub params: &'static [PropertyDef],
}

impl FunctionDef {
    pub fn param(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.params.iter().find(|param| param.identifier == identifier)
    }
    pub fn required_params(&self) -> impl Iterator<Item = &'static PropertyDef> {
        self.params.iter().filter(|param| param.is_required())
    }
}

/// One struct definition group: either a named struct created with
/// `add_struct`, or the properties a `def_*` function adds to the struct
/// passed in (then `name` is empty and `defined_by` names the function).
#[derive(Clone, Copy, Debug)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub defined_by: &'static str,
    pub sdna_from: Option<(&'static str, &'static str)>,
    pub sdna: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub chain: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub functions: &'static [FunctionDef],
    /// Helper definition calls made while building this struct, as
    /// (function, arguments) — e.g. item-array common functions.
    pub helper_calls: &'static [(&'static str, &'static str)],
}

impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.properties.iter().find(|prop| prop.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&'static FunctionDef> {
        self.functions.iter().find(|func| func.identifier == identifier)
    }
}

/// A `define(base, struct, def_fn)` node registration.
#[derive(Clone, Copy, Debug)]
pub struct Registration {
    pub base: &'static str,
    pub struct_name: &'static str,
    pub define_fn: Option<&'static str>,
}

pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|def| def.name == name && !name.is_empty())
}

pub fn def_group(define_fn: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|def| def.defined_by == define_fn && def.name.is_empty())
}

pub fn registration(struct_name: &str) -> Option<&'static Registration> {
    REGISTRATIONS.iter().find(|reg| reg.struct_name == struct_name)
}

/// Properties a registration contributes: the named struct's own properties
/// plus those added by its `def_*` function, in definition order.
pub fn registration_properties(struct_name: &str) -> Vec<&'static PropertyDef> {
    let mut out = Vec::new();
    if let Some(def) = struct_def(struct_name) {
        out.extend(def.properties.iter());
    }
    if let Some(reg) = registration(struct_name) {
        if let Some(fn_name) = reg.define_fn {
            if let Some(group) = def_group(fn_name) {
                out.extend(group.properties.iter());
            }
        }
    }
    out
}

pub const ENUM_TABLES: &[EnumTable] = &[
    EnumTable { name: "space_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "CONSTRAINT_SPACE_WORLD", identifier: "WORLD", icon_symbol: "0", name: "World Space", description: "The most global space in Blender" },
        EnumItem { value: 2, value_symbol: "CONSTRAINT_SPACE_POSE", identifier: "POSE", icon_symbol: "0", name: "Pose Space", description: "The pose space of a bone (its armature's object space)" },
        EnumItem { value: 3, value_symbol: "CONSTRAINT_SPACE_PARLOCAL", identifier: "LOCAL_WITH_PARENT", icon_symbol: "0", name: "Local With Parent", description: "The rest pose local space of a bone (this matrix includes parent transforms)" },
        EnumItem { value: 1, value_symbol: "CONSTRAINT_SPACE_LOCAL", identifier: "LOCAL", icon_symbol: "0", name: "Local Space", description: "The local space of an object/bone" },
    ] },
    EnumTable { name: "mesh_type_items", defined_in: "RNA_api_object", items: &[
        EnumItem { value: 1, value_symbol: "eModifierMode_Realtime", identifier: "PREVIEW", icon_symbol: "0", name: "Preview", description: "Apply modifier preview settings" },
        EnumItem { value: 2, value_symbol: "eModifierMode_Render", identifier: "RENDER", icon_symbol: "0", name: "Render", description: "Apply modifier render settings" },
    ] },
    EnumTable { name: "mesh_dm_info_items", defined_in: "RNA_api_object", items: &[
        EnumItem { value: 0, value_symbol: "0", identifier: "SOURCE", icon_symbol: "0", name: "Source", description: "Source mesh" },
        EnumItem { value: 1, value_symbol: "1", identifier: "DEFORM", icon_symbol: "0", name: "Deform", description: "Objects deform mesh" },
        EnumItem { value: 2, value_symbol: "2", identifier: "FINAL", icon_symbol: "0", name: "Final", description: "Objects final mesh" },
    ] },
];
pub const STRUCT_DEFS: &[StructDef] = &[
    StructDef {
        name: "", base: None, defined_by: "RNA_api_object",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "select_get", callback: "rna_Object_select_get", description: "Test if the object is selected. The selection state is per view layer.", chain: &[("description", "\"Test if the object is selected. The selection state is per view layer.\""), ("use_context", "")], params: &[
                PropertyDef { identifier: "view_layer", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Use this instead of the active view layer", struct_type: Some("ViewLayer"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ViewLayer\""), ("label", "\"\""), ("description", "\"Use this instead of the active view layer\""), ("rna_pointer", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Object selected", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Object selected\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "select_set", callback: "rna_Object_select_set", description: "Select or deselect the object. The selection state is per view layer.", chain: &[("description", "\"Select or deselect the object. The selection state is per view layer.\""), ("use_context", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "state", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Selection state to define", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Selection state to define\""), ("required", "")] },
                PropertyDef { identifier: "view_layer", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Use this instead of the active view layer", struct_type: Some("ViewLayer"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ViewLayer\""), ("label", "\"\""), ("description", "\"Use this instead of the active view layer\""), ("rna_pointer", "")] },
            ] },
            FunctionDef { identifier: "hide_get", callback: "rna_Object_hide_get", description: "Test if the object is hidden for viewport editing. This hiding state is per view layer.", chain: &[("description", "\"Test if the object is hidden for viewport editing. This hiding state is per view \" \"layer.\""), ("use_context", "")], params: &[
                PropertyDef { identifier: "view_layer", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Use this instead of the active view layer", struct_type: Some("ViewLayer"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ViewLayer\""), ("label", "\"\""), ("description", "\"Use this instead of the active view layer\""), ("rna_pointer", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Object hidden", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Object hidden\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "hide_set", callback: "rna_Object_hide_set", description: "Hide the object for viewport editing. This hiding state is per view layer.", chain: &[("description", "\"Hide the object for viewport editing. This hiding state is per view layer.\""), ("use_context", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "state", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Hide state to define", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Hide state to define\""), ("required", "")] },
                PropertyDef { identifier: "view_layer", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Use this instead of the active view layer", struct_type: Some("ViewLayer"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ViewLayer\""), ("label", "\"\""), ("description", "\"Use this instead of the active view layer\""), ("rna_pointer", "")] },
            ] },
            FunctionDef { identifier: "visible_get", callback: "rna_Object_visible_get", description: "Test if the object is visible in the 3D viewport, taking into account all visibility settings", chain: &[("description", "\"Test if the object is visible in the 3D viewport, taking into \" \"account all visibility settings\""), ("use_context", "")], params: &[
                PropertyDef { identifier: "view_layer", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Use this instead of the active view layer", struct_type: Some("ViewLayer"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ViewLayer\""), ("label", "\"\""), ("description", "\"Use this instead of the active view layer\""), ("rna_pointer", "")] },
                PropertyDef { identifier: "viewport", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Use this instead of the active 3D viewport", struct_type: Some("SpaceView3D"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"SpaceView3D\""), ("label", "\"\""), ("description", "\"Use this instead of the active 3D viewport\"")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Object visible", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Object visible\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "holdout_get", callback: "rna_Object_holdout_get", description: "Test if object is masked in the view layer", chain: &[("description", "\"Test if object is masked in the view layer\""), ("use_context", "")], params: &[
                PropertyDef { identifier: "view_layer", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Use this instead of the active view layer", struct_type: Some("ViewLayer"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ViewLayer\""), ("label", "\"\""), ("description", "\"Use this instead of the active view layer\""), ("rna_pointer", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Object holdout", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Object holdout\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "indirect_only_get", callback: "rna_Object_indirect_only_get", description: "Test if object is set to contribute only indirectly (through shadows and reflections) in the view layer", chain: &[("description", "\"Test if object is set to contribute only indirectly (through \" \"shadows and reflections) in the view layer\""), ("use_context", "")], params: &[
                PropertyDef { identifier: "view_layer", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Use this instead of the active view layer", struct_type: Some("ViewLayer"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ViewLayer\""), ("label", "\"\""), ("description", "\"Use this instead of the active view layer\""), ("rna_pointer", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Object indirect only", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Object indirect only\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "local_view_get", callback: "rna_Object_local_view_get", description: "Get the local view state for this object", chain: &[("description", "\"Get the local view state for this object\""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "viewport", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Viewport in local view", struct_type: Some("SpaceView3D"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"SpaceView3D\""), ("label", "\"\""), ("description", "\"Viewport in local view\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Object local view state", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Object local view state\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "local_view_set", callback: "rna_Object_local_view_set", description: "Set the local view state for this object", chain: &[("description", "\"Set the local view state for this object\""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "viewport", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Viewport in local view", struct_type: Some("SpaceView3D"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"SpaceView3D\""), ("label", "\"\""), ("description", "\"Viewport in local view\""), ("never_null", ""), ("required", ""), ("rna_pointer", "")] },
                PropertyDef { identifier: "state", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Local view state to define", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Local view state to define\""), ("required", "")] },
            ] },
            FunctionDef { identifier: "visible_in_viewport_get", callback: "rna_Object_visible_in_viewport_get", description: "Check for local view and local collections for this viewport and object", chain: &[("description", "\"Check for local view and local collections for this viewport and object\"")], params: &[
                PropertyDef { identifier: "viewport", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Viewport in local collections", struct_type: Some("SpaceView3D"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"SpaceView3D\""), ("label", "\"\""), ("description", "\"Viewport in local collections\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Object viewport visibility", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Object viewport visibility\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "convert_space", callback: "rna_Object_mat_convert_space", description: "Convert (transform) the given matrix from one space to another", chain: &[("description", "\"Convert (transform) the given matrix from one space to another\""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "pose_bone", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Bone to use to define spaces (may be None, in which case only the two 'WORLD' and 'LOCAL' spaces are usable)", struct_type: Some("PoseBone"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"PoseBone\""), ("label", "\"\""), ("description", "\"Bone to use to define spaces (may be None, in which case only the two 'WORLD' and \" \"'LOCAL' spaces are usable)\"")] },
                PropertyDef { identifier: "matrix", kind: PropKind::FloatArray, extra_args: "{4, 4}; PROP_MATRIX", sdna: None, label: "", description: "The matrix to transform", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"The matrix to transform\"")] },
                PropertyDef { identifier: "matrix_return", kind: PropKind::FloatArray, extra_args: "{4, 4}; PROP_MATRIX", sdna: None, label: "", description: "The transformed matrix", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"The transformed matrix\""), ("function_output", "")] },
                PropertyDef { identifier: "from_space", kind: PropKind::Enum, extra_args: "", sdna: None, label: "", description: "The space in which 'matrix' is currently", struct_type: None, enum_items: Some("space_items"), range: None, soft_range: None, default_value: "CONSTRAINT_SPACE_WORLD", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"The space in which 'matrix' is currently\""), ("items", "space_items"), ("default_value", "CONSTRAINT_SPACE_WORLD")] },
                PropertyDef { identifier: "to_space", kind: PropKind::Enum, extra_args: "", sdna: None, label: "", description: "The space to which you want to transform 'matrix'", struct_type: None, enum_items: Some("space_items"), range: None, soft_range: None, default_value: "CONSTRAINT_SPACE_WORLD", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"The space to which you want to transform 'matrix'\""), ("items", "space_items"), ("default_value", "CONSTRAINT_SPACE_WORLD")] },
            ] },
            FunctionDef { identifier: "calc_matrix_camera", callback: "rna_Object_calc_matrix_camera", description: "Generate the camera projection matrix of this object (mostly useful for Camera and Light types)", chain: &[("description", "\"Generate the camera projection matrix of this object \" \"(mostly useful for Camera and Light types)\"")], params: &[
                PropertyDef { identifier: "depsgraph", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Depsgraph to get evaluated data from", struct_type: Some("Depsgraph"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Depsgraph\""), ("label", "\"\""), ("description", "\"Depsgraph to get evaluated data from\""), ("required", "")] },
                PropertyDef { identifier: "result", kind: PropKind::FloatArray, extra_args: "{4, 4}; PROP_MATRIX", sdna: None, label: "", description: "The camera projection matrix", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"The camera projection matrix\""), ("function_output", "")] },
                PropertyDef { identifier: "x", kind: PropKind::Int, extra_args: "", sdna: None, label: "", description: "Width of the render area", struct_type: None, enum_items: None, range: Some((0.0, 2147483647.0)), soft_range: Some((0.0, 10000.0)), default_value: "1", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Width of the render area\""), ("default_value", "1"), ("range", "0, INT_MAX"), ("soft_range", "0, 10000")] },
                PropertyDef { identifier: "y", kind: PropKind::Int, extra_args: "", sdna: None, label: "", description: "Height of the render area", struct_type: None, enum_items: None, range: Some((0.0, 2147483647.0)), soft_range: Some((0.0, 10000.0)), default_value: "1", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Height of the render area\""), ("default_value", "1"), ("range", "0, INT_MAX"), ("soft_range", "0, 10000")] },
                PropertyDef { identifier: "scale_x", kind: PropKind::Float, extra_args: "", sdna: None, label: "", description: "Width scaling factor", struct_type: None, enum_items: None, range: Some((1e-06, 3.4028235e+38)), soft_range: Some((0.01, 100.0)), default_value: "1.0f", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Width scaling factor\""), ("default_value", "1.0f"), ("range", "1.0e-6f, FLT_MAX"), ("soft_range", "1.0e-2f, 100.0f"), ("step", "1")] },
                PropertyDef { identifier: "scale_y", kind: PropKind::Float, extra_args: "", sdna: None, label: "", description: "Height scaling factor", struct_type: None, enum_items: None, range: Some((1e-06, 3.4028235e+38)), soft_range: Some((0.01, 100.0)), default_value: "1.0f", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Height scaling factor\""), ("default_value", "1.0f"), ("range", "1.0e-6f, FLT_MAX"), ("soft_range", "1.0e-2f, 100.0f"), ("step", "1")] },
            ] },
            FunctionDef { identifier: "camera_fit_coords", callback: "rna_Object_camera_fit_coords", description: "Compute the coordinate (and scale for ortho cameras) given object should be to 'see' all given coordinates", chain: &[("description", "\"Compute the coordinate (and scale for ortho cameras) \" \"given object should be to 'see' all given coordinates\"")], params: &[
                PropertyDef { identifier: "depsgraph", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Depsgraph to get evaluated data from", struct_type: Some("Depsgraph"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Depsgraph\""), ("label", "\"\""), ("description", "\"Depsgraph to get evaluated data from\""), ("required", "")] },
                PropertyDef { identifier: "coordinates", kind: PropKind::FloatArray, extra_args: "1", sdna: None, label: "", description: "Coordinates to fit in", struct_type: None, enum_items: None, range: Some((-3.4028235e+38, 3.4028235e+38)), soft_range: None, default_value: "", update: "", funcs: "", chain: &[("dynamic", ""), ("label", "\"\""), ("description", "\"Coordinates to fit in\""), ("range", "-FLT_MAX, FLT_MAX"), ("step", "1"), ("required", "")] },
                PropertyDef { identifier: "co_return", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "", description: "The location to aim to be able to see all given points", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"The location to aim to be able to see all given points\""), ("output", "")] },
                PropertyDef { identifier: "scale_return", kind: PropKind::Float, extra_args: "", sdna: None, label: "", description: "The ortho scale to aim to be able to see all given points (if relevant)", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"The ortho scale to aim to be able to see all given points (if relevant)\""), ("output", "")] },
            ] },
            FunctionDef { identifier: "crazyspace_eval", callback: "rna_Object_crazyspace_eval", description: "Compute orientation mapping between vertices of an original object and object with shape keys and deforming modifiers applied. The evaluation is to be freed with the crazyspace_eval_clear function", chain: &[("description", "\"Compute orientation mapping between vertices of an original object and object with \" \"shape \" \"keys and deforming modifiers applied. \" \"The evaluation is to be freed with the crazyspace_eval_clear function\""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "depsgraph", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Dependency Graph", description: "Evaluated dependency graph", struct_type: Some("Depsgraph"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Depsgraph\""), ("label", "\"Dependency Graph\""), ("description", "\"Evaluated dependency graph\""), ("required", "")] },
                PropertyDef { identifier: "scene", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Scene", description: "Scene of the object", struct_type: Some("Scene"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Scene\""), ("label", "\"Scene\""), ("description", "\"Scene of the object\""), ("required", "")] },
            ] },
            FunctionDef { identifier: "crazyspace_displacement_to_deformed", callback: "rna_Object_crazyspace_displacement_to_deformed", description: "Convert displacement vector from non-deformed object space to deformed object space", chain: &[("description", "\"Convert displacement vector from non-deformed object space to deformed object space\""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "vertex_index", kind: PropKind::Int, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("required", "")] },
                PropertyDef { identifier: "displacement", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[] },
                PropertyDef { identifier: "displacement_deformed", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("function_output", "")] },
            ] },
            FunctionDef { identifier: "crazyspace_displacement_to_original", callback: "rna_Object_crazyspace_displacement_to_original", description: "Convert displacement vector from deformed object space to non-deformed object space", chain: &[("description", "\"Convert displacement vector from deformed object space to non-deformed object space\""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "vertex_index", kind: PropKind::Int, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("required", "")] },
                PropertyDef { identifier: "displacement", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[] },
                PropertyDef { identifier: "displacement_original", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("function_output", "")] },
            ] },
            FunctionDef { identifier: "crazyspace_eval_clear", callback: "rna_Object_crazyspace_eval_clear", description: "Free evaluated state of crazyspace", chain: &[("description", "\"Free evaluated state of crazyspace\"")], params: &[
            ] },
            FunctionDef { identifier: "to_mesh", callback: "rna_Object_to_mesh", description: "Create a Mesh data-block from the current state of the object. The object owns the data-block. To force free it use to_mesh_clear(). The result is temporary and cannot be used by objects from the main database.", chain: &[("description", "\"Create a Mesh data-block from the current state of the object. The object owns the \" \"data-block. To force free it use to_mesh_clear(). \" \"The result is temporary and cannot be used by objects from the main database.\""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "preserve_all_data_layers", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Preserve all data layers in the mesh, like UV maps and vertex groups. By default Blender only computes the subset of data layers needed for viewport display and rendering, for better performance.", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Preserve all data layers in the mesh, like UV maps and vertex groups. \" \"By default Blender only computes the subset of data layers needed for viewport \" \"display and rendering, for better performance.\"")] },
                PropertyDef { identifier: "depsgraph", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Dependency Graph", description: "Evaluated dependency graph which is required when preserve_all_data_layers is true", struct_type: Some("Depsgraph"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Depsgraph\""), ("label", "\"Dependency Graph\""), ("description", "\"Evaluated dependency graph which is required when preserve_all_data_layers is true\"")] },
                PropertyDef { identifier: "mesh", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Mesh created from object", struct_type: Some("Mesh"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Mesh\""), ("label", "\"\""), ("description", "\"Mesh created from object\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "to_mesh_clear", callback: "rna_Object_to_mesh_clear", description: "Clears mesh data-block created by to_mesh()", chain: &[("description", "\"Clears mesh data-block created by to_mesh()\"")], params: &[
            ] },
            FunctionDef { identifier: "to_curve", callback: "rna_Object_to_curve", description: "Create a Curve data-block from the current state of the object. This only works for curve and text objects. The object owns the data-block. To force free it, use to_curve_clear(). The result is temporary and cannot be used by objects from the main database.", chain: &[("description", "\"Create a Curve data-block from the current state of the object. This only works for \" \"curve \" \"and text objects. The object owns the data-block. To force free it, use \" \"to_curve_clear(). \" \"The result is temporary and cannot be used by objects from the main database.\""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "depsgraph", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Dependency Graph", description: "Evaluated dependency graph", struct_type: Some("Depsgraph"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Depsgraph\""), ("label", "\"Dependency Graph\""), ("description", "\"Evaluated dependency graph\""), ("required", "")] },
                PropertyDef { identifier: "apply_modifiers", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Apply the deform modifiers on the control points of the curve. This is only supported for curve objects.", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Apply the deform modifiers on the control points of the curve. This is only \" \"supported for curve objects.\"")] },
                PropertyDef { identifier: "curve", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Curve created from object", struct_type: Some("Curve"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Curve\""), ("label", "\"\""), ("description", "\"Curve created from object\""), ("never_null", ""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "to_curve_clear", callback: "rna_Object_to_curve_clear", description: "Clears curve data-block created by to_curve()", chain: &[("description", "\"Clears curve data-block created by to_curve()\"")], params: &[
            ] },
            FunctionDef { identifier: "find_armature", callback: "BKE_modifiers_is_deformed_by_armature", description: "Find armature influencing this object as a parent or via a modifier", chain: &[("description", "\"Find armature influencing this object as a parent or via a modifier\"")], params: &[
                PropertyDef { identifier: "ob_arm", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Armature object influencing this object or None", struct_type: Some("Object"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Object\""), ("label", "\"\""), ("description", "\"Armature object influencing this object or None\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "shape_key_add", callback: "rna_Object_shape_key_add", description: "Add shape key to this object", chain: &[("description", "\"Add shape key to this object\""), ("use_context", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "", description: "Unique name for the new key-block", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "Key", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Unique name for the new key-block\""), ("default_value", "\"Key\"")] },
                PropertyDef { identifier: "from_mix", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Create new shape from existing mix of shapes", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Create new shape from existing mix of shapes\""), ("default_value", "true")] },
                PropertyDef { identifier: "key", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "New shape key-block", struct_type: Some("ShapeKey"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ShapeKey\""), ("label", "\"\""), ("description", "\"New shape key-block\""), ("never_null", ""), ("rna_pointer", ""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "shape_key_remove", callback: "rna_Object_shape_key_remove", description: "Remove a Shape Key from this object", chain: &[("description", "\"Remove a Shape Key from this object\""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "key", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Key-block to be removed", struct_type: Some("ShapeKey"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ShapeKey\""), ("label", "\"\""), ("description", "\"Key-block to be removed\""), ("never_null", ""), ("required", ""), ("rna_pointer_ref", "")] },
            ] },
            FunctionDef { identifier: "shape_key_clear", callback: "rna_Object_shape_key_clear", description: "Remove all Shape Keys from this object", chain: &[("description", "\"Remove all Shape Keys from this object\""), ("use_main", "")], params: &[
            ] },
            FunctionDef { identifier: "shape_keys_selected", callback: "rna_Object_shape_keys_selected", description: "Return selected shape keys", chain: &[("description", "\"Return selected shape keys\"")], params: &[
                PropertyDef { identifier: "keyblocks", kind: PropKind::Collection, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("ShapeKey"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ShapeKey\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "ray_cast", callback: "rna_Object_ray_cast", description: "Cast a ray onto evaluated geometry, in object space (using context's or provided depsgraph to get evaluated mesh if needed)", chain: &[("description", "\"Cast a ray onto evaluated geometry, in object space \" \"(using context's or provided depsgraph to get evaluated mesh if needed)\""), ("use_context", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "origin", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "", description: "Origin of the ray, in object space", struct_type: None, enum_items: None, range: Some((-3.4028235e+38, 3.4028235e+38)), soft_range: Some((-10000.0, 10000.0)), default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Origin of the ray, in object space\""), ("range", "-FLT_MAX, FLT_MAX"), ("soft_range", "-1e4, 1e4"), ("step", "1"), ("required", "")] },
                PropertyDef { identifier: "direction", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "", description: "Direction of the ray, in object space", struct_type: None, enum_items: None, range: Some((-3.4028235e+38, 3.4028235e+38)), soft_range: Some((-10000.0, 10000.0)), default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Direction of the ray, in object space\""), ("range", "-FLT_MAX, FLT_MAX"), ("soft_range", "-1e4, 1e4"), ("step", "1"), ("required", "")] },
                PropertyDef { identifier: "distance", kind: PropKind::Float, extra_args: "", sdna: None, label: "", description: "Maximum distance", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "BVH_RAYCAST_DIST_MAX", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Maximum distance\""), ("default_value", "BVH_RAYCAST_DIST_MAX"), ("range", "0.0, BVH_RAYCAST_DIST_MAX"), ("step", "1")] },
                PropertyDef { identifier: "depsgraph", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Depsgraph to use to get evaluated data, when called from original object (only needed if current Context's depsgraph is not suitable)", struct_type: Some("Depsgraph"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Depsgraph\""), ("label", "\"\""), ("description", "\"Depsgraph to use to get evaluated data, when called from original object \" \"(only needed if current Context's depsgraph is not suitable)\""), ("rna_pointer", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Whether the ray successfully hit the geometry", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Whether the ray successfully hit the geometry\""), ("function_output", "")] },
                PropertyDef { identifier: "location", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "Location", description: "The hit location of this ray cast", struct_type: None, enum_items: None, range: Some((-3.4028235e+38, 3.4028235e+38)), soft_range: Some((-10000.0, 10000.0)), default_value: "", update: "", funcs: "", chain: &[("label", "\"Location\""), ("description", "\"The hit location of this ray cast\""), ("range", "-FLT_MAX, FLT_MAX"), ("soft_range", "-1e4, 1e4"), ("step", "1"), ("function_output", "")] },
                PropertyDef { identifier: "normal", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "Normal", description: "The face normal at the ray cast hit location", struct_type: None, enum_items: None, range: Some((-3.4028235e+38, 3.4028235e+38)), soft_range: Some((-10000.0, 10000.0)), default_value: "", update: "", funcs: "", chain: &[("label", "\"Normal\""), ("description", "\"The face normal at the ray cast hit location\""), ("range", "-FLT_MAX, FLT_MAX"), ("soft_range", "-1e4, 1e4"), ("step", "1"), ("function_output", "")] },
                PropertyDef { identifier: "index", kind: PropKind::Int, extra_args: "", sdna: None, label: "", description: "The face index, -1 when original data isn't available", struct_type: None, enum_items: None, range: None, soft_range: Some((0.0, 0.0)), default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"The face index, -1 when original data isn't available\""), ("soft_range", "0, 0"), ("function_output", "")] },
            ] },
            FunctionDef { identifier: "closest_point_on_mesh", callback: "rna_Object_closest_point_on_mesh", description: "Find the nearest point on evaluated geometry, in object space (using context's or provided depsgraph to get evaluated mesh if needed)", chain: &[("description", "\"Find the nearest point on evaluated geometry, in object space \" \"(using context's or provided depsgraph to get evaluated mesh if needed)\""), ("use_context", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "origin", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "", description: "Point to find closest geometry from (in object space)", struct_type: None, enum_items: None, range: Some((-3.4028235e+38, 3.4028235e+38)), soft_range: Some((-10000.0, 10000.0)), default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Point to find closest geometry from (in object space)\""), ("range", "-FLT_MAX, FLT_MAX"), ("soft_range", "-1e4, 1e4"), ("step", "1"), ("required", "")] },
                PropertyDef { identifier: "distance", kind: PropKind::Float, extra_args: "", sdna: None, label: "", description: "Maximum distance", struct_type: None, enum_items: None, range: Some((0.0, 3.4028235e+38)), soft_range: None, default_value: "1.844674352395373e+19", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Maximum distance\""), ("default_value", "1.844674352395373e+19"), ("range", "0.0, FLT_MAX"), ("step", "1")] },
                PropertyDef { identifier: "depsgraph", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Depsgraph to use to get evaluated data, when called from original object (only needed if current Context's depsgraph is not suitable)", struct_type: Some("Depsgraph"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Depsgraph\""), ("label", "\"\""), ("description", "\"Depsgraph to use to get evaluated data, when called from original object \" \"(only needed if current Context's depsgraph is not suitable)\""), ("rna_pointer", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Whether closest point on geometry was found", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Whether closest point on geometry was found\""), ("function_output", "")] },
                PropertyDef { identifier: "location", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "Location", description: "The location on the object closest to the point", struct_type: None, enum_items: None, range: Some((-3.4028235e+38, 3.4028235e+38)), soft_range: Some((-10000.0, 10000.0)), default_value: "", update: "", funcs: "", chain: &[("label", "\"Location\""), ("description", "\"The location on the object closest to the point\""), ("range", "-FLT_MAX, FLT_MAX"), ("soft_range", "-1e4, 1e4"), ("step", "1"), ("function_output", "")] },
                PropertyDef { identifier: "normal", kind: PropKind::FloatArray, extra_args: "3; PROP_XYZ", sdna: None, label: "Normal", description: "The face normal at the closest point", struct_type: None, enum_items: None, range: Some((-3.4028235e+38, 3.4028235e+38)), soft_range: Some((-10000.0, 10000.0)), default_value: "", update: "", funcs: "", chain: &[("label", "\"Normal\""), ("description", "\"The face normal at the closest point\""), ("range", "-FLT_MAX, FLT_MAX"), ("soft_range", "-1e4, 1e4"), ("step", "1"), ("function_output", "")] },
                PropertyDef { identifier: "index", kind: PropKind::Int, extra_args: "", sdna: None, label: "", description: "The face index, -1 when original data isn't available", struct_type: None, enum_items: None, range: None, soft_range: Some((0.0, 0.0)), default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"The face index, -1 when original data isn't available\""), ("soft_range", "0, 0"), ("function_output", "")] },
            ] },
            FunctionDef { identifier: "is_modified", callback: "rna_Object_is_modified", description: "Determine if this object is modified from the base mesh data", chain: &[("description", "\"Determine if this object is modified from the base mesh data\"")], params: &[
                PropertyDef { identifier: "scene", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Scene in which to check the object", struct_type: Some("Scene"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Scene\""), ("label", "\"\""), ("description", "\"Scene in which to check the object\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "settings", kind: PropKind::Enum, extra_args: "", sdna: None, label: "", description: "Modifier settings to apply", struct_type: None, enum_items: Some("mesh_type_items"), range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Modifier settings to apply\""), ("items", "mesh_type_items"), ("required", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Whether the object is modified", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Whether the object is modified\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "is_deform_modified", callback: "rna_Object_is_deform_modified", description: "Determine if this object is modified by a deformation from the base mesh data", chain: &[("description", "\"Determine if this object is modified by a deformation from the base mesh data\"")], params: &[
                PropertyDef { identifier: "scene", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Scene in which to check the object", struct_type: Some("Scene"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Scene\""), ("label", "\"\""), ("description", "\"Scene in which to check the object\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "settings", kind: PropKind::Enum, extra_args: "", sdna: None, label: "", description: "Modifier settings to apply", struct_type: None, enum_items: Some("mesh_type_items"), range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Modifier settings to apply\""), ("items", "mesh_type_items"), ("required", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Whether the object is deform-modified", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Whether the object is deform-modified\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "dm_info", callback: "rna_Object_me_eval_info", description: "Returns a string for original/evaluated mesh data (debug builds only, using context's or provided depsgraph to get evaluated mesh if needed)", chain: &[("description", "\"Returns a string for original/evaluated mesh data (debug builds only, \" \"using context's or provided depsgraph to get evaluated mesh if needed)\""), ("use_context", "")], params: &[
                PropertyDef { identifier: "type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "", description: "Modifier settings to apply", struct_type: None, enum_items: Some("mesh_dm_info_items"), range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Modifier settings to apply\""), ("items", "mesh_dm_info_items"), ("required", "")] },
                PropertyDef { identifier: "depsgraph", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "Depsgraph to use to get evaluated data, when called from original object (only needed if current Context's depsgraph is not suitable)", struct_type: Some("Depsgraph"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Depsgraph\""), ("label", "\"\""), ("description", "\"Depsgraph to use to get evaluated data, when called from original object \" \"(only needed if current Context's depsgraph is not suitable)\""), ("rna_pointer", "")] },
                PropertyDef { identifier: "result", kind: PropKind::String, extra_args: "", sdna: None, label: "", description: "Requested information", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Requested information\""), ("buffer", "MESH_DM_INFO_STR_MAX"), ("function_output", "")] },
            ] },
            FunctionDef { identifier: "update_from_editmode", callback: "rna_Object_update_from_editmode", description: "Load the objects edit-mode data into the object data", chain: &[("description", "\"Load the objects edit-mode data into the object data\""), ("use_main", "")], params: &[
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Success", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Success\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "cache_release", callback: "BKE_object_free_caches", description: "Release memory used by caches associated with this object. Intended to be used by render engines only.", chain: &[("description", "\"Release memory used by caches associated with this object. \" \"Intended to be used by render engines only.\"")], params: &[
            ] },
        ],
        helper_calls: &[],
    },
];
pub const REGISTRATIONS: &[Registration] = &[
];

// ---------------------------------------------------------------------------
// Runtime callbacks, ported over local stand-in types. Depsgraph evaluation,
// evaluated-mesh creation and camera-parameter computation need the real
// kernel; the checks, flag logic and geometry math here are the file's own.
// ---------------------------------------------------------------------------

pub mod base_flag {
    pub const SELECTED: i32 = 1;
    pub const HIDDEN: i32 = 256;
    pub const HOLDOUT: i32 = 1024;
    pub const INDIRECT_ONLY: i32 = 2048;
}
pub const OB_HOLDOUT: i32 = 512;
pub const KEYBLOCK_SEL: i32 = 2;

pub mod object_type {
    pub const MESH: i32 = 1;
    pub const CURVES_LEGACY: i32 = 2;
    pub const SURF: i32 = 3;
    pub const FONT: i32 = 4;
    pub const MBALL: i32 = 5;
}

pub mod constraint_space {
    pub const WORLD: i32 = 0;
    pub const LOCAL: i32 = 1;
    pub const POSE: i32 = 2;
    pub const PARLOCAL: i32 = 3;
    pub const CUSTOM: i32 = 5;
    pub const OWNLOCAL: i32 = 6;
}

/// Per-view-layer object state (the `Base` stand-in).
#[derive(Clone, Copy, Debug, Default)]
pub struct ViewLayerBase {
    pub flag: i32,
    pub local_view_bits: i16,
}

#[derive(Clone, Debug, Default)]
pub struct ObjectModel {
    pub name: String,
    pub object_type: i32,
    pub visibility_flag: i32,
    pub base_local_view_bits: i16,
    pub events: Vec<&'static str>,
}

impl ObjectModel {
    /// select_set: error only when selecting an object absent from the layer.
    pub fn select_set(
        &mut self,
        base: Option<&mut ViewLayerBase>,
        view_layer_name: &str,
        select: bool,
    ) -> Result<(), String> {
        match base {
            None => {
                if select {
                    Err(format!(
                        "Object '{}' cannot be selected because it is not in View Layer '{}'!",
                        self.name, view_layer_name
                    ))
                } else {
                    Ok(())
                }
            }
            Some(base) => {
                if select {
                    base.flag |= base_flag::SELECTED;
                } else {
                    base.flag &= !base_flag::SELECTED;
                }
                self.events.push("tag_select");
                self.events.push("notifier_ob_select");
                self.events.push("outliner_select_sync");
                Ok(())
            }
        }
    }

    pub fn select_get(base: Option<&ViewLayerBase>) -> bool {
        base.is_some_and(|base| base.flag & base_flag::SELECTED != 0)
    }

    pub fn hide_set(
        &mut self,
        base: Option<&mut ViewLayerBase>,
        view_layer_name: &str,
        hide: bool,
    ) -> Result<(), String> {
        match base {
            None => {
                if hide {
                    Err(format!(
                        "Object '{}' cannot be hidden because it is not in View Layer '{}'!",
                        self.name, view_layer_name
                    ))
                } else {
                    Ok(())
                }
            }
            Some(base) => {
                if hide {
                    base.flag |= base_flag::HIDDEN;
                } else {
                    base.flag &= !base_flag::HIDDEN;
                }
                self.events.push("view_layer_resync");
                self.events.push("tag_base_flags");
                self.events.push("notifier_ob_select");
                Ok(())
            }
        }
    }

    pub fn hide_get(base: Option<&ViewLayerBase>) -> bool {
        base.is_some_and(|base| base.flag & base_flag::HIDDEN != 0)
    }

    /// visible_get: absent base is invisible; otherwise hidden bases are
    /// invisible unless the viewport shows hidden objects (`show_hidden`
    /// stands in for the BASE_VISIBLE macro's viewport test).
    pub fn visible_get(base: Option<&ViewLayerBase>, show_hidden: bool) -> bool {
        match base {
            None => false,
            Some(base) => show_hidden || base.flag & base_flag::HIDDEN == 0,
        }
    }

    pub fn holdout_get(&self, base: Option<&ViewLayerBase>) -> bool {
        match base {
            None => false,
            Some(base) => {
                base.flag & base_flag::HOLDOUT != 0
                    || self.visibility_flag & OB_HOLDOUT != 0
            }
        }
    }

    pub fn indirect_only_get(base: Option<&ViewLayerBase>) -> bool {
        base.is_some_and(|base| base.flag & base_flag::INDIRECT_ONLY != 0)
    }

    /// local_view_get: the viewport must be in local view.
    pub fn local_view_get(&self, in_local_view: bool, local_view_uid: i16) -> Result<bool, String> {
        if !in_local_view {
            return Err("Viewport not in local view".to_owned());
        }
        Ok(self.base_local_view_bits & local_view_uid != 0)
    }

    /// local_view_set: returns whether the bits changed (the original only
    /// tags/redraws on a change).
    pub fn local_view_set(
        &mut self,
        base: &mut ViewLayerBase,
        in_local_view: bool,
        local_view_uid: i16,
        state: bool,
    ) -> Result<bool, String> {
        if !in_local_view {
            return Err("Viewport not in local view".to_owned());
        }
        let previous = base.local_view_bits;
        if state {
            base.local_view_bits |= local_view_uid;
        } else {
            base.local_view_bits &= !local_view_uid;
        }
        let changed = previous != base.local_view_bits;
        if changed {
            self.events.push("tag_base_flags");
            self.events.push("area_tag_redraw");
        }
        Ok(changed)
    }

    /// to_mesh type gate.
    pub fn to_mesh_check(&self) -> Result<(), String> {
        match self.object_type {
            object_type::FONT
            | object_type::CURVES_LEGACY
            | object_type::SURF
            | object_type::MBALL
            | object_type::MESH => Ok(()),
            _ => Err("Object does not have geometry data".to_owned()),
        }
    }

    /// to_curve type + depsgraph gates.
    pub fn to_curve_check(&self, has_depsgraph: bool) -> Result<(), String> {
        if !matches!(self.object_type, object_type::FONT | object_type::CURVES_LEGACY) {
            return Err("Object is not a curve or a text".to_owned());
        }
        if !has_depsgraph {
            return Err("Invalid depsgraph".to_owned());
        }
        Ok(())
    }

    pub fn update_from_editmode(&mut self, loaded: bool) -> bool {
        if loaded {
            self.events.push("tag_geometry");
        }
        loaded
    }
}

/// is_modified / is_deform_modified: mask test against modifier settings.
pub fn is_modified(modified_flags: i32, settings: i32) -> bool {
    modified_flags & settings != 0
}

/// dm_info mesh selection: 0 source (mesh objects only), 1 deform, 2 final;
/// evaluated types need an evaluated object first.
pub fn dm_info_source(type_: i32, object_type: i32, has_evaluated: bool) -> Option<&'static str> {
    match type_ {
        0 => (object_type == object_type::MESH).then_some("source"),
        1 => has_evaluated.then_some("deform"),
        2 => has_evaluated.then_some("final"),
        _ => None,
    }
}

// --- Matrix space conversion ------------------------------------------------

pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for row in 0..4 {
        for col in 0..4 {
            out[row][col] = (0..4).map(|k| a[row][k] * b[k][col]).sum();
        }
    }
    out
}

/// Inverse of an affine matrix (rotation/scale + translation), the shape
/// object/bone space matrices have. Returns None for a singular 3x3 part.
pub fn mat4_invert_affine(m: &Mat4) -> Option<Mat4> {
    let (a, b, c) = (m[0][0], m[0][1], m[0][2]);
    let (d, e, f) = (m[1][0], m[1][1], m[1][2]);
    let (g, h, i) = (m[2][0], m[2][1], m[2][2]);
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if det.abs() < f32::EPSILON {
        return None;
    }
    let inv_det = 1.0 / det;
    let mut out = MAT4_IDENTITY;
    out[0][0] = (e * i - f * h) * inv_det;
    out[0][1] = (c * h - b * i) * inv_det;
    out[0][2] = (b * f - c * e) * inv_det;
    out[1][0] = (f * g - d * i) * inv_det;
    out[1][1] = (a * i - c * g) * inv_det;
    out[1][2] = (c * d - a * f) * inv_det;
    out[2][0] = (d * h - e * g) * inv_det;
    out[2][1] = (b * g - a * h) * inv_det;
    out[2][2] = (a * e - b * d) * inv_det;
    for row in 0..3 {
        out[row][3] = -(out[row][0] * m[0][3] + out[row][1] * m[1][3] + out[row][2] * m[2][3]);
    }
    Some(out)
}

fn space_identifier(space: i32) -> String {
    enum_table("space_items")
        .and_then(|table| table.find_by_value(space as i64))
        .map(|item| item.identifier.to_owned())
        .unwrap_or_default()
}

/// convert_space validation, exactly as the original orders it. On success
/// the caller converts with the space matrices (see `convert_space`).
pub fn convert_space_validate(has_pose_bone: bool, from: i32, to: i32) -> Result<(), String> {
    if !has_pose_bone {
        if matches!(from, constraint_space::POSE | constraint_space::PARLOCAL) {
            return Err(format!(
                "'from_space' '{}' is invalid when no pose bone is given!",
                space_identifier(from)
            ));
        }
        if matches!(to, constraint_space::POSE | constraint_space::PARLOCAL) {
            return Err(format!(
                "'to_space' '{}' is invalid when no pose bone is given!",
                space_identifier(to)
            ));
        }
    }
    if from == constraint_space::CUSTOM {
        return Err(format!(
            "'from_space' '{}' is invalid when no custom space is given!",
            space_identifier(from)
        ));
    }
    if to == constraint_space::CUSTOM {
        return Err(format!(
            "'to_space' '{}' is invalid when no custom space is given!",
            space_identifier(to)
        ));
    }
    Ok(())
}

/// Convert `matrix` from one space to another given each space's matrix
/// relative to world: result = inverse(to) * from * matrix. The original
/// starts from a copy, so a validation failure returns the input unchanged
/// alongside the error.
pub fn convert_space(
    matrix: &Mat4,
    has_pose_bone: bool,
    from: i32,
    to: i32,
    from_matrix: &Mat4,
    to_matrix: &Mat4,
) -> Result<Mat4, (Mat4, String)> {
    if let Err(error) = convert_space_validate(has_pose_bone, from, to) {
        return Err((*matrix, error));
    }
    let Some(to_inverse) = mat4_invert_affine(to_matrix) else {
        return Err((*matrix, "Target space matrix is singular".to_owned()));
    };
    Ok(mat4_mul(&to_inverse, &mat4_mul(from_matrix, matrix)))
}

// --- Shape keys ---------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ShapeKeyBlock {
    pub name: String,
    pub curval: f32,
    pub slider_min: f32,
    pub slider_max: f32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct ShapeKeys {
    pub blocks: Vec<ShapeKeyBlock>,
    pub supports_shapes: bool,
}

impl ShapeKeys {
    /// shape_key_add: unique name, initial value 1 clamped to the slider.
    pub fn add(&mut self, object_name: &str, name: &str) -> Result<usize, String> {
        if !self.supports_shapes {
            return Err(format!("Object '{object_name}' does not support shapes"));
        }
        let mut unique = name.to_owned();
        let mut suffix = 1;
        while self.blocks.iter().any(|block| block.name == unique) {
            unique = format!("{name}.{suffix:03}");
            suffix += 1;
        }
        let (slider_min, slider_max) = (0.0f32, 1.0f32);
        self.blocks.push(ShapeKeyBlock {
            name: unique,
            curval: 1.0f32.clamp(slider_min, slider_max),
            slider_min,
            slider_max,
            flag: 0,
        });
        Ok(self.blocks.len() - 1)
    }

    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.blocks.len() {
            return Err("ShapeKey not found".to_owned());
        }
        self.blocks.remove(index);
        Ok(())
    }

    pub fn clear(&mut self) {
        self.blocks.clear();
    }

    pub fn selected(&self) -> Vec<usize> {
        self.blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| block.flag & KEYBLOCK_SEL != 0)
            .map(|(index, _)| index)
            .collect()
    }
}

// --- Crazy-space displacement -------------------------------------------------

/// Per-vertex orientation matrices captured by crazyspace_eval.
#[derive(Clone, Debug, Default)]
pub struct CrazySpace {
    pub matrices: Vec<[[f32; 3]; 3]>,
}

impl CrazySpace {
    fn apply(matrix: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
        [
            matrix[0][0] * v[0] + matrix[0][1] * v[1] + matrix[0][2] * v[2],
            matrix[1][0] * v[0] + matrix[1][1] * v[1] + matrix[1][2] * v[2],
            matrix[2][0] * v[0] + matrix[2][1] * v[1] + matrix[2][2] * v[2],
        ]
    }

    pub fn displacement_to_deformed(
        &self,
        vertex_index: usize,
        displacement: [f32; 3],
    ) -> Result<[f32; 3], String> {
        let matrix = self
            .matrices
            .get(vertex_index)
            .ok_or_else(|| "Crazy-space data not evaluated".to_owned())?;
        Ok(Self::apply(matrix, displacement))
    }

    pub fn displacement_to_original(
        &self,
        vertex_index: usize,
        displacement: [f32; 3],
    ) -> Result<[f32; 3], String> {
        let matrix = self
            .matrices
            .get(vertex_index)
            .ok_or_else(|| "Crazy-space data not evaluated".to_owned())?;
        let mut mat4 = MAT4_IDENTITY;
        for row in 0..3 {
            mat4[row][..3].copy_from_slice(&matrix[row]);
        }
        let inverse = mat4_invert_affine(&mat4)
            .ok_or_else(|| "Crazy-space matrix is singular".to_owned())?;
        let mut inv3 = [[0.0f32; 3]; 3];
        for row in 0..3 {
            inv3[row].copy_from_slice(&inverse[row][..3]);
        }
        Ok(Self::apply(&inv3, displacement))
    }

    pub fn eval_clear(&mut self) {
        self.matrices.clear();
    }
}

// --- Ray cast / closest point over a triangle mesh ----------------------------

#[derive(Clone, Debug, Default)]
pub struct TriangleMesh {
    pub positions: Vec<[f32; 3]>,
    /// Corner-triangle vertex indices.
    pub triangles: Vec<[usize; 3]>,
    /// Face index per corner triangle.
    pub tri_faces: Vec<usize>,
    /// Optional original face index per face (CD_ORIGINDEX).
    pub orig_face_index: Option<Vec<i32>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub location: [f32; 3],
    pub normal: [f32; 3],
    pub index: i32,
    pub distance: f32,
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = dot(v, v).sqrt();
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0; 3]
    }
}

impl TriangleMesh {
    fn face_index(&self, tri_index: usize) -> i32 {
        let face = self.tri_faces.get(tri_index).copied().unwrap_or(tri_index);
        match &self.orig_face_index {
            Some(orig) => orig.get(face).copied().unwrap_or(face as i32),
            None => face as i32,
        }
    }

    fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        let first = *self.positions.first()?;
        let mut min = first;
        let mut max = first;
        for pos in &self.positions {
            for axis in 0..3 {
                min[axis] = min[axis].min(pos[axis]);
                max[axis] = max[axis].max(pos[axis]);
            }
        }
        Some((min, max))
    }

    /// ray_cast: AABB pre-test, then nearest triangle hit within `distance`.
    /// A miss yields the original's zeroed outputs via `None` here.
    pub fn ray_cast(&self, origin: [f32; 3], direction: [f32; 3], distance: f32) -> Option<RayHit> {
        if self.triangles.is_empty() {
            return None;
        }
        let (min, max) = self.bounds()?;
        let dir = normalize(direction);
        // Slab test; also yields the entry distance for the limit check.
        let mut t_min = 0.0f32;
        let mut t_max = f32::INFINITY;
        for axis in 0..3 {
            if dir[axis].abs() < f32::EPSILON {
                if origin[axis] < min[axis] || origin[axis] > max[axis] {
                    return None;
                }
            } else {
                let inv = 1.0 / dir[axis];
                let mut t0 = (min[axis] - origin[axis]) * inv;
                let mut t1 = (max[axis] - origin[axis]) * inv;
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }
                t_min = t_min.max(t0);
                t_max = t_max.min(t1);
                if t_max < t_min {
                    return None;
                }
            }
        }
        if t_min > distance {
            return None;
        }
        let mut best: Option<RayHit> = None;
        for (tri_index, tri) in self.triangles.iter().enumerate() {
            let (v0, v1, v2) = (
                self.positions[tri[0]],
                self.positions[tri[1]],
                self.positions[tri[2]],
            );
            let edge1 = sub(v1, v0);
            let edge2 = sub(v2, v0);
            let pvec = cross(dir, edge2);
            let det = dot(edge1, pvec);
            if det.abs() < f32::EPSILON {
                continue;
            }
            let inv_det = 1.0 / det;
            let tvec = sub(origin, v0);
            let u = dot(tvec, pvec) * inv_det;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let qvec = cross(tvec, edge1);
            let v = dot(dir, qvec) * inv_det;
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let t = dot(edge2, qvec) * inv_det;
            if t < 0.0 || t > distance {
                continue;
            }
            if best.is_none_or(|hit| t < hit.distance) {
                best = Some(RayHit {
                    location: [
                        origin[0] + dir[0] * t,
                        origin[1] + dir[1] * t,
                        origin[2] + dir[2] * t,
                    ],
                    normal: normalize(cross(edge1, edge2)),
                    index: self.face_index(tri_index),
                    distance: t,
                });
            }
        }
        best
    }

    /// closest_point_on_mesh: nearest point on any triangle within
    /// `distance`, with the triangle's (unnormalized, as upstream) normal.
    pub fn closest_point(&self, origin: [f32; 3], distance: f32) -> Option<RayHit> {
        if self.triangles.is_empty() {
            return None;
        }
        let mut best: Option<RayHit> = None;
        for (tri_index, tri) in self.triangles.iter().enumerate() {
            let (a, b, c) = (
                self.positions[tri[0]],
                self.positions[tri[1]],
                self.positions[tri[2]],
            );
            let point = closest_point_on_triangle(origin, a, b, c);
            let dist = dot(sub(point, origin), sub(point, origin)).sqrt();
            if dist > distance {
                continue;
            }
            if best.is_none_or(|hit| dist < hit.distance) {
                best = Some(RayHit {
                    location: point,
                    normal: cross(sub(b, a), sub(c, a)),
                    index: self.face_index(tri_index),
                    distance: dist,
                });
            }
        }
        best
    }
}

fn closest_point_on_triangle(p: [f32; 3], a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return [a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2]];
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return [a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2]];
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        let bc = sub(c, b);
        return [b[0] + w * bc[0], b[1] + w * bc[1], b[2] + w * bc[2]];
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    [
        a[0] + ab[0] * v + ac[0] * w,
        a[1] + ab[1] * v + ac[1] * w,
        a[2] + ab[2] * v + ac[2] * w,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_and_hide_errors_only_when_setting() {
        let mut ob = ObjectModel { name: "Cube".into(), ..Default::default() };
        assert!(ob.select_set(None, "ViewLayer", true).is_err());
        assert!(ob.select_set(None, "ViewLayer", false).is_ok());
        assert!(ob.hide_set(None, "ViewLayer", true).is_err());
        let mut base = ViewLayerBase::default();
        ob.select_set(Some(&mut base), "ViewLayer", true).unwrap();
        assert!(ObjectModel::select_get(Some(&base)));
        assert!(!ObjectModel::select_get(None));
    }

    #[test]
    fn holdout_combines_base_and_object_flags() {
        let mut ob = ObjectModel::default();
        let base = ViewLayerBase::default();
        assert!(!ob.holdout_get(Some(&base)));
        ob.visibility_flag = OB_HOLDOUT;
        assert!(ob.holdout_get(Some(&base)));
        assert!(!ob.holdout_get(None));
    }

    #[test]
    fn convert_space_validation_and_math() {
        let err = convert_space_validate(false, constraint_space::POSE, constraint_space::WORLD)
            .unwrap_err();
        assert!(err.contains("'POSE'"));
        assert!(convert_space_validate(true, constraint_space::POSE, constraint_space::WORLD).is_ok());
        // Translate-by-10 space to world keeps the translation.
        let mut from = MAT4_IDENTITY;
        from[0][3] = 10.0;
        let out = convert_space(
            &MAT4_IDENTITY,
            false,
            constraint_space::LOCAL,
            constraint_space::WORLD,
            &from,
            &MAT4_IDENTITY,
        )
        .unwrap();
        assert_eq!(out[0][3], 10.0);
    }

    #[test]
    fn shape_key_add_remove_selected() {
        let mut keys = ShapeKeys { blocks: Vec::new(), supports_shapes: true };
        keys.add("Cube", "Key").unwrap();
        keys.add("Cube", "Key").unwrap();
        assert_eq!(keys.blocks[1].name, "Key.001");
        assert_eq!(keys.blocks[0].curval, 1.0);
        keys.blocks[1].flag = KEYBLOCK_SEL;
        assert_eq!(keys.selected(), vec![1]);
        assert!(keys.remove(9).is_err());
        keys.remove(0).unwrap();
        assert_eq!(keys.blocks.len(), 1);
    }

    #[test]
    fn ray_cast_and_closest_point() {
        let mesh = TriangleMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            tri_faces: vec![7],
            orig_face_index: Some(vec![0, 0, 0, 0, 0, 0, 0, 42]),
        };
        let hit = mesh.ray_cast([0.25, 0.25, 1.0], [0.0, 0.0, -1.0], 10.0).unwrap();
        assert_eq!(hit.index, 42);
        assert!((hit.distance - 1.0).abs() < 1e-6);
        assert!(mesh.ray_cast([2.0, 2.0, 1.0], [0.0, 0.0, -1.0], 10.0).is_none());
        let near = mesh.closest_point([0.25, 0.25, 2.0], 10.0).unwrap();
        assert_eq!(near.location, [0.25, 0.25, 0.0]);
        assert!(mesh.closest_point([0.25, 0.25, 2.0], 1.0).is_none());
    }

    #[test]
    fn api_functions_defined() {
        let group = def_group("RNA_api_object").expect("api group");
        assert_eq!(group.functions.len(), 33);
        let ray = group.function("ray_cast").expect("ray_cast");
        assert!(ray.param("origin").is_some_and(|p| p.is_required()));
        let table = enum_table("space_items").expect("space items");
        assert_eq!(table.find_by_identifier("WORLD").map(|i| i.value), Some(0));
    }
}

