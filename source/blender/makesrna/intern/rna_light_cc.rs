//! RNA definitions for light data-blocks (point, sun, spot, area).
//!
//! Port of the upstream makesrna file: struct/property/function
//! definitions as data tables, plus the runtime accessor behaviour
//! implemented over local stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_light.cc";
pub const ORIGINAL_LINES: usize = 616;
pub const STATUS: &str = "written-partial: blackbody temperature conversion is a Planckian approximation instead of the color-management transform; depsgraph/notifier delivery is recorded as events";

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

/// Enum item table `rna_enum_light_type_items_data`.
pub const RNA_ENUM_LIGHT_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "LA_LOCAL", identifier: "POINT", icon: "0", name: "Point", description: "Omnidirectional point light source" },
    EnumItem { value: Some(1), value_expr: "LA_SUN", identifier: "SUN", icon: "0", name: "Sun", description: "Constant direction parallel ray light source" },
    EnumItem { value: Some(2), value_expr: "LA_SPOT", identifier: "SPOT", icon: "0", name: "Spot", description: "Directional cone light source" },
    EnumItem { value: Some(4), value_expr: "LA_AREA", identifier: "AREA", icon: "0", name: "Area", description: "Directional area light source" },
];

/// Enum item table `prop_areashape_items`.
pub const PROP_AREASHAPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "LA_AREA_SQUARE", identifier: "SQUARE", icon: "0", name: "Square", description: "" },
    EnumItem { value: Some(1), value_expr: "LA_AREA_RECT", identifier: "RECTANGLE", icon: "0", name: "Rectangle", description: "" },
    EnumItem { value: Some(4), value_expr: "LA_AREA_DISK", identifier: "DISK", icon: "0", name: "Disk", description: "" },
    EnumItem { value: Some(5), value_expr: "LA_AREA_ELLIPSE", identifier: "ELLIPSE", icon: "0", name: "Ellipse", description: "" },
];

/// Properties added by shared helper `rna_def_light_api(rna::StructBuilder srna)`.
pub const COMMON_RNA_DEF_LIGHT_API: &[PropDef] = &[];

