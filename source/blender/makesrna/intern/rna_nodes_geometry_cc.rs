//! Geometry-node RNA definitions and runtime callbacks.
//!
//! Port of the upstream file: every `define(...)` registration, every
//! property/function the def functions add (identifier, kind, SDNA field,
//! label, description, enum table, ranges, defaults, update and accessor
//! callbacks, full builder chain), the enum tables defined in the file
//! with values resolved from the DNA/RNA headers, and the runtime item
//! callbacks / menu-socket proxies over local stand-in types.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_nodes_geometry.cc";
pub const ORIGINAL_LINES: usize = 1932;
pub const STATUS: &str = "written-partial: real RNA runtime registration, depsgraph/notifier side effects (recorded as model events), socket field/grid support tables from the nodes module, and item-array accessor internals (socket creation) need the kernel";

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
    EnumTable { name: "rna_node_geometry_curve_handle_type_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "GEO_NODE_CURVE_HANDLE_FREE", identifier: "FREE", icon_symbol: "ICON_HANDLE_FREE", name: "Free", description: "The handle can be moved anywhere, and does not influence the point's other handle" },
        EnumItem { value: 1, value_symbol: "GEO_NODE_CURVE_HANDLE_AUTO", identifier: "AUTO", icon_symbol: "ICON_HANDLE_AUTO", name: "Auto", description: "The location is automatically calculated to be smooth" },
        EnumItem { value: 2, value_symbol: "GEO_NODE_CURVE_HANDLE_VECTOR", identifier: "VECTOR", icon_symbol: "ICON_HANDLE_VECTOR", name: "Vector", description: "The location is calculated to point to the next/previous control point" },
        EnumItem { value: 3, value_symbol: "GEO_NODE_CURVE_HANDLE_ALIGN", identifier: "ALIGN", icon_symbol: "ICON_HANDLE_ALIGNED", name: "Align", description: "The location is constrained to point in the opposite direction as the other handle" },
    ] },
    EnumTable { name: "rna_enum_node_geometry_curve_handle_side_items_data", defined_in: "", items: &[
        EnumItem { value: 1, value_symbol: "GEO_NODE_CURVE_HANDLE_LEFT", identifier: "LEFT", icon_symbol: "ICON_NONE", name: "Left", description: "Use the left handles" },
        EnumItem { value: 2, value_symbol: "GEO_NODE_CURVE_HANDLE_RIGHT", identifier: "RIGHT", icon_symbol: "ICON_NONE", name: "Right", description: "Use the right handles" },
    ] },
    EnumTable { name: "rna_enum_node_grease_pencil_merge_mode_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "GEO_NODE_MERGE_LAYERS_BY_NAME", identifier: "MERGE_BY_NAME", icon_symbol: "0", name: "By Name", description: "Combine all layers which have the same name" },
        EnumItem { value: 1, value_symbol: "GEO_NODE_MERGE_LAYERS_BY_ID", identifier: "MERGE_BY_ID", icon_symbol: "0", name: "By Group ID", description: "Provide a custom group ID for each layer and all layers with the same ID will be merged into one" },
    ] },
    EnumTable { name: "rna_enum_node_grease_pencil_stroke_type_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "GEO_NODE_GREASE_PENCIL_STROKE", identifier: "STROKE", icon_symbol: "ICON_GP_DRAW_STROKE", name: "Stroke", description: "Set the color and opacity for the points of the stroke" },
        EnumItem { value: 1, value_symbol: "GEO_NODE_GREASE_PENCIL_FILL", identifier: "FILL", icon_symbol: "ICON_GP_DRAW_FILL", name: "Fill", description: "Set the color and opacity for the stroke fills" },
        EnumItem { value: 2, value_symbol: "GEO_NODE_GREASE_PENCIL_BOTH", identifier: "BOTH", icon_symbol: "ICON_GP_DRAW_BOTH", name: "Both", description: "Set the color and opacity for stroke points and fills together" },
    ] },
    EnumTable { name: "fn_tex_prop_interpolation_items", defined_in: "def_geo_image_texture", items: &[
        EnumItem { value: 0, value_symbol: "SHD_INTERP_LINEAR", identifier: "Linear", icon_symbol: "0", name: "Linear", description: "Linear interpolation" },
        EnumItem { value: 1, value_symbol: "SHD_INTERP_CLOSEST", identifier: "Closest", icon_symbol: "0", name: "Closest", description: "No interpolation (sample closest texel)" },
        EnumItem { value: 2, value_symbol: "SHD_INTERP_CUBIC", identifier: "Cubic", icon_symbol: "0", name: "Cubic", description: "Cubic interpolation" },
    ] },
    EnumTable { name: "mode_items", defined_in: "def_geo_curve_sample", items: &[
        EnumItem { value: 0, value_symbol: "GEO_NODE_CURVE_SAMPLE_FACTOR", identifier: "FACTOR", icon_symbol: "0", name: "Factor", description: "Find sample positions on the curve using a factor of its total length" },
        EnumItem { value: 1, value_symbol: "GEO_NODE_CURVE_SAMPLE_LENGTH", identifier: "LENGTH", icon_symbol: "0", name: "Length", description: "Find sample positions on the curve using a distance from its beginning" },
    ] },
    EnumTable { name: "rna_node_geometry_distribute_points_on_faces_mode_items", defined_in: "def_geo_distribute_points_on_faces", items: &[
        EnumItem { value: 0, value_symbol: "GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_RANDOM", identifier: "RANDOM", icon_symbol: "0", name: "Random", description: "Distribute points randomly on the surface" },
        EnumItem { value: 1, value_symbol: "GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_POISSON", identifier: "POISSON", icon_symbol: "0", name: "Poisson Disk", description: "Distribute the points randomly on the surface while taking a minimum distance between points into account" },
    ] },
    EnumTable { name: "type_items", defined_in: "rna_def_rasterize_points_item", items: &[
        EnumItem { value: 0, value_symbol: "GEO_NODE_RASTERIZE_POINTS_ITEM_TYPE_SCALAR", identifier: "SCALAR", icon_symbol: "0", name: "Scalar", description: "Rasterize a scalar attribute" },
        EnumItem { value: 1, value_symbol: "GEO_NODE_RASTERIZE_POINTS_ITEM_TYPE_VECTOR", identifier: "VECTOR", icon_symbol: "0", name: "Vector", description: "Rasterize a vector attribute" },
    ] },
];
pub const STRUCT_DEFS: &[StructDef] = &[
    StructDef {
        name: "", base: None, defined_by: "def_geo_image_texture",
        sdna_from: Some(("NodeGeometryImageTexture", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryImageTexture\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "interpolation", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Interpolation", description: "Method for smoothing values between pixels", struct_type: None, enum_items: Some("fn_tex_prop_interpolation_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "fn_tex_prop_interpolation_items"), ("label", "\"Interpolation\""), ("description", "\"Method for smoothing values between pixels\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "extension", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Extension", description: "How the image is extrapolated past its original bounds", struct_type: None, enum_items: Some("prop_image_extension"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "prop_image_extension"), ("label", "\"Extension\""), ("description", "\"How the image is extrapolated past its original bounds\""), ("translation_context", "BLT_I18NCONTEXT_ID_IMAGE"), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "rna_def_geo_gizmo_transform",
        sdna_from: Some(("NodeGeometryTransformGizmo", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryTransformGizmo\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "use_translation_x", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_X"), label: "Use Translation X", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_X"), ("default_value", "true"), ("label", "\"Use Translation X\""), ("description", "nullptr"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "use_translation_y", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Y"), label: "Use Translation Y", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Y"), ("default_value", "true"), ("label", "\"Use Translation Y\""), ("description", "nullptr"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "use_translation_z", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Z"), label: "Use Translation Z", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Z"), ("default_value", "true"), ("label", "\"Use Translation Z\""), ("description", "nullptr"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "use_rotation_x", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_X"), label: "Use Rotation X", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_X"), ("default_value", "true"), ("label", "\"Use Rotation X\""), ("description", "nullptr"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "use_rotation_y", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Y"), label: "Use Rotation Y", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Y"), ("default_value", "true"), ("label", "\"Use Rotation Y\""), ("description", "nullptr"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "use_rotation_z", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Z"), label: "Use Rotation Z", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Z"), ("default_value", "true"), ("label", "\"Use Rotation Z\""), ("description", "nullptr"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "use_scale_x", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_X"), label: "Use Scale X", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_X"), ("default_value", "true"), ("label", "\"Use Scale X\""), ("description", "nullptr"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "use_scale_y", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Y"), label: "Use Scale Y", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Y"), ("default_value", "true"), ("label", "\"Use Scale Y\""), ("description", "nullptr"), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "use_scale_z", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Z"), label: "Use Scale Z", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Z"), ("default_value", "true"), ("label", "\"Use Scale Z\""), ("description", "nullptr"), ("update", "\"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_curve_sample",
        sdna_from: Some(("NodeGeometryCurveSample", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryCurveSample\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "mode", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Mode", description: "Method for sampling input", struct_type: None, enum_items: Some("mode_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("items", "mode_items"), ("label", "\"Mode\""), ("description", "\"Method for sampling input\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
            PropertyDef { identifier: "use_all_curves", kind: PropKind::Bool, extra_args: "", sdna: None, label: "All Curves", description: "Sample lengths based on the total length of all curves, rather than using a length inside each selected curve", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("label", "\"All Curves\""), ("description", "\"Sample lengths based on the total length of all curves, rather than \" \"using a length inside each selected curve\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
            PropertyDef { identifier: "data_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Data Type", description: "", struct_type: None, enum_items: Some("rna_enum_attribute_type_items"), range: None, soft_range: None, default_value: "CD_PROP_FLOAT", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "nullptr, nullptr, \"rna_GeometryNodeAttributeType_type_with_socket_itemf\"", chain: &[("items", "rna_enum_attribute_type_items"), ("funcs", "nullptr, nullptr, \"rna_GeometryNodeAttributeType_type_with_socket_itemf\""), ("default_value", "CD_PROP_FLOAT"), ("label", "\"Data Type\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_distribute_points_on_faces",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "distribute_method", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Distribution Method", description: "Method to use for scattering points", struct_type: None, enum_items: Some("rna_node_geometry_distribute_points_on_faces_mode_items"), range: None, soft_range: None, default_value: "GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_RANDOM", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "rna_node_geometry_distribute_points_on_faces_mode_items"), ("default_value", "GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_RANDOM"), ("label", "\"Distribution Method\""), ("description", "\"Method to use for scattering points\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
            PropertyDef { identifier: "use_legacy_normal", kind: PropKind::Bool, extra_args: "", sdna: Some("custom2|1"), label: "Legacy Normal", description: "Output the normal and rotation values that have been output before the node started taking smooth normals into account", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("sdna", "\"custom2\", 1"), ("label", "\"Legacy Normal\""), ("description", "\"Output the normal and rotation values that have been output \" \"before the node started taking smooth normals into account\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_curve_set_handle_type",
        sdna_from: Some(("NodeGeometryCurveSetHandles", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryCurveSetHandles\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "handle_type", kind: PropKind::Enum, extra_args: "", sdna: Some("handle_type"), label: "Handle Type", description: "", struct_type: None, enum_items: Some("rna_node_geometry_curve_handle_type_items"), range: None, soft_range: None, default_value: "GEO_NODE_CURVE_HANDLE_AUTO", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("sdna", "\"handle_type\""), ("label", "\"Handle Type\""), ("items", "rna_node_geometry_curve_handle_type_items"), ("default_value", "GEO_NODE_CURVE_HANDLE_AUTO"), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
            PropertyDef { identifier: "mode", kind: PropKind::EnumFlag, extra_args: "", sdna: None, label: "Mode", description: "Whether to update left and right handles", struct_type: None, enum_items: Some("rna_enum_node_geometry_curve_handle_side_items"), range: None, soft_range: None, default_value: "GEO_NODE_CURVE_HANDLE_LEFT | GEO_NODE_CURVE_HANDLE_RIGHT", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("animatable", "false"), ("items", "rna_enum_node_geometry_curve_handle_side_items"), ("default_value", "GEO_NODE_CURVE_HANDLE_LEFT | GEO_NODE_CURVE_HANDLE_RIGHT"), ("label", "\"Mode\""), ("description", "\"Whether to update left and right handles\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_simulation_input",
        sdna_from: Some(("NodeGeometrySimulationInput", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometrySimulationInput\", \"storage\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("def_common_zone_input", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_repeat_input",
        sdna_from: Some(("NodeGeometryRepeatInput", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryRepeatInput\", \"storage\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("def_common_zone_input", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_foreach_geometry_element_input",
        sdna_from: Some(("NodeGeometryForeachGeometryElementInput", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryForeachGeometryElementInput\", \"storage\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("def_common_zone_input", "brna, srna")],
    },
    StructDef {
        name: "SimulationStateItem", base: None, defined_by: "rna_def_geo_simulation_state_item",
        sdna_from: None, sdna: Some("NodeSimulationItem"), label: "Simulation Item", description: "", icon: "",
        chain: &[("label", "\"Simulation Item\""), ("sdna", "\"NodeSimulationItem\"")],
        properties: &[
            PropertyDef { identifier: "attribute_domain", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Attribute Domain", description: "Domain where the field is captured if it is not already an attribute-field", struct_type: None, enum_items: Some("rna_enum_attribute_domain_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<SimulationItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_GeometryNodeAttributeDomain_attribute_domain_itemf\"", chain: &[("items", "rna_enum_attribute_domain_items"), ("funcs", "nullptr, nullptr, \"rna_GeometryNodeAttributeDomain_attribute_domain_itemf\""), ("label", "\"Attribute Domain\""), ("description", "\"Domain where the field is captured if it is not already an attribute-field\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<SimulationItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"SimulationItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeGeometrySimulationOutputItems", base: None, defined_by: "rna_def_geo_simulation_state_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of simulation items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Items\""), ("description", "\"Collection of simulation items\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"SimulationStateItem\", \"SimulationItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"SimulationStateItem\", \"SimulationItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_simulation_output",
        sdna_from: Some(("NodeGeometrySimulationOutput", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometrySimulationOutput\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "state_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("SimulationStateItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"SimulationStateItem\""), ("label", "\"Items\""), ("srna", "\"NodeGeometrySimulationOutputItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("no_deg_update", ""), ("animatable", "false"), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item Index", description: "Index of the active item", struct_type: Some("SimulationStateItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<SimulationItemsAccessor>\", \"rna_Node_ItemArray_active_set<SimulationItemsAccessor>\"", chain: &[("struct_type", "\"SimulationStateItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<SimulationItemsAccessor>\", \"rna_Node_ItemArray_active_set<SimulationItemsAccessor>\""), ("editable", ""), ("no_deg_update", ""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("update", "NC_NODE")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_simulation_state_item", "brna"), ("rna_def_geo_simulation_state_items", "brna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_merge_layers",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "mode", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Mode", description: "Determines how to choose which layers are merged", struct_type: None, enum_items: Some("rna_enum_node_grease_pencil_merge_mode_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "\"rna_MergeLayers_mode_get\", \"rna_MergeLayers_mode_set\"", chain: &[("items", "rna_enum_node_grease_pencil_merge_mode_items"), ("label", "\"Mode\""), ("description", "\"Determines how to choose which layers are merged\""), ("funcs", "\"rna_MergeLayers_mode_get\", \"rna_MergeLayers_mode_set\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\""), ("deprecated", "\"Replaced by '.inputs[\\\"Mode\\\"]'.\", 503, 600")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_set_grease_pencil_color",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "mode", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Mode", description: "Set the color and opacity for strokes or fills", struct_type: None, enum_items: Some("rna_enum_node_grease_pencil_stroke_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "\"rna_SetGreasePencilColor_mode_get\", \"rna_SetGreasePencilColor_mode_set\"", chain: &[("items", "rna_enum_node_grease_pencil_stroke_type_items"), ("label", "\"Mode\""), ("description", "\"Set the color and opacity for strokes or fills\""), ("funcs", "\"rna_SetGreasePencilColor_mode_get\", \"rna_SetGreasePencilColor_mode_set\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\""), ("deprecated", "\"Replaced by '.inputs[\\\"Mode\\\"]'.\", 503, 600")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_set_grease_pencil_depth",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "depth_order", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Depth Order", description: "", struct_type: None, enum_items: Some("rna_enum_stroke_depth_order_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "\"rna_SetGreasePencilDepth_depth_order_get\", \"rna_SetGreasePencilDepth_depth_order_set\"", chain: &[("items", "rna_enum_stroke_depth_order_items"), ("label", "\"Depth Order\""), ("funcs", "\"rna_SetGreasePencilDepth_depth_order_get\", \"rna_SetGreasePencilDepth_depth_order_set\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\""), ("deprecated", "\"Replaced by '.inputs[\\\"Depth Order\\\"]'.\", 503, 600")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "RepeatItem", base: None, defined_by: "rna_def_geo_repeat_item",
        sdna_from: None, sdna: Some("NodeRepeatItem"), label: "Repeat Item", description: "", icon: "",
        chain: &[("label", "\"Repeat Item\""), ("sdna", "\"NodeRepeatItem\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"RepeatItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeGeometryRepeatOutputItems", base: None, defined_by: "rna_def_geo_repeat_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of repeat items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Items\""), ("description", "\"Collection of repeat items\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"RepeatItem\", \"RepeatItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"RepeatItem\", \"RepeatItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_repeat_output",
        sdna_from: Some(("NodeGeometryRepeatOutput", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryRepeatOutput\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "repeat_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("RepeatItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"RepeatItem\""), ("label", "\"Items\""), ("srna", "\"NodeGeometryRepeatOutputItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item Index", description: "Index of the active item", struct_type: Some("RepeatItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<RepeatItemsAccessor>\", \"rna_Node_ItemArray_active_set<RepeatItemsAccessor>\"", chain: &[("struct_type", "\"RepeatItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<RepeatItemsAccessor>\", \"rna_Node_ItemArray_active_set<RepeatItemsAccessor>\""), ("editable", ""), ("no_deg_update", ""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "inspection_index", kind: PropKind::Int, extra_args: "", sdna: None, label: "Inspection Index", description: "Iteration index that is used by inspection features like the viewer node or socket inspection", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("soft_range", "0, INT32_MAX"), ("label", "\"Inspection Index\""), ("description", "\"Iteration index that is used by inspection features like the viewer \" \"node or socket inspection\""), ("update", "NC_NODE, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_repeat_item", "brna"), ("rna_def_geo_repeat_items", "brna")],
    },
    StructDef {
        name: "NodeGeometryViewerItem", base: None, defined_by: "rna_def_geo_viewer_item",
        sdna_from: None, sdna: Some("NodeGeometryViewerItem"), label: "Viewer Item", description: "", icon: "",
        chain: &[("label", "\"Viewer Item\""), ("sdna", "\"NodeGeometryViewerItem\"")],
        properties: &[
            PropertyDef { identifier: "auto_remove", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_GEO_VIEWER_ITEM_FLAG_AUTO_REMOVE"), label: "Auto Remove", description: "Remove the item automatically when it is unlinked", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<GeoViewerItemsAccessor>\"", funcs: "", chain: &[("sdna", "\"flag\", NODE_GEO_VIEWER_ITEM_FLAG_AUTO_REMOVE"), ("no_deg_update", ""), ("animatable", "false"), ("label", "\"Auto Remove\""), ("description", "\"Remove the item automatically when it is unlinked\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<GeoViewerItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"GeoViewerItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeGeometryViewerItems", base: None, defined_by: "rna_def_geo_viewer_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of viewer items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Items\""), ("description", "\"Collection of viewer items\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeGeometryViewerItem\", \"GeoViewerItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeGeometryViewerItem\", \"GeoViewerItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "rna_def_geo_viewer",
        sdna_from: Some(("NodeGeometryViewer", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryViewer\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "ui_shortcut", kind: PropKind::Int, extra_args: "", sdna: Some("custom1"), label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "NODE_VIEWER_SHORTCUT_NONE", update: "NC_NODE | ND_DISPLAY", funcs: "nullptr, \"rna_Node_Viewer_shortcut_node_set\"", chain: &[("sdna", "\"custom1\""), ("funcs", "nullptr, \"rna_Node_Viewer_shortcut_node_set\""), ("animatable", "false"), ("override_ignore", ""), ("default_value", "NODE_VIEWER_SHORTCUT_NONE"), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "viewer_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Viewer Items", description: "", struct_type: Some("NodeGeometryViewerItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"NodeGeometryViewerItem\""), ("label", "\"Viewer Items\""), ("srna", "\"NodeGeometryViewerItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item", description: "", struct_type: Some("NodeGeometryViewerItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_Node_ItemArray_active_get<GeoViewerItemsAccessor>\", \"rna_Node_ItemArray_active_set<GeoViewerItemsAccessor>\"", chain: &[("struct_type", "\"NodeGeometryViewerItem\""), ("label", "\"Active Item\""), ("editable", ""), ("no_deg_update", ""), ("funcs", "\"rna_Node_ItemArray_active_get<GeoViewerItemsAccessor>\", \"rna_Node_ItemArray_active_set<GeoViewerItemsAccessor>\"")] },
            PropertyDef { identifier: "domain", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Domain", description: "Domain to evaluate fields on", struct_type: None, enum_items: Some("rna_enum_attribute_domain_with_auto_items"), range: None, soft_range: None, default_value: "int(bke::AttrDomainSelection::Auto)", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("items", "rna_enum_attribute_domain_with_auto_items"), ("default_value", "int(bke::AttrDomainSelection::Auto)"), ("animatable", "false"), ("label", "\"Domain\""), ("description", "\"Domain to evaluate fields on\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_viewer_item", "brna"), ("rna_def_geo_viewer_items", "brna")],
    },
    StructDef {
        name: "ForeachGeometryElementInputItem", base: None, defined_by: "rna_def_geo_foreach_geometry_element_input_item",
        sdna_from: None, sdna: Some("NodeForeachGeometryElementInputItem"), label: "For Each Geometry Element Item", description: "", icon: "",
        chain: &[("label", "\"For Each Geometry Element Item\""), ("sdna", "\"NodeForeachGeometryElementInputItem\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"ForeachGeometryElementInputItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeGeometryForeachGeometryElementInputItems", base: None, defined_by: "rna_def_geo_foreach_geometry_element_input_items",
        sdna_from: None, sdna: Some("bNode"), label: "Input Items", description: "Collection of input items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Input Items\""), ("description", "\"Collection of input items\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"ForeachGeometryElementInputItem\", \"ForeachGeometryElementInputItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"ForeachGeometryElementInputItem\", \"ForeachGeometryElementInputItemsAccessor\"")],
    },
    StructDef {
        name: "ForeachGeometryElementMainItem", base: None, defined_by: "rna_def_geo_foreach_geometry_element_main_item",
        sdna_from: None, sdna: Some("NodeForeachGeometryElementMainItem"), label: "For Each Geometry Element Item", description: "", icon: "",
        chain: &[("label", "\"For Each Geometry Element Item\""), ("sdna", "\"NodeForeachGeometryElementMainItem\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"ForeachGeometryElementMainItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeGeometryForeachGeometryElementMainItems", base: None, defined_by: "rna_def_geo_foreach_geometry_element_main_items",
        sdna_from: None, sdna: Some("bNode"), label: "Main Items", description: "Collection of main items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Main Items\""), ("description", "\"Collection of main items\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"ForeachGeometryElementMainItem\", \"ForeachGeometryElementMainItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"ForeachGeometryElementMainItem\", \"ForeachGeometryElementMainItemsAccessor\"")],
    },
    StructDef {
        name: "ForeachGeometryElementGenerationItem", base: None, defined_by: "rna_def_geo_foreach_geometry_element_generation_item",
        sdna_from: None, sdna: Some("NodeForeachGeometryElementGenerationItem"), label: "For Each Geometry Element Item", description: "", icon: "",
        chain: &[("label", "\"For Each Geometry Element Item\""), ("sdna", "\"NodeForeachGeometryElementGenerationItem\"")],
        properties: &[
            PropertyDef { identifier: "domain", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Domain", description: "Domain that the field is evaluated on", struct_type: None, enum_items: Some("rna_enum_attribute_domain_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<ForeachGeometryElementGenerationItemsAccessor>\"", funcs: "", chain: &[("label", "\"Domain\""), ("description", "\"Domain that the field is evaluated on\""), ("items", "rna_enum_attribute_domain_items"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<ForeachGeometryElementGenerationItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"ForeachGeometryElementGenerationItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeGeometryForeachGeometryElementGenerationItems", base: None, defined_by: "rna_def_geo_foreach_geometry_element_generation_items",
        sdna_from: None, sdna: Some("bNode"), label: "Generation Items", description: "Collection of generation items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Generation Items\""), ("description", "\"Collection of generation items\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"ForeachGeometryElementGenerationItem\", \"ForeachGeometryElementGenerationItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"ForeachGeometryElementGenerationItem\", \"ForeachGeometryElementGenerationItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_foreach_geometry_element_output",
        sdna_from: Some(("NodeGeometryForeachGeometryElementOutput", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryForeachGeometryElementOutput\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "input_items", kind: PropKind::Collection, extra_args: "", sdna: Some("input_items.items|\"input_items.items_num\""), label: "", description: "", struct_type: Some("ForeachGeometryElementInputItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"input_items.items\", \"input_items.items_num\""), ("struct_type", "\"ForeachGeometryElementInputItem\""), ("srna", "\"NodeGeometryForeachGeometryElementInputItems\"")] },
            PropertyDef { identifier: "main_items", kind: PropKind::Collection, extra_args: "", sdna: Some("main_items.items|\"main_items.items_num\""), label: "", description: "", struct_type: Some("ForeachGeometryElementMainItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"main_items.items\", \"main_items.items_num\""), ("struct_type", "\"ForeachGeometryElementMainItem\""), ("srna", "\"NodeGeometryForeachGeometryElementMainItems\"")] },
            PropertyDef { identifier: "generation_items", kind: PropKind::Collection, extra_args: "", sdna: Some("generation_items.items|\"generation_items.items_num\""), label: "", description: "", struct_type: Some("ForeachGeometryElementGenerationItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"generation_items.items\", \"generation_items.items_num\""), ("struct_type", "\"ForeachGeometryElementGenerationItem\""), ("srna", "\"NodeGeometryForeachGeometryElementGenerationItems\"")] },
            PropertyDef { identifier: "active_input_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("input_items.active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"input_items.active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_generation_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("generation_items.active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"generation_items.active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_main_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("main_items.active_index"), label: "Active Main Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"main_items.active_index\""), ("label", "\"Active Main Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "domain", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Domain", description: "Geometry domain that is iterated over", struct_type: None, enum_items: Some("rna_enum_attribute_domain_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Domain\""), ("description", "\"Geometry domain that is iterated over\""), ("items", "rna_enum_attribute_domain_items"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "inspection_index", kind: PropKind::Int, extra_args: "", sdna: None, label: "Inspection Index", description: "Iteration index that is used by inspection features like the viewer node or socket inspection", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("soft_range", "0, INT32_MAX"), ("label", "\"Inspection Index\""), ("description", "\"Iteration index that is used by inspection features like the viewer \" \"node or socket inspection\""), ("update", "NC_NODE, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_foreach_geometry_element_input_item", "brna"), ("rna_def_geo_foreach_geometry_element_input_items", "brna"), ("rna_def_geo_foreach_geometry_element_main_item", "brna"), ("rna_def_geo_foreach_geometry_element_main_items", "brna"), ("rna_def_geo_foreach_geometry_element_generation_items", "brna"), ("rna_def_geo_foreach_geometry_element_generation_item", "brna")],
    },
    StructDef {
        name: "NodeGeometryCaptureAttributeItem", base: None, defined_by: "rna_def_geo_capture_attribute_item",
        sdna_from: None, sdna: Some("NodeGeometryAttributeCaptureItem"), label: "Capture Attribute Item", description: "", icon: "",
        chain: &[("label", "\"Capture Attribute Item\""), ("sdna", "\"NodeGeometryAttributeCaptureItem\"")],
        properties: &[
            PropertyDef { identifier: "data_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Data Type", description: "", struct_type: None, enum_items: Some("rna_enum_attribute_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<CaptureAttributeItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_NodeGeometryCaptureAttributeItem_data_type_itemf\"", chain: &[("items", "rna_enum_attribute_type_items"), ("funcs", "nullptr, nullptr, \"rna_NodeGeometryCaptureAttributeItem_data_type_itemf\""), ("label", "\"Data Type\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<CaptureAttributeItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"CaptureAttributeItemsAccessor\", false")],
    },
    StructDef {
        name: "NodeGeometryCaptureAttributeItems", base: None, defined_by: "rna_def_geo_capture_attribute_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of capture attribute items", icon: "",
        chain: &[("label", "\"Items\""), ("description", "\"Collection of capture attribute items\""), ("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeGeometryCaptureAttributeItem\", \"CaptureAttributeItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeGeometryCaptureAttributeItem\", \"CaptureAttributeItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "rna_def_geo_capture_attribute",
        sdna_from: Some(("NodeGeometryAttributeCapture", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryAttributeCapture\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "capture_items", kind: PropKind::Collection, extra_args: "", sdna: Some("capture_items|\"capture_items_num\""), label: "Items", description: "", struct_type: Some("NodeGeometryCaptureAttributeItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"capture_items\", \"capture_items_num\""), ("struct_type", "\"NodeGeometryCaptureAttributeItem\""), ("label", "\"Items\""), ("srna", "\"NodeGeometryCaptureAttributeItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item Index", description: "Index of the active item", struct_type: Some("NodeGeometryCaptureAttributeItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<CaptureAttributeItemsAccessor>\", \"rna_Node_ItemArray_active_set<CaptureAttributeItemsAccessor>\"", chain: &[("struct_type", "\"NodeGeometryCaptureAttributeItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<CaptureAttributeItemsAccessor>\", \"rna_Node_ItemArray_active_set<CaptureAttributeItemsAccessor>\""), ("editable", ""), ("no_deg_update", ""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "domain", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Domain", description: "Which domain to store the data in", struct_type: None, enum_items: Some("rna_enum_attribute_domain_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "nullptr, nullptr, \"rna_GeometryNodeAttributeDomain_attribute_domain_itemf\"", chain: &[("label", "\"Domain\""), ("description", "\"Which domain to store the data in\""), ("items", "rna_enum_attribute_domain_items"), ("funcs", "nullptr, nullptr, \"rna_GeometryNodeAttributeDomain_attribute_domain_itemf\""), ("update", "NC_NODE, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_capture_attribute_item", "brna"), ("rna_def_geo_capture_attribute_items", "brna")],
    },
    StructDef {
        name: "NodeGeometryBakeItem", base: None, defined_by: "rna_def_geo_bake_item",
        sdna_from: None, sdna: None, label: "Bake Item", description: "", icon: "",
        chain: &[("label", "\"Bake Item\"")],
        properties: &[
            PropertyDef { identifier: "attribute_domain", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Attribute Domain", description: "Domain where the field is captured if it is not already an attribute-field", struct_type: None, enum_items: Some("rna_enum_attribute_domain_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<BakeItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_GeometryNodeAttributeDomain_attribute_domain_itemf\"", chain: &[("items", "rna_enum_attribute_domain_items"), ("funcs", "nullptr, nullptr, \"rna_GeometryNodeAttributeDomain_attribute_domain_itemf\""), ("label", "\"Attribute Domain\""), ("description", "\"Domain where the field is captured if it is not already an attribute-field\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<BakeItemsAccessor>\"")] },
            PropertyDef { identifier: "is_attribute", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|GEO_NODE_BAKE_ITEM_IS_ATTRIBUTE"), label: "Is Attribute", description: "Bake item is an attribute stored on a geometry", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<BakeItemsAccessor>\"", funcs: "", chain: &[("sdna", "\"flag\", GEO_NODE_BAKE_ITEM_IS_ATTRIBUTE"), ("label", "\"Is Attribute\""), ("description", "\"Bake item is an attribute stored on a geometry\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<BakeItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"BakeItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeGeometryBakeItems", base: None, defined_by: "rna_def_geo_bake_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of bake items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Items\""), ("description", "\"Collection of bake items\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeGeometryBakeItem\", \"BakeItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeGeometryBakeItem\", \"BakeItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "rna_def_geo_bake",
        sdna_from: Some(("NodeGeometryBake", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryBake\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "bake_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("NodeGeometryBakeItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"NodeGeometryBakeItem\""), ("label", "\"Items\""), ("srna", "\"NodeGeometryBakeItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item Index", description: "Index of the active item", struct_type: Some("NodeGeometryBakeItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<BakeItemsAccessor>\", \"rna_Node_ItemArray_active_set<BakeItemsAccessor>\"", chain: &[("struct_type", "\"NodeGeometryBakeItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<BakeItemsAccessor>\", \"rna_Node_ItemArray_active_set<BakeItemsAccessor>\""), ("editable", ""), ("no_deg_update", ""), ("animatable", "false"), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("update", "NC_NODE")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_bake_item", "brna"), ("rna_def_geo_bake_items", "brna")],
    },
    StructDef {
        name: "NodeGeometryRasterizePointsItem", base: None, defined_by: "rna_def_rasterize_points_item",
        sdna_from: None, sdna: Some("NodeGeometryRasterizePointsItem"), label: "Rasterize Points Item", description: "", icon: "",
        chain: &[("label", "\"Rasterize Points Item\""), ("sdna", "\"NodeGeometryRasterizePointsItem\"")],
        properties: &[
            PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<RasterizePointsItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_Node_ItemArray_item_name_set<RasterizePointsItemsAccessor>\"", chain: &[("funcs", "nullptr, nullptr, \"rna_Node_ItemArray_item_name_set<RasterizePointsItemsAccessor>\""), ("label", "\"Name\""), ("name_property", ""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<RasterizePointsItemsAccessor>\"")] },
            PropertyDef { identifier: "type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Type", description: "", struct_type: None, enum_items: Some("type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<RasterizePointsItemsAccessor>\"", funcs: "", chain: &[("items", "type_items"), ("label", "\"Type\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<RasterizePointsItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeGeometryRasterizePointsItems", base: None, defined_by: "rna_def_geo_rasterize_points_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of grid items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Items\""), ("description", "\"Collection of grid items\"")],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "new", callback: "rna_NodeGeometryRasterizePointsItems_new", description: "Add an a new point attribute item", chain: &[("description", "\"Add an a new point attribute item\""), ("use_self_id", ""), ("use_main", "")], params: &[
                PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Name\""), ("maxlength", "MAX_NAME"), ("required", "")] },
                PropertyDef { identifier: "item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Item", description: "New item", struct_type: Some("NodeGeometryRasterizePointsItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeGeometryRasterizePointsItem\""), ("label", "\"Item\""), ("description", "\"New item\""), ("never_null", ""), ("function_return", "")] },
            ] },
        ],
        helper_calls: &[("rna_def_node_item_array_common_functions", "srna, \"NodeGeometryRasterizePointsItem\", \"RasterizePointsItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_rasterize_points",
        sdna_from: Some(("NodeGeometryRasterizePoints", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryRasterizePoints\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "rasterize_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("NodeGeometryRasterizePointsItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"NodeGeometryRasterizePointsItem\""), ("label", "\"Items\""), ("srna", "\"NodeGeometryRasterizePointsItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item Index", description: "Index of the active item", struct_type: Some("NodeGeometryRasterizePointsItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<RasterizePointsItemsAccessor>\", \"rna_Node_ItemArray_active_set<RasterizePointsItemsAccessor>\"", chain: &[("struct_type", "\"NodeGeometryRasterizePointsItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<RasterizePointsItemsAccessor>\", \"rna_Node_ItemArray_active_set<RasterizePointsItemsAccessor>\""), ("editable", ""), ("no_deg_update", ""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("update", "NC_NODE")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_rasterize_points_item", "brna"), ("rna_def_geo_rasterize_points_items", "brna")],
    },
    StructDef {
        name: "IndexSwitchItem", base: None, defined_by: "rna_def_index_switch_item",
        sdna_from: None, sdna: Some("IndexSwitchItem"), label: "Index Switch Item", description: "", icon: "",
        chain: &[("label", "\"Index Switch Item\""), ("sdna", "\"IndexSwitchItem\"")],
        properties: &[
            PropertyDef { identifier: "identifier", kind: PropKind::Int, extra_args: "", sdna: None, label: "Identifier", description: "Consistent identifier used for the item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("soft_range", "0, INT32_MAX"), ("label", "\"Identifier\""), ("description", "\"Consistent identifier used for the item\""), ("editable", "false"), ("update", "NC_NODE, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeIndexSwitchItems", base: None, defined_by: "rna_def_geo_index_switch_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of index_switch items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Items\""), ("description", "\"Collection of index_switch items\"")],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "new", callback: "rna_NodeIndexSwitchItems_new", description: "Add an item at the end", chain: &[("description", "\"Add an item at the end\""), ("use_self_id", ""), ("use_main", "")], params: &[
                PropertyDef { identifier: "item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Item", description: "New item", struct_type: Some("IndexSwitchItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"IndexSwitchItem\""), ("label", "\"Item\""), ("description", "\"New item\""), ("never_null", ""), ("function_return", "")] },
            ] },
        ],
        helper_calls: &[("rna_def_node_item_array_common_functions", "srna, \"IndexSwitchItem\", \"IndexSwitchItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_index_switch",
        sdna_from: Some(("NodeIndexSwitch", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeIndexSwitch\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "index_switch_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("IndexSwitchItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"IndexSwitchItem\""), ("label", "\"Items\""), ("srna", "\"NodeIndexSwitchItems\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_index_switch_item", "brna"), ("rna_def_geo_index_switch_items", "brna")],
    },
    StructDef {
        name: "CombineListItem", base: None, defined_by: "rna_def_combine_list_item",
        sdna_from: None, sdna: Some("CombineListItem"), label: "Combine List Item", description: "", icon: "",
        chain: &[("label", "\"Combine List Item\""), ("sdna", "\"CombineListItem\"")],
        properties: &[
            PropertyDef { identifier: "identifier", kind: PropKind::Int, extra_args: "", sdna: None, label: "Identifier", description: "Consistent identifier used for the item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("soft_range", "0, INT32_MAX"), ("label", "\"Identifier\""), ("description", "\"Consistent identifier used for the item\""), ("editable", "false"), ("update", "NC_NODE, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeCombineListItems", base: None, defined_by: "rna_def_geo_combine_list_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of combine list items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Items\""), ("description", "\"Collection of combine list items\"")],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "new", callback: "rna_NodeCombineListItems_new", description: "Add an item at the end", chain: &[("description", "\"Add an item at the end\""), ("use_self_id", ""), ("use_main", "")], params: &[
                PropertyDef { identifier: "item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Item", description: "New item", struct_type: Some("CombineListItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"CombineListItem\""), ("label", "\"Item\""), ("description", "\"New item\""), ("function_return", "")] },
            ] },
        ],
        helper_calls: &[("rna_def_node_item_array_common_functions", "srna, \"CombineListItem\", \"CombineListItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_combine_list",
        sdna_from: Some(("NodeCombineList", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeCombineList\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "combine_list_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("CombineListItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"CombineListItem\""), ("label", "\"Items\""), ("srna", "\"NodeCombineListItems\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_combine_list_item", "brna"), ("rna_def_geo_combine_list_items", "brna")],
    },
    StructDef {
        name: "GeometryNodeFieldToGridItem", base: None, defined_by: "rna_def_geo_field_to_grid_item",
        sdna_from: None, sdna: Some("GeometryNodeFieldToGridItem"), label: "Field to Grid Item", description: "", icon: "",
        chain: &[("label", "\"Field to Grid Item\""), ("sdna", "\"GeometryNodeFieldToGridItem\"")],
        properties: &[
            PropertyDef { identifier: "data_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Data Type", description: "", struct_type: None, enum_items: Some("rna_enum_node_socket_data_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<FieldToGridItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_NodeFieldToGridItem_data_type_itemf\"", chain: &[("items", "rna_enum_node_socket_data_type_items"), ("funcs", "nullptr, nullptr, \"rna_NodeFieldToGridItem_data_type_itemf\""), ("label", "\"Data Type\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<FieldToGridItemsAccessor>\"")] },
            PropertyDef { identifier: "identifier", kind: PropKind::Int, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("editable", "false")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"FieldToGridItemsAccessor\", false")],
    },
    StructDef {
        name: "GeometryNodeFieldToGridItems", base: None, defined_by: "rna_def_geo_field_to_grid_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of field to grid items", icon: "",
        chain: &[("label", "\"Items\""), ("description", "\"Collection of field to grid items\""), ("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"GeometryNodeFieldToGridItem\", \"FieldToGridItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"GeometryNodeFieldToGridItem\", \"FieldToGridItemsAccessor\"")],
    },
    StructDef {
        name: "GeometryNodeClosureToListItem", base: None, defined_by: "rna_def_geo_closure_to_list_item",
        sdna_from: None, sdna: Some("GeometryNodeClosureToListItem"), label: "Closure to List Item", description: "", icon: "",
        chain: &[("label", "\"Closure to List Item\""), ("sdna", "\"GeometryNodeClosureToListItem\"")],
        properties: &[
            PropertyDef { identifier: "structure_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: Some("rna_enum_node_socket_structure_type_items"), range: None, soft_range: None, default_value: "", update: "", funcs: "nullptr, nullptr, \"rna_GeometryNodeClosureToListItem_structure_type_itemf\"", chain: &[("items", "rna_enum_node_socket_structure_type_items"), ("funcs", "nullptr, nullptr, \"rna_GeometryNodeClosureToListItem_structure_type_itemf\"")] },
            PropertyDef { identifier: "identifier", kind: PropKind::Int, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("editable", "false")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"ClosureToListItemsAccessor\", true")],
    },
    StructDef {
        name: "GeometryNodeClosureToListItems", base: None, defined_by: "rna_def_geo_closure_to_list_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of closure to list items", icon: "",
        chain: &[("label", "\"Items\""), ("description", "\"Collection of closure to list items\""), ("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"GeometryNodeClosureToListItem\", \"ClosureToListItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"GeometryNodeClosureToListItem\", \"ClosureToListItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_closure_to_list",
        sdna_from: Some(("GeometryNodeClosureToList", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"GeometryNodeClosureToList\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "list_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("GeometryNodeClosureToListItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"GeometryNodeClosureToListItem\""), ("label", "\"Items\""), ("srna", "\"GeometryNodeClosureToListItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item Index", description: "Index of the active item", struct_type: Some("GeometryNodeClosureToListItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<ClosureToListItemsAccessor>\", \"rna_Node_ItemArray_active_set<ClosureToListItemsAccessor>\"", chain: &[("struct_type", "\"GeometryNodeClosureToListItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<ClosureToListItemsAccessor>\", \"rna_Node_ItemArray_active_set<ClosureToListItemsAccessor>\""), ("editable", ""), ("no_deg_update", ""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("update", "NC_NODE")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_closure_to_list_item", "brna"), ("rna_def_geo_closure_to_list_items", "brna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_field_to_grid",
        sdna_from: Some(("GeometryNodeFieldToGrid", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"GeometryNodeFieldToGrid\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "grid_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("GeometryNodeFieldToGridItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"GeometryNodeFieldToGridItem\""), ("label", "\"Items\""), ("srna", "\"GeometryNodeFieldToGridItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item Index", description: "Index of the active item", struct_type: Some("GeometryNodeFieldToGridItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<FieldToGridItemsAccessor>\", \"rna_Node_ItemArray_active_set<FieldToGridItemsAccessor>\"", chain: &[("struct_type", "\"GeometryNodeFieldToGridItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<FieldToGridItemsAccessor>\", \"rna_Node_ItemArray_active_set<FieldToGridItemsAccessor>\""), ("editable", ""), ("no_deg_update", ""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "data_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Data Type", description: "Data type for topology grid", struct_type: None, enum_items: Some("rna_enum_node_socket_data_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "nullptr, nullptr, \"rna_NodeFieldToGridItem_data_type_itemf\"", chain: &[("items", "rna_enum_node_socket_data_type_items"), ("funcs", "nullptr, nullptr, \"rna_NodeFieldToGridItem_data_type_itemf\""), ("label", "\"Data Type\""), ("description", "\"Data type for topology grid\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_field_to_grid_item", "brna"), ("rna_def_geo_field_to_grid_items", "brna")],
    },
    StructDef {
        name: "GeometryNodeFieldToListItem", base: None, defined_by: "rna_def_geo_field_to_list_item",
        sdna_from: None, sdna: Some("GeometryNodeFieldToListItem"), label: "Field to List Item", description: "", icon: "",
        chain: &[("label", "\"Field to List Item\""), ("sdna", "\"GeometryNodeFieldToListItem\"")],
        properties: &[
            PropertyDef { identifier: "identifier", kind: PropKind::Int, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("editable", "false")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"FieldToListItemsAccessor\", true")],
    },
    StructDef {
        name: "GeometryNodeFieldToListItems", base: None, defined_by: "rna_def_geo_field_to_list_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of field to list items", icon: "",
        chain: &[("label", "\"Items\""), ("description", "\"Collection of field to list items\""), ("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"GeometryNodeFieldToListItem\", \"FieldToListItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"GeometryNodeFieldToListItem\", \"FieldToListItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_field_to_list",
        sdna_from: Some(("GeometryNodeFieldToList", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"GeometryNodeFieldToList\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "list_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("GeometryNodeFieldToListItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"GeometryNodeFieldToListItem\""), ("label", "\"Items\""), ("srna", "\"GeometryNodeFieldToListItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item Index", description: "Index of the active item", struct_type: Some("GeometryNodeFieldToListItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<FieldToListItemsAccessor>\", \"rna_Node_ItemArray_active_set<FieldToListItemsAccessor>\"", chain: &[("struct_type", "\"GeometryNodeFieldToListItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<FieldToListItemsAccessor>\", \"rna_Node_ItemArray_active_set<FieldToListItemsAccessor>\""), ("editable", ""), ("no_deg_update", ""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("update", "NC_NODE")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_field_to_list_item", "brna"), ("rna_def_geo_field_to_list_items", "brna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_curve_handle_type_selection",
        sdna_from: Some(("NodeGeometryCurveSelectHandles", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometryCurveSelectHandles\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "handle_type", kind: PropKind::Enum, extra_args: "", sdna: Some("handle_type"), label: "Handle Type", description: "", struct_type: None, enum_items: Some("rna_node_geometry_curve_handle_type_items"), range: None, soft_range: None, default_value: "GEO_NODE_CURVE_HANDLE_AUTO", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("sdna", "\"handle_type\""), ("label", "\"Handle Type\""), ("items", "rna_node_geometry_curve_handle_type_items"), ("default_value", "GEO_NODE_CURVE_HANDLE_AUTO"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
            PropertyDef { identifier: "mode", kind: PropKind::EnumFlag, extra_args: "", sdna: None, label: "Mode", description: "Whether to check the type of left and right handles", struct_type: None, enum_items: Some("rna_enum_node_geometry_curve_handle_side_items"), range: None, soft_range: None, default_value: "GEO_NODE_CURVE_HANDLE_LEFT | GEO_NODE_CURVE_HANDLE_RIGHT", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("items", "rna_enum_node_geometry_curve_handle_side_items"), ("default_value", "GEO_NODE_CURVE_HANDLE_LEFT | GEO_NODE_CURVE_HANDLE_RIGHT"), ("label", "\"Mode\""), ("description", "\"Whether to check the type of left and right handles\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_sample_index",
        sdna_from: Some(("NodeGeometrySampleIndex", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeGeometrySampleIndex\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "data_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Data Type", description: "", struct_type: None, enum_items: Some("rna_enum_attribute_type_items"), range: None, soft_range: None, default_value: "CD_PROP_FLOAT", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "nullptr, nullptr, \"rna_GeometryNodeAttributeType_type_with_socket_itemf\"", chain: &[("items", "rna_enum_attribute_type_items"), ("funcs", "nullptr, nullptr, \"rna_GeometryNodeAttributeType_type_with_socket_itemf\""), ("default_value", "CD_PROP_FLOAT"), ("label", "\"Data Type\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
            PropertyDef { identifier: "domain", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Domain", description: "", struct_type: None, enum_items: Some("rna_enum_attribute_domain_items"), range: None, soft_range: None, default_value: "int(bke::AttrDomain::Point)", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "nullptr, nullptr, \"rna_GeometryNodeAttributeDomain_attribute_domain_itemf\"", chain: &[("items", "rna_enum_attribute_domain_items"), ("funcs", "nullptr, nullptr, \"rna_GeometryNodeAttributeDomain_attribute_domain_itemf\""), ("default_value", "int(bke::AttrDomain::Point)"), ("label", "\"Domain\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "clamp", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Clamp", description: "Clamp the indices to the size of the attribute domain instead of outputting a default value for invalid indices", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("label", "\"Clamp\""), ("description", "\"Clamp the indices to the size of the attribute domain instead of \" \"outputting a default value for invalid indices\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_input_material",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "material", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Material", description: "", struct_type: Some("Material"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"Material\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"Material\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_input_collection",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "collection", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Collection", description: "", struct_type: Some("Collection"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"Collection\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"Collection\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_input_font",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "font", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Font", description: "", struct_type: Some("VectorFont"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"VectorFont\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"Font\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_input_normal",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "legacy_corner_normals", kind: PropKind::Bool, extra_args: "", sdna: Some("custom1|1"), label: "Flat Corner Normals", description: "Always use face normals for the face corner domain, matching old behavior of the node", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\", 1"), ("label", "\"Flat Corner Normals\""), ("description", "\"Always use face normals for the face corner domain, matching old behavior of the node\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_input_object",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "object", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Object", description: "", struct_type: Some("Object"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"Object\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"Object\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_input_sound",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "sound", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Sound", description: "", struct_type: Some("Sound"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"Sound\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"Sound\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_image",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "image", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Image", description: "", struct_type: Some("Image"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"", chain: &[("sdna", "\"id\""), ("struct_type", "\"Image\""), ("editable", ""), ("id_refcount", ""), ("label", "\"Image\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\""), ("funcs", "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeEnumItem", base: None, defined_by: "rna_def_geo_menu_switch_item",
        sdna_from: None, sdna: None, label: "Enum Item", description: "", icon: "",
        chain: &[("label", "\"Enum Item\"")],
        properties: &[
            PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<MenuSwitchItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_Node_ItemArray_item_name_set<MenuSwitchItemsAccessor>\"", chain: &[("funcs", "nullptr, nullptr, \"rna_Node_ItemArray_item_name_set<MenuSwitchItemsAccessor>\""), ("label", "\"Name\""), ("name_property", ""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<MenuSwitchItemsAccessor>\"")] },
            PropertyDef { identifier: "description", kind: PropKind::String, extra_args: "", sdna: Some("description"), label: "Description", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<MenuSwitchItemsAccessor>\"", funcs: "", chain: &[("sdna", "\"description\""), ("label", "\"Description\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<MenuSwitchItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeMenuSwitchItems", base: None, defined_by: "rna_def_geo_menu_switch_items",
        sdna_from: None, sdna: Some("bNode"), label: "Enum Definition Items", description: "Collection of items that make up an enum", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Enum Definition Items\""), ("description", "\"Collection of items that make up an enum\"")],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "new", callback: "rna_NodeMenuSwitchItems_new", description: "Add an a new enum item", chain: &[("description", "\"Add an a new enum item\""), ("use_self_id", ""), ("use_main", "")], params: &[
                PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Name\""), ("maxlength", "MAX_NAME"), ("required", "")] },
                PropertyDef { identifier: "item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Item", description: "New item", struct_type: Some("NodeEnumItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeEnumItem\""), ("label", "\"Item\""), ("description", "\"New item\""), ("never_null", ""), ("function_return", "")] },
            ] },
        ],
        helper_calls: &[("rna_def_node_item_array_common_functions", "srna, \"NodeEnumItem\", \"MenuSwitchItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_geo_menu_switch",
        sdna_from: Some(("NodeMenuSwitch", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeMenuSwitch\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "enum_items", kind: PropKind::Collection, extra_args: "", sdna: Some("enum_definition.items_array|\"enum_definition.items_num\""), label: "Items", description: "", struct_type: Some("NodeEnumItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"enum_definition.items_array\", \"enum_definition.items_num\""), ("struct_type", "\"NodeEnumItem\""), ("label", "\"Items\""), ("srna", "\"NodeMenuSwitchItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("enum_definition.active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"enum_definition.active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Item", description: "Active item", struct_type: Some("NodeEnumItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "\"rna_Node_ItemArray_active_get<MenuSwitchItemsAccessor>\", \"rna_Node_ItemArray_active_set<MenuSwitchItemsAccessor>\"", chain: &[("struct_type", "\"NodeEnumItem\""), ("funcs", "\"rna_Node_ItemArray_active_get<MenuSwitchItemsAccessor>\", \"rna_Node_ItemArray_active_set<MenuSwitchItemsAccessor>\""), ("editable", ""), ("label", "\"Active Item\""), ("description", "\"Active item\""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "enum_definition", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Enum Definition (deprecated)", description: "The enum definition can now be accessed directly on the node. This exists for backward compatibility.", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeMenuSwitch_enum_definition_get\"", chain: &[("struct_type", "\"Node\""), ("funcs", "\"rna_NodeMenuSwitch_enum_definition_get\""), ("override_no_comparison", ""), ("label", "\"Enum Definition (deprecated)\""), ("description", "\"The enum definition can now be accessed directly on the node. This \" \"exists for backward compatibility.\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_geo_menu_switch_item", "brna"), ("rna_def_geo_menu_switch_items", "brna")],
    },
];
pub const REGISTRATIONS: &[Registration] = &[
    Registration { base: "GeometryNode", struct_name: "GeometryNodeAccumulateField", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeAttributeDomainSize", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeAttributeStatistic", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeBake", define_fn: Some("rna_def_geo_bake") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeBlurAttribute", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeBoneInfo", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeBoundBox", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCameraInfo", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCaptureAttribute", define_fn: Some("rna_def_geo_capture_attribute") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeClosureToList", define_fn: Some("def_geo_closure_to_list") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeClusterByConnected", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeClusterByDistance", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCollectionChildren", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCollectionInfo", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeConstructCurves", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeConvexHull", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCornersOfEdge", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCornersOfFace", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCornersOfVertex", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCubeGridTopology", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveArc", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveEndpointSelection", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveHandleTypeSelection", define_fn: Some("def_geo_curve_handle_type_selection") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveLength", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveOfPoint", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurvePrimitiveBezierSegment", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurvePrimitiveCircle", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurvePrimitiveLine", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurvePrimitiveQuadrilateral", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveQuadraticBezier", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveSetHandles", define_fn: Some("def_geo_curve_set_handle_type") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveSpiral", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveSplineType", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveStar", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurvesToGreasePencil", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveToMesh", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCurveToPoints", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeDeformCurvesOnSurface", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeDelaunayTriangulation", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeDeleteGeometry", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeDistributePointsInGrid", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeDistributePointsInVolume", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeDistributePointsOnFaces", define_fn: Some("def_geo_distribute_points_on_faces") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeDualMesh", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeDuplicateElements", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeEdgePathsToCurves", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeEdgePathsToSelection", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeEdgesOfCorner", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeEdgesOfVertex", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeEdgesToFaceGroups", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeExtrudeMesh", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFaceOfCorner", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFieldAtIndex", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFieldAverage", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFieldMinAndMax", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFieldOnDomain", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFieldToGrid", define_fn: Some("def_geo_field_to_grid") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFieldToList", define_fn: Some("def_geo_field_to_list") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFieldVariance", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFillCurve", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFilletCurve", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFilterList", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeFlipFaces", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeForeachGeometryElementInput", define_fn: Some("def_geo_foreach_geometry_element_input") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeForeachGeometryElementOutput", define_fn: Some("def_geo_foreach_geometry_element_output") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGeometryToInstance", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGetAttributeNames", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGetBoneNames", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGetGeometryBundle", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGetGeometryComponent", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGetGridNames", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGetNamedGrid", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGizmoDial", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGizmoLinear", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGizmoTransform", define_fn: Some("rna_def_geo_gizmo_transform") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGreasePencilColor", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGreasePencilDrawTime", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGreasePencilFillID", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGreasePencilOpacity", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGreasePencilMaterialInfo", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGreasePencilStrokeSoftness", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGreasePencilStrokeVisibility", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGreasePencilToCurves", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridAdvect", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridCurl", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridDeactivateVoxels", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridDilateAndErode", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridDivergence", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridGradient", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridInfo", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridLaplacian", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridMean", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridMedian", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridPrune", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridClip", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridSolvePoisson", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridToMesh", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridToPoints", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridTopologyBoolean", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGridVoxelize", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeImageInfo", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeImageTexture", define_fn: Some("def_geo_image_texture") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeImportCSV", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeImportOBJ", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeImportPLY", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeImportSPZ", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeImportSTL", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeImportText", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeImportVDB", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeIndexOfNearest", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCombineList", define_fn: Some("def_geo_combine_list") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeIndexSwitch", define_fn: Some("def_geo_index_switch") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputActiveCamera", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputCollection", define_fn: Some("def_geo_input_collection") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputCurveHandlePositions", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputCurveTilt", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputEdgeSmooth", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputFont", define_fn: Some("def_geo_input_font") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputID", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputImage", define_fn: Some("def_geo_image") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputIndex", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputInstanceBounds", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputInstanceReference", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputInstanceRotation", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputInstanceScale", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMaterial", define_fn: Some("def_geo_input_material") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMaterialIndex", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMeshEdgeAngle", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMeshEdgeNeighbors", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMeshEdgeVertices", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMeshFaceArea", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMeshFaceIsPlanar", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMeshFaceNeighbors", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMeshIsland", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputMeshVertexNeighbors", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputNamedAttribute", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputNamedLayerSelection", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputNormal", define_fn: Some("def_geo_input_normal") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputObject", define_fn: Some("def_geo_input_object") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputPosition", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputRadius", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputSceneTime", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputShadeSmooth", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputShortestEdgePaths", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputSound", define_fn: Some("def_geo_input_sound") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputSplineCyclic", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputSplineResolution", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputTangent", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInputVoxelIndex", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInstanceOnPoints", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInstancesToPoints", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInstanceTransform", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeInterpolateCurves", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeIsViewport", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeJoinGeometry", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeListGetItem", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeListLength", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGeometryMaterials", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMaterialSelection", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMenuSwitch", define_fn: Some("def_geo_menu_switch") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMergeByDistance", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMergeLayers", define_fn: Some("def_geo_merge_layers") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMergePoints", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshBevel", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshBoolean", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshCircle", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshCone", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshCube", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshCylinder", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshFaceSetBoundaries", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshGrid", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshIcoSphere", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshLine", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshToCurve", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshToDensityGrid", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshToPoints", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshToSDFGrid", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshToVolume", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeMeshUVSphere", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeNURBSOrder", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeNURBSWeight", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeObjectInfo", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeOffsetCornerInFace", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeOffsetPointInCurve", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodePoints", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodePointsOfCurve", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodePointsSetType", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodePointsToCurves", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodePointsToSDFGrid", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodePointsToVertices", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodePointsToVolume", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeProximity", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeRasterizePoints", define_fn: Some("def_geo_rasterize_points") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeRaycast", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeRealizeInstances", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeRemoveAttribute", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeRenameAttribute", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeRepeatInput", define_fn: Some("def_geo_repeat_input") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeRepeatOutput", define_fn: Some("def_geo_repeat_output") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeReplaceMaterial", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeResampleCurve", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeReverseCurve", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeRotateInstances", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSampleCurve", define_fn: Some("def_geo_curve_sample") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSampleGrid", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSampleGridIndex", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSampleIndex", define_fn: Some("def_geo_sample_index") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSampleNearest", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSampleNearestSurface", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSampleSoundFrequencies", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSampleUVSurface", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeScaleElements", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeScaleInstances", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSDFGridBoolean", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSDFGridFillet", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSDFGridLaplacian", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSDFGridMean", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSDFGridMeanCurvature", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSDFGridMedian", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSDFGridOffset", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSelfObject", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSeparateComponents", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSeparateGeometry", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetCurveHandlePositions", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetCurveNormal", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetCurveRadius", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetCurveTilt", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetGeometryBundle", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetGeometryName", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetGreasePencilColor", define_fn: Some("def_geo_set_grease_pencil_color") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetGreasePencilDepth", define_fn: Some("def_geo_set_grease_pencil_depth") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetGreasePencilSoftness", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetGridBackground", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetGridTransform", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetID", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetInstanceTransform", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetMaterial", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetMaterialIndex", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetMeshNormal", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetNURBSOrder", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetNURBSWeight", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetPointRadius", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetPosition", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetShadeSmooth", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetSplineCyclic", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSetSplineResolution", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSimulationInput", define_fn: Some("def_geo_simulation_input") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSimulationOutput", define_fn: Some("def_geo_simulation_output") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSortElements", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSortList", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSoundInfo", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSplineLength", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSplineParameter", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSplitEdges", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSplitToInstances", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeStoreNamedAttribute", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeStoreNamedGrid", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeStringJoin", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeStringToCurves", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSubdivideCurve", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSubdivideMesh", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSubdivisionSurface", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeSwitch", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeTagFilter", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeTool3DCursor", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeToolActiveElement", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeToolFaceSet", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeToolMousePosition", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeToolSelection", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeToolSetFaceSet", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeToolSetSelection", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeTransform", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeTranslateInstances", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeTransferAttributes", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeTriangulate", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeTrimCurve", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeUVPackIslands", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeUVTangent", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeUVUnwrap", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeVertexOfCorner", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeViewer", define_fn: Some("rna_def_geo_viewer") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeViewportTransform", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeVolumeCube", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeVolumeToMesh", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeWarning", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeXPBDSolver", define_fn: None },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeGroup", define_fn: Some("def_group") },
];

// ---------------------------------------------------------------------------
// Runtime callbacks (the RNA_RUNTIME half of the original file), ported over
// local stand-in types. Update tagging / notifiers / invariant enforcement
// have no local equivalent and are recorded as events on the model instead.
// ---------------------------------------------------------------------------

/// CustomData property types (DNA_customdata_types.h).
pub mod cd_prop {
    pub const FLOAT: i64 = 10;
    pub const INT32: i64 = 11;
    pub const BYTE_COLOR: i64 = 17;
    pub const FLOAT4X4: i64 = 20;
    pub const COLOR: i64 = 47;
    pub const FLOAT3: i64 = 48;
    pub const FLOAT2: i64 = 49;
    pub const BOOL: i64 = 50;
    pub const QUATERNION: i64 = 52;
}

pub const NTREE_GEOMETRY: i64 = 3;

/// NodeSocketInterfaceStructureType (DNA_node_tree_interface_types.h).
pub mod structure_type {
    pub const AUTO: i64 = 0;
    pub const SINGLE: i64 = 1;
    pub const DYNAMIC: i64 = 2;
    pub const FIELD: i64 = 3;
    pub const GRID: i64 = 4;
    pub const LIST: i64 = 5;
}

pub fn generic_attribute_type_supported(item: &EnumItem) -> bool {
    matches!(
        item.value,
        cd_prop::FLOAT
            | cd_prop::FLOAT2
            | cd_prop::FLOAT3
            | cd_prop::COLOR
            | cd_prop::BOOL
            | cd_prop::INT32
            | cd_prop::BYTE_COLOR
            | cd_prop::QUATERNION
            | cd_prop::FLOAT4X4
    )
}

pub fn generic_attribute_type_supported_with_socket(item: &EnumItem) -> bool {
    generic_attribute_type_supported(item)
        && !matches!(item.value, cd_prop::BYTE_COLOR | cd_prop::FLOAT2)
}

/// `type_with_socket` item callback: attribute types usable with a socket.
pub fn attribute_type_with_socket_items(items: &[EnumItem]) -> Vec<EnumItem> {
    filter_enum_items(items, generic_attribute_type_supported_with_socket)
}

/// Attribute-domain item callback: the table passes through unchanged.
pub fn attribute_domain_items(items: &[EnumItem]) -> Vec<EnumItem> {
    items.to_vec()
}

/// Capture-attribute data-type callback: like the socket variant but also
/// without float2/byte-color (only field-capable types remain).
pub fn capture_attribute_data_type_items(items: &[EnumItem]) -> Vec<EnumItem> {
    filter_enum_items(items, |item| {
        matches!(
            item.value,
            cd_prop::FLOAT
                | cd_prop::FLOAT3
                | cd_prop::COLOR
                | cd_prop::BOOL
                | cd_prop::INT32
                | cd_prop::QUATERNION
                | cd_prop::FLOAT4X4
        )
    })
}

/// Field-to-grid data-type callback; grid support per socket type is decided
/// by the nodes module upstream, so the predicate is supplied by the caller.
pub fn field_to_grid_data_type_items(
    items: &[EnumItem],
    supports_grids: impl Fn(i64) -> bool,
) -> Vec<EnumItem> {
    filter_enum_items(items, |item| supports_grids(item.value))
}

/// Closure-to-list structure-type callback. Without an owning tree the
/// upstream code returns the dummy table; lists are never offered.
pub fn closure_to_list_structure_type_items(
    items: &[EnumItem],
    owner_tree_type: Option<i64>,
    supports_fields: bool,
    supports_grids: bool,
) -> Vec<EnumItem> {
    let Some(tree_type) = owner_tree_type else {
        return Vec::new();
    };
    let is_geometry = tree_type == NTREE_GEOMETRY;
    let fields = is_geometry && supports_fields;
    let grids = is_geometry && supports_grids;
    filter_enum_items(items, |item| match item.value {
        structure_type::SINGLE => true,
        structure_type::AUTO => false,
        structure_type::DYNAMIC => fields || grids,
        structure_type::FIELD => fields,
        structure_type::GRID => grids,
        structure_type::LIST => false,
        _ => false,
    })
}

/// One socket item in a node's item array (index-switch, menu-switch,
/// rasterize-points, combine-list, ... share this shape upstream).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SocketItem {
    pub name: String,
    pub socket_type: i64,
    pub structure_type: i64,
}

/// Local model of a node owning an item array. `events` stands in for the
/// update tag + invariant pass + notifier the original fires on mutation.
#[derive(Clone, Debug, Default)]
pub struct ItemArrayNode {
    pub items: Vec<SocketItem>,
    pub active_index: i32,
    pub events: Vec<&'static str>,
}

impl ItemArrayNode {
    fn tag_edited(&mut self) {
        self.events.push("tag_node_property");
        self.events.push("ensure_invariants");
        self.events.push("notifier_node_edited");
    }

    fn unique_name(&self, desired: &str) -> String {
        if !self.items.iter().any(|item| item.name == desired) {
            return desired.to_owned();
        }
        for suffix in 1..1000 {
            let candidate = format!("{desired}.{suffix:03}");
            if !self.items.iter().any(|item| item.name == candidate) {
                return candidate;
            }
        }
        desired.to_owned()
    }

    /// `new` without a name (index switch / combine list).
    pub fn add_item(&mut self) -> usize {
        self.items.push(SocketItem::default());
        self.tag_edited();
        self.items.len() - 1
    }

    /// `new(name=...)` (rasterize points / menu switch): the name is made
    /// unique within the array.
    pub fn add_item_with_name(&mut self, name: &str) -> usize {
        let unique = self.unique_name(name);
        self.items.push(SocketItem { name: unique, ..SocketItem::default() });
        self.tag_edited();
        self.items.len() - 1
    }

    pub fn active_item(&self) -> Option<&SocketItem> {
        if self.active_index >= 0 {
            self.items.get(self.active_index as usize)
        } else {
            None
        }
    }
}

/// Menu-switch `enum_definition` getter returns the node itself.
pub fn menu_switch_enum_definition<'a>(node: &'a ItemArrayNode) -> &'a ItemArrayNode {
    node
}

/// Deprecated mode/depth-order properties proxy the named menu input socket's
/// default value.
#[derive(Clone, Debug, Default)]
pub struct MenuSocketNode {
    pub inputs: Vec<(String, i32)>,
}

impl MenuSocketNode {
    pub fn menu_value(&self, socket_name: &str) -> Option<i32> {
        self.inputs.iter().find(|(name, _)| name == socket_name).map(|(_, value)| *value)
    }
    pub fn set_menu_value(&mut self, socket_name: &str, value: i32) -> bool {
        match self.inputs.iter_mut().find(|(name, _)| name == socket_name) {
            Some((_, slot)) => {
                *slot = value;
                true
            }
            None => false,
        }
    }
    /// Merge-layers / set-grease-pencil-color `mode`.
    pub fn mode_get(&self) -> Option<i32> {
        self.menu_value("Mode")
    }
    pub fn mode_set(&mut self, value: i32) -> bool {
        self.set_menu_value("Mode", value)
    }
    /// Set-grease-pencil-depth `depth_order`.
    pub fn depth_order_get(&self) -> Option<i32> {
        self.menu_value("Depth Order")
    }
    pub fn depth_order_set(&mut self, value: i32) -> bool {
        self.set_menu_value("Depth Order", value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(value: i64) -> EnumItem {
        EnumItem { value, value_symbol: "", identifier: "X", icon_symbol: "0", name: "", description: "" }
    }

    #[test]
    fn attribute_type_filters() {
        let items = [item(cd_prop::FLOAT), item(cd_prop::BYTE_COLOR), item(cd_prop::FLOAT2), item(999)];
        assert_eq!(attribute_type_with_socket_items(&items).len(), 1);
        assert_eq!(capture_attribute_data_type_items(&items).len(), 1);
        assert!(generic_attribute_type_supported(&item(cd_prop::BYTE_COLOR)));
    }

    #[test]
    fn structure_type_filter_needs_geometry_tree() {
        let items: Vec<EnumItem> = (0..=5).map(item).collect();
        assert!(closure_to_list_structure_type_items(&items, None, true, true).is_empty());
        let geo = closure_to_list_structure_type_items(&items, Some(NTREE_GEOMETRY), true, false);
        let values: Vec<i64> = geo.iter().map(|i| i.value).collect();
        assert_eq!(values, vec![structure_type::SINGLE, structure_type::DYNAMIC, structure_type::FIELD]);
    }

    #[test]
    fn item_array_add_makes_names_unique_and_tags() {
        let mut node = ItemArrayNode::default();
        node.add_item_with_name("Item");
        let second = node.add_item_with_name("Item");
        assert_eq!(node.items[second].name, "Item.001");
        assert_eq!(node.events.len(), 6);
        node.active_index = 1;
        assert_eq!(node.active_item().map(|i| i.name.as_str()), Some("Item.001"));
    }

    #[test]
    fn menu_socket_proxy() {
        let mut node = MenuSocketNode { inputs: vec![("Mode".into(), 0), ("Depth Order".into(), 1)] };
        assert!(node.mode_set(2));
        assert_eq!(node.mode_get(), Some(2));
        assert_eq!(node.depth_order_get(), Some(1));
        assert!(!node.set_menu_value("Missing", 0));
    }

    #[test]
    fn registrations_and_props_resolve() {
        assert_eq!(REGISTRATIONS.len(), 287);
        let props = registration_properties("GeometryNodeImageTexture");
        assert!(props.iter().any(|p| p.identifier == "interpolation"));
        let table = enum_table("rna_node_geometry_curve_handle_type_items").expect("table");
        assert_eq!(table.find_by_identifier("FREE").map(|i| i.value_symbol), Some("GEO_NODE_CURVE_HANDLE_FREE"));
    }
}

