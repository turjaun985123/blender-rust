//! RNA definitions for light probes (plane, sphere, volume).
//!
//! Port of the upstream makesrna file: struct/property/function
//! definitions as data tables, plus the runtime accessor behaviour
//! implemented over local stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_lightprobe.cc";
pub const ORIGINAL_LINES: usize = 470;
pub const STATUS: &str = "written-partial: depsgraph geometry recalc tagging is recorded as an event; probe baking/capture itself is outside this file";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    /// Numeric value from the DNA enum (None only for separator rows).
    pub value: Option<i32>,
    /// C expression the value came from, kept for traceability.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA property (or function parameter) definition metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, string, enum, pointer, collection, *_array.
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA field name, empty when the property is purely computed.
    pub sdna: &'static str,
    /// DNA flag/bit expression for boolean properties, empty otherwise.
    pub sdna_flag: &'static str,
    pub subtype: &'static str,
    /// Array dimensions as written upstream, empty for scalars.
    pub array_dims: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_raw: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub soft_range_raw: &'static str,
    pub default_raw: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    pub maxlength: &'static str,
    /// Remaining builder modifiers, e.g. "editable=false", "never_null",
    /// "conditional:<condition>" for conditionally defined properties.
    pub flags: &'static [&'static str],
    /// Positional get/set/length/lookup callback names ("" = none).
    pub funcs: &'static [&'static str],
    /// Update callback arguments as written upstream.
    pub update: &'static str,
    /// Enum item table name for enum properties.
    pub enum_items: &'static str,
    pub struct_type: &'static str,
    pub translation_context: &'static str,
    pub icon: &'static str,
}

/// RNA function definition on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub call: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// RNA struct definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub refine_func: &'static str,
    pub path_func: &'static str,
    pub flags: &'static [&'static str],
    /// Shared definition helpers applied to this struct, with arguments.
    pub common: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

/// Look a struct definition up by RNA name.
pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look a property definition up on a struct by identifier.
pub fn property_def(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    struct_def(struct_name)?.properties.iter().find(|p| p.identifier == identifier)
}

/// Clamp `value` into a property hard range when one is defined.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Find an enum item by identifier in a table.
pub fn enum_item<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

/// Enum item table `parallax_type_items`.
pub const PARALLAX_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "LIGHTPROBE_SHAPE_ELLIPSOID", identifier: "ELIPSOID", icon: "ICON_NONE", name: "Sphere", description: "" },
    EnumItem { value: Some(1), value_expr: "LIGHTPROBE_SHAPE_BOX", identifier: "BOX", icon: "ICON_NONE", name: "Box", description: "" },
];

