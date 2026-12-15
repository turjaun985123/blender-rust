// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_cloth.cc";
pub const ORIGINAL_LINES: u32 = 1229;
pub const STATUS: &str = "written-partial: all definitions plus paired stiffness setters, vertex-group/shape-key name resolution, gravity, editable gate and RNA paths ported; omissions: depsgraph tagging, notifiers and cloth modifier freeing (returned as ClothUpdate effects), resolution against real object vertex groups/shape keys and modifier/particle-system ownership search, RNA runtime registration and Python binding";

/// One entry of an RNA enum property item table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    /// Upstream constant expression the value was resolved from.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    /// Icon constant name as written upstream ("0" when none).
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// Metadata for one RNA property (or one RNA function parameter).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, float_array, string, enum,
    /// enum_flag, pointer, collection, bool_array, ...
    pub kind: &'static str,
    /// Subtype constant or array size argument, when given.
    pub subtype: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    /// SDNA member the property is bound to, when bound directly.
    pub sdna: Option<&'static str>,
    /// Flag constant for bit-bound boolean/enum properties.
    pub sdna_flag: Option<&'static str>,
    pub range: Option<(f64, f64)>,
    pub range_raw: Option<&'static str>,
    pub soft_range: Option<(f64, f64)>,
    pub step: Option<f64>,
    pub precision: Option<i32>,
    /// Default value exactly as written upstream.
    pub default_value: Option<&'static str>,
    /// Update callback name, when one is registered.
    pub update: Option<&'static str>,
    /// Getter/setter/item-function callback list as written upstream.
    pub funcs: Option<&'static str>,
    /// Enum item table name for enum properties.
    pub items: Option<&'static str>,
    /// Target struct type for pointer/collection properties.
    pub struct_type: Option<&'static str>,
    pub lib_overridable: Option<bool>,
    /// Every remaining builder call, in order, as `method(args)`.
    pub extra: &'static [&'static str],
}

/// One RNA function declared on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: Option<&'static str>,
    pub extra: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// One RNA struct definition with its properties and functions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub sdna: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    pub icon: Option<&'static str>,
    pub extra: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&'static PropDef> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&'static FuncDef> {
        self.functions.iter().find(|f| f.identifier == identifier)
    }
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

pub fn enum_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

pub fn enum_by_value(items: &[EnumItem], value: i32) -> Option<&EnumItem> {
    items.iter().find(|i| i.value == value)
}

/// Clamp a numeric value to a property's declared hard range, mirroring
/// what the RNA runtime does on assignment.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Whether a flag-style enum value only uses bits present in the table.
pub fn enum_flag_value_valid(items: &[EnumItem], value: i32) -> bool {
    let known: i32 = items.iter().fold(0, |acc, i| acc | i.value);
    value & !known == 0
}

/// Enum item table `status_items` (4 items).
pub const STATUS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "SIM_SOLVER_SUCCESS", identifier: "SUCCESS", icon: "0", name: "Success", description: "Computation was successful" },
    EnumItem { value: 2, value_expr: "SIM_SOLVER_NUMERICAL_ISSUE", identifier: "NUMERICAL_ISSUE", icon: "0", name: "Numerical Issue", description: "The provided data did not satisfy the prerequisites" },
    EnumItem { value: 4, value_expr: "SIM_SOLVER_NO_CONVERGENCE", identifier: "NO_CONVERGENCE", icon: "0", name: "No Convergence", description: "Iterative procedure did not converge" },
    EnumItem { value: 8, value_expr: "SIM_SOLVER_INVALID_INPUT", identifier: "INVALID_INPUT", icon: "0", name: "Invalid Input", description: "The inputs are invalid, or the algorithm has been improperly called" },
];

