// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_collection.cc";
pub const ORIGINAL_LINES: u32 = 1179;
pub const STATUS: &str = "written-partial: all definitions plus link/unlink with edit checks, override replace, hide/color master-collection rules, light-linking paths, exporter lifecycle and importer/exporter filepath ID-property logic ported; omissions: recursive all-objects cache, depsgraph tagging/notifiers/cache resync (returned as CollectionUpdate effects), linked-data content-editable determination, file-handler/operator registry lookup for importer/exporter properties, ID user-count management, RNA runtime registration and Python binding";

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

/// Enum item table `rna_enum_collection_color_items_data` (9 items).
pub const RNA_ENUM_COLLECTION_COLOR_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: -1, value_expr: "COLLECTION_COLOR_NONE", identifier: "NONE", icon: "ICON_X", name: "None", description: "Assign no color tag to the collection" },
    EnumItem { value: 0, value_expr: "COLLECTION_COLOR_01", identifier: "COLOR_01", icon: "ICON_COLLECTION_COLOR_01", name: "Color 01", description: "" },
    EnumItem { value: 1, value_expr: "COLLECTION_COLOR_02", identifier: "COLOR_02", icon: "ICON_COLLECTION_COLOR_02", name: "Color 02", description: "" },
    EnumItem { value: 2, value_expr: "COLLECTION_COLOR_03", identifier: "COLOR_03", icon: "ICON_COLLECTION_COLOR_03", name: "Color 03", description: "" },
    EnumItem { value: 3, value_expr: "COLLECTION_COLOR_04", identifier: "COLOR_04", icon: "ICON_COLLECTION_COLOR_04", name: "Color 04", description: "" },
    EnumItem { value: 4, value_expr: "COLLECTION_COLOR_05", identifier: "COLOR_05", icon: "ICON_COLLECTION_COLOR_05", name: "Color 05", description: "" },
    EnumItem { value: 5, value_expr: "COLLECTION_COLOR_06", identifier: "COLOR_06", icon: "ICON_COLLECTION_COLOR_06", name: "Color 06", description: "" },
    EnumItem { value: 6, value_expr: "COLLECTION_COLOR_07", identifier: "COLOR_07", icon: "ICON_COLLECTION_COLOR_07", name: "Color 07", description: "" },
    EnumItem { value: 7, value_expr: "COLLECTION_COLOR_08", identifier: "COLOR_08", icon: "ICON_COLLECTION_COLOR_08", name: "Color 08", description: "" },
];

/// Enum item table `light_linking_state_items` (2 items).
pub const LIGHT_LINKING_STATE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "COLLECTION_LIGHT_LINKING_STATE_INCLUDE", identifier: "INCLUDE", icon: "ICON_OUTLINER_OB_LIGHT", name: "Include", description: "" },
    EnumItem { value: 1, value_expr: "COLLECTION_LIGHT_LINKING_STATE_EXCLUDE", identifier: "EXCLUDE", icon: "ICON_LIGHT", name: "Exclude", description: "" },
];