/// Enum item table `lightprobe_type_items`.
pub const LIGHTPROBE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "LIGHTPROBE_TYPE_SPHERE", identifier: "SPHERE", icon: "ICON_LIGHTPROBE_SPHERE", name: "Sphere", description: "Light probe that captures precise lighting from all directions at a single point in space" },
    EnumItem { value: Some(1), value_expr: "LIGHTPROBE_TYPE_PLANE", identifier: "PLANE", icon: "ICON_LIGHTPROBE_PLANE", name: "Plane", description: "Light probe that captures incoming light from a single direction on a plane" },
    EnumItem { value: Some(2), value_expr: "LIGHTPROBE_TYPE_VOLUME", identifier: "VOLUME", icon: "ICON_LIGHTPROBE_VOLUME", name: "Volume", description: "Light probe that captures low frequency lighting inside a volume" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "LightProbe",
        base: Some("ID"),
        label: "LightProbe",
        description: "Light Probe data-block for lighting capture objects",
        sdna: "",
        icon: "ICON_OUTLINER_DATA_LIGHTPROBE",
        refine_func: "rna_LightProbe_refine",
        path_func: "",
        flags: &[],
        common: &["rna_def_animdata_common(srna)"],
        properties: &[
            PropDef {
                identifier: "type",
                kind: "enum",
                label: "Type",
                description: "Type of light probe",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "conditional:default"],
                funcs: &[],
                update: "",
                enum_items: "lightprobe_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "clip_start",
                kind: "float",
                label: "Clip Start",
                description: "Probe clip start, below which objects will not appear in reflections",
                sdna: "clipsta",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: Some((1e-06, 3.4028234663852886e+38)),
                range_raw: "1e-6f, FLT_MAX",
                soft_range: Some((0.001, 3.4028234663852886e+38)),
                soft_range_raw: "0.001f, FLT_MAX",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["conditional:default"],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "show_clip",
                kind: "bool",
                label: "Clipping",
                description: "Show the clipping distances in the 3D view",
                sdna: "flag",
                sdna_flag: "LIGHTPROBE_FLAG_SHOW_CLIP_DIST",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "show_influence",
                kind: "bool",
                label: "Influence",
                description: "Show the influence volume in the 3D view",
                sdna: "flag",
                sdna_flag: "LIGHTPROBE_FLAG_SHOW_INFLUENCE",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "influence_distance",
                kind: "float",
                label: "Influence Distance",
                description: "Influence distance of the probe",
                sdna: "distinf",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "visibility_buffer_bias",
                kind: "float",
                label: "Visibility Bias",
                description: "Bias for reducing self shadowing (Deprecated)",
                sdna: "vis_bias",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.001, 9999.0)),
                range_raw: "0.001f, 9999.0f",
                soft_range: Some((0.001, 5.0)),
                soft_range_raw: "0.001f, 5.0f",
                default_raw: "",
                step: "1.0",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "visibility_bleed_bias",
                kind: "float",
                label: "Visibility Bleed Bias",
                description: "Bias for reducing light-bleed on variance shadow maps (Deprecated)",
                sdna: "vis_bleedbias",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "visibility_blur",
                kind: "float",
                label: "Visibility Blur",
                description: "Filter size of the visibility blur (Deprecated)",
                sdna: "vis_blur",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "visibility_collection",
                kind: "pointer",
                label: "Visibility Collection",
                description: "Restrict objects visible for this probe (Deprecated)",
                sdna: "visibility_grp",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable", "overridable_library"],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "Collection",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "invert_visibility_collection",
                kind: "bool",
                label: "Invert Collection",
                description: "Invert visibility collection (Deprecated)",
                sdna: "flag",
                sdna_flag: "LIGHTPROBE_FLAG_INVERT_GROUP",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable"],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "show_data",
                kind: "bool",
                label: "Display Data (Deprecated)",
                description: "Deprecated, use use_data_display instead",
                sdna: "flag",
                sdna_flag: "LIGHTPROBE_FLAG_SHOW_DATA",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library"],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_HIDE_ON, 1",
            },
            PropDef {
                identifier: "use_data_display",
                kind: "bool",
                label: "Display Data",
                description: "Display sampled data in the viewport to debug captured light",
                sdna: "flag",
                sdna_flag: "LIGHTPROBE_FLAG_SHOW_DATA",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library"],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "data_display_size",
                kind: "float",
                label: "Display Data Size",
                description: "Viewport display size of the sampled data",
                sdna: "data_display_size",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.01, 1.0)),
                soft_range_raw: "0.01f, 1.0f",
                default_raw: "",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "LightProbePlane",
        base: Some("LightProbe"),
        label: "Planar Probe",
        description: "Light probe that captures incoming light from a single direction on a plane",
        sdna: "LightProbe",
        icon: "ICON_LIGHTPROBE_PLANE",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "parallax_distance",
                kind: "float",
                label: "Parallax Radius",
                description: "Amount of parallax to use for reflections on Blended materials or Shader To RGB evaluation",
                sdna: "distpar",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "LightProbeSphere",
        base: Some("LightProbe"),
        label: "Spherical Probe",
        description: "Light probe that captures precise lighting from all directions at a single point in space",
        sdna: "LightProbe",
        icon: "ICON_LIGHTPROBE_SPHERE",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "influence_type",
                kind: "enum",
                label: "Type",
                description: "Type of influence volume",
                sdna: "attenuation_type",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "parallax_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "falloff",
                kind: "float",
                label: "Falloff",
                description: "Control how fast the probe influence decreases",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "clip_end",
                kind: "float",
                label: "Clip End",
                description: "Probe clip end, beyond which objects will not appear in reflections",
                sdna: "clipend",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: Some((1e-06, 3.4028234663852886e+38)),
                range_raw: "1e-6f, FLT_MAX",
                soft_range: Some((0.001, 3.4028234663852886e+38)),
                soft_range_raw: "0.001f, FLT_MAX",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_custom_parallax",
                kind: "bool",
                label: "Use Custom Parallax",
                description: "Enable custom settings for the parallax correction volume",
                sdna: "flag",
                sdna_flag: "LIGHTPROBE_FLAG_CUSTOM_PARALLAX",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "show_parallax",
                kind: "bool",
                label: "Parallax",
                description: "Show the parallax correction volume in the 3D view",
                sdna: "flag",
                sdna_flag: "LIGHTPROBE_FLAG_SHOW_PARALLAX",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "parallax_type",
                kind: "enum",
                label: "Type",
                description: "Type of parallax volume",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "parallax_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "parallax_distance",
                kind: "float",
                label: "Parallax Radius",
                description: "Lowest corner of the parallax bounding box",
                sdna: "distpar",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "LightProbeVolume",
        base: Some("LightProbe"),
        label: "Volume Probe",
        description: "Light probe that captures low frequency lighting inside a volume",
        sdna: "LightProbe",
        icon: "ICON_LIGHTPROBE_VOLUME",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "intensity",
                kind: "float",
                label: "Intensity",
                description: "Modify the intensity of the lighting captured by this probe",
                sdna: "intensity",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 3.0)),
                soft_range_raw: "0.0f, 3.0f",
                default_raw: "",
                step: "1.0",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "resolution_x",
                kind: "int",
                label: "Resolution X",
                description: "Number of samples along the x axis of the volume",
                sdna: "grid_resolution_x",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 256.0)),
                range_raw: "1, 256",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "resolution_y",
                kind: "int",
                label: "Resolution Y",
                description: "Number of samples along the y axis of the volume",
                sdna: "grid_resolution_y",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 256.0)),
                range_raw: "1, 256",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "resolution_z",
                kind: "int",
                label: "Resolution Z",
                description: "Number of samples along the z axis of the volume",
                sdna: "grid_resolution_z",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 256.0)),
                range_raw: "1, 256",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "capture_distance",
                kind: "float",
                label: "Capture Distance",
                description: "Distance around the probe volume that will be considered during the bake",
                sdna: "clipend",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: Some((1e-06, 3.4028234663852886e+38)),
                range_raw: "1e-6f, FLT_MAX",
                soft_range: Some((0.001, 3.4028234663852886e+38)),
                soft_range_raw: "0.001f, FLT_MAX",
                default_raw: "",
                step: "",
                precision: "1",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "normal_bias",
                kind: "float",
                label: "Normal Bias",
                description: "Offset sampling of the irradiance grid in the surface normal direction to reduce light bleeding",
                sdna: "grid_normal_bias",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1.0)),
                soft_range_raw: "0.0f, 1.0f",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "view_bias",
                kind: "float",
                label: "View Bias",
                description: "Offset sampling of the irradiance grid in the viewing direction to reduce light bleeding",
                sdna: "grid_view_bias",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1.0)),
                soft_range_raw: "0.0f, 1.0f",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "facing_bias",
                kind: "float",
                label: "Facing Bias",
                description: "Smoother irradiance interpolation but introduce light bleeding",
                sdna: "grid_facing_bias",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1.0)),
                soft_range_raw: "0.0f, 1.0f",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "bake_samples",
                kind: "int",
                label: "Bake Samples",
                description: "Number of ray directions to evaluate when baking",
                sdna: "grid_bake_samples",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 2147483647.0)),
                range_raw: "1, INT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "surface_bias",
                kind: "float",
                label: "Surface Offset",
                description: "Moves capture points away from surfaces to prevent artifacts",
                sdna: "grid_surface_bias",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "escape_bias",
                kind: "float",
                label: "Search Distance",
                description: "Distance to search for valid capture positions to prevent lighting artifacts",
                sdna: "grid_escape_bias",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "surfel_density",
                kind: "int",
                label: "Surfel Resolution",
                description: "Number of surfels to spawn in one local unit distance (higher values improve quality)",
                sdna: "grid_surfel_density",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 2147483647.0)),
                range_raw: "1, INT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "validity_threshold",
                kind: "float",
                label: "Validity Threshold",
                description: "Ratio of front-facing surface hits under which a grid sample will not be considered for lighting",
                sdna: "grid_validity_threshold",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "dilation_threshold",
                kind: "float",
                label: "Dilation Threshold",
                description: "Ratio of front-facing surface hits under which a grid sample will reuse neighbors grid sample lighting",
                sdna: "grid_dilation_threshold",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "dilation_radius",
                kind: "float",
                label: "Dilation Radius",
                description: "Radius in grid sample to search valid grid samples to copy into invalid grid samples",
                sdna: "grid_dilation_radius",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((1.0, 5.0)),
                range_raw: "1.0f, 5.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "capture_world",
                kind: "bool",
                label: "Capture World",
                description: "Bake incoming light from the world instead of just the visibility for more accurate lighting, but lose correct blending to surrounding irradiance volumes",
                sdna: "grid_flag",
                sdna_flag: "LIGHTPROBE_GRID_CAPTURE_WORLD",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "capture_indirect",
                kind: "bool",
                label: "Capture Indirect",
                description: "Bake light bounces from light sources for more accurate lighting",
                sdna: "grid_flag",
                sdna_flag: "LIGHTPROBE_GRID_CAPTURE_INDIRECT",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "capture_emission",
                kind: "bool",
                label: "Capture Emission",
                description: "Bake emissive surfaces for more accurate lighting",
                sdna: "grid_flag",
                sdna_flag: "LIGHTPROBE_GRID_CAPTURE_EMISSION",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "clamp_direct",
                kind: "float",
                label: "Clamp Direct",
                description: "Clamp the direct lighting intensity to reduce noise (0 to disable)",
                sdna: "grid_clamp_direct",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "clamp_indirect",
                kind: "float",
                label: "Clamp Indirect",
                description: "Clamp the indirect lighting intensity to reduce noise (0 to disable)",
                sdna: "grid_clamp_indirect",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_MATERIAL | ND_SHADING, \"rna_LightProbe_recalc\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
];