/// Enum item table `prop_bending_model_items` (2 items).
pub const PROP_BENDING_MODEL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "CLOTH_BENDING_ANGULAR", identifier: "ANGULAR", icon: "0", name: "Angular", description: "Cloth model with angular bending springs" },
    EnumItem { value: 0, value_expr: "CLOTH_BENDING_LINEAR", identifier: "LINEAR", icon: "0", name: "Linear", description: "Cloth model with linear bending springs (legacy)" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "ClothSolverResult", parent: None, sdna: None, label: Some("Solver Result"), description: Some("Result of cloth solver iteration"), icon: None,
        extra: &["label(\"Solver Result\")", "description(\"Result of cloth solver iteration\")"],
        properties: &[
            PropDef { identifier: "status", kind: "enum_flag", subtype: None, label: Some("Status"), description: Some("Status of the solver iteration"), sdna: Some("status"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: Some("status_items"), struct_type: None, lib_overridable: None, extra: &["items(status_items)", "sdna(\"status\")", "editable(false)", "label(\"Status\")", "description(\"Status of the solver iteration\")"] },
            PropDef { identifier: "max_error", kind: "float", subtype: None, label: Some("Maximum Error"), description: Some("Maximum error during substeps"), sdna: Some("max_error"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"max_error\")", "editable(false)", "label(\"Maximum Error\")", "description(\"Maximum error during substeps\")"] },
            PropDef { identifier: "min_error", kind: "float", subtype: None, label: Some("Minimum Error"), description: Some("Minimum error during substeps"), sdna: Some("min_error"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"min_error\")", "editable(false)", "label(\"Minimum Error\")", "description(\"Minimum error during substeps\")"] },
            PropDef { identifier: "avg_error", kind: "float", subtype: None, label: Some("Average Error"), description: Some("Average error during substeps"), sdna: Some("avg_error"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"avg_error\")", "editable(false)", "label(\"Average Error\")", "description(\"Average error during substeps\")"] },
            PropDef { identifier: "max_iterations", kind: "int", subtype: None, label: Some("Maximum Iterations"), description: Some("Maximum iterations during substeps"), sdna: Some("max_iterations"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"max_iterations\")", "editable(false)", "label(\"Maximum Iterations\")", "description(\"Maximum iterations during substeps\")"] },
            PropDef { identifier: "min_iterations", kind: "int", subtype: None, label: Some("Minimum Iterations"), description: Some("Minimum iterations during substeps"), sdna: Some("min_iterations"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"min_iterations\")", "editable(false)", "label(\"Minimum Iterations\")", "description(\"Minimum iterations during substeps\")"] },
            PropDef { identifier: "avg_iterations", kind: "float", subtype: None, label: Some("Average Iterations"), description: Some("Average iterations during substeps"), sdna: Some("avg_iterations"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"avg_iterations\")", "editable(false)", "label(\"Average Iterations\")", "description(\"Average iterations during substeps\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ClothSettings", parent: None, sdna: Some("ClothSimSettings"), label: Some("Cloth Settings"), description: Some("Cloth simulation settings for an object"), icon: None,
        extra: &["label(\"Cloth Settings\")", "description(\"Cloth simulation settings for an object\")", "sdna(\"ClothSimSettings\")", "path_func(\"rna_ClothSettings_path\")"],
        properties: &[
            PropDef { identifier: "goal_min", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Goal Minimum"), description: Some("Goal minimum, vertex group weights are scaled to match this range"), sdna: Some("mingoal"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"mingoal\")", "range(0.0f, 1.0f)", "label(\"Goal Minimum\")", "description(\"Goal minimum, vertex group weights are scaled to match this range\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "goal_max", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Goal Maximum"), description: Some("Goal maximum, vertex group weights are scaled to match this range"), sdna: Some("maxgoal"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"maxgoal\")", "range(0.0f, 1.0f)", "label(\"Goal Maximum\")", "description(\"Goal maximum, vertex group weights are scaled to match this range\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "goal_default", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Goal Default"), description: Some("Default Goal (vertex target position) value, when no Vertex Group used"), sdna: Some("defgoal"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"defgoal\")", "range(0.0f, 1.0f)", "label(\"Goal Default\")", "description(\"Default Goal (vertex target position) value, when no Vertex Group used\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "goal_spring", kind: "float", subtype: None, label: Some("Goal Stiffness"), description: Some("Goal (vertex target position) spring stiffness"), sdna: Some("goalspring"), sdna_flag: None, range: Some((0.0, 0.999)), range_raw: Some("0.0f, 0.999f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"goalspring\")", "range(0.0f, 0.999f)", "label(\"Goal Stiffness\")", "description(\"Goal (vertex target position) spring stiffness\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "goal_friction", kind: "float", subtype: None, label: Some("Goal Damping"), description: Some("Goal (vertex target position) friction"), sdna: Some("goalfrict"), sdna_flag: None, range: Some((0.0, 50.0)), range_raw: Some("0.0f, 50.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"goalfrict\")", "range(0.0f, 50.0f)", "label(\"Goal Damping\")", "description(\"Goal (vertex target position) friction\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "internal_friction", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Internal Friction"), description: None, sdna: Some("velocity_smooth"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"velocity_smooth\")", "range(0.0f, 1.0f)", "label(\"Internal Friction\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "collider_friction", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Collider Friction"), description: None, sdna: Some("collider_friction"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"collider_friction\")", "range(0.0f, 1.0f)", "label(\"Collider Friction\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "density_target", kind: "float", subtype: None, label: Some("Target Density"), description: Some("Maximum density of hair"), sdna: Some("density_target"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"density_target\")", "range(0.0f, 10000.0f)", "label(\"Target Density\")", "description(\"Maximum density of hair\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "density_strength", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Target Density Strength"), description: Some("Influence of target density on the simulation"), sdna: Some("density_strength"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"density_strength\")", "range(0.0f, 1.0f)", "label(\"Target Density Strength\")", "description(\"Influence of target density on the simulation\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "mass", kind: "float", subtype: Some("PROP_MASS"), label: Some("Vertex Mass"), description: Some("The mass of each vertex on the cloth material"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, FLT_MAX)", "label(\"Vertex Mass\")", "description(\"The mass of each vertex on the cloth material\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "vertex_group_mass", kind: "string", subtype: None, label: Some("Pin Vertex Group"), description: Some("Vertex Group for pinning of vertices"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_pinning_changed"), funcs: Some("\"rna_ClothSettings_mass_vgroup_get\", \"rna_ClothSettings_mass_vgroup_length\", \"rna_ClothSettings_mass_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ClothSettings_mass_vgroup_get\", \"rna_ClothSettings_mass_vgroup_length\", \"rna_ClothSettings_mass_vgroup_set\")", "overridable_library(false)", "label(\"Pin Vertex Group\")", "description(\"Vertex Group for pinning of vertices\")", "update(\"rna_cloth_pinning_changed\")"] },
            PropDef { identifier: "gravity", kind: "float_array", subtype: Some("3"), label: Some("Gravity"), description: Some("Gravity or external force vector"), sdna: None, sdna_flag: None, range: Some((-100.0, 100.0)), range_raw: Some("-100.0, 100.0"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_ClothSettings_gravity_get\", \"rna_ClothSettings_gravity_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_ACCELERATION)", "range(-100.0, 100.0)", "funcs(\"rna_ClothSettings_gravity_get\", \"rna_ClothSettings_gravity_set\")", "label(\"Gravity\")", "description(\"Gravity or external force vector\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "air_damping", kind: "float", subtype: None, label: Some("Air Damping"), description: Some("Air has normally some thickness which slows falling things down"), sdna: Some("Cvi"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"Cvi\")", "range(0.0f, 10.0f)", "label(\"Air Damping\")", "description(\"Air has normally some thickness which slows falling things down\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "pin_stiffness", kind: "float", subtype: None, label: Some("Pin Stiffness"), description: Some("Pin (vertex target position) spring stiffness"), sdna: Some("goalspring"), sdna_flag: None, range: Some((0.0, 50.0)), range_raw: Some("0.0f, 50.0"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"goalspring\")", "range(0.0f, 50.0)", "label(\"Pin Stiffness\")", "description(\"Pin (vertex target position) spring stiffness\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "quality", kind: "int", subtype: None, label: Some("Quality"), description: Some("Quality of the simulation in steps per frame (higher is better quality but slower)"), sdna: Some("stepsPerFrame"), sdna_flag: None, range: Some((1.0, 2147483647.0)), range_raw: Some("1, INT_MAX"), soft_range: Some((1.0, 80.0)), step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"stepsPerFrame\")", "range(1, INT_MAX)", "soft_range(1, 80)", "label(\"Quality\")", "description(\"Quality of the simulation in steps per frame (higher is better quality but slower)\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "time_scale", kind: "float", subtype: None, label: Some("Speed"), description: Some("Cloth speed is multiplied by this value"), sdna: Some("time_scale"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 10.0)), step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"time_scale\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 10.0f)", "label(\"Speed\")", "description(\"Cloth speed is multiplied by this value\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "vertex_group_shrink", kind: "string", subtype: None, label: Some("Shrink Vertex Group"), description: Some("Vertex Group for shrinking cloth"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_ClothSettings_shrink_vgroup_get\", \"rna_ClothSettings_shrink_vgroup_length\", \"rna_ClothSettings_shrink_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ClothSettings_shrink_vgroup_get\", \"rna_ClothSettings_shrink_vgroup_length\", \"rna_ClothSettings_shrink_vgroup_set\")", "overridable_library(false)", "label(\"Shrink Vertex Group\")", "description(\"Vertex Group for shrinking cloth\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "shrink_min", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Shrink Factor"), description: Some("Factor by which to shrink cloth"), sdna: Some("shrink_min"), sdna_flag: None, range: Some((-3.4028235e+38, 1.0)), range_raw: Some("-FLT_MAX, 1.0f"), soft_range: Some((-1.0, 1.0)), step: Some(0.05), precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_shrink_min_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"shrink_min\")", "range(-FLT_MAX, 1.0f)", "soft_range(-1.0f, 1.0f)", "step(0.05f)", "funcs(nullptr, \"rna_ClothSettings_shrink_min_set\")", "label(\"Shrink Factor\")", "description(\"Factor by which to shrink cloth\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "shrink_max", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Shrink Factor Max"), description: Some("Max amount to shrink cloth by"), sdna: Some("shrink_max"), sdna_flag: None, range: Some((-3.4028235e+38, 1.0)), range_raw: Some("-FLT_MAX, 1.0f"), soft_range: Some((-1.0, 1.0)), step: Some(0.05), precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_shrink_max_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"shrink_max\")", "range(-FLT_MAX, 1.0f)", "soft_range(-1.0f, 1.0f)", "step(0.05f)", "funcs(nullptr, \"rna_ClothSettings_shrink_max_set\")", "label(\"Shrink Factor Max\")", "description(\"Max amount to shrink cloth by\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "voxel_cell_size", kind: "float", subtype: Some("PROP_UNSIGNED"), label: Some("Voxel Grid Cell Size"), description: Some("Size of the voxel grid cells for interaction effects"), sdna: Some("voxel_cell_size"), sdna_flag: None, range: Some((0.0001, 10000.0)), range_raw: Some("0.0001f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"voxel_cell_size\")", "range(0.0001f, 10000.0f)", "label(\"Voxel Grid Cell Size\")", "description(\"Size of the voxel grid cells for interaction effects\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "tension_damping", kind: "float", subtype: None, label: Some("Tension Spring Damping"), description: Some("Amount of damping in stretching behavior"), sdna: Some("tension_damp"), sdna_flag: None, range: Some((0.0, 50.0)), range_raw: Some("0.0f, 50.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"tension_damp\")", "range(0.0f, 50.0f)", "label(\"Tension Spring Damping\")", "description(\"Amount of damping in stretching behavior\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "compression_damping", kind: "float", subtype: None, label: Some("Compression Spring Damping"), description: Some("Amount of damping in compression behavior"), sdna: Some("compression_damp"), sdna_flag: None, range: Some((0.0, 50.0)), range_raw: Some("0.0f, 50.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"compression_damp\")", "range(0.0f, 50.0f)", "label(\"Compression Spring Damping\")", "description(\"Amount of damping in compression behavior\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "shear_damping", kind: "float", subtype: None, label: Some("Shear Spring Damping"), description: Some("Amount of damping in shearing behavior"), sdna: Some("shear_damp"), sdna_flag: None, range: Some((0.0, 50.0)), range_raw: Some("0.0f, 50.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"shear_damp\")", "range(0.0f, 50.0f)", "label(\"Shear Spring Damping\")", "description(\"Amount of damping in shearing behavior\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "tension_stiffness", kind: "float", subtype: None, label: Some("Tension Stiffness"), description: Some("How much the material resists stretching"), sdna: Some("tension"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_tension_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"tension\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_tension_set\")", "label(\"Tension Stiffness\")", "description(\"How much the material resists stretching\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "tension_stiffness_max", kind: "float", subtype: None, label: Some("Tension Stiffness Maximum"), description: Some("Maximum tension stiffness value"), sdna: Some("max_tension"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_max_tension_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"max_tension\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_max_tension_set\")", "label(\"Tension Stiffness Maximum\")", "description(\"Maximum tension stiffness value\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "compression_stiffness", kind: "float", subtype: None, label: Some("Compression Stiffness"), description: Some("How much the material resists compression"), sdna: Some("compression"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_compression_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"compression\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_compression_set\")", "label(\"Compression Stiffness\")", "description(\"How much the material resists compression\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "compression_stiffness_max", kind: "float", subtype: None, label: Some("Compression Stiffness Maximum"), description: Some("Maximum compression stiffness value"), sdna: Some("max_compression"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_max_compression_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"max_compression\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_max_compression_set\")", "label(\"Compression Stiffness Maximum\")", "description(\"Maximum compression stiffness value\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "shear_stiffness", kind: "float", subtype: None, label: Some("Shear Stiffness"), description: Some("How much the material resists shearing"), sdna: Some("shear"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_shear_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"shear\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_shear_set\")", "label(\"Shear Stiffness\")", "description(\"How much the material resists shearing\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "shear_stiffness_max", kind: "float", subtype: None, label: Some("Shear Stiffness Maximum"), description: Some("Maximum shear scaling value"), sdna: Some("max_shear"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_max_shear_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"max_shear\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_max_shear_set\")", "label(\"Shear Stiffness Maximum\")", "description(\"Maximum shear scaling value\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "sewing_force_max", kind: "float", subtype: None, label: Some("Sewing Force Max"), description: Some("Maximum sewing force"), sdna: Some("max_sewing"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_max_sewing_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"max_sewing\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_max_sewing_set\")", "label(\"Sewing Force Max\")", "description(\"Maximum sewing force\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "vertex_group_structural_stiffness", kind: "string", subtype: None, label: Some("Structural Stiffness Vertex Group"), description: Some("Vertex group for fine control over structural stiffness"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_ClothSettings_struct_vgroup_get\", \"rna_ClothSettings_struct_vgroup_length\", \"rna_ClothSettings_struct_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ClothSettings_struct_vgroup_get\", \"rna_ClothSettings_struct_vgroup_length\", \"rna_ClothSettings_struct_vgroup_set\")", "overridable_library(false)", "label(\"Structural Stiffness Vertex Group\")", "description(\"Vertex group for fine control over structural stiffness\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "vertex_group_shear_stiffness", kind: "string", subtype: None, label: Some("Shear Stiffness Vertex Group"), description: Some("Vertex group for fine control over shear stiffness"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_ClothSettings_shear_vgroup_get\", \"rna_ClothSettings_shear_vgroup_length\", \"rna_ClothSettings_shear_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ClothSettings_shear_vgroup_get\", \"rna_ClothSettings_shear_vgroup_length\", \"rna_ClothSettings_shear_vgroup_set\")", "overridable_library(false)", "label(\"Shear Stiffness Vertex Group\")", "description(\"Vertex group for fine control over shear stiffness\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "bending_stiffness", kind: "float", subtype: None, label: Some("Bending Stiffness"), description: Some("How much the material resists bending"), sdna: Some("bending"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_bending_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"bending\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_bending_set\")", "label(\"Bending Stiffness\")", "description(\"How much the material resists bending\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "bending_stiffness_max", kind: "float", subtype: None, label: Some("Bending Stiffness Maximum"), description: Some("Maximum bending stiffness value"), sdna: Some("max_bend"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_max_bend_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"max_bend\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_max_bend_set\")", "label(\"Bending Stiffness Maximum\")", "description(\"Maximum bending stiffness value\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "bending_damping", kind: "float", subtype: None, label: Some("Bending Spring Damping"), description: Some("Amount of damping in bending behavior"), sdna: Some("bending_damping"), sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0.0f, 1000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"bending_damping\")", "range(0.0f, 1000.0f)", "label(\"Bending Spring Damping\")", "description(\"Amount of damping in bending behavior\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "use_sewing_springs", kind: "bool", subtype: None, label: Some("Sew Cloth"), description: Some("Pulls loose edges together"), sdna: Some("flags"), sdna_flag: Some("CLOTH_SIMSETTINGS_FLAG_SEW"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", CLOTH_SIMSETTINGS_FLAG_SEW)", "label(\"Sew Cloth\")", "description(\"Pulls loose edges together\")", "animatable(false)", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "vertex_group_bending", kind: "string", subtype: None, label: Some("Bending Stiffness Vertex Group"), description: Some("Vertex group for fine control over bending stiffness"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_ClothSettings_bend_vgroup_get\", \"rna_ClothSettings_bend_vgroup_length\", \"rna_ClothSettings_bend_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ClothSettings_bend_vgroup_get\", \"rna_ClothSettings_bend_vgroup_length\", \"rna_ClothSettings_bend_vgroup_set\")", "overridable_library(false)", "label(\"Bending Stiffness Vertex Group\")", "description(\"Vertex group for fine control over bending stiffness\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "effector_weights", kind: "pointer", subtype: None, label: Some("Effector Weights"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("EffectorWeights"), lib_overridable: Some(true), extra: &["struct_type(\"EffectorWeights\")", "editable(false)", "label(\"Effector Weights\")"] },
            PropDef { identifier: "rest_shape_key", kind: "pointer", subtype: None, label: Some("Rest Shape Key"), description: Some("Shape key to use the rest spring lengths from"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_ClothSettings_rest_shape_key_get\", \"rna_ClothSettings_rest_shape_key_set\""), items: None, struct_type: Some("ShapeKey"), lib_overridable: Some(true), extra: &["editable()", "struct_type(\"ShapeKey\")", "funcs(\"rna_ClothSettings_rest_shape_key_get\", \"rna_ClothSettings_rest_shape_key_set\")", "overridable_library(false)", "label(\"Rest Shape Key\")", "description(\"Shape key to use the rest spring lengths from\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "use_dynamic_mesh", kind: "bool", subtype: None, label: Some("Dynamic Base Mesh"), description: Some("Make simulation respect deformations in the base mesh"), sdna: Some("flags"), sdna_flag: Some("CLOTH_SIMSETTINGS_FLAG_DYNAMIC_BASEMESH"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", CLOTH_SIMSETTINGS_FLAG_DYNAMIC_BASEMESH)", "label(\"Dynamic Base Mesh\")", "description(\"Make simulation respect deformations in the base mesh\")", "update(\"rna_cloth_update\")", "animatable(false)"] },
            PropDef { identifier: "bending_model", kind: "enum", subtype: None, label: Some("Bending Model"), description: Some("Physical model for simulating bending forces"), sdna: Some("bending_model"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: Some("prop_bending_model_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"bending_model\")", "items(prop_bending_model_items)", "label(\"Bending Model\")", "description(\"Physical model for simulating bending forces\")", "update(\"rna_cloth_update\")", "animatable(false)"] },
            PropDef { identifier: "use_internal_springs", kind: "bool", subtype: None, label: Some("Create Internal Springs"), description: Some("Simulate an internal volume structure by creating springs connecting the opposite sides of the mesh"), sdna: Some("flags"), sdna_flag: Some("CLOTH_SIMSETTINGS_FLAG_INTERNAL_SPRINGS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", CLOTH_SIMSETTINGS_FLAG_INTERNAL_SPRINGS)", "label(\"Create Internal Springs\")", "description(\"Simulate an internal volume structure by creating springs connecting \" \"the opposite sides of the mesh\")", "update(\"rna_cloth_update\")", "animatable(false)"] },
            PropDef { identifier: "internal_spring_normal_check", kind: "bool", subtype: None, label: Some("Check Internal Spring Normals"), description: Some("Require the points the internal springs connect to have opposite normal directions"), sdna: Some("flags"), sdna_flag: Some("CLOTH_SIMSETTINGS_FLAG_INTERNAL_SPRINGS_NORMAL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", CLOTH_SIMSETTINGS_FLAG_INTERNAL_SPRINGS_NORMAL)", "label(\"Check Internal Spring Normals\")", "description(\"Require the points the internal springs connect to have opposite \" \"normal directions\")", "editable_func(\"rna_ClothSettings_internal_editable\")", "update(\"rna_cloth_update\")", "animatable(false)"] },
            PropDef { identifier: "internal_spring_max_length", kind: "float", subtype: None, label: Some("Internal Spring Max Length"), description: Some("The maximum length an internal spring can have during creation. If the distance between internal points is greater than this, no internal spring will be created between these points. A length of zero means that there is no length limit."), sdna: Some("internal_spring_max_length"), sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0.0f, 1000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"internal_spring_max_length\")", "range(0.0f, 1000.0f)", "label(\"Internal Spring Max Length\")", "description(\"The maximum length an internal spring can have during creation. If the distance \" \"between \" \"internal points is greater than this, no internal spring will be created between these \" \"points. \" \"A length of zero means that there is no length limit.\")", "editable_func(\"rna_ClothSettings_internal_editable\")", "update(\"rna_cloth_update\")", "animatable(false)"] },
            PropDef { identifier: "internal_spring_max_diversion", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Internal Spring Max Diversion"), description: Some("How much the rays used to connect the internal points can diverge from the vertex normal"), sdna: Some("internal_spring_max_diversion"), sdna_flag: None, range: Some((0.0, 0.7853981633974483)), range_raw: Some("0.0f, M_PI_4"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"internal_spring_max_diversion\")", "range(0.0f, M_PI_4)", "label(\"Internal Spring Max Diversion\")", "description(\"How much the rays used to connect the internal points can diverge \" \"from the vertex normal\")", "editable_func(\"rna_ClothSettings_internal_editable\")", "update(\"rna_cloth_update\")", "animatable(false)"] },
            PropDef { identifier: "internal_tension_stiffness", kind: "float", subtype: None, label: Some("Tension Stiffness"), description: Some("How much the material resists stretching"), sdna: Some("internal_tension"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_internal_tension_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"internal_tension\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_internal_tension_set\")", "label(\"Tension Stiffness\")", "description(\"How much the material resists stretching\")", "editable_func(\"rna_ClothSettings_internal_editable\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "internal_tension_stiffness_max", kind: "float", subtype: None, label: Some("Tension Stiffness Maximum"), description: Some("Maximum tension stiffness value"), sdna: Some("max_internal_tension"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_max_internal_tension_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"max_internal_tension\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_max_internal_tension_set\")", "label(\"Tension Stiffness Maximum\")", "description(\"Maximum tension stiffness value\")", "editable_func(\"rna_ClothSettings_internal_editable\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "internal_compression_stiffness", kind: "float", subtype: None, label: Some("Compression Stiffness"), description: Some("How much the material resists compression"), sdna: Some("internal_compression"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_internal_compression_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"internal_compression\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_internal_compression_set\")", "label(\"Compression Stiffness\")", "description(\"How much the material resists compression\")", "editable_func(\"rna_ClothSettings_internal_editable\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "internal_compression_stiffness_max", kind: "float", subtype: None, label: Some("Compression Stiffness Maximum"), description: Some("Maximum compression stiffness value"), sdna: Some("max_internal_compression"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("nullptr, \"rna_ClothSettings_max_internal_compression_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"max_internal_compression\")", "range(0.0f, 10000.0f)", "funcs(nullptr, \"rna_ClothSettings_max_internal_compression_set\")", "label(\"Compression Stiffness Maximum\")", "description(\"Maximum compression stiffness value\")", "editable_func(\"rna_ClothSettings_internal_editable\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "vertex_group_intern", kind: "string", subtype: None, label: Some("Internal Springs Vertex Group"), description: Some("Vertex group for fine control over the internal spring stiffness"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_ClothSettings_internal_vgroup_get\", \"rna_ClothSettings_internal_vgroup_length\", \"rna_ClothSettings_internal_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ClothSettings_internal_vgroup_get\", \"rna_ClothSettings_internal_vgroup_length\", \"rna_ClothSettings_internal_vgroup_set\")", "overridable_library(false)", "label(\"Internal Springs Vertex Group\")", "description(\"Vertex group for fine control over the internal spring stiffness\")", "editable_func(\"rna_ClothSettings_internal_editable\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "use_pressure", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Simulate pressure inside a closed cloth mesh"), sdna: Some("flags"), sdna_flag: Some("CLOTH_SIMSETTINGS_FLAG_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", CLOTH_SIMSETTINGS_FLAG_PRESSURE)", "label(\"Use Pressure\")", "description(\"Simulate pressure inside a closed cloth mesh\")", "animatable(false)", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "use_pressure_volume", kind: "bool", subtype: None, label: Some("Use Custom Volume"), description: Some("Use the Target Volume parameter as the initial volume, instead of calculating it from the mesh itself"), sdna: Some("flags"), sdna_flag: Some("CLOTH_SIMSETTINGS_FLAG_PRESSURE_VOL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", CLOTH_SIMSETTINGS_FLAG_PRESSURE_VOL)", "label(\"Use Custom Volume\")", "description(\"Use the Target Volume parameter as the initial volume, instead \" \"of calculating it from the mesh itself\")", "animatable(false)", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "uniform_pressure_force", kind: "float", subtype: None, label: Some("Pressure"), description: Some("The uniform pressure that is constantly applied to the mesh, in units of Pressure Scale. Can be negative."), sdna: Some("uniform_pressure_force"), sdna_flag: None, range: Some((-10000.0, 10000.0)), range_raw: Some("-10000.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: Some("0.0f"), update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"uniform_pressure_force\")", "range(-10000.0f, 10000.0f)", "default_value(0.0f)", "label(\"Pressure\")", "description(\"The uniform pressure that is constantly applied to the mesh, in units \" \"of Pressure Scale. Can be negative.\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "target_volume", kind: "float", subtype: None, label: Some("Target Volume"), description: Some("The mesh volume where the inner/outer pressure will be the same. If set to zero the change in volume will not affect pressure."), sdna: Some("target_volume"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: Some("0.0f"), update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"target_volume\")", "range(0.0f, 10000.0f)", "default_value(0.0f)", "label(\"Target Volume\")", "description(\"The mesh volume where the inner/outer pressure will be the same. If \" \"set to zero the change in volume will not affect pressure.\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "pressure_factor", kind: "float", subtype: None, label: Some("Pressure Scale"), description: Some("Ambient pressure (kPa) that balances out between the inside and outside of the object when it has the target volume"), sdna: Some("pressure_factor"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"pressure_factor\")", "range(0.0f, 10000.0f)", "label(\"Pressure Scale\")", "description(\"Ambient pressure (kPa) that balances out between the inside and \" \"outside of the object when it has the target volume\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "fluid_density", kind: "float", subtype: None, label: Some("Fluid Density"), description: Some("Density (kg/l) of the fluid contained inside the object, used to create a hydrostatic pressure gradient simulating the weight of the internal fluid, or buoyancy from the surrounding fluid if negative"), sdna: Some("fluid_density"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((-2.0, 2.0)), step: Some(0.05), precision: Some(4), default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"fluid_density\")", "soft_range(-2.0f, 2.0f)", "step(0.05f)", "precision(4)", "label(\"Fluid Density\")", "description(\"Density (kg/l) of the fluid contained inside the object, used to create \" \"a hydrostatic pressure gradient simulating the weight of the internal fluid, \" \"or buoyancy from the surrounding fluid if negative\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "vertex_group_pressure", kind: "string", subtype: None, label: Some("Pressure Vertex Group"), description: Some("Vertex Group for where to apply pressure. Zero weight means no pressure while a weight of one means full pressure. Faces with a vertex that has zero weight will be excluded from the volume calculation."), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_ClothSettings_pressure_vgroup_get\", \"rna_ClothSettings_pressure_vgroup_length\", \"rna_ClothSettings_pressure_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ClothSettings_pressure_vgroup_get\", \"rna_ClothSettings_pressure_vgroup_length\", \"rna_ClothSettings_pressure_vgroup_set\")", "overridable_library(false)", "label(\"Pressure Vertex Group\")", "description(\"Vertex Group for where to apply pressure. Zero weight means no \" \"pressure while a weight of one means full pressure. Faces with a vertex \" \"that has zero weight will be excluded from the volume calculation.\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "effector_force_scale", kind: "float", subtype: None, label: Some("Effector Force Scale"), description: None, sdna: Some("eff_force_scale"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"eff_force_scale\")", "range(0.0f, 100.0f)", "label(\"Effector Force Scale\")"] },
            PropDef { identifier: "effector_wind_scale", kind: "float", subtype: None, label: Some("Effector Wind Scale"), description: None, sdna: Some("eff_wind_scale"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"eff_wind_scale\")", "range(0.0f, 100.0f)", "label(\"Effector Wind Scale\")"] },
            PropDef { identifier: "tearing", kind: "bool", subtype: None, label: Some("Tearing"), description: None, sdna: Some("flags"), sdna_flag: Some("CLOTH_SIMSETTINGS_FLAG_TEARING"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", CLOTH_SIMSETTINGS_FLAG_TEARING)", "label(\"Tearing\")"] },
            PropDef { identifier: "max_spring_extensions", kind: "int", subtype: None, label: Some("Maximum Spring Extension"), description: Some("Maximum extension before spring gets cut"), sdna: Some("maxspringlen"), sdna_flag: None, range: Some((1.0, 1000.0)), range_raw: Some("1.0, 1000.0"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"maxspringlen\")", "range(1.0, 1000.0)", "label(\"Maximum Spring Extension\")", "description(\"Maximum extension before spring gets cut\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ClothCollisionSettings", parent: None, sdna: Some("ClothCollSettings"), label: Some("Cloth Collision Settings"), description: Some("Cloth simulation settings for self collision and collision with other objects"), icon: None,
        extra: &["label(\"Cloth Collision Settings\")", "description(\"Cloth simulation settings for self collision and collision with other objects\")", "sdna(\"ClothCollSettings\")", "path_func(\"rna_ClothCollisionSettings_path\")"],
        properties: &[
            PropDef { identifier: "use_collision", kind: "bool", subtype: None, label: Some("Enable Collision"), description: Some("Enable collisions with other objects"), sdna: Some("flags"), sdna_flag: Some("CLOTH_COLLSETTINGS_FLAG_ENABLED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_dependency_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", CLOTH_COLLSETTINGS_FLAG_ENABLED)", "label(\"Enable Collision\")", "description(\"Enable collisions with other objects\")", "update(\"rna_cloth_dependency_update\")"] },
            PropDef { identifier: "distance_min", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Minimum Distance"), description: Some("Minimum distance between collision objects before collision response takes effect"), sdna: Some("epsilon"), sdna_flag: None, range: Some((0.001, 1.0)), range_raw: Some("0.001f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"epsilon\")", "range(0.001f, 1.0f)", "label(\"Minimum Distance\")", "description(\"Minimum distance between collision objects before collision response takes effect\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "friction", kind: "float", subtype: None, label: Some("Friction"), description: Some("Friction force if a collision happened (higher = less movement)"), sdna: None, sdna_flag: None, range: Some((0.0, 80.0)), range_raw: Some("0.0f, 80.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, 80.0f)", "label(\"Friction\")", "description(\"Friction force if a collision happened (higher = less movement)\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "damping", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Restitution"), description: Some("Amount of velocity lost on collision"), sdna: Some("damping"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: Some("1.0f"), update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"damping\")", "range(0.0f, 1.0f)", "default_value(1.0f)", "label(\"Restitution\")", "description(\"Amount of velocity lost on collision\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "collision_quality", kind: "int", subtype: None, label: Some("Collision Quality"), description: Some("How many collision iterations should be done (higher is better quality but slower)"), sdna: Some("loop_count"), sdna_flag: None, range: Some((1.0, 32767.0)), range_raw: Some("1, SHRT_MAX"), soft_range: Some((1.0, 20.0)), step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"loop_count\")", "range(1, SHRT_MAX)", "soft_range(1, 20)", "label(\"Collision Quality\")", "description(\"How many collision iterations should be done (higher is better quality but slower)\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "impulse_clamp", kind: "float", subtype: None, label: Some("Impulse Clamping"), description: Some("Clamp collision impulses to avoid instability (0.0 to disable clamping)"), sdna: Some("clamp"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"clamp\")", "range(0.0f, 100.0f)", "label(\"Impulse Clamping\")", "description(\"Clamp collision impulses to avoid instability (0.0 to disable clamping)\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "use_self_collision", kind: "bool", subtype: None, label: Some("Enable Self Collision"), description: Some("Enable self collisions"), sdna: Some("flags"), sdna_flag: Some("CLOTH_COLLSETTINGS_FLAG_SELF"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flags\", CLOTH_COLLSETTINGS_FLAG_SELF)", "label(\"Enable Self Collision\")", "description(\"Enable self collisions\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "self_distance_min", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Self Minimum Distance"), description: Some("Minimum distance between cloth faces before collision response takes effect"), sdna: Some("selfepsilon"), sdna_flag: None, range: Some((0.001, 0.1)), range_raw: Some("0.001f, 0.1f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"selfepsilon\")", "range(0.001f, 0.1f)", "label(\"Self Minimum Distance\")", "description(\"Minimum distance between cloth faces before collision response takes effect\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "self_friction", kind: "float", subtype: None, label: Some("Self Friction"), description: Some("Friction with self contact"), sdna: None, sdna_flag: None, range: Some((0.0, 80.0)), range_raw: Some("0.0f, 80.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(0.0f, 80.0f)", "label(\"Self Friction\")", "description(\"Friction with self contact\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "collection", kind: "pointer", subtype: None, label: Some("Collision Collection"), description: Some("Limit colliders to this Collection"), sdna: Some("group"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_dependency_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"group\")", "editable()", "label(\"Collision Collection\")", "description(\"Limit colliders to this Collection\")", "update(\"rna_cloth_dependency_update\")"] },
            PropDef { identifier: "vertex_group_self_collisions", kind: "string", subtype: None, label: Some("Selfcollision Vertex Group"), description: Some("Triangles with all vertices in this group are not used during self collisions"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_CollSettings_selfcol_vgroup_get\", \"rna_CollSettings_selfcol_vgroup_length\", \"rna_CollSettings_selfcol_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_CollSettings_selfcol_vgroup_get\", \"rna_CollSettings_selfcol_vgroup_length\", \"rna_CollSettings_selfcol_vgroup_set\")", "overridable_library(false)", "label(\"Selfcollision Vertex Group\")", "description(\"Triangles with all vertices in this group are not used during self collisions\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "vertex_group_object_collisions", kind: "string", subtype: None, label: Some("Collision Vertex Group"), description: Some("Triangles with all vertices in this group are not used during object collisions"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: Some("\"rna_CollSettings_objcol_vgroup_get\", \"rna_CollSettings_objcol_vgroup_length\", \"rna_CollSettings_objcol_vgroup_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_CollSettings_objcol_vgroup_get\", \"rna_CollSettings_objcol_vgroup_length\", \"rna_CollSettings_objcol_vgroup_set\")", "overridable_library(false)", "label(\"Collision Vertex Group\")", "description(\"Triangles with all vertices in this group are not used during object collisions\")", "update(\"rna_cloth_update\")"] },
            PropDef { identifier: "self_impulse_clamp", kind: "float", subtype: None, label: Some("Impulse Clamping"), description: Some("Clamp collision impulses to avoid instability (0.0 to disable clamping)"), sdna: Some("self_clamp"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_cloth_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"self_clamp\")", "range(0.0f, 100.0f)", "label(\"Impulse Clamping\")", "description(\"Clamp collision impulses to avoid instability (0.0 to disable clamping)\")", "update(\"rna_cloth_update\")"] },
        ],
        functions: &[
        ],
    },
];

// ---------------------------------------------------------------------------
// Hand-written accessor logic over local stand-ins for the cloth DNA.
// The paired stiffness setters keep each "max" value at or above its
// base value; vertex-group and shape-key properties are index-backed
// names resolved against the owning object's lists, modelled here as
// plain name lists. Depsgraph tagging / notifiers / modifier freeing
// are returned as effects for the host (see STATUS).
// ---------------------------------------------------------------------------

pub const CLOTH_BENDING_LINEAR: i32 = 0;
pub const CLOTH_BENDING_ANGULAR: i32 = 1;

/// What an update callback asks the host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClothUpdate {
    /// Tag the owner object for geometry recalc + modifier notifier.
    GeometryTag,
    /// Rebuild depsgraph relations, then the geometry tag.
    RelationsThenGeometry,
    /// Free the cloth modifier's cached data, then the geometry tag
    /// (pinning changes invalidate the simulation setup).
    FreeModifierThenGeometry,
}

/// Resolve a stored vertex-group index to a name. Index 0 (and any
/// out-of-range index) means "no group" and reads as empty, matching
/// the shared object vertex-group RNA helpers.
pub fn vgroup_name_get(groups: &[String], index: i32) -> &str {
    if index >= 1 {
        groups.get((index - 1) as usize).map(|s| s.as_str()).unwrap_or("")
    } else {
        ""
    }
}

pub fn vgroup_name_length(groups: &[String], index: i32) -> usize {
    vgroup_name_get(groups, index).len()
}

/// Store a vertex-group by name; unknown or empty names clear it.
pub fn vgroup_name_set(groups: &[String], value: &str) -> i32 {
    if value.is_empty() {
        return 0;
    }
    match groups.iter().position(|g| g == value) {
        Some(pos) => pos as i32 + 1,
        None => 0,
    }
}

/// Shape-key index accessors: same 1-based convention, but an
/// unresolvable assignment keeps the previous index upstream.
pub fn shapekey_index_get(keys: &[String], index: i32) -> Option<&str> {
    if index >= 1 {
        keys.get((index - 1) as usize).map(|s| s.as_str())
    } else {
        None
    }
}

pub fn shapekey_index_set(keys: &[String], value: Option<&str>, previous: i32) -> i32 {
    match value {
        None => 0,
        Some(name) => match keys.iter().position(|k| k == name) {
            Some(pos) => pos as i32 + 1,
            None => previous,
        },
    }
}

/// Escape a name for embedding in an RNA path `["..."]` segment.
pub fn escape_rna_path_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Stand-in for `ClothSimSettings` (fields the accessors touch).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClothSettings {
    pub bending_model: i32,
    pub bending: f32,
    pub max_bend: f32,
    pub tension: f32,
    pub max_tension: f32,
    pub compression: f32,
    pub max_compression: f32,
    pub shear: f32,
    pub max_shear: f32,
    pub max_sewing: f32,
    pub shrink_min: f32,
    pub shrink_max: f32,
    pub internal_tension: f32,
    pub max_internal_tension: f32,
    pub internal_compression: f32,
    pub max_internal_compression: f32,
    pub gravity: [f32; 3],
    pub vgroup_mass: i32,
    pub vgroup_shrink: i32,
    pub vgroup_struct: i32,
    pub vgroup_shear: i32,
    pub vgroup_bend: i32,
    pub vgroup_intern: i32,
    pub vgroup_pressure: i32,
    pub shapekey_rest: i32,
}

macro_rules! paired_setters {
    ($($base:ident, $max:ident, $set_base:ident, $set_max:ident);* $(;)?) => {
        impl ClothSettings {
            $(
                /// Setting the base value raises the max to match.
                pub fn $set_base(&mut self, value: f32) {
                    self.$base = value;
                    self.$max = self.$max.max(value);
                }
                /// Setting the max never drops it below the base.
                pub fn $set_max(&mut self, value: f32) {
                    self.$max = value.max(self.$base);
                }
            )*
        }
    };
}

paired_setters! {
    bending, max_bend, set_bending, set_max_bend;
    tension, max_tension, set_tension, set_max_tension;
    compression, max_compression, set_compression, set_max_compression;
    shear, max_shear, set_shear, set_max_shear;
    shrink_min, shrink_max, set_shrink_min, set_shrink_max;
    internal_tension, max_internal_tension, set_internal_tension, set_max_internal_tension;
    internal_compression, max_internal_compression, set_internal_compression, set_max_internal_compression;
}

impl ClothSettings {
    /// `rna_ClothSettings_max_sewing_set`: clamped at zero below.
    pub fn set_max_sewing(&mut self, value: f32) {
        self.max_sewing = value.max(0.0);
    }

    pub fn gravity(&self) -> [f32; 3] {
        self.gravity
    }
    pub fn set_gravity(&mut self, values: [f32; 3]) {
        self.gravity = values;
    }

    /// Internal-spring properties are only editable with the angular
    /// bending model; returns the reason when they are not.
    pub fn internal_editable(&self) -> Result<(), &'static str> {
        if self.bending_model == CLOTH_BENDING_LINEAR {
            Err("Only available with angular bending springs.")
        } else {
            Ok(())
        }
    }

    /// RNA path when reached through a cloth modifier.
    pub fn path_via_modifier(modifier_name: &str) -> String {
        format!("modifiers[\"{}\"].settings", escape_rna_path_name(modifier_name))
    }
    /// RNA path when reached through hair dynamics.
    pub fn path_via_particle_system(psys_name: &str) -> String {
        format!(
            "particle_systems[\"{}\"].cloth.settings",
            escape_rna_path_name(psys_name)
        )
    }
}

/// Stand-in for `ClothCollSettings` vertex-group fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClothCollisionSettings {
    pub vgroup_selfcol: i32,
    pub vgroup_objcol: i32,
}

impl ClothCollisionSettings {
    pub fn path_via_modifier(modifier_name: &str) -> String {
        format!(
            "modifiers[\"{}\"].collision_settings",
            escape_rna_path_name(modifier_name)
        )
    }
    pub fn path_via_particle_system(psys_name: &str) -> String {
        format!(
            "particle_systems[\"{}\"].cloth.collision_settings",
            escape_rna_path_name(psys_name)
        )
    }
}

pub fn cloth_update_effect() -> ClothUpdate {
    ClothUpdate::GeometryTag
}
pub fn cloth_dependency_update_effect() -> ClothUpdate {
    ClothUpdate::RelationsThenGeometry
}
pub fn cloth_pinning_changed_effect() -> ClothUpdate {
    ClothUpdate::FreeModifierThenGeometry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_setters_keep_max_above_base() {
        let mut s = ClothSettings::default();
        s.set_tension(15.0);
        assert_eq!((s.tension, s.max_tension), (15.0, 15.0));
        s.set_max_tension(10.0);
        assert_eq!(s.max_tension, 15.0);
        s.set_max_tension(20.0);
        s.set_tension(12.0);
        assert_eq!((s.tension, s.max_tension), (12.0, 20.0));
        s.set_shrink_min(0.5);
        assert_eq!(s.shrink_max, 0.5);
        s.set_max_sewing(-3.0);
        assert_eq!(s.max_sewing, 0.0);
    }

    #[test]
    fn vgroup_and_shapekey_name_resolution() {
        let groups = vec!["Pin".to_string(), "Weight".to_string()];
        assert_eq!(vgroup_name_get(&groups, 0), "");
        assert_eq!(vgroup_name_get(&groups, 2), "Weight");
        assert_eq!(vgroup_name_length(&groups, 1), 3);
        assert_eq!(vgroup_name_set(&groups, "Pin"), 1);
        assert_eq!(vgroup_name_set(&groups, "Missing"), 0);
        assert_eq!(shapekey_index_get(&groups, 1), Some("Pin"));
        assert_eq!(shapekey_index_set(&groups, Some("Missing"), 2), 2);
        assert_eq!(shapekey_index_set(&groups, None, 2), 0);
    }

    #[test]
    fn internal_editable_gated_by_bending_model() {
        // DNA default bending model is angular.
        let mut s = ClothSettings { bending_model: CLOTH_BENDING_ANGULAR, ..Default::default() };
        assert!(s.internal_editable().is_ok());
        s.bending_model = CLOTH_BENDING_LINEAR;
        assert!(s.internal_editable().is_err());
    }

    #[test]
    fn rna_paths_escape_names() {
        assert_eq!(
            ClothSettings::path_via_modifier("Cloth \"A\""),
            "modifiers[\"Cloth \\\"A\\\"\"].settings"
        );
        assert_eq!(
            ClothCollisionSettings::path_via_particle_system("Hair"),
            "particle_systems[\"Hair\"].cloth.collision_settings"
        );
    }

    #[test]
    fn definitions_and_solver_status_enum() {
        assert!(find_struct("ClothSettings").is_some());
        assert!(find_struct("ClothCollisionSettings").is_some());
        assert!(find_struct("ClothSolverResult").is_some());
        assert_eq!(enum_by_identifier(STATUS_ITEMS, "SUCCESS").unwrap().value, 1);
        assert_eq!(enum_by_identifier(STATUS_ITEMS, "INVALID_INPUT").unwrap().value, 8);
        let settings = find_struct("ClothSettings").unwrap();
        assert!(settings.property("vertex_group_mass").is_some()
            || settings.properties.iter().any(|p| p.funcs.map_or(false, |f| f.contains("mass_vgroup"))));
    }
}