/// Enum item table `rna_collection_lineart_usage` (6 items).
pub const RNA_COLLECTION_LINEART_USAGE: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "COLLECTION_LRT_INCLUDE", identifier: "INCLUDE", icon: "0", name: "Include", description: "Generate feature lines for this collection" },
    EnumItem { value: 1, value_expr: "COLLECTION_LRT_OCCLUSION_ONLY", identifier: "OCCLUSION_ONLY", icon: "0", name: "Occlusion Only", description: "Only use the collection to produce occlusion" },
    EnumItem { value: 2, value_expr: "COLLECTION_LRT_EXCLUDE", identifier: "EXCLUDE", icon: "0", name: "Exclude", description: "Don't use this collection in Line Art" },
    EnumItem { value: 4, value_expr: "COLLECTION_LRT_INTERSECTION_ONLY", identifier: "INTERSECTION_ONLY", icon: "0", name: "Intersection Only", description: "Only generate intersection lines for this collection" },
    EnumItem { value: 8, value_expr: "COLLECTION_LRT_NO_INTERSECTION", identifier: "NO_INTERSECTION", icon: "0", name: "No Intersection", description: "Include this collection but do not generate intersection lines" },
    EnumItem { value: 16, value_expr: "COLLECTION_LRT_FORCE_INTERSECTION", identifier: "FORCE_INTERSECTION", icon: "0", name: "Force Intersection", description: "Generate intersection lines even with objects that disabled intersection" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "CollectionObjects", parent: None, sdna: Some("Collection"), label: Some("Collection Objects"), description: Some("Collection of collection objects"), icon: None,
        extra: &["sdna(\"Collection\")", "label(\"Collection Objects\")", "description(\"Collection of collection objects\")"],
        properties: &[
        ],
        functions: &[
            FuncDef { identifier: "link", callback: "rna_Collection_objects_link", description: Some("Add this object to a collection"), extra: &["use_reports()", "use_main()", "description(\"Add this object to a collection\")"], params: &[
                PropDef { identifier: "object", kind: "pointer", subtype: None, label: Some(""), description: Some("Object to add"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Object"), lib_overridable: None, extra: &["struct_type(\"Object\")", "label(\"\")", "description(\"Object to add\")", "never_null()", "required()"] },
            ] },
            FuncDef { identifier: "unlink", callback: "rna_Collection_objects_unlink", description: Some("Remove this object from a collection"), extra: &["description(\"Remove this object from a collection\")", "use_reports()", "use_main()"], params: &[
                PropDef { identifier: "object", kind: "pointer", subtype: None, label: Some(""), description: Some("Object to remove"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Object"), lib_overridable: None, extra: &["struct_type(\"Object\")", "label(\"\")", "description(\"Object to remove\")", "required()"] },
            ] },
        ],
    },
    StructDef {
        name: "CollectionChildren", parent: None, sdna: Some("Collection"), label: Some("Collection Children"), description: Some("Collection of child collections"), icon: None,
        extra: &["sdna(\"Collection\")", "label(\"Collection Children\")", "description(\"Collection of child collections\")"],
        properties: &[
        ],
        functions: &[
            FuncDef { identifier: "link", callback: "rna_Collection_children_link", description: Some("Add this collection as child of this collection"), extra: &["use_reports()", "use_main()", "description(\"Add this collection as child of this collection\")"], params: &[
                PropDef { identifier: "child", kind: "pointer", subtype: None, label: Some(""), description: Some("Collection to add"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Collection"), lib_overridable: None, extra: &["struct_type(\"Collection\")", "label(\"\")", "description(\"Collection to add\")", "never_null()", "required()"] },
            ] },
            FuncDef { identifier: "unlink", callback: "rna_Collection_children_unlink", description: Some("Remove this child collection from a collection"), extra: &["description(\"Remove this child collection from a collection\")", "use_reports()", "use_main()"], params: &[
                PropDef { identifier: "child", kind: "pointer", subtype: None, label: Some(""), description: Some("Collection to remove"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Collection"), lib_overridable: None, extra: &["struct_type(\"Collection\")", "label(\"\")", "description(\"Collection to remove\")", "required()"] },
            ] },
        ],
    },
    StructDef {
        name: "CollectionExports", parent: None, sdna: Some("Collection"), label: Some("Export Handlers"), description: Some("Collection of export handlers"), icon: None,
        extra: &["sdna(\"Collection\")", "label(\"Export Handlers\")", "description(\"Collection of export handlers\")"],
        properties: &[
        ],
        functions: &[
            FuncDef { identifier: "new", callback: "rna_CollectionExport_new", description: Some("Add an export handler to the collection"), extra: &["description(\"Add an export handler to the collection\")", "use_reports()"], params: &[
                PropDef { identifier: "type", kind: "enum", subtype: None, label: Some("Type"), description: Some("The type of export handler to add"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("nullptr, nullptr, \"rna_CollectionExport_type_itemf\""), items: Some("rna_enum_dummy_DEFAULT_items"), struct_type: None, lib_overridable: None, extra: &["label(\"Type\")", "description(\"The type of export handler to add\")", "items(rna_enum_dummy_DEFAULT_items)", "funcs(nullptr, nullptr, \"rna_CollectionExport_type_itemf\")", "enum_no_context()", "required()"] },
                PropDef { identifier: "name", kind: "string", subtype: None, label: Some("Name"), description: Some("Name of the new export handler"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Name\")", "description(\"Name of the new export handler\")"] },
                PropDef { identifier: "exporter", kind: "pointer", subtype: None, label: Some(""), description: Some("Newly created export handler"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CollectionExport"), lib_overridable: None, extra: &["struct_type(\"CollectionExport\")", "label(\"\")", "description(\"Newly created export handler\")", "never_null()", "function_return()"] },
            ] },
            FuncDef { identifier: "remove", callback: "rna_CollectionExport_remove", description: Some("Remove an export handler from the collection"), extra: &["description(\"Remove an export handler from the collection\")"], params: &[
                PropDef { identifier: "exporter", kind: "pointer", subtype: None, label: Some(""), description: Some("Export Handler to remove"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CollectionExport"), lib_overridable: None, extra: &["struct_type(\"CollectionExport\")", "label(\"\")", "description(\"Export Handler to remove\")", "required()"] },
            ] },
            FuncDef { identifier: "move", callback: "rna_CollectionExport_move", description: Some("Move an export handler"), extra: &["description(\"Move an export handler\")", "use_reports()"], params: &[
                PropDef { identifier: "from_index", kind: "int", subtype: None, label: Some("From Index"), description: Some("Index to move"), sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: Some((0.0, 10000.0)), step: None, precision: None, default_value: Some("-1"), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"From Index\")", "description(\"Index to move\")", "default_value(-1)", "range(INT_MIN, INT_MAX)", "soft_range(0, 10000)", "required()"] },
                PropDef { identifier: "to_index", kind: "int", subtype: None, label: Some("To Index"), description: Some("Target index"), sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: Some((0.0, 10000.0)), step: None, precision: None, default_value: Some("-1"), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"To Index\")", "description(\"Target index\")", "default_value(-1)", "range(INT_MIN, INT_MAX)", "soft_range(0, 10000)", "required()"] },
            ] },
        ],
    },
    StructDef {
        name: "CollectionLightLinking", parent: None, sdna: Some("CollectionLightLinking"), label: Some("Collection Light Linking"), description: Some("Light linking settings of objects and children collections of a collection"), icon: None,
        extra: &["sdna(\"CollectionLightLinking\")", "label(\"Collection Light Linking\")", "description(\"Light linking settings of objects and children collections of a collection\")", "path_func(\"rna_CollectionLightLinking_path\")"],
        properties: &[
            PropDef { identifier: "link_state", kind: "enum", subtype: None, label: Some("Link State"), description: Some("Light or shadow receiving state of the object or collection"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CollectionLightLinking_update"), funcs: None, items: Some("light_linking_state_items"), struct_type: None, lib_overridable: Some(true), extra: &["items(light_linking_state_items)", "label(\"Link State\")", "description(\"Light or shadow receiving state of the object or collection\")", "animatable(false)", "update(NC_OBJECT | ND_DRAW, \"rna_CollectionLightLinking_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CollectionObject", parent: None, sdna: Some("CollectionObject"), label: Some("Collection Object"), description: Some("Object of a collection with its collection related settings"), icon: None,
        extra: &["sdna(\"CollectionObject\")", "label(\"Collection Object\")", "description(\"Object of a collection with its collection related settings\")"],
        properties: &[
            PropDef { identifier: "sort_index", kind: "int", subtype: None, label: Some("Sort Index"), description: Some("Custom sort index of the object in the collection"), sdna: Some("sort_index"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Collection_sort_index_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"sort_index\")", "label(\"Sort Index\")", "description(\"Custom sort index of the object in the collection\")", "update(NC_SCENE | ND_LAYER, \"rna_Collection_sort_index_update\")"] },
            PropDef { identifier: "parented_sort_index", kind: "int", subtype: None, label: Some("Sort Index Child"), description: Some("Custom sort index when the object is shown under a parent of another object"), sdna: Some("parented_sort_index"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Collection_sort_index_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"parented_sort_index\")", "label(\"Sort Index Child\")", "description(\"Custom sort index when the object is shown under a parent of another object\")", "update(NC_SCENE | ND_LAYER, \"rna_Collection_sort_index_update\")"] },
            PropDef { identifier: "light_linking", kind: "pointer", subtype: None, label: Some("Light Linking"), description: Some("Light linking settings of the collection"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CollectionLightLinking"), lib_overridable: Some(true), extra: &["never_null()", "struct_type(\"CollectionLightLinking\")", "label(\"Light Linking\")", "description(\"Light linking settings of the collection\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CollectionChild", parent: None, sdna: Some("CollectionChild"), label: Some("Collection Child"), description: Some("Child collection with its collection related settings"), icon: None,
        extra: &["sdna(\"CollectionChild\")", "label(\"Collection Child\")", "description(\"Child collection with its collection related settings\")"],
        properties: &[
            PropDef { identifier: "sort_index", kind: "int", subtype: None, label: Some("Sort Index"), description: Some("Custom sort index of the collection in the parent collection"), sdna: Some("sort_index"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Collection_sort_index_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"sort_index\")", "label(\"Sort Index\")", "description(\"Custom sort index of the collection in the parent collection\")", "update(NC_SCENE | ND_LAYER, \"rna_Collection_sort_index_update\")"] },
            PropDef { identifier: "light_linking", kind: "pointer", subtype: None, label: Some("Light Linking"), description: Some("Light linking settings of the collection object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CollectionLightLinking"), lib_overridable: Some(true), extra: &["never_null()", "struct_type(\"CollectionLightLinking\")", "label(\"Light Linking\")", "description(\"Light linking settings of the collection object\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CollectionImport", parent: None, sdna: Some("CollectionImport"), label: Some("Collection Import Data"), description: Some("Importer configured for the collection"), icon: None,
        extra: &["sdna(\"CollectionImport\")", "label(\"Collection Import Data\")", "description(\"Importer configured for the collection\")"],
        properties: &[
            PropDef { identifier: "archive_library", kind: "pointer", subtype: None, label: Some("Imported Library"), description: Some("Archive library owning all imported data from this collection importer (None if no data has been imported yet)"), sdna: Some("runtime->archive_library"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_CollectionImport_archive_library_get\""), items: None, struct_type: Some("Library"), lib_overridable: Some(false), extra: &["sdna(\"runtime->archive_library\")", "struct_type(\"Library\")", "funcs(\"rna_CollectionImport_archive_library_get\")", "label(\"Imported Library\")", "description(\"Archive library owning all imported data from this collection \" \"importer (None if no data has been imported yet)\")", "editable(false)"] },
            PropDef { identifier: "is_open", kind: "bool", subtype: None, label: Some("Is Open"), description: Some("Whether the panel is expanded or closed"), sdna: Some("flag"), sdna_flag: Some("IO_HANDLER_PANEL_OPEN"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SPACE | ND_SPACE_PROPERTIES"), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", IO_HANDLER_PANEL_OPEN)", "label(\"Is Open\")", "description(\"Whether the panel is expanded or closed\")", "no_deg_update()", "update(NC_SPACE | ND_SPACE_PROPERTIES)"] },
            PropDef { identifier: "import_properties", kind: "pointer", subtype: None, label: Some("Import Properties"), description: Some("Properties associated with the configured importer"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_CollectionImport_import_properties_get\""), items: None, struct_type: Some("PropertyGroup"), lib_overridable: Some(false), extra: &["struct_type(\"PropertyGroup\")", "label(\"Import Properties\")", "description(\"Properties associated with the configured importer\")", "funcs(\"rna_CollectionImport_import_properties_get\")"] },
            PropDef { identifier: "filepath", kind: "string", subtype: Some("PROP_FILEPATH"), label: Some("File Path"), description: Some("The file path used for importing"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SPACE | ND_SPACE_PROPERTIES"), funcs: Some("\"rna_CollectionImport_filepath_get\", \"rna_CollectionImport_filepath_length\", \"rna_CollectionImport_filepath_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["path_supports_blend_relative()", "funcs(\"rna_CollectionImport_filepath_get\", \"rna_CollectionImport_filepath_length\", \"rna_CollectionImport_filepath_set\")", "maxlength(FILE_MAX)", "label(\"File Path\")", "description(\"The file path used for importing\")", "no_deg_update()", "editable_func(\"rna_CollectionImport_filepath_is_editable\")", "update(NC_SPACE | ND_SPACE_PROPERTIES)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CollectionExport", parent: None, sdna: Some("CollectionExport"), label: Some("Name"), description: Some(""), icon: None,
        extra: &["sdna(\"CollectionExport\")", "label(\"Collection Export Data\")", "description(\"Exporter configured for the collection\")", "label(\"Name\")", "description(\"\")"],
        properties: &[
            PropDef { identifier: "name", kind: "string", subtype: None, label: None, description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("nullptr, nullptr, \"rna_CollectionExport_name_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["name_property()", "funcs(nullptr, nullptr, \"rna_CollectionExport_name_set\")"] },
            PropDef { identifier: "is_open", kind: "bool", subtype: None, label: Some("Is Open"), description: Some("Whether the panel is expanded or closed"), sdna: Some("flag"), sdna_flag: Some("IO_HANDLER_PANEL_OPEN"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SPACE | ND_SPACE_PROPERTIES"), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", IO_HANDLER_PANEL_OPEN)", "label(\"Is Open\")", "description(\"Whether the panel is expanded or closed\")", "no_deg_update()", "update(NC_SPACE | ND_SPACE_PROPERTIES)"] },
            PropDef { identifier: "export_properties", kind: "pointer", subtype: None, label: Some("Export Properties"), description: Some("Properties associated with the configured exporter"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_CollectionExport_export_properties_get\""), items: None, struct_type: Some("PropertyGroup"), lib_overridable: Some(false), extra: &["struct_type(\"PropertyGroup\")", "label(\"Export Properties\")", "description(\"Properties associated with the configured exporter\")", "funcs(\"rna_CollectionExport_export_properties_get\")"] },
            PropDef { identifier: "filepath", kind: "string", subtype: Some("PROP_FILEPATH"), label: Some("File Path"), description: Some("The file path used for exporting"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SPACE | ND_SPACE_PROPERTIES"), funcs: Some("\"rna_CollectionExport_filepath_get\", \"rna_CollectionExport_filepath_length\", \"rna_CollectionExport_filepath_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["path_supports_blend_relative()", "funcs(\"rna_CollectionExport_filepath_get\", \"rna_CollectionExport_filepath_length\", \"rna_CollectionExport_filepath_set\")", "maxlength(FILE_MAX)", "label(\"File Path\")", "description(\"The file path used for exporting\")", "no_deg_update()", "update(NC_SPACE | ND_SPACE_PROPERTIES)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Collection", parent: Some("ID"), sdna: None, label: Some("Collection"), description: Some("Collection of Object data-blocks"), icon: Some("ICON_GROUP"),
        extra: &["label(\"Collection\")", "description(\"Collection of Object data-blocks\")", "icon(ICON_GROUP)", "id_refcount(false)"],
        properties: &[
            PropDef { identifier: "instance_offset", kind: "float_array", subtype: Some("3"), label: Some("Instance Offset"), description: Some("Offset from the origin to use when instancing"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: Some((-10000.0, 10000.0)), step: None, precision: Some(5), default_value: None, update: Some("rna_Collection_instance_offset_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["add_args(PROP_TRANSLATION)", "label(\"Instance Offset\")", "description(\"Offset from the origin to use when instancing\")", "soft_range(-10000.0, 10000.0)", "precision(RNA_TRANSLATION_PREC_DEFAULT)", "update(NC_OBJECT | ND_DRAW, \"rna_Collection_instance_offset_update\")"] },
            PropDef { identifier: "objects", kind: "collection", subtype: None, label: Some("Objects"), description: Some("Objects that are directly in this collection"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Collection_objects_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_Collection_objects_get\""), items: None, struct_type: Some("Object"), lib_overridable: Some(true), extra: &["struct_type(\"Object\")", "override_funcs(nullptr, nullptr, \"rna_Collection_objects_override_apply\")", "label(\"Objects\")", "description(\"Objects that are directly in this collection\")", "funcs(\"rna_Collection_objects_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_Collection_objects_get\")"] },
            PropDef { identifier: "all_objects", kind: "collection", subtype: None, label: Some("All Objects"), description: Some("Objects that are in this collection and its child collections"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Collection_all_objects_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_Collection_all_objects_get\""), items: None, struct_type: Some("Object"), lib_overridable: Some(true), extra: &["struct_type(\"Object\")", "label(\"All Objects\")", "description(\"Objects that are in this collection and its child collections\")", "override_no_comparison()", "overridable_library(false)", "funcs(\"rna_Collection_all_objects_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_Collection_all_objects_get\")"] },
            PropDef { identifier: "children", kind: "collection", subtype: None, label: Some("Children"), description: Some("Collections that are immediate children of this collection"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Collection_children_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_Collection_children_get\""), items: None, struct_type: Some("Collection"), lib_overridable: Some(true), extra: &["struct_type(\"Collection\")", "override_funcs(nullptr, nullptr, \"rna_Collection_children_override_apply\")", "label(\"Children\")", "description(\"Collections that are immediate children of this collection\")", "funcs(\"rna_Collection_children_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_Collection_children_get\")"] },
            PropDef { identifier: "collection_objects", kind: "collection", subtype: None, label: Some("Collection Objects"), description: Some("Objects of the collection with their parent-collection-specific settings"), sdna: Some("gobject"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CollectionObject"), lib_overridable: Some(true), extra: &["struct_type(\"CollectionObject\")", "sdna(\"gobject\")", "label(\"Collection Objects\")", "description(\"Objects of the collection with their parent-collection-specific settings\")"] },
            PropDef { identifier: "collection_children", kind: "collection", subtype: None, label: Some("Collection Children"), description: Some("Children collections with their parent-collection-specific settings"), sdna: Some("children"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CollectionChild"), lib_overridable: Some(true), extra: &["struct_type(\"CollectionChild\")", "sdna(\"children\")", "label(\"Collection Children\")", "description(\"Children collections with their parent-collection-specific settings\")"] },
            PropDef { identifier: "importer", kind: "pointer", subtype: None, label: Some("Collection Import Handler"), description: Some("Import Handler configured for the collection"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CollectionImport"), lib_overridable: Some(true), extra: &["struct_type(\"CollectionImport\")", "label(\"Collection Import Handler\")", "description(\"Import Handler configured for the collection\")"] },
            PropDef { identifier: "exporters", kind: "collection", subtype: None, label: Some("Collection Export Handlers"), description: Some("Export Handlers configured for the collection"), sdna: Some("exporters"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CollectionExport"), lib_overridable: Some(true), extra: &["struct_type(\"CollectionExport\")", "sdna(\"exporters\")", "label(\"Collection Export Handlers\")", "description(\"Export Handlers configured for the collection\")"] },
            PropDef { identifier: "active_exporter_index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Active Collection Exporter Index"), description: Some("Active index in the exporters list"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["animatable(false)", "label(\"Active Collection Exporter Index\")", "description(\"Active index in the exporters list\")"] },
            PropDef { identifier: "hide_select", kind: "bool", subtype: None, label: Some("Disable Selection"), description: Some("Disable selection in viewport"), sdna: Some("flag"), sdna_flag: Some("COLLECTION_HIDE_SELECT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Collection_flag_update"), funcs: Some("nullptr, \"rna_Collection_hide_select_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", COLLECTION_HIDE_SELECT)", "funcs(nullptr, \"rna_Collection_hide_select_set\")", "animatable(false)", "icon(ICON_RESTRICT_SELECT_OFF, -1)", "label(\"Disable Selection\")", "description(\"Disable selection in viewport\")", "update(NC_SCENE | ND_LAYER_CONTENT, \"rna_Collection_flag_update\")"] },
            PropDef { identifier: "hide_viewport", kind: "bool", subtype: None, label: Some("Disable in Viewports"), description: Some("Globally disable in viewports"), sdna: Some("flag"), sdna_flag: Some("COLLECTION_HIDE_VIEWPORT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Collection_flag_update"), funcs: Some("nullptr, \"rna_Collection_hide_viewport_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", COLLECTION_HIDE_VIEWPORT)", "funcs(nullptr, \"rna_Collection_hide_viewport_set\")", "animatable(false)", "icon(ICON_RESTRICT_VIEW_OFF, -1)", "label(\"Disable in Viewports\")", "description(\"Globally disable in viewports\")", "update(NC_SCENE | ND_LAYER_CONTENT, \"rna_Collection_flag_update\")"] },
            PropDef { identifier: "hide_render", kind: "bool", subtype: None, label: Some("Disable in Renders"), description: Some("Globally disable in renders"), sdna: Some("flag"), sdna_flag: Some("COLLECTION_HIDE_RENDER"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Collection_flag_update"), funcs: Some("nullptr, \"rna_Collection_hide_render_set\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", COLLECTION_HIDE_RENDER)", "funcs(nullptr, \"rna_Collection_hide_render_set\")", "animatable(false)", "icon(ICON_RESTRICT_RENDER_OFF, -1)", "label(\"Disable in Renders\")", "description(\"Globally disable in renders\")", "update(NC_SCENE | ND_LAYER_CONTENT, \"rna_Collection_flag_update\")"] },
            PropDef { identifier: "lineart_usage", kind: "enum", subtype: None, label: Some("Usage"), description: Some("How to use this collection in Line Art calculation"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SCENE"), funcs: None, items: Some("rna_collection_lineart_usage"), struct_type: None, lib_overridable: Some(true), extra: &["items(rna_collection_lineart_usage)", "label(\"Usage\")", "description(\"How to use this collection in Line Art calculation\")", "update(NC_SCENE)"] },
            PropDef { identifier: "lineart_use_intersection_mask", kind: "bool", subtype: None, label: Some("Use Intersection Masks"), description: Some("Use custom intersection mask for faces in this collection"), sdna: Some("lineart_flags"), sdna_flag: Some("1"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SCENE"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"lineart_flags\", 1)", "label(\"Use Intersection Masks\")", "description(\"Use custom intersection mask for faces in this collection\")", "update(NC_SCENE)"] },
            PropDef { identifier: "lineart_intersection_mask", kind: "bool_array", subtype: Some("8"), label: Some("Masks"), description: Some("Intersection generated by this collection will have this mask value"), sdna: Some("lineart_intersection_mask"), sdna_flag: Some("1 << 0 [sdna_bitset]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SCENE"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna_bitset(\"lineart_intersection_mask\", 1 << 0)", "label(\"Masks\")", "description(\"Intersection generated by this collection will have this mask value\")", "update(NC_SCENE)"] },
            PropDef { identifier: "lineart_intersection_priority", kind: "int", subtype: None, label: Some("Intersection Priority"), description: Some("The intersection line will be included into the object with the higher intersection priority value"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SCENE"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Intersection Priority\")", "description(\"The intersection line will be included into the object with the \" \"higher intersection priority value\")", "update(NC_SCENE)"] },
            PropDef { identifier: "use_lineart_intersection_priority", kind: "bool", subtype: None, label: Some("Use Intersection Priority"), description: Some("Assign intersection priority value for this collection"), sdna: Some("lineart_flags"), sdna_flag: Some("COLLECTION_LRT_USE_INTERSECTION_PRIORITY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("false"), update: Some("NC_SCENE"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["default_value(false)", "sdna(\"lineart_flags\", COLLECTION_LRT_USE_INTERSECTION_PRIORITY)", "label(\"Use Intersection Priority\")", "description(\"Assign intersection priority value for this collection\")", "update(NC_SCENE)"] },
            PropDef { identifier: "color_tag", kind: "enum", subtype: None, label: Some("Collection Color"), description: Some("Color tag for a collection"), sdna: Some("color_tag"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Collection_color_tag_update"), funcs: Some("\"rna_Collection_color_tag_get\", \"rna_Collection_color_tag_set\""), items: Some("rna_enum_collection_color_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"color_tag\")", "funcs(\"rna_Collection_color_tag_get\", \"rna_Collection_color_tag_set\")", "items(rna_enum_collection_color_items)", "label(\"Collection Color\")", "description(\"Color tag for a collection\")", "update(NC_SCENE | ND_LAYER_CONTENT, \"rna_Collection_color_tag_update\")"] },
        ],
        functions: &[
        ],
    },
];

// ---------------------------------------------------------------------------
// Hand-written accessor logic over local stand-ins for collection DNA.
// Objects/children are identified by name in the local model (pointer
// identity upstream). Depsgraph tagging, notifiers, content-editable
// checks against linked data, file-handler/operator lookup and the
// recursive all-objects cache need host systems; edit checks and
// effects are modelled explicitly (see STATUS).
// ---------------------------------------------------------------------------

pub const COLLECTION_HIDE_VIEWPORT: i32 = 1 << 0;
pub const COLLECTION_HIDE_SELECT: i32 = 1 << 1;
pub const COLLECTION_HIDE_RENDER: i32 = 1 << 3;
pub const COLLECTION_IS_MASTER: i32 = 1 << 5;
/// `FILE_MAX`: cap for exporter/importer filepath ID properties.
pub const FILE_MAX: usize = 1024;

/// What an update callback asks the host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionUpdate {
    /// Tag sync-to-eval, rebuild relations, post object-draw notifier.
    LinkChanged,
    /// Free the object cache, resync, tag, relations, selection note.
    FlagChanged,
    /// Post a layer-content notifier only.
    ColorTagChanged,
    /// Tag geometry recalc (instance offset edits).
    GeometryTag,
    /// Tag hierarchy recalc and rebuild relations (light linking).
    LightLinkingChanged,
    /// Tag sync-to-eval + hierarchy, relations, layer notifier.
    SortIndexChanged,
    /// Post a scene notifier (exporter list edits).
    ExportersChanged,
}

/// Preconditions for (un)linking collection content, as checked by
/// the edit-check helpers before any mutation happens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditCheck {
    pub collection_is_original: bool,
    pub item_is_original: bool,
    /// Reason the collection content is not editable, when it is not.
    pub not_editable_reason: Option<String>,
}

impl EditCheck {
    pub fn editable() -> Self {
        Self {
            collection_is_original: true,
            item_is_original: true,
            not_editable_reason: None,
        }
    }
    fn verify(&self, collection_name: &str, item_name: &str, kind: &str) -> Result<(), String> {
        if !self.collection_is_original {
            return Err(format!("Collection '{collection_name}' is not an original ID"));
        }
        if !self.item_is_original {
            // Upstream message says "Collection" even for objects.
            return Err(format!("Collection '{item_name}' is not an original ID"));
        }
        if let Some(reason) = &self.not_editable_reason {
            return Err(format!("Could not (un)link the {kind} '{item_name}'. {reason}"));
        }
        Ok(())
    }
}

/// A minimal ID-property group: string properties by name, enough for
/// the filepath accessors that store into importer/exporter groups.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdPropertyGroup {
    pub strings: Vec<(String, String)>,
    /// Names of non-string properties present (replaced on filepath set).
    pub non_strings: Vec<String>,
}

impl IdPropertyGroup {
    pub fn get_string(&self, name: &str) -> Option<&str> {
        self.strings.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
    /// Assign a string property capped at `max_size - 1` characters,
    /// replacing any existing property of that name (any type).
    pub fn set_string_max(&mut self, name: &str, value: &str, max_size: usize) {
        self.non_strings.retain(|n| n != name);
        let capped: String = value.chars().take(max_size.saturating_sub(1)).collect();
        if let Some(slot) = self.strings.iter_mut().find(|(n, _)| n == name) {
            slot.1 = capped;
        } else {
            self.strings.push((name.to_string(), capped));
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollectionObjectEntry {
    pub object_name: String,
    /// Light-linking state for this entry (see light-linking enum).
    pub light_linking_state: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollectionChildEntry {
    pub collection_name: String,
    pub light_linking_state: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollectionImport {
    pub fh_idname: String,
    pub import_properties: Option<IdPropertyGroup>,
    /// Archive library present: filepath becomes read-only.
    pub has_archive_library: bool,
}

impl CollectionImport {
    pub fn filepath(&self) -> &str {
        self.import_properties
            .as_ref()
            .and_then(|g| g.get_string("filepath"))
            .unwrap_or("")
    }
    pub fn filepath_length(&self) -> usize {
        self.filepath().len()
    }
    pub fn set_filepath(&mut self, value: &str) {
        self.import_properties
            .get_or_insert_with(IdPropertyGroup::default)
            .set_string_max("filepath", value, FILE_MAX);
    }
    /// `rna_CollectionImport_filepath_is_editable`.
    pub fn filepath_editable(&self) -> Result<(), &'static str> {
        if self.has_archive_library {
            Err("Path of imported external data cannot be edited")
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollectionExport {
    pub name: String,
    pub fh_idname: String,
    pub export_properties: Option<IdPropertyGroup>,
}

impl CollectionExport {
    pub fn filepath(&self) -> &str {
        self.export_properties
            .as_ref()
            .and_then(|g| g.get_string("filepath"))
            .unwrap_or("")
    }
    pub fn filepath_length(&self) -> usize {
        self.filepath().len()
    }
    pub fn set_filepath(&mut self, value: &str) {
        self.export_properties
            .get_or_insert_with(IdPropertyGroup::default)
            .set_string_max("filepath", value, FILE_MAX);
    }
}

/// Make `name` unique among `existing` with a `.NNN` numeric suffix,
/// the way Blender's unique-name helper disambiguates list entries.
pub fn unique_name(existing: &[String], name: &str) -> String {
    if !existing.iter().any(|e| e == name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !existing.iter().any(|e| e == &candidate) {
            return candidate;
        }
    }
    name.to_string()
}

/// Stand-in for the `Collection` ID data-block.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Collection {
    pub name: String,
    pub flag: i32,
    pub color_tag: i32,
    pub objects: Vec<CollectionObjectEntry>,
    pub children: Vec<CollectionChildEntry>,
    pub exporters: Vec<CollectionExport>,
    pub active_exporter_index: i32,
    pub importer: Option<CollectionImport>,
    pub instance_offset: [f32; 3],
}

impl Collection {
    pub fn is_master(&self) -> bool {
        self.flag & COLLECTION_IS_MASTER != 0
    }

    /// Direct member object names, in list order (`objects`).
    pub fn object_names(&self) -> Vec<&str> {
        self.objects.iter().map(|o| o.object_name.as_str()).collect()
    }
    /// Direct child collection names (`children`).
    pub fn child_names(&self) -> Vec<&str> {
        self.children.iter().map(|c| c.collection_name.as_str()).collect()
    }

    /// `objects.link(object)`.
    pub fn objects_link(&mut self, object_name: &str, check: &EditCheck) -> Result<CollectionUpdate, String> {
        check.verify(&self.name, object_name, "object")?;
        if self.objects.iter().any(|o| o.object_name == object_name) {
            return Err(format!(
                "Object '{object_name}' already in collection '{}'",
                self.name
            ));
        }
        self.objects.push(CollectionObjectEntry {
            object_name: object_name.to_string(),
            ..Default::default()
        });
        Ok(CollectionUpdate::LinkChanged)
    }

    /// `objects.unlink(object)`.
    pub fn objects_unlink(&mut self, object_name: &str, check: &EditCheck) -> Result<CollectionUpdate, String> {
        check.verify(&self.name, object_name, "object")?;
        match self.objects.iter().position(|o| o.object_name == object_name) {
            Some(pos) => {
                self.objects.remove(pos);
                Ok(CollectionUpdate::LinkChanged)
            }
            None => Err(format!(
                "Object '{object_name}' not in collection '{}'",
                self.name
            )),
        }
    }

    /// Library-override replace for the objects collection: swap one
    /// member object for another; identical replacement is a no-op
    /// success, a missing destination fails.
    pub fn objects_override_replace(&mut self, dst: &str, src: &str) -> bool {
        if dst == src {
            return true;
        }
        match self.objects.iter_mut().find(|o| o.object_name == dst) {
            Some(entry) => {
                entry.object_name = src.to_string();
                true
            }
            None => false,
        }
    }

    /// `children.link(child)`.
    pub fn children_link(&mut self, child_name: &str, check: &EditCheck) -> Result<CollectionUpdate, String> {
        check.verify(&self.name, child_name, "collection")?;
        if self.children.iter().any(|c| c.collection_name == child_name) {
            return Err(format!(
                "Collection '{child_name}' already in collection '{}'",
                self.name
            ));
        }
        self.children.push(CollectionChildEntry {
            collection_name: child_name.to_string(),
            ..Default::default()
        });
        Ok(CollectionUpdate::LinkChanged)
    }

    /// `children.unlink(child)`.
    pub fn children_unlink(&mut self, child_name: &str, check: &EditCheck) -> Result<CollectionUpdate, String> {
        check.verify(&self.name, child_name, "collection")?;
        match self.children.iter().position(|c| c.collection_name == child_name) {
            Some(pos) => {
                self.children.remove(pos);
                Ok(CollectionUpdate::LinkChanged)
            }
            None => Err(format!(
                "Collection '{child_name}' not in collection '{}'",
                self.name
            )),
        }
    }

    /// Library-override replace for children (same contract as objects).
    pub fn children_override_replace(&mut self, dst: &str, src: &str) -> bool {
        match self.children.iter_mut().find(|c| c.collection_name == dst) {
            Some(entry) => {
                entry.collection_name = src.to_string();
                true
            }
            None => false,
        }
    }

    /// Shared flag setter: the master collection ignores hide flags.
    fn set_flag(&mut self, value: bool, flag: i32) {
        if self.is_master() {
            return;
        }
        if value {
            self.flag |= flag;
        } else {
            self.flag &= !flag;
        }
    }
    pub fn set_hide_select(&mut self, value: bool) {
        self.set_flag(value, COLLECTION_HIDE_SELECT);
    }
    pub fn set_hide_viewport(&mut self, value: bool) {
        self.set_flag(value, COLLECTION_HIDE_VIEWPORT);
    }
    pub fn set_hide_render(&mut self, value: bool) {
        self.set_flag(value, COLLECTION_HIDE_RENDER);
    }
    pub fn hide_select(&self) -> bool {
        self.flag & COLLECTION_HIDE_SELECT != 0
    }
    pub fn hide_viewport(&self) -> bool {
        self.flag & COLLECTION_HIDE_VIEWPORT != 0
    }
    pub fn hide_render(&self) -> bool {
        self.flag & COLLECTION_HIDE_RENDER != 0
    }

    /// Color tag setter: also ignored on the master collection.
    pub fn set_color_tag(&mut self, value: i32) {
        if self.is_master() {
            return;
        }
        self.color_tag = value;
    }

    /// RNA path of an entry's light-linking settings, searching the
    /// object entries first, then the child entries; `..` when the
    /// entry is not part of this collection.
    pub fn light_linking_path(&self, object_index: Option<usize>, child_index: Option<usize>) -> String {
        if let Some(i) = object_index {
            if i < self.objects.len() {
                return format!("collection_objects[{i}].light_linking");
            }
        }
        if let Some(i) = child_index {
            if i < self.children.len() {
                return format!("collection_children[{i}].light_linking");
            }
        }
        "..".to_string()
    }

    /// `exporters.new(type, name)`: `handlers` is the host's file
    /// handler registry as (idname, label) pairs; the type enum is an
    /// index into it. The new exporter becomes the active one and
    /// gets a uniquified name (label when no name is given).
    pub fn exporters_new(
        &mut self,
        handlers: &[(&str, &str)],
        type_index: i32,
        name: Option<&str>,
    ) -> Result<(usize, CollectionUpdate), String> {
        let Some((idname, label)) = handlers.get(type_index as usize) else {
            return Err("File handler not found".to_string());
        };
        let wanted = name.filter(|n| !n.is_empty()).unwrap_or(label);
        let existing: Vec<String> = self.exporters.iter().map(|e| e.name.clone()).collect();
        self.exporters.push(CollectionExport {
            name: unique_name(&existing, wanted),
            fh_idname: idname.to_string(),
            export_properties: Some(IdPropertyGroup::default()),
        });
        self.active_exporter_index = self.exporters.len() as i32 - 1;
        Ok((self.exporters.len() - 1, CollectionUpdate::ExportersChanged))
    }

    /// `exporters.remove(exporter)`: active index clamps into range.
    pub fn exporters_remove(&mut self, index: usize) -> Option<CollectionUpdate> {
        if index >= self.exporters.len() {
            return None;
        }
        self.exporters.remove(index);
        let count = self.exporters.len() as i32;
        self.active_exporter_index = if count == 0 {
            0
        } else {
            self.active_exporter_index.min(count - 1)
        };
        Some(CollectionUpdate::ExportersChanged)
    }

    /// `exporters.move(from, to)`: same-index and out-of-range moves fail.
    pub fn exporters_move(&mut self, from: i32, to: i32) -> Result<CollectionUpdate, String> {
        let len = self.exporters.len() as i32;
        if from == to || from < 0 || to < 0 || from >= len || to >= len {
            return Err(format!(
                "Could not move collection exporter from index '{from}' to '{to}'"
            ));
        }
        let entry = self.exporters.remove(from as usize);
        self.exporters.insert(to as usize, entry);
        Ok(CollectionUpdate::ExportersChanged)
    }

    /// Rename an exporter, uniquified against its siblings; empty
    /// names are ignored.
    pub fn exporter_set_name(&mut self, index: usize, new_name: &str) {
        if new_name.is_empty() || index >= self.exporters.len() {
            return;
        }
        let existing: Vec<String> = self
            .exporters
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, e)| e.name.clone())
            .collect();
        self.exporters[index].name = unique_name(&existing, new_name);
    }

    /// Dynamic enum items for the exporter `type` parameter: one item
    /// per registered handler that has an export operator.
    pub fn exporter_type_items(handlers: &[(&str, &str, bool)]) -> Vec<EnumItem> {
        handlers
            .iter()
            .enumerate()
            .filter(|(_, (_, _, has_operator))| *has_operator)
            .map(|(i, (idname, label, _))| EnumItem {
                value: i as i32,
                value_expr: "",
                identifier: leak_str(idname),
                icon: "0",
                name: leak_str(label),
                description: "",
            })
            .collect()
    }
}

/// The dynamic exporter-type items borrow handler registry strings
/// upstream; the local model leaks a copy to fit the static table type.
fn leak_str(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Collection {
        Collection {
            name: "Props".into(),
            ..Default::default()
        }
    }

    #[test]
    fn link_unlink_objects_and_children_with_errors() {
        let mut c = sample();
        let ok = EditCheck::editable();
        c.objects_link("Cube", &ok).unwrap();
        assert!(c.objects_link("Cube", &ok).unwrap_err().contains("already in collection"));
        assert!(c.objects_unlink("Sphere", &ok).unwrap_err().contains("not in collection"));
        c.objects_unlink("Cube", &ok).unwrap();
        c.children_link("Sub", &ok).unwrap();
        assert_eq!(c.child_names(), vec!["Sub"]);
        let blocked = EditCheck {
            not_editable_reason: Some("Collection is linked.".into()),
            ..EditCheck::editable()
        };
        assert!(c.children_link("Other", &blocked).unwrap_err().contains("Could not (un)link"));
        let evaluated = EditCheck {
            collection_is_original: false,
            ..EditCheck::editable()
        };
        assert!(c.objects_link("Cube", &evaluated).unwrap_err().contains("not an original ID"));
    }

    #[test]
    fn master_collection_ignores_hide_and_color() {
        let mut c = Collection {
            flag: COLLECTION_IS_MASTER,
            color_tag: -1,
            ..Default::default()
        };
        c.set_hide_viewport(true);
        c.set_color_tag(3);
        assert!(!c.hide_viewport());
        assert_eq!(c.color_tag, -1);
        let mut normal = sample();
        normal.set_hide_select(true);
        normal.set_hide_render(true);
        assert!(normal.hide_select() && normal.hide_render());
        normal.set_color_tag(2);
        assert_eq!(normal.color_tag, 2);
    }

    #[test]
    fn override_replace_contract() {
        let mut c = sample();
        c.objects_link("Cube", &EditCheck::editable()).unwrap();
        assert!(c.objects_override_replace("Cube", "Cube"));
        assert!(c.objects_override_replace("Cube", "Sphere"));
        assert!(!c.objects_override_replace("Cube", "Cone"));
        assert_eq!(c.object_names(), vec!["Sphere"]);
    }

    #[test]
    fn exporter_lifecycle() {
        let mut c = sample();
        let handlers = [("io_scene_gltf2", "glTF 2.0"), ("io_scene_fbx", "FBX")];
        assert!(c.exporters_new(&handlers, 5, None).is_err());
        c.exporters_new(&handlers, 0, None).unwrap();
        c.exporters_new(&handlers, 0, None).unwrap();
        assert_eq!(c.exporters[1].name, "glTF 2.0.001");
        assert_eq!(c.active_exporter_index, 1);
        c.exporter_set_name(1, "");
        assert_eq!(c.exporters[1].name, "glTF 2.0.001");
        assert!(c.exporters_move(1, 1).is_err());
        c.exporters_move(1, 0).unwrap();
        assert_eq!(c.exporters[0].name, "glTF 2.0.001");
        c.exporters_remove(0);
        c.exporters_remove(0);
        assert_eq!(c.active_exporter_index, 0);
    }

    #[test]
    fn filepath_id_property_accessors() {
        let mut imp = CollectionImport::default();
        assert_eq!(imp.filepath(), "");
        imp.set_filepath("//scene.usd");
        assert_eq!(imp.filepath_length(), 11);
        assert!(imp.filepath_editable().is_ok());
        imp.has_archive_library = true;
        assert!(imp.filepath_editable().is_err());
        let mut exp = CollectionExport::default();
        exp.set_filepath(&"x".repeat(FILE_MAX + 10));
        assert_eq!(exp.filepath_length(), FILE_MAX - 1);
    }

    #[test]
    fn definitions_and_enums() {
        let coll = find_struct("Collection").unwrap();
        assert_eq!(coll.parent, Some("ID"));
        assert_eq!(enum_by_identifier(RNA_ENUM_COLLECTION_COLOR_ITEMS_DATA, "NONE").unwrap().value, -1);
        assert_eq!(enum_by_identifier(RNA_COLLECTION_LINEART_USAGE, "EXCLUDE").unwrap().value, 2);
        let objects = find_struct("CollectionObjects").unwrap();
        assert!(objects.function("link").is_some());
        // Element type, not the collection wrapper: upstream
        // rna_collection.cc objects collection is .struct_type("Object").
        assert_eq!(coll.property("objects").unwrap().struct_type, Some("Object"));
        let items = Collection::exporter_type_items(&[("a", "A", true), ("b", "B", false)]);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].identifier, "a");
    }
}