// ---- Local model and runtime behaviour ----

/// DNA light-probe types (`eLightProbeType`).
pub const LIGHTPROBE_TYPE_SPHERE: i32 = 0;
pub const LIGHTPROBE_TYPE_PLANE: i32 = 1;
pub const LIGHTPROBE_TYPE_VOLUME: i32 = 2;
/// DNA influence/parallax shapes (`eLightProbeShape`).
pub const LIGHTPROBE_SHAPE_ELLIPSOID: i32 = 0;
pub const LIGHTPROBE_SHAPE_BOX: i32 = 1;
/// DNA probe flag bits (`eLightProbe_Flag`).
pub const LIGHTPROBE_FLAG_CUSTOM_PARALLAX: i32 = 1 << 0;
pub const LIGHTPROBE_FLAG_SHOW_INFLUENCE: i32 = 1 << 1;
pub const LIGHTPROBE_FLAG_SHOW_PARALLAX: i32 = 1 << 2;
pub const LIGHTPROBE_FLAG_SHOW_CLIP_DIST: i32 = 1 << 3;
pub const LIGHTPROBE_FLAG_SHOW_DATA: i32 = 1 << 4;
pub const LIGHTPROBE_FLAG_INVERT_GROUP: i32 = 1 << 5;
/// DNA volume capture bits.
pub const LIGHTPROBE_GRID_CAPTURE_WORLD: i32 = 1 << 0;
pub const LIGHTPROBE_GRID_CAPTURE_INDIRECT: i32 = 1 << 1;
pub const LIGHTPROBE_GRID_CAPTURE_EMISSION: i32 = 1 << 2;

