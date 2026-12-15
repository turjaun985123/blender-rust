// RNA definitions for shape keys (Key/KeyBlock) and their point data.
//
// Port of the upstream makesrna file: struct/property/function
// definitions as data tables, plus the runtime accessor behaviour
// implemented over local stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_key.cc";
pub const ORIGINAL_LINES: usize = 1145;
pub const STATUS: &str = "written-partial: mesh normal calculation (BKE_keyblock_mesh_calc_normals) and depsgraph tagging are modelled as lengths/events; rename uniquification is local";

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

/// Enum item table `rna_enum_keyblock_type_items_data`.
pub const RNA_ENUM_KEYBLOCK_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "KEY_LINEAR", identifier: "KEY_LINEAR", icon: "0", name: "Linear", description: "" },
    EnumItem { value: Some(1), value_expr: "KEY_CARDINAL", identifier: "KEY_CARDINAL", icon: "0", name: "Cardinal", description: "" },
    EnumItem { value: Some(3), value_expr: "KEY_CATMULL_ROM", identifier: "KEY_CATMULL_ROM", icon: "0", name: "Catmull-Rom", description: "" },
    EnumItem { value: Some(2), value_expr: "KEY_BSPLINE", identifier: "KEY_BSPLINE", icon: "0", name: "BSpline", description: "" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "ShapeKeyPoint",
        base: None,
        label: "Shape Key Point",
        description: "Point in a shape key",
        sdna: "vec3f",
        icon: "",
        refine_func: "",
        path_func: "rna_ShapeKeyPoint_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "co",
                kind: "float_array",
                label: "Location",
                description: "",
                sdna: "x",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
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
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "ShapeKeyCurvePoint",
        base: None,
        label: "Shape Key Curve Point",
        description: "Point in a shape key for curves",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "rna_ShapeKeyPoint_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "co",
                kind: "float_array",
                label: "Location",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_ShapeKeyPoint_co_get", "rna_ShapeKeyPoint_co_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "tilt",
                kind: "float",
                label: "Tilt",
                description: "Tilt in 3D View",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: Some((-376.9911184307752, 376.9911184307752)),
                range_raw: "-tilt_limit, tilt_limit",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_ShapeKeyCurvePoint_tilt_get", "rna_ShapeKeyCurvePoint_tilt_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "radius",
                kind: "float",
                label: "Radius",
                description: "Radius for beveling",
                sdna: "",
                sdna_flag: "",
                subtype: "",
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
                funcs: &["rna_ShapeKeyCurvePoint_radius_get", "rna_ShapeKeyCurvePoint_radius_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "ShapeKeyBezierPoint",
        base: None,
        label: "Shape Key Bézier Point",
        description: "Point in a shape key for Bézier curves",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "rna_ShapeKeyPoint_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "co",
                kind: "float_array",
                label: "Location",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_ShapeKeyBezierPoint_co_get", "rna_ShapeKeyBezierPoint_co_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "handle_left",
                kind: "float_array",
                label: "Handle 1 Location",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_ShapeKeyBezierPoint_handle_1_co_get", "rna_ShapeKeyBezierPoint_handle_1_co_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "handle_right",
                kind: "float_array",
                label: "Handle 2 Location",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_ShapeKeyBezierPoint_handle_2_co_get", "rna_ShapeKeyBezierPoint_handle_2_co_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "tilt",
                kind: "float",
                label: "Tilt",
                description: "Tilt in 3D View",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: Some((-376.9911184307752, 376.9911184307752)),
                range_raw: "-tilt_limit, tilt_limit",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_ShapeKeyBezierPoint_tilt_get", "rna_ShapeKeyBezierPoint_tilt_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "radius",
                kind: "float",
                label: "Radius",
                description: "Radius for beveling",
                sdna: "",
                sdna_flag: "",
                subtype: "",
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
                funcs: &["rna_ShapeKeyBezierPoint_radius_get", "rna_ShapeKeyBezierPoint_radius_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "ShapeKey",
        base: None,
        label: "Shape Key",
        description: "Shape key in a shape keys data-block",
        sdna: "KeyBlock",
        icon: "ICON_SHAPEKEY_DATA",
        refine_func: "",
        path_func: "rna_ShapeKey_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "name",
                kind: "string",
                label: "Name",
                description: "Name of Shape Key",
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
                flags: &["editable_func(\"rna_ID_owner_editable_if_in_bmain\")", "name_property"],
                funcs: &["", "", "rna_ShapeKey_name_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "select",
                kind: "bool",
                label: "Select",
                description: "Shape key selection state",
                sdna: "flag",
                sdna_flag: "KEYBLOCK_SEL",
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
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "frame",
                kind: "float",
                label: "Frame",
                description: "Frame for absolute keys",
                sdna: "pos",
                sdna_flag: "",
                subtype: "PROP_TIME",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_ShapeKey_frame_get"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "value",
                kind: "float",
                label: "Value",
                description: "Value of shape key at the current frame",
                sdna: "curval",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: Some((-10.0, 10.0)),
                soft_range_raw: "-10.0f, 10.0f",
                default_raw: "0.0f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library"],
                funcs: &["", "rna_ShapeKey_value_set", "rna_ShapeKey_value_range"],
                update: "ND_KEYS, \"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "interpolation",
                kind: "enum",
                label: "Interpolation",
                description: "Interpolation type for absolute shape keys",
                sdna: "type",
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
                update: "\"rna_Key_update_data\"",
                enum_items: "rna_enum_keyblock_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "vertex_group",
                kind: "string",
                label: "Vertex Group",
                description: "Vertex weight group, to blend with basis shape",
                sdna: "vgroup",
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
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "relative_key",
                kind: "pointer",
                label: "Relative Key",
                description: "Shape used as a relative key",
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
                flags: &["editable", "never_null", "no_ownership"],
                funcs: &["rna_ShapeKey_relative_key_get", "rna_ShapeKey_relative_key_set"],
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "ShapeKey",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "mute",
                kind: "bool",
                label: "Mute",
                description: "Toggle the effect of the shape key",
                sdna: "flag",
                sdna_flag: "KEYBLOCK_MUTE",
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
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_CHECKBOX_HLT, -1",
            },
            PropDef {
                identifier: "lock_shape",
                kind: "bool",
                label: "Lock Shape",
                description: "Protect the shape key from accidental sculpting and editing",
                sdna: "flag",
                sdna_flag: "KEYBLOCK_LOCKED_SHAPE",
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
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_UNLOCKED, 1",
            },
            PropDef {
                identifier: "slider_min",
                kind: "float",
                label: "Slider Min",
                description: "Lowest value allowed by the shape key slider",
                sdna: "slidermin",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((-10.0, 10.0)),
                range_raw: "-10.0f, 10.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_ShapeKey_slider_min_set", "rna_ShapeKey_slider_min_range"],
                update: "\"rna_ShapeKey_update_minmax\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "slider_max",
                kind: "float",
                label: "Slider Max",
                description: "Highest value allowed by the shape key slider",
                sdna: "slidermax",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((-10.0, 10.0)),
                range_raw: "-10.0f, 10.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "1.0f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_ShapeKey_slider_max_set", "rna_ShapeKey_slider_max_range"],
                update: "\"rna_ShapeKey_update_minmax\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "data",
                kind: "collection",
                label: "Data",
                description: "",
                sdna: "data",
                sdna_flag: "\"totelem\"",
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
                flags: &["override_ignore"],
                funcs: &["rna_ShapeKey_data_begin", "", "", "rna_ShapeKey_data_get", "rna_ShapeKey_data_length", "rna_ShapeKey_data_lookup_int"],
                update: "",
                enum_items: "",
                struct_type: "UnknownType",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "points",
                kind: "collection",
                label: "Points",
                description: "Optimized access to shape keys point data, when using foreach_get/foreach_set accessors. Warning: Does not support legacy Curve shape keys.",
                sdna: "data",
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
                flags: &["override_ignore"],
                funcs: &["rna_ShapeKey_points_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get", "rna_ShapeKey_points_length", "rna_ShapeKey_points_lookup_int"],
                update: "",
                enum_items: "",
                struct_type: "ShapeKeyPoint",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "normals_vertex_get",
                call: "rna_KeyBlock_normals_vert_calc",
                description: "Compute local space vertices' normals for this shape key",
                flags: &["use_self_id"],
                params: &[
                    PropDef {
                        identifier: "normals",
                        kind: "float_array",
                        label: "",
                        description: "",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "{0, 0}",
                        range: Some((-1.0, 1.0)),
                        range_raw: "-1.0f, 1.0f",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["output", "dynamic(\"rna_KeyBlock_normals_vert_len\")"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "normals_polygon_get",
                call: "rna_KeyBlock_normals_poly_calc",
                description: "Compute local space faces' normals for this shape key",
                flags: &["use_self_id"],
                params: &[
                    PropDef {
                        identifier: "normals",
                        kind: "float_array",
                        label: "",
                        description: "",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "{0, 0}",
                        range: Some((-1.0, 1.0)),
                        range_raw: "-1.0f, 1.0f",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["output", "dynamic(\"rna_KeyBlock_normals_poly_len\")"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "normals_split_get",
                call: "rna_KeyBlock_normals_loop_calc",
                description: "Compute local space face corners' normals for this shape key",
                flags: &["use_self_id"],
                params: &[
                    PropDef {
                        identifier: "normals",
                        kind: "float_array",
                        label: "",
                        description: "",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "{0, 0}",
                        range: Some((-1.0, 1.0)),
                        range_raw: "-1.0f, 1.0f",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["output", "dynamic(\"rna_KeyBlock_normals_loop_len\")"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
        ],
    },
    StructDef {
        name: "Key",
        base: Some("ID"),
        label: "Key",
        description: "Shape keys data-block containing different shapes of geometric data-blocks",
        sdna: "",
        icon: "ICON_SHAPEKEY_DATA",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &["rna_def_animdata_common(srna)"],
        properties: &[
            PropDef {
                identifier: "reference_key",
                kind: "pointer",
                label: "Reference Key",
                description: "",
                sdna: "refkey",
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
                flags: &["never_null", "editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "key_blocks",
                kind: "collection",
                label: "Key Blocks",
                description: "Shape keys",
                sdna: "block",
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
                flags: &["overridable_library"],
                funcs: &["", "", "", "", "", "", "rna_KeyBlock_lookup_string"],
                update: "",
                enum_items: "",
                struct_type: "ShapeKey",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "user",
                kind: "pointer",
                label: "User",
                description: "Data-block using these shape keys",
                sdna: "from",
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
                flags: &["never_null", "override_no_comparison"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_relative",
                kind: "bool",
                label: "Relative",
                description: "Make shape keys relative, otherwise play through shapes as a sequence using the evaluation time",
                sdna: "type",
                sdna_flag: "KEY_RELATIVE",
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
                update: "\"rna_Key_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "eval_time",
                kind: "float",
                label: "Evaluation Time",
                description: "Evaluation time for absolute shape keys",
                sdna: "ctime",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 1048574.0)),
                range_raw: "MINFRAME, MAXFRAME",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library"],
                funcs: &[],
                update: "\"rna_Key_update_data\"",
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

/// DNA key interpolation types (`KeyInterpolationType`).
pub const KEY_LINEAR: i32 = 0;
pub const KEY_CARDINAL: i32 = 1;
pub const KEY_BSPLINE: i32 = 2;
pub const KEY_CATMULL_ROM: i32 = 3;
/// Floats per curve point element / bezier triple element in key data.
pub const KEYELEM_FLOAT_LEN_BPOINT: usize = 6;
pub const KEYELEM_FLOAT_LEN_BEZTRIPLE: usize = 12;
/// How close the two ends of a shape-key slider range may get.
pub const SHAPEKEY_SLIDER_TOL: f32 = 0.001;

/// Which data-block owns a key, for `rna_ShapeKey_find_key` routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOwner {
    Curve,
    Key,
    Lattice,
    Mesh,
    Object,
    Other,
}

/// Stand-in for a DNA `KeyBlock` (one shape key).
#[derive(Debug, Clone, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    /// Current value, clamped into the slider range on write.
    pub curval: f32,
    pub slidermin: f32,
    pub slidermax: f32,
    /// Stored frame position; RNA exposes it scaled by 100.
    pub pos: f32,
    /// Index of the relative key block.
    pub relative: i32,
    pub mute: bool,
    pub vertex_group: String,
    /// Flat point data; element layout depends on the owner type.
    pub data: Vec<f32>,
}

impl KeyBlock {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            curval: 0.0,
            slidermin: 0.0,
            slidermax: 1.0,
            pos: 0.0,
            relative: 0,
            mute: false,
            vertex_group: String::new(),
            data: Vec::new(),
        }
    }

    /// `rna_ShapeKey_frame_get`: stored position is frame / 100.
    pub fn frame(&self) -> f32 {
        self.pos * 100.0
    }

    /// `rna_ShapeKey_value_set` + value range.
    pub fn value_range(&self) -> (f32, f32) {
        (self.slidermin, self.slidermax)
    }
    pub fn set_value(&mut self, value: f32) {
        self.curval = value.clamp(self.slidermin, self.slidermax);
    }

    /// Slider-min range: -10 up to just below the slider max.
    pub fn slider_min_range(&self) -> (f32, f32) {
        (-10.0, self.slidermax - SHAPEKEY_SLIDER_TOL)
    }
    pub fn set_slider_min(&mut self, value: f32) {
        let (min, max) = self.slider_min_range();
        self.slidermin = value.clamp(min, max);
    }

    /// Slider-max range: just above the slider min up to 10.
    pub fn slider_max_range(&self) -> (f32, f32) {
        (self.slidermin + SHAPEKEY_SLIDER_TOL, 10.0)
    }
    pub fn set_slider_max(&mut self, value: f32) {
        let (min, max) = self.slider_max_range();
        self.slidermax = value.clamp(min, max);
    }

    /// `rna_ShapeKey_update_minmax`: re-clamp the value after a range
    /// change; returns true when an update notification is needed.
    pub fn update_minmax(&mut self) -> bool {
        if self.curval >= self.slidermin && self.curval <= self.slidermax {
            return false;
        }
        self.curval = self.curval.clamp(self.slidermin, self.slidermax);
        true
    }

    /// RNA path of this block, depending on the owning ID type.
    pub fn path(&self, owner_is_key: bool) -> String {
        if owner_is_key {
            format!("key_blocks[\"{}\"]", escape_name(&self.name))
        } else {
            format!("shape_keys.key_blocks[\"{}\"]", escape_name(&self.name))
        }
    }
}

/// Stand-in for the DNA `Key` data-block.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub blocks: Vec<KeyBlock>,
    /// Bytes per data element upstream; here floats per element.
    pub elem_floats: usize,
    pub owner: KeyOwner,
    /// Sub-curves of a legacy curve owner, for point indexing.
    pub nurbs: Vec<Nurb>,
    /// Update notifications recorded by the RNA update callbacks.
    pub events: Vec<&'static str>,
}

/// One sub-curve of a legacy curve: bezier triples or plain points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nurb {
    pub is_bezier: bool,
    pub pntsu: i32,
    pub pntsv: i32,
}

impl Nurb {
    /// Points in this sub-curve.
    pub fn size(&self) -> i32 {
        if self.is_bezier {
            self.pntsu
        } else {
            self.pntsu * self.pntsv
        }
    }
    /// Data elements per point (bezier triple = 4, curve point = 2).
    pub fn elem_step(&self) -> i32 {
        if self.is_bezier {
            4
        } else {
            2
        }
    }
    /// RNA struct name for points of this sub-curve.
    pub fn point_type(&self) -> &'static str {
        if self.is_bezier {
            "ShapeKeyBezierPoint"
        } else {
            "ShapeKeyCurvePoint"
        }
    }
}

impl Key {
    pub fn new(owner: KeyOwner) -> Self {
        Self { blocks: Vec::new(), elem_floats: 3, owner, nurbs: Vec::new(), events: Vec::new() }
    }

    /// Rename a block, keeping names unique within the key the way
    /// `BKE_keyblock_rename` does (numeric suffix on collision).
    pub fn rename_block(&mut self, index: usize, value: &str) {
        if index >= self.blocks.len() {
            return;
        }
        let mut name = value.to_string();
        let mut suffix = 1;
        while self
            .blocks
            .iter()
            .enumerate()
            .any(|(i, b)| i != index && b.name == name)
        {
            suffix += 1;
            name = format!("{value}.{suffix:03}");
        }
        self.blocks[index].name = name;
    }

    /// `rna_KeyBlock_lookup_string`.
    pub fn block_by_name(&self, name: &str) -> Option<usize> {
        self.blocks.iter().position(|b| b.name == name)
    }

    /// `rna_object_shapekey_index_get`: block index, if in range.
    pub fn shapekey_index_get(&self, value: i32) -> Option<usize> {
        if value >= 0 && (value as usize) < self.blocks.len() {
            Some(value as usize)
        } else {
            None
        }
    }

    /// `rna_object_shapekey_index_set`: resolve a block reference to its
    /// index, keeping the current value when it is not part of this key.
    pub fn shapekey_index_set(&self, block_name: Option<&str>, current: i32) -> i32 {
        match block_name.and_then(|n| self.block_by_name(n)) {
            Some(index) => index as i32,
            None => current,
        }
    }

    /// Relative-key accessors on a block.
    pub fn relative_key(&self, block: usize) -> Option<usize> {
        self.shapekey_index_get(self.blocks.get(block)?.relative)
    }
    pub fn set_relative_key(&mut self, block: usize, target_name: Option<&str>) {
        if block < self.blocks.len() {
            let current = self.blocks[block].relative;
            self.blocks[block].relative = self.shapekey_index_set(target_name, current);
        }
    }

    /// Convert a raw data-element index into a curve point index by
    /// walking the sub-curves (`rna_ShapeKey_curve_find_index`).
    pub fn curve_find_index(&self, elem_index: i32) -> i32 {
        let mut raw = elem_index;
        let mut item_index = 0;
        for nurb in &self.nurbs {
            if raw < 0 {
                break;
            }
            let step = nurb.elem_step();
            let taken = nurb.size().min(raw / step);
            raw -= nurb.size() * step;
            item_index += taken;
        }
        item_index
    }

    /// `rna_ShapeKey_data_length` for a block.
    pub fn data_length(&self, block: usize) -> i32 {
        let Some(kb) = self.blocks.get(block) else {
            return 0;
        };
        let totelem = (kb.data.len() / self.elem_floats.max(1)) as i32;
        if self.owner == KeyOwner::Curve {
            self.curve_find_index(totelem)
        } else {
            totelem
        }
    }

    /// `rna_ShapeKey_points_length`: legacy curves expose no plain points.
    pub fn points_length(&self, block: usize) -> i32 {
        if self.owner == KeyOwner::Curve {
            0
        } else {
            self.data_length(block)
        }
    }

    /// Locate a point for `data[index]`: returns the RNA point type and
    /// the float offset into the block data, or `None` out of range.
    pub fn data_lookup(&self, block: usize, index: i32) -> Option<(&'static str, usize)> {
        let kb = self.blocks.get(block)?;
        if index < 0 {
            return None;
        }
        if self.owner == KeyOwner::Curve {
            let mut raw = index;
            let mut elem_index = 0;
            for nurb in &self.nurbs {
                if raw < nurb.size() {
                    let offset = (elem_index + raw * nurb.elem_step()) as usize
                        * self.elem_floats;
                    if offset < kb.data.len() {
                        return Some((nurb.point_type(), offset));
                    }
                    return None;
                }
                raw -= nurb.size();
                elem_index += nurb.size() * nurb.elem_step();
            }
            None
        } else {
            let offset = index as usize * self.elem_floats;
            if offset < kb.data.len() {
                Some(("ShapeKeyPoint", offset))
            } else {
                None
            }
        }
    }

    /// `rna_Key_update_data`: tag every object using this key.
    pub fn update_data(&mut self, object_names: &[&str]) {
        for _ in object_names {
            self.events.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)");
            self.events.push("NC_OBJECT|ND_MODIFIER");
            self.events.push("NC_ANIMATION|ND_ANIMCHAN");
        }
    }
}

// ---- Point element accessors (flat float layouts) ----

/// ShapeKeyPoint coordinate: elements 0..3.
pub fn point_co(data: &[f32]) -> [f32; 3] {
    [data[0], data[1], data[2]]
}
pub fn set_point_co(data: &mut [f32], values: [f32; 3]) {
    data[0..3].copy_from_slice(&values);
}

/// ShapeKeyCurvePoint: co at 0..3, tilt at 3, radius at 4.
pub fn curve_point_tilt(data: &[f32]) -> f32 {
    data[3]
}
pub fn set_curve_point_tilt(data: &mut [f32], value: f32) {
    data[3] = value;
}
pub fn curve_point_radius(data: &[f32]) -> f32 {
    data[4]
}
pub fn set_curve_point_radius(data: &mut [f32], value: f32) {
    data[4] = value.max(0.0);
}

/// ShapeKeyBezierPoint: handle 1 at 0..3, co at 3..6, handle 2 at 6..9,
/// tilt at 9, radius at 10.
pub fn bezier_handle_1_co(data: &[f32]) -> [f32; 3] {
    [data[0], data[1], data[2]]
}
pub fn set_bezier_handle_1_co(data: &mut [f32], values: [f32; 3]) {
    data[0..3].copy_from_slice(&values);
}
pub fn bezier_co(data: &[f32]) -> [f32; 3] {
    [data[3], data[4], data[5]]
}
pub fn set_bezier_co(data: &mut [f32], values: [f32; 3]) {
    data[3..6].copy_from_slice(&values);
}
pub fn bezier_handle_2_co(data: &[f32]) -> [f32; 3] {
    [data[6], data[7], data[8]]
}
pub fn set_bezier_handle_2_co(data: &mut [f32], values: [f32; 3]) {
    data[6..9].copy_from_slice(&values);
}
pub fn bezier_tilt(data: &[f32]) -> f32 {
    data[9]
}
pub fn set_bezier_tilt(data: &mut [f32], value: f32) {
    data[9] = value;
}
pub fn bezier_radius(data: &[f32]) -> f32 {
    data[10]
}
pub fn set_bezier_radius(data: &mut [f32], value: f32) {
    data[10] = value.max(0.0);
}

/// Normal array lengths for the mesh-backed normals functions:
/// (vertex, polygon, loop) element counts, each times 3 components.
/// A missing mesh yields zero lengths.
pub fn normals_lengths(mesh: Option<(i32, i32, i32)>) -> [(i32, i32); 3] {
    match mesh {
        Some((verts, faces, corners)) => [(verts, 3), (faces, 3), (corners, 3)],
        None => [(0, 3), (0, 3), (0, 3)],
    }
}

fn escape_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch == '"' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_and_slider_clamping() {
        let mut kb = KeyBlock::new("Basis");
        kb.set_value(2.0);
        assert_eq!(kb.curval, 1.0);
        kb.set_slider_min(-20.0);
        assert_eq!(kb.slidermin, -10.0);
        // Upstream slider-max range is (slidermin + TOL, 10), so only a
        // value below slidermin + TOL clamps up to that bound; 0.0 would
        // be inside the range and stored as-is.
        kb.set_slider_max(-20.0);
        assert!((kb.slidermax - (-10.0 + SHAPEKEY_SLIDER_TOL)).abs() < 1e-6);
        assert!(kb.update_minmax());
        assert_eq!(kb.curval, kb.slidermax);
        kb.pos = 0.25;
        assert_eq!(kb.frame(), 25.0);
    }

    #[test]
    fn rename_keeps_names_unique() {
        let mut key = Key::new(KeyOwner::Mesh);
        key.blocks.push(KeyBlock::new("Basis"));
        key.blocks.push(KeyBlock::new("Key 1"));
        key.rename_block(1, "Basis");
        assert_eq!(key.blocks[1].name, "Basis.002");
        assert_eq!(key.block_by_name("Basis.002"), Some(1));
        assert_eq!(key.shapekey_index_set(Some("Basis"), 9), 0);
        assert_eq!(key.shapekey_index_set(Some("Nope"), 9), 9);
    }

    #[test]
    fn curve_point_indexing_walks_sub_curves() {
        let mut key = Key::new(KeyOwner::Curve);
        key.elem_floats = 3;
        key.nurbs = vec![
            Nurb { is_bezier: true, pntsu: 2, pntsv: 1 },
            Nurb { is_bezier: false, pntsu: 3, pntsv: 1 },
        ];
        // 2 bezier points (4 elems each) + 3 curve points (2 elems each).
        assert_eq!(key.curve_find_index(14), 5);
        let mut kb = KeyBlock::new("Basis");
        kb.data = vec![0.0; 14 * 3];
        key.blocks.push(kb);
        assert_eq!(key.data_length(0), 5);
        assert_eq!(key.points_length(0), 0);
        assert_eq!(key.data_lookup(0, 1).unwrap().0, "ShapeKeyBezierPoint");
        assert_eq!(key.data_lookup(0, 2).unwrap().0, "ShapeKeyCurvePoint");
        assert!(key.data_lookup(0, 5).is_none());
        assert!(key.data_lookup(0, -1).is_none());
    }

    #[test]
    fn point_layouts() {
        let mut data = vec![0.0f32; 12];
        set_bezier_co(&mut data, [1.0, 2.0, 3.0]);
        set_bezier_handle_1_co(&mut data, [0.0, 1.0, 0.0]);
        set_bezier_handle_2_co(&mut data, [2.0, 1.0, 0.0]);
        set_bezier_radius(&mut data, -1.0);
        assert_eq!(bezier_co(&data), [1.0, 2.0, 3.0]);
        assert_eq!(bezier_handle_2_co(&data), [2.0, 1.0, 0.0]);
        assert_eq!(bezier_radius(&data), 0.0);
        let mut curve = vec![0.0f32; 6];
        set_curve_point_tilt(&mut curve, 0.5);
        set_curve_point_radius(&mut curve, 2.0);
        assert_eq!(curve_point_tilt(&curve), 0.5);
        assert_eq!(curve_point_radius(&curve), 2.0);
    }

    #[test]
    fn struct_table_and_enum() {
        assert_eq!(enum_item(RNA_ENUM_KEYBLOCK_TYPE_ITEMS_DATA, "KEY_BSPLINE").unwrap().value, Some(2));
        let shape = struct_def("ShapeKey").unwrap();
        assert!(shape.functions.iter().any(|f| f.identifier == "normals_vertex_get"));
        assert_eq!(normals_lengths(None), [(0, 3), (0, 3), (0, 3)]);
    }
}