/// Functions added by shared helper `rna_def_light_api`.
pub const COMMON_RNA_DEF_LIGHT_API_FUNCTIONS: &[FuncDef] = &[
    FuncDef {
        identifier: "area",
        call: "rna_Light_area",
        description: "Compute light area based on type and shape. The normalize option divides light intensity by this area",
        flags: &[],
        params: &[
            PropDef {
                identifier: "matrix_world",
                kind: "float_array",
                label: "",
                description: "Object to world space transformation matrix",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_MATRIX",
                array_dims: "{4, 4}",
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
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "area",
                kind: "float",
                label: "",
                description: "",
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
                flags: &["function_return"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
    },
];

/// Properties added by shared helper `rna_def_light_energy(rna::StructBuilder srna, const short light_type)`.
pub const COMMON_RNA_DEF_LIGHT_ENERGY: &[PropDef] = &[
    PropDef {
        identifier: "energy",
        kind: "float",
        label: "Strength",
        description: "Sunlight strength in watts per meter squared (W/m²)",
        sdna: "",
        sdna_flag: "",
        subtype: "",
        array_dims: "",
        range: None,
        range_raw: "",
        soft_range: Some((0.0, 10.0)),
        soft_range_raw: "0.0f, 10.0f",
        default_raw: "",
        step: "1",
        precision: "",
        maxlength: "",
        flags: &["conditional:case LA_SUN", "lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_draw_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "energy",
        kind: "float",
        label: "Power",
        description: "The energy this light would emit over its entire area if it wasn't limited by the spot angle, in units of radiant power (W)",
        sdna: "",
        sdna_flag: "",
        subtype: "",
        array_dims: "",
        range: None,
        range_raw: "",
        soft_range: Some((0.0, 1000000.0)),
        soft_range_raw: "0.0f, 1000000.0f",
        default_raw: "",
        step: "",
        precision: "",
        maxlength: "",
        flags: &["conditional:case LA_SPOT", "lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_draw_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "energy",
        kind: "float",
        label: "Power",
        description: "Light energy emitted over the entire area of the light in all directions, in units of radiant power (W)",
        sdna: "",
        sdna_flag: "",
        subtype: "",
        array_dims: "",
        range: None,
        range_raw: "",
        soft_range: Some((0.0, 1000000.0)),
        soft_range_raw: "0.0f, 1000000.0f",
        default_raw: "",
        step: "",
        precision: "",
        maxlength: "",
        flags: &["conditional:default", "lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_draw_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
];

/// Properties added by shared helper `rna_def_light_shadow(rna::StructBuilder srna, bool sun)`.
pub const COMMON_RNA_DEF_LIGHT_SHADOW: &[PropDef] = &[
    PropDef {
        identifier: "shadow_buffer_clip_start",
        kind: "float",
        label: "Shadow Buffer Clip Start",
        description: "Shadow map clip start, below which objects will not generate shadows",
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
        flags: &["conditional:default", "lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_draw_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "shadow_soft_size",
        kind: "float",
        label: "Shadow Soft Size",
        description: "Light size for ray shadow sampling (Raytraced shadows)",
        sdna: "radius",
        sdna_flag: "",
        subtype: "PROP_DISTANCE",
        array_dims: "",
        range: Some((0.0, 3.4028234663852886e+38)),
        range_raw: "0.0f, FLT_MAX",
        soft_range: Some((0.0, 100.0)),
        soft_range_raw: "0, 100",
        default_raw: "",
        step: "0.1",
        precision: "",
        maxlength: "",
        flags: &["lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_draw_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "shadow_filter_radius",
        kind: "float",
        label: "Shadow Filter Radius",
        description: "Blur shadow aliasing using Percentage Closer Filtering",
        sdna: "",
        sdna_flag: "",
        subtype: "",
        array_dims: "",
        range: Some((0.0, 3.4028234663852886e+38)),
        range_raw: "0.0f, FLT_MAX",
        soft_range: Some((0.0, 5.0)),
        soft_range_raw: "0.0f, 5.0f",
        default_raw: "",
        step: "1.0f",
        precision: "2",
        maxlength: "",
        flags: &["lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "shadow_maximum_resolution",
        kind: "float",
        label: "Shadows Resolution Limit",
        description: "Minimum size of a shadow map pixel. Higher values use less memory at the cost of shadow quality.",
        sdna: "",
        sdna_flag: "",
        subtype: "PROP_DISTANCE",
        array_dims: "",
        range: Some((0.0, 3.4028234663852886e+38)),
        range_raw: "0.0f, FLT_MAX",
        soft_range: Some((0.0001, 0.02)),
        soft_range_raw: "0.0001f, 0.020f",
        default_raw: "",
        step: "0.05f",
        precision: "4",
        maxlength: "",
        flags: &["lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "use_shadow_jitter",
        kind: "bool",
        label: "Shadow Jitter",
        description: "Enable jittered soft shadows to increase shadow precision (disabled in viewport unless enabled in the render settings). Has a high performance impact.",
        sdna: "mode",
        sdna_flag: "LA_SHADOW_JITTER",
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
        flags: &["lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "shadow_jitter_overblur",
        kind: "float",
        label: "Shadow Jitter Overblur",
        description: "Apply shadow tracing to each jittered sample to reduce under-sampling artifacts",
        sdna: "",
        sdna_flag: "",
        subtype: "PROP_PERCENTAGE",
        array_dims: "",
        range: Some((0.0, 100.0)),
        range_raw: "0.0f, 100.0f",
        soft_range: Some((0.0, 20.0)),
        soft_range_raw: "0.0f, 20.0f",
        default_raw: "",
        step: "",
        precision: "0",
        maxlength: "",
        flags: &["lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "shadow_cascade_max_distance",
        kind: "float",
        label: "Cascade Max Distance",
        description: "End distance of the cascaded shadow map (only in perspective view)",
        sdna: "cascade_max_dist",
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
        flags: &["conditional:sun", "lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "shadow_cascade_count",
        kind: "int",
        label: "Cascade Count",
        description: "Number of texture used by the cascaded shadow map",
        sdna: "cascade_count",
        sdna_flag: "",
        subtype: "",
        array_dims: "",
        range: Some((1.0, 4.0)),
        range_raw: "1, 4",
        soft_range: None,
        soft_range_raw: "",
        default_raw: "",
        step: "",
        precision: "",
        maxlength: "",
        flags: &["conditional:sun", "lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "shadow_cascade_exponent",
        kind: "float",
        label: "Exponential Distribution",
        description: "Higher value increase resolution towards the viewpoint",
        sdna: "cascade_exponent",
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
        flags: &["conditional:sun", "lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "shadow_cascade_fade",
        kind: "float",
        label: "Cascade Fade",
        description: "How smooth is the transition between each cascade",
        sdna: "cascade_fade",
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
        flags: &["conditional:sun", "lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
    PropDef {
        identifier: "use_absolute_resolution",
        kind: "bool",
        label: "Absolute Resolution Limit",
        description: "Limit the resolution at 1 unit from the light origin instead of relative to the shadowed pixel",
        sdna: "mode",
        sdna_flag: "LA_SHAD_RES_ABSOLUTE",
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
        flags: &["lib_overridable"],
        funcs: &[],
        update: "\"rna_Light_update\"",
        enum_items: "",
        struct_type: "",
        translation_context: "",
        icon: "",
    },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "Light",
        base: Some("ID"),
        label: "Light",
        description: "Light data-block for lighting a scene",
        sdna: "Light",
        icon: "ICON_LIGHT_DATA",
        refine_func: "rna_Light_refine",
        path_func: "",
        flags: &["translation_context(BLT_I18NCONTEXT_ID_LIGHT)"],
        common: &["rna_def_animdata_common(srna)", "rna_def_light_api(srna)"],
        properties: &[
            PropDef {
                identifier: "type",
                kind: "enum",
                label: "Type",
                description: "Type of light",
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
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "rna_enum_light_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_temperature",
                kind: "bool",
                label: "Use Temperature",
                description: "Use blackbody temperature to define a natural light color",
                sdna: "mode",
                sdna_flag: "LA_USE_TEMPERATURE",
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
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "color",
                kind: "float_array",
                label: "Color",
                description: "Light color",
                sdna: "r",
                sdna_flag: "",
                subtype: "PROP_COLOR",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "default_color",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "temperature",
                kind: "float",
                label: "Temperature",
                description: "Light color temperature in Kelvin",
                sdna: "temperature",
                sdna_flag: "",
                subtype: "PROP_COLOR_TEMPERATURE",
                array_dims: "",
                range: Some((800.0, 20000.0)),
                range_raw: "800.0f, 20000.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "400.0f",
                precision: "1",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "temperature_color",
                kind: "float_array",
                label: "Temperature Color",
                description: "Color from Temperature",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_COLOR",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Light_temperature_color_get"],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "specular_factor",
                kind: "float",
                label: "Specular Factor",
                description: "Specular reflection multiplier",
                sdna: "spec_fac",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1.0)),
                soft_range_raw: "0.0f, 1.0f",
                default_raw: "",
                step: "0.01",
                precision: "2",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "diffuse_factor",
                kind: "float",
                label: "Diffuse Factor",
                description: "Diffuse reflection multiplier",
                sdna: "diff_fac",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1.0)),
                soft_range_raw: "0.0f, 1.0f",
                default_raw: "",
                step: "0.01",
                precision: "2",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "transmission_factor",
                kind: "float",
                label: "Transmission Factor",
                description: "Transmission light multiplier",
                sdna: "transmission_fac",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1.0)),
                soft_range_raw: "0.0f, 1.0f",
                default_raw: "",
                step: "0.01",
                precision: "2",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "volume_factor",
                kind: "float",
                label: "Volume Factor",
                description: "Volume light multiplier",
                sdna: "volume_fac",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1.0)),
                soft_range_raw: "0.0f, 1.0f",
                default_raw: "",
                step: "0.01",
                precision: "2",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_custom_distance",
                kind: "bool",
                label: "Custom Attenuation",
                description: "Use custom attenuation distance instead of global light threshold",
                sdna: "mode",
                sdna_flag: "LA_CUSTOM_ATTENUATION",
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
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "cutoff_distance",
                kind: "float",
                label: "Cutoff Distance",
                description: "Distance at which the light influence will be set to 0",
                sdna: "att_dist",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.01, 100.0)),
                soft_range_raw: "0.01f, 100.0f",
                default_raw: "",
                step: "1.0",
                precision: "2",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_shadow",
                kind: "bool",
                label: "",
                description: "",
                sdna: "mode",
                sdna_flag: "LA_SHADOW",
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
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "exposure",
                kind: "float",
                label: "Exposure",
                description: "Scales the power of the light exponentially, multiplying the intensity by 2^exposure",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((-32.0, 32.0)),
                range_raw: "-32.0f, 32.0f",
                soft_range: Some((-10.0, 10.0)),
                soft_range_raw: "-10.0f, 10.0f",
                default_raw: "0.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "normalize",
                kind: "bool",
                label: "Normalize",
                description: "Normalize intensity by light area, for consistent total light output regardless of size and shape",
                sdna: "mode",
                sdna_flag: "LA_UNNORMALIZED",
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
                flags: &["sdna_negative", "animatable(false)", "lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "node_tree",
                kind: "pointer",
                label: "Node Tree",
                description: "Node tree for node based lights",
                sdna: "nodetree",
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
                flags: &["no_ownership(false)", "overridable_library"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_nodes",
                kind: "bool",
                label: "Use Nodes",
                description: "Use shader nodes to render the light",
                sdna: "use_nodes",
                sdna_flag: "1",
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
                flags: &["animatable(false)", "deprecated(\"Unused but kept for compatibility reasons. Setting the property \" \"has no effect, and getting it always returns True.\", 501, 600)"],
                funcs: &["rna_Light_use_nodes_get", "rna_Light_use_nodes_set"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "PointLight",
        base: Some("Light"),
        label: "Point Light",
        description: "Omnidirectional point Light",
        sdna: "Light",
        icon: "ICON_LIGHT_POINT",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &["rna_def_light_energy(srna, LA_LOCAL)", "rna_def_light_shadow(srna, false)"],
        properties: &[
            PropDef {
                identifier: "use_soft_falloff",
                kind: "bool",
                label: "Soft Falloff",
                description: "Apply falloff to avoid sharp edges when the light geometry intersects with other objects",
                sdna: "mode",
                sdna_flag: "LA_USE_SOFT_FALLOFF",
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
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "AreaLight",
        base: Some("Light"),
        label: "Area Light",
        description: "Directional area Light",
        sdna: "Light",
        icon: "ICON_LIGHT_AREA",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &["rna_def_light_energy(srna, LA_AREA)", "rna_def_light_shadow(srna, false)"],
        properties: &[
            PropDef {
                identifier: "shape",
                kind: "enum",
                label: "Shape",
                description: "Shape of the area Light",
                sdna: "area_shape",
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
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "prop_areashape_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "size",
                kind: "float",
                label: "Size",
                description: "Size of the area of the area light, X direction size for rectangle shapes",
                sdna: "area_size",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0, 100",
                default_raw: "",
                step: "0.1",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "size_y",
                kind: "float",
                label: "Size Y",
                description: "Size of the area of the area light in the Y direction for rectangle shapes",
                sdna: "area_sizey",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0, 100",
                default_raw: "",
                step: "0.1",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spread",
                kind: "float",
                label: "Spread",
                description: "How widely the emitted light fans out, as in the case of a gridded softbox",
                sdna: "area_spread",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: Some((0.0, 3.141592653589793)),
                range_raw: "DEG2RADF(0.0f), DEG2RADF(180.0f)",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "SpotLight",
        base: Some("Light"),
        label: "Spot Light",
        description: "Directional cone Light",
        sdna: "Light",
        icon: "ICON_LIGHT_SPOT",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &["rna_def_light_energy(srna, LA_SPOT)", "rna_def_light_shadow(srna, false)"],
        properties: &[
            PropDef {
                identifier: "use_square",
                kind: "bool",
                label: "Square",
                description: "Cast a square spot light shape",
                sdna: "mode",
                sdna_flag: "LA_SQUARE",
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
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spot_blend",
                kind: "float",
                label: "Spot Blend",
                description: "The softness of the spotlight edge",
                sdna: "spotblend",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spot_size",
                kind: "float",
                label: "Beam Angle",
                description: "Angular diameter of the spotlight beam",
                sdna: "spotsize",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: Some((0.017453292519943295, 3.141592653589793)),
                range_raw: "DEG2RADF(1.0f), DEG2RADF(180.0f)",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "show_cone",
                kind: "bool",
                label: "Show Cone",
                description: "Display transparent cone in 3D view to visualize which objects are contained in it",
                sdna: "mode",
                sdna_flag: "LA_SHOW_CONE",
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
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_soft_falloff",
                kind: "bool",
                label: "Soft Falloff",
                description: "Apply falloff to avoid sharp edges when the light geometry intersects with other objects",
                sdna: "mode",
                sdna_flag: "LA_USE_SOFT_FALLOFF",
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
                flags: &["lib_overridable"],
                funcs: &[],
                update: "\"rna_Light_draw_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "SunLight",
        base: Some("Light"),
        label: "Sun Light",
        description: "Constant direction parallel ray Light",
        sdna: "Light",
        icon: "ICON_LIGHT_SUN",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &["rna_def_light_energy(srna, LA_SUN)", "rna_def_light_shadow(srna, true)"],
        properties: &[
            PropDef {
                identifier: "angle",
                kind: "float",
                label: "Angle",
                description: "Angular diameter of the Sun as seen from the Earth",
                sdna: "sun_angle",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: Some((0.0, 3.141592653589793)),
                range_raw: "DEG2RADF(0.0f), DEG2RADF(180.0f)",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library"],
                funcs: &[],
                update: "\"rna_Light_update\"",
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

/// DNA light types (`eLightType`).
pub const LA_LOCAL: i32 = 0;
pub const LA_SUN: i32 = 1;
pub const LA_SPOT: i32 = 2;
pub const LA_AREA: i32 = 4;
/// DNA area-light shapes (`eLightAreaShape`).
pub const LA_AREA_SQUARE: i32 = 0;
pub const LA_AREA_RECT: i32 = 1;
pub const LA_AREA_DISK: i32 = 4;
pub const LA_AREA_ELLIPSE: i32 = 5;
/// DNA light mode bits used by this file.
pub const LA_USE_TEMPERATURE: i32 = 1 << 24;
pub const LA_UNNORMALIZED: i32 = 1 << 25;

/// Stand-in for the DNA `Light` data-block.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    pub light_type: i32,
    pub mode: i32,
    pub color: [f32; 3],
    pub temperature: f32,
    pub energy: f32,
    /// Point/spot radius, area-light X size, sun angular diameter.
    pub radius: f32,
    pub area_shape: i32,
    pub area_size: f32,
    pub area_sizey: f32,
    pub sun_angle: f32,
    /// Update notifications recorded by the RNA update callbacks.
    pub events: Vec<&'static str>,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            light_type: LA_LOCAL,
            mode: 0,
            color: [1.0; 3],
            temperature: 6500.0,
            energy: 1000.0,
            radius: 0.0,
            area_shape: LA_AREA_SQUARE,
            area_size: 1.0,
            area_sizey: 1.0,
            sun_angle: 0.00918,
            events: Vec::new(),
        }
    }
}

impl Light {
    /// `rna_Light_refine`: the RNA struct name for this light type.
    pub fn refine(&self) -> &'static str {
        match self.light_type {
            LA_LOCAL => "PointLight",
            LA_SUN => "SunLight",
            LA_SPOT => "SpotLight",
            LA_AREA => "AreaLight",
            _ => "Light",
        }
    }

    /// `rna_Light_update`.
    pub fn update(&mut self) {
        self.events.push("DEG_id_tag_update(0)");
        self.events.push("NC_LAMP|ND_LIGHTING");
    }

    /// `rna_Light_draw_update`.
    pub fn draw_update(&mut self) {
        self.events.push("DEG_id_tag_update(0)");
        self.events.push("NC_LAMP|ND_LIGHTING_DRAW");
    }

    /// `use_nodes` is deprecated: it always reads true and ignores writes.
    pub fn use_nodes(&self) -> bool {
        true
    }
    pub fn set_use_nodes(&mut self, _value: bool) {}

    pub fn use_temperature(&self) -> bool {
        self.mode & LA_USE_TEMPERATURE != 0
    }
    pub fn set_use_temperature(&mut self, value: bool) {
        set_flag(&mut self.mode, LA_USE_TEMPERATURE, value);
    }
    /// `normalize` is the negative view of the unnormalized mode bit.
    pub fn normalize(&self) -> bool {
        self.mode & LA_UNNORMALIZED == 0
    }
    pub fn set_normalize(&mut self, value: bool) {
        set_flag(&mut self.mode, LA_UNNORMALIZED, !value);
    }

    /// `rna_Light_temperature_color_get`: blackbody colour when the
    /// temperature mode is on, plain white otherwise.
    pub fn temperature_color(&self) -> [f32; 3] {
        if self.use_temperature() {
            blackbody_temperature_to_rgb(self.temperature)
        } else {
            [1.0; 3]
        }
    }

    /// `rna_Light_area` / `BKE_light_area`: emitting area for the type,
    /// with the object-to-world scale applied for area lights.
    /// `matrix_world` is flat with `mat[column * 4 + row]` layout.
    pub fn area(&self, matrix_world: &[f32; 16]) -> f32 {
        match self.light_type {
            LA_AREA => {
                let scale_x = column_len(matrix_world, 0);
                let scale_y = column_len(matrix_world, 1);
                let size_x = self.area_size * scale_x;
                let size_y = if self.area_shape == LA_AREA_RECT
                    || self.area_shape == LA_AREA_ELLIPSE
                {
                    self.area_sizey
                } else {
                    self.area_size
                } * scale_y;
                let mut area = size_x * size_y;
                if self.area_shape == LA_AREA_DISK || self.area_shape == LA_AREA_ELLIPSE {
                    area *= std::f32::consts::PI / 4.0;
                }
                area
            }
            LA_LOCAL | LA_SPOT => {
                if self.radius > 0.0 {
                    4.0 * std::f32::consts::PI * self.radius * self.radius
                } else {
                    4.0
                }
            }
            LA_SUN => {
                let angle = self.sun_angle / 2.0;
                if angle > 0.0 {
                    std::f32::consts::PI * angle.sin() * angle.sin()
                } else {
                    1.0
                }
            }
            _ => 1.0,
        }
    }
}

fn column_len(mat: &[f32; 16], column: usize) -> f32 {
    let (x, y, z) = (mat[column * 4], mat[column * 4 + 1], mat[column * 4 + 2]);
    (x * x + y * y + z * z).sqrt()
}

fn set_flag(flag: &mut i32, bit: i32, value: bool) {
    if value {
        *flag |= bit;
    } else {
        *flag &= !bit;
    }
}

/// Planckian-locus approximation of a blackbody colour (Kim et al.),
/// normalized so the largest channel is 1. Upstream converts through the
/// color-management system; this keeps the same shape locally.
pub fn blackbody_temperature_to_rgb(kelvin: f32) -> [f32; 3] {
    let t = kelvin.clamp(1000.0, 40000.0) / 100.0;
    let r = if t <= 66.0 {
        255.0
    } else {
        329.698_727_446 * (t - 60.0).powf(-0.133_204_759_2)
    };
    let g = if t <= 66.0 {
        99.470_802_586_1 * t.ln() - 161.119_568_166_1
    } else {
        288.122_169_528_3 * (t - 60.0).powf(-0.075_514_849_2)
    };
    let b = if t >= 66.0 {
        255.0
    } else if t <= 19.0 {
        0.0
    } else {
        138.517_731_223_1 * (t - 10.0).ln() - 305.044_792_730_7
    };
    let rgb = [r.clamp(0.0, 255.0) / 255.0, g.clamp(0.0, 255.0) / 255.0, b.clamp(0.0, 255.0) / 255.0];
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    if max > 0.0 {
        [rgb[0] / max, rgb[1] / max, rgb[2] / max]
    } else {
        [1.0; 3]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refine_maps_types_to_structs() {
        let mut light = Light::default();
        assert_eq!(light.refine(), "PointLight");
        light.light_type = LA_SUN;
        assert_eq!(light.refine(), "SunLight");
        light.light_type = LA_SPOT;
        assert_eq!(light.refine(), "SpotLight");
        light.light_type = LA_AREA;
        assert_eq!(light.refine(), "AreaLight");
        light.light_type = 99;
        assert_eq!(light.refine(), "Light");
    }

    #[test]
    fn temperature_color_and_deprecated_use_nodes() {
        let mut light = Light::default();
        assert_eq!(light.temperature_color(), [1.0; 3]);
        light.set_use_temperature(true);
        light.temperature = 2700.0;
        let warm = light.temperature_color();
        assert!(warm[0] > warm[2], "warm light is redder than blue: {warm:?}");
        assert!(light.use_nodes());
        light.set_use_nodes(false);
        assert!(light.use_nodes());
        light.set_normalize(false);
        assert!(!light.normalize());
    }

    #[test]
    fn area_matches_type_rules() {
        let identity = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        let mut light = Light::default();
        assert_eq!(light.area(&identity), 4.0);
        light.radius = 0.5;
        assert!((light.area(&identity) - std::f32::consts::PI).abs() < 1e-6);
        light.light_type = LA_AREA;
        light.area_shape = LA_AREA_RECT;
        light.area_size = 2.0;
        light.area_sizey = 3.0;
        assert_eq!(light.area(&identity), 6.0);
        light.area_shape = LA_AREA_DISK;
        assert!((light.area(&identity) - std::f32::consts::PI).abs() < 1e-6);
        light.light_type = LA_SUN;
        light.sun_angle = 0.0;
        assert_eq!(light.area(&identity), 1.0);
    }

    #[test]
    fn struct_table_and_enums() {
        assert_eq!(struct_def("SpotLight").unwrap().base, Some("Light"));
        let ty = enum_item(RNA_ENUM_LIGHT_TYPE_ITEMS_DATA, "AREA").unwrap();
        assert_eq!(ty.value, Some(LA_AREA));
        let temp = property_def("Light", "temperature").unwrap();
        assert_eq!(temp.range, Some((800.0, 20000.0)));
        assert!(COMMON_RNA_DEF_LIGHT_SHADOW.iter().any(|p| p.identifier == "shadow_buffer_clip_start"));
    }
}