/// Stand-in for the DNA `LightProbe` data-block. Fields for the plane,
/// sphere and volume variants live side by side, as they do in DNA.
#[derive(Debug, Clone, PartialEq)]
pub struct LightProbe {
    pub probe_type: i32,
    pub flag: i32,
    pub clip_start: f32,
    pub influence_distance: f32,
    pub attenuation_type: i32,
    pub parallax_type: i32,
    pub parallax_distance: f32,
    pub falloff: f32,
    pub clip_end: f32,
    // Volume (irradiance grid) settings.
    pub intensity: f32,
    pub resolution: [i32; 3],
    pub capture_distance: f32,
    pub bake_samples: i32,
    pub surfel_density: i32,
    pub grid_capture_flag: i32,
    /// Update notifications recorded by the RNA update callbacks.
    pub events: Vec<&'static str>,
}

impl Default for LightProbe {
    fn default() -> Self {
        Self {
            probe_type: LIGHTPROBE_TYPE_SPHERE,
            flag: LIGHTPROBE_FLAG_SHOW_INFLUENCE,
            clip_start: 0.05,
            influence_distance: 5.0,
            attenuation_type: LIGHTPROBE_SHAPE_ELLIPSOID,
            parallax_type: LIGHTPROBE_SHAPE_ELLIPSOID,
            parallax_distance: 5.0,
            falloff: 1.0,
            clip_end: 1000.0,
            intensity: 1.0,
            resolution: [4, 4, 4],
            capture_distance: 0.0,
            bake_samples: 128,
            surfel_density: 1,
            grid_capture_flag: LIGHTPROBE_GRID_CAPTURE_WORLD
                | LIGHTPROBE_GRID_CAPTURE_INDIRECT
                | LIGHTPROBE_GRID_CAPTURE_EMISSION,
            events: Vec::new(),
        }
    }
}

impl LightProbe {
    /// `rna_LightProbe_refine`: the RNA struct name for this probe type.
    pub fn refine(&self) -> &'static str {
        match self.probe_type {
            LIGHTPROBE_TYPE_PLANE => "LightProbePlane",
            LIGHTPROBE_TYPE_SPHERE => "LightProbeSphere",
            LIGHTPROBE_TYPE_VOLUME => "LightProbeVolume",
            _ => "LightProbe",
        }
    }

    /// `rna_LightProbe_recalc`: tag the owner ID for a geometry recalc.
    pub fn recalc(&mut self) {
        self.events.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)");
    }

    fn flag_bit(&self, bit: i32) -> bool {
        self.flag & bit != 0
    }
    fn set_flag_bit(&mut self, bit: i32, value: bool) {
        if value {
            self.flag |= bit;
        } else {
            self.flag &= !bit;
        }
    }

    pub fn show_influence(&self) -> bool {
        self.flag_bit(LIGHTPROBE_FLAG_SHOW_INFLUENCE)
    }
    pub fn set_show_influence(&mut self, value: bool) {
        self.set_flag_bit(LIGHTPROBE_FLAG_SHOW_INFLUENCE, value);
    }
    pub fn show_clip(&self) -> bool {
        self.flag_bit(LIGHTPROBE_FLAG_SHOW_CLIP_DIST)
    }
    pub fn set_show_clip(&mut self, value: bool) {
        self.set_flag_bit(LIGHTPROBE_FLAG_SHOW_CLIP_DIST, value);
    }
    pub fn show_parallax(&self) -> bool {
        self.flag_bit(LIGHTPROBE_FLAG_SHOW_PARALLAX)
    }
    pub fn set_show_parallax(&mut self, value: bool) {
        self.set_flag_bit(LIGHTPROBE_FLAG_SHOW_PARALLAX, value);
    }
    pub fn use_custom_parallax(&self) -> bool {
        self.flag_bit(LIGHTPROBE_FLAG_CUSTOM_PARALLAX)
    }
    pub fn set_use_custom_parallax(&mut self, value: bool) {
        self.set_flag_bit(LIGHTPROBE_FLAG_CUSTOM_PARALLAX, value);
    }
    pub fn invert_visibility_collection(&self) -> bool {
        self.flag_bit(LIGHTPROBE_FLAG_INVERT_GROUP)
    }
    pub fn set_invert_visibility_collection(&mut self, value: bool) {
        self.set_flag_bit(LIGHTPROBE_FLAG_INVERT_GROUP, value);
    }
    pub fn show_data(&self) -> bool {
        self.flag_bit(LIGHTPROBE_FLAG_SHOW_DATA)
    }
    pub fn set_show_data(&mut self, value: bool) {
        self.set_flag_bit(LIGHTPROBE_FLAG_SHOW_DATA, value);
    }

    pub fn capture_world(&self) -> bool {
        self.grid_capture_flag & LIGHTPROBE_GRID_CAPTURE_WORLD != 0
    }
    pub fn set_capture_world(&mut self, value: bool) {
        set_bit(&mut self.grid_capture_flag, LIGHTPROBE_GRID_CAPTURE_WORLD, value);
    }
    pub fn capture_indirect(&self) -> bool {
        self.grid_capture_flag & LIGHTPROBE_GRID_CAPTURE_INDIRECT != 0
    }
    pub fn set_capture_indirect(&mut self, value: bool) {
        set_bit(&mut self.grid_capture_flag, LIGHTPROBE_GRID_CAPTURE_INDIRECT, value);
    }
    pub fn capture_emission(&self) -> bool {
        self.grid_capture_flag & LIGHTPROBE_GRID_CAPTURE_EMISSION != 0
    }
    pub fn set_capture_emission(&mut self, value: bool) {
        set_bit(&mut self.grid_capture_flag, LIGHTPROBE_GRID_CAPTURE_EMISSION, value);
    }

    /// Total irradiance-grid samples implied by the volume resolution.
    pub fn grid_sample_count(&self) -> i64 {
        self.resolution.iter().map(|&r| r.max(0) as i64).product()
    }
}

fn set_bit(flag: &mut i32, bit: i32, value: bool) {
    if value {
        *flag |= bit;
    } else {
        *flag &= !bit;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refine_maps_types_to_structs() {
        let mut probe = LightProbe::default();
        assert_eq!(probe.refine(), "LightProbeSphere");
        probe.probe_type = LIGHTPROBE_TYPE_PLANE;
        assert_eq!(probe.refine(), "LightProbePlane");
        probe.probe_type = LIGHTPROBE_TYPE_VOLUME;
        assert_eq!(probe.refine(), "LightProbeVolume");
        probe.probe_type = 42;
        assert_eq!(probe.refine(), "LightProbe");
    }

    #[test]
    fn flag_accessors_are_independent() {
        let mut probe = LightProbe::default();
        assert!(probe.show_influence());
        probe.set_show_clip(true);
        probe.set_use_custom_parallax(true);
        assert!(probe.show_clip() && probe.use_custom_parallax() && probe.show_influence());
        probe.set_show_influence(false);
        assert!(!probe.show_influence() && probe.show_clip());
        probe.set_capture_world(false);
        assert!(!probe.capture_world() && probe.capture_indirect());
        probe.recalc();
        assert_eq!(probe.events.len(), 1);
    }

    #[test]
    fn struct_table_and_enums() {
        assert_eq!(struct_def("LightProbeVolume").unwrap().base, Some("LightProbe"));
        assert_eq!(enum_item(LIGHTPROBE_TYPE_ITEMS, "PLANE").unwrap().value, Some(1));
        // The upstream identifier spelling is kept verbatim.
        assert_eq!(enum_item(PARALLAX_TYPE_ITEMS, "ELIPSOID").unwrap().value, Some(0));
        let clip = property_def("LightProbe", "clip_start").unwrap();
        assert_eq!(clip.sdna, "clipsta");
        assert!(clip.range.is_some());
    }
}
