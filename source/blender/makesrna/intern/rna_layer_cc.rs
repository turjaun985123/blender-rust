//! RNA definitions for view layers, layer collections and object bases.
//!
//! Port of the upstream makesrna file: struct/property/function
//! definitions as data tables, plus the runtime accessor behaviour
//! implemented over local stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_layer.cc";
pub const ORIGINAL_LINES: usize = 722;
pub const STATUS: &str = "written-partial: view-layer sync, depsgraph access/update, render-pass/AOV verification and selection sync need the real scene/depsgraph; modelled as local state plus recorded events";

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

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "LayerCollection",
        base: None,
        label: "Layer Collection",
        description: "Layer collection",
        sdna: "",
        icon: "ICON_OUTLINER_COLLECTION",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "collection",
                kind: "pointer",
                label: "Collection",
                description: "Collection this layer collection is wrapping",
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
                flags: &["never_null", "editable(false)", "animatable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "Collection",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "name",
                kind: "string",
                label: "Name",
                description: "Name of this layer collection (same as its collection one)",
                sdna: "collection->id.name",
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
                flags: &["editable(false)", "animatable(false)", "name_property"],
                funcs: &["rna_LayerCollection_name_get", "rna_LayerCollection_name_length"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "children",
                kind: "collection",
                label: "Children",
                description: "Layer collection children",
                sdna: "layer_collections",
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
                funcs: &["rna_LayerCollection_children_begin", "", "", "", "", "rna_LayerCollection_children_lookupint", "rna_LayerCollection_children_lookupstring"],
                update: "",
                enum_items: "",
                struct_type: "LayerCollection",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "exclude",
                kind: "bool",
                label: "Exclude from View Layer",
                description: "Exclude from view layer",
                sdna: "flag",
                sdna_flag: "LAYER_COLLECTION_EXCLUDE",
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
                flags: &["animatable(false)"],
                funcs: &["", "rna_LayerCollection_exclude_set"],
                update: "NC_SCENE | ND_LAYER, \"rna_LayerCollection_exclude_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_CHECKBOX_HLT, -1",
            },
            PropDef {
                identifier: "holdout",
                kind: "bool",
                label: "Holdout",
                description: "Mask out objects in collection from view layer",
                sdna: "flag",
                sdna_flag: "LAYER_COLLECTION_HOLDOUT",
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
                flags: &["animatable(false)"],
                funcs: &["", "rna_LayerCollection_holdout_set"],
                update: "NC_SCENE | ND_LAYER, \"rna_LayerCollection_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_HOLDOUT_OFF, 1",
            },
            PropDef {
                identifier: "indirect_only",
                kind: "bool",
                label: "Indirect Only",
                description: "Objects in collection only contribute indirectly (through shadows and reflections) in the view layer",
                sdna: "flag",
                sdna_flag: "LAYER_COLLECTION_INDIRECT_ONLY",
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
                flags: &["animatable(false)"],
                funcs: &["", "rna_LayerCollection_indirect_only_set"],
                update: "NC_SCENE | ND_LAYER, \"rna_LayerCollection_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_INDIRECT_ONLY_OFF, 1",
            },
            PropDef {
                identifier: "hide_viewport",
                kind: "bool",
                label: "Hide in Viewport",
                description: "Temporarily hide in viewport",
                sdna: "flag",
                sdna_flag: "LAYER_COLLECTION_HIDE",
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
                funcs: &["", "rna_LayerCollection_hide_viewport_set"],
                update: "NC_SCENE | ND_LAYER_CONTENT, \"rna_LayerCollection_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_HIDE_OFF, -1",
            },
            PropDef {
                identifier: "is_visible",
                kind: "bool",
                label: "Visible",
                description: "Whether this collection is visible for the view layer, take into account the collection parent",
                sdna: "runtime_flag",
                sdna_flag: "LAYER_COLLECTION_VISIBLE_VIEW_LAYER",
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
                flags: &["editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "visible_get",
                call: "rna_LayerCollection_visible_get",
                description: "Whether this collection is visible, take into account the collection parent and the viewport",
                flags: &["use_context"],
                params: &[
                    PropDef {
                        identifier: "result",
                        kind: "bool",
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
            FuncDef {
                identifier: "has_objects",
                call: "rna_LayerCollection_has_objects",
                description: "",
                flags: &[],
                params: &[
                    PropDef {
                        identifier: "result",
                        kind: "bool",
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
            FuncDef {
                identifier: "has_selected_objects",
                call: "rna_LayerCollection_has_selected_objects",
                description: "",
                flags: &["use_main"],
                params: &[
                    PropDef {
                        identifier: "view_layer",
                        kind: "pointer",
                        label: "",
                        description: "View layer the layer collection belongs to",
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
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "ViewLayer",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "result",
                        kind: "bool",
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
        ],
    },
    StructDef {
        name: "LayerObjects",
        base: None,
        label: "Layer Objects",
        description: "Collections of objects",
        sdna: "ViewLayer",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "active",
                kind: "pointer",
                label: "Active Object",
                description: "Active object for this layer",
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
                flags: &["editable", "never_unlink"],
                funcs: &["rna_LayerObjects_active_object_get", "rna_LayerObjects_active_object_set"],
                update: "NC_SCENE | ND_OB_ACTIVE",
                enum_items: "",
                struct_type: "Object",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "selected",
                kind: "collection",
                label: "Selected Objects",
                description: "All the selected objects of this layer",
                sdna: "object_bases",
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
                funcs: &["rna_LayerObjects_selected_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_ViewLayer_objects_get"],
                update: "",
                enum_items: "",
                struct_type: "Object",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "ObjectBase",
        base: None,
        label: "Object Base",
        description: "An object instance in a View Layer (currently never exposed in Python API)",
        sdna: "Base",
        icon: "ICON_OBJECT_DATA",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "object",
                kind: "pointer",
                label: "Object",
                description: "Object this base links to",
                sdna: "object",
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
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "select",
                kind: "bool",
                label: "Select",
                description: "Object base selection state",
                sdna: "flag",
                sdna_flag: "BASE_SELECTED",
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
                update: "NC_OBJECT | ND_DRAW, \"rna_ObjectBase_select_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "hide_viewport",
                kind: "bool",
                label: "Hide in Viewport",
                description: "Temporarily hide in viewport",
                sdna: "flag",
                sdna_flag: "BASE_HIDDEN",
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
                flags: &["library_editable", "no_deg_update", "overridable_library"],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, \"rna_ObjectBase_hide_viewport_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "ICON_HIDE_OFF, -1",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "ViewLayer",
        base: None,
        label: "View Layer",
        description: "View layer",
        sdna: "",
        icon: "ICON_RENDER_RESULT",
        refine_func: "",
        path_func: "rna_ViewLayer_path",
        flags: &["idprops_func(\"rna_ViewLayer_idprops\")", "system_idprops_func(\"rna_ViewLayer_system_idprops\")"],
        common: &["rna_def_view_layer_common(brna, srna, true)", "rna_def_layer_objects(brna, prop)"],
        properties: &[
            PropDef {
                identifier: "layer_collection",
                kind: "pointer",
                label: "Layer Collection",
                description: "Root of collections hierarchy of this view layer, its 'collection' pointer property is the same as the scene's master collection",
                sdna: "layer_collections.first_",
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
                flags: &["never_null"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "LayerCollection",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "active_layer_collection",
                kind: "pointer",
                label: "Active Layer Collection",
                description: "Active layer collection in this view layer's hierarchy",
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
                flags: &["editable", "never_null"],
                funcs: &["rna_ViewLayer_active_layer_collection_get", "rna_ViewLayer_active_layer_collection_set"],
                update: "NC_SCENE | ND_LAYER",
                enum_items: "",
                struct_type: "LayerCollection",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "objects",
                kind: "collection",
                label: "Objects",
                description: "All the objects in this layer",
                sdna: "object_bases",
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
                funcs: &["", "", "", "rna_ViewLayer_objects_get"],
                update: "",
                enum_items: "",
                struct_type: "Object",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use",
                kind: "bool",
                label: "Enabled",
                description: "Enable or disable rendering of this View Layer",
                sdna: "flag",
                sdna_flag: "VIEW_LAYER_RENDER",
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
                update: "NC_SCENE | ND_LAYER",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "has_export_collections",
                kind: "bool",
                label: "Has export collections",
                description: "At least one Collection in this View Layer has an exporter",
                sdna: "flag",
                sdna_flag: "VIEW_LAYER_HAS_EXPORT_COLLECTIONS",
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
                flags: &["editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_freestyle",
                kind: "bool",
                label: "Freestyle",
                description: "Render stylized strokes in this Layer",
                sdna: "flag",
                sdna_flag: "VIEW_LAYER_FREESTYLE",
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
                update: "NC_SCENE | ND_LAYER",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "freestyle_settings",
                kind: "pointer",
                label: "Freestyle Settings",
                description: "",
                sdna: "freestyle_config",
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
                flags: &["never_null"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "FreestyleSettings",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_pass_grease_pencil",
                kind: "bool",
                label: "Grease Pencil",
                description: "Deliver Grease Pencil render result in a separate pass",
                sdna: "grease_pencil_flags",
                sdna_flag: "GREASE_PENCIL_AS_SEPARATE_PASS",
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
                update: "NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "depsgraph",
                kind: "pointer",
                label: "Dependency Graph",
                description: "Dependencies in the scene data",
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
                flags: &["override_no_comparison", "hide_from_ui_workaround"],
                funcs: &["rna_ViewLayer_depsgraph_get"],
                update: "",
                enum_items: "",
                struct_type: "Depsgraph",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "update_render_passes",
                call: "rna_ViewLayer_update_render_passes",
                description: "Requery the enabled render passes from the render engine",
                flags: &["use_self_id", "use_main", "no_self"],
                params: &[],
            },
            FuncDef {
                identifier: "update",
                call: "rna_ViewLayer_update_tagged",
                description: "Update data tagged to be updated from previous access to data or operators",
                flags: &["use_self_id", "use_main", "use_reports"],
                params: &[],
            },
        ],
    },
];

// ---- Local model and runtime behaviour ----

/// DNA layer-collection flag bits (`eLayerCollection_Flag`).
pub const LAYER_COLLECTION_EXCLUDE: i32 = 1 << 4;
pub const LAYER_COLLECTION_HOLDOUT: i32 = 1 << 5;
pub const LAYER_COLLECTION_INDIRECT_ONLY: i32 = 1 << 6;
pub const LAYER_COLLECTION_HIDE: i32 = 1 << 7;
/// DNA layer-collection runtime bits.
pub const LAYER_COLLECTION_HAS_OBJECTS: i32 = 1 << 0;
pub const LAYER_COLLECTION_HIDE_VIEWPORT: i32 = 1 << 2;
pub const LAYER_COLLECTION_VISIBLE_VIEW_LAYER: i32 = 1 << 4;
/// DNA collection flag: the scene master collection.
pub const COLLECTION_IS_MASTER: i32 = 1 << 5;
/// DNA base flag: object selected in this view layer.
pub const BASE_SELECTED: i32 = 1 << 0;

/// Stand-in for a DNA `Collection` as seen through a layer collection.
#[derive(Debug, Clone, PartialEq)]
pub struct Collection {
    /// Name without the two-character ID prefix.
    pub name: String,
    pub flag: i32,
}

impl Collection {
    pub fn is_master(&self) -> bool {
        self.flag & COLLECTION_IS_MASTER != 0
    }
}

/// Stand-in for a DNA `LayerCollection` tree node.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerCollection {
    pub collection: Collection,
    pub flag: i32,
    pub runtime_flag: i32,
    /// Local-collection membership bits for viewport-local visibility.
    pub local_collections_bits: u64,
    pub children: Vec<LayerCollection>,
}

impl LayerCollection {
    pub fn new(name: &str) -> Self {
        Self {
            collection: Collection { name: name.to_string(), flag: 0 },
            flag: 0,
            runtime_flag: 0,
            local_collections_bits: 0,
            children: Vec::new(),
        }
    }

    /// `rna_LayerCollection_name_get` / `_length`.
    pub fn name(&self) -> &str {
        &self.collection.name
    }

    /// Shared flag setter: the master collection ignores flag writes.
    fn set_flag(&mut self, value: bool, flag: i32) {
        if self.collection.is_master() {
            return;
        }
        if value {
            self.flag |= flag;
        } else {
            self.flag &= !flag;
        }
    }
    pub fn exclude(&self) -> bool {
        self.flag & LAYER_COLLECTION_EXCLUDE != 0
    }
    pub fn set_exclude(&mut self, value: bool) {
        self.set_flag(value, LAYER_COLLECTION_EXCLUDE);
    }
    pub fn holdout(&self) -> bool {
        self.flag & LAYER_COLLECTION_HOLDOUT != 0
    }
    pub fn set_holdout(&mut self, value: bool) {
        self.set_flag(value, LAYER_COLLECTION_HOLDOUT);
    }
    pub fn indirect_only(&self) -> bool {
        self.flag & LAYER_COLLECTION_INDIRECT_ONLY != 0
    }
    pub fn set_indirect_only(&mut self, value: bool) {
        self.set_flag(value, LAYER_COLLECTION_INDIRECT_ONLY);
    }
    pub fn hide_viewport(&self) -> bool {
        self.flag & LAYER_COLLECTION_HIDE != 0
    }
    pub fn set_hide_viewport(&mut self, value: bool) {
        self.set_flag(value, LAYER_COLLECTION_HIDE);
    }

    /// `rna_LayerCollection_has_objects`.
    pub fn has_objects(&self) -> bool {
        self.runtime_flag & LAYER_COLLECTION_HAS_OBJECTS != 0
    }

    /// `rna_LayerCollection_visible_get`. `local_collections_uid` is the
    /// viewport's local-collection mask, or `None` when the viewport does
    /// not use local collections.
    pub fn visible_get(&self, local_collections_uid: Option<u64>) -> bool {
        match local_collections_uid {
            None => self.runtime_flag & LAYER_COLLECTION_VISIBLE_VIEW_LAYER != 0,
            Some(uid) => {
                if uid & self.local_collections_bits != 0 {
                    self.runtime_flag & LAYER_COLLECTION_HIDE_VIEWPORT == 0
                } else {
                    false
                }
            }
        }
    }

    /// Child lookup by index (`children_lookupint`).
    pub fn child_by_index(&self, key: i32) -> Option<&LayerCollection> {
        if key < 0 {
            None
        } else {
            self.children.get(key as usize)
        }
    }

    /// Child lookup by collection name (`children_lookupstring`).
    pub fn child_by_name(&self, key: &str) -> Option<&LayerCollection> {
        self.children.iter().find(|c| c.collection.name == key)
    }

    /// Depth-first search for a collection by name, self included.
    pub fn find(&self, name: &str) -> Option<&LayerCollection> {
        if self.collection.name == name {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(name))
    }

    /// Propagate an exclude flag to the whole subtree, as the exclude
    /// update does through `BKE_layer_collection_set_flag`.
    pub fn set_exclude_recursive(&mut self, value: bool) {
        self.set_exclude(value);
        for child in &mut self.children {
            child.set_exclude_recursive(value);
        }
    }
}

/// Stand-in for a DNA `Base` (object membership in a view layer).
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectBase {
    pub object_name: String,
    pub flag: i32,
}

impl ObjectBase {
    pub fn select(&self) -> bool {
        self.flag & BASE_SELECTED != 0
    }
    pub fn set_select(&mut self, value: bool) {
        if value {
            self.flag |= BASE_SELECTED;
        } else {
            self.flag &= !BASE_SELECTED;
        }
    }
    /// Iterator skip predicate for the selected-objects collection:
    /// selected bases are kept, everything else is skipped.
    pub fn skip_in_selected(&self) -> bool {
        !self.select()
    }
}

/// Stand-in for a DNA `ViewLayer`.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewLayer {
    pub name: String,
    pub layer_collection: LayerCollection,
    /// Name of the active layer collection, if any.
    pub active_collection: Option<String>,
    pub bases: Vec<ObjectBase>,
    /// Index of the active object base.
    pub active_base: Option<usize>,
    pub aovs: Vec<String>,
    /// Update notifications recorded by the RNA update callbacks.
    pub events: Vec<&'static str>,
}

impl ViewLayer {
    pub fn new(name: &str) -> Self {
        let mut master = LayerCollection::new("Scene Collection");
        master.collection.flag |= COLLECTION_IS_MASTER;
        Self {
            name: name.to_string(),
            layer_collection: master,
            active_collection: None,
            bases: Vec::new(),
            active_base: None,
            aovs: Vec::new(),
            events: Vec::new(),
        }
    }

    /// `rna_ViewLayer_path`: `view_layers["<escaped name>"]`.
    pub fn path(&self) -> String {
        format!("view_layers[\"{}\"]", escape_name(&self.name))
    }

    /// Active layer collection; falls back to the master collection.
    pub fn active_layer_collection(&self) -> &LayerCollection {
        match &self.active_collection {
            Some(name) => self.layer_collection.find(name).unwrap_or(&self.layer_collection),
            None => &self.layer_collection,
        }
    }

    /// Activate a collection by name; unknown names are ignored, matching
    /// the find-index check in the RNA setter. Returns success.
    pub fn set_active_layer_collection(&mut self, name: &str) -> bool {
        if self.layer_collection.find(name).is_some() {
            self.active_collection = Some(name.to_string());
            true
        } else {
            false
        }
    }

    pub fn active_object(&self) -> Option<&str> {
        self.active_base
            .and_then(|i| self.bases.get(i))
            .map(|b| b.object_name.as_str())
    }

    /// `rna_LayerObjects_active_object_set`: `None` clears the active
    /// object; an object outside the layer is an error and changes nothing.
    pub fn set_active_object(&mut self, object: Option<&str>) -> Result<(), String> {
        match object {
            None => {
                self.active_base = None;
                Ok(())
            }
            Some(name) => match self.bases.iter().position(|b| b.object_name == name) {
                Some(index) => {
                    self.active_base = Some(index);
                    Ok(())
                }
                None => Err(format!(
                    "ViewLayer '{}' does not contain object '{}'",
                    self.name, name
                )),
            },
        }
    }

    /// Selected object names, in base order.
    pub fn selected_objects(&self) -> Vec<&str> {
        self.bases
            .iter()
            .filter(|b| !b.skip_in_selected())
            .map(|b| b.object_name.as_str())
            .collect()
    }

    /// Whether the named collection holds a selected object base.
    /// (Upstream resolves this through the synced scene data.)
    pub fn collection_has_selected_objects(&self, collection: &str, members: &[&str]) -> bool {
        if self.layer_collection.find(collection).is_none() {
            return false;
        }
        self.bases.iter().any(|b| b.select() && members.contains(&b.object_name.as_str()))
    }

    /// `rna_ViewLayer_remove_aov`.
    pub fn remove_aov(&mut self, aov: &str) -> Result<(), String> {
        match self.aovs.iter().position(|a| a == aov) {
            Some(index) => {
                self.aovs.remove(index);
                Ok(())
            }
            None => Err(format!("AOV not found in view-layer '{}'", self.name)),
        }
    }

    /// `rna_ViewLayer_update_tagged`: refuse while the depsgraph is
    /// evaluating, otherwise record the tagged update.
    pub fn update_tagged(&mut self, depsgraph_evaluating: bool) -> Result<(), String> {
        if depsgraph_evaluating {
            return Err("Dependency graph update requested during evaluation".to_string());
        }
        self.events.push("DEG_make_active");
        self.events.push("BKE_scene_graph_update_tagged");
        Ok(())
    }

    /// Exclude update bookkeeping: resync tag, base-flag recalc, relation
    /// rebuild, and active-object refresh when excluding.
    pub fn layer_collection_exclude_update(&mut self, exclude: bool) {
        self.events.push("BKE_view_layer_need_resync_tag");
        self.events.push("DEG_id_tag_update(ID_RECALC_BASE_FLAGS)");
        if !exclude {
            self.events.push("DEG_id_tag_update(ID_RECALC_ANIMATION) for objects");
        }
        self.events.push("DEG_relations_tag_update");
        self.events.push("NC_SCENE|ND_LAYER_CONTENT");
        if exclude {
            self.events.push("base_active_refresh");
        }
    }

    /// Generic layer-collection update bookkeeping.
    pub fn layer_collection_update(&mut self) {
        self.events.push("BKE_view_layer_need_resync_tag");
        self.events.push("DEG_id_tag_update(ID_RECALC_BASE_FLAGS)");
        self.events.push("NC_SCENE|ND_LAYER_CONTENT");
        self.events.push("NC_IMAGE|ND_LAYER_CONTENT");
    }
}

/// Escape a name for an RNA path (quotes and backslashes).
pub fn escape_name(name: &str) -> String {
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

    fn layer_with_children() -> ViewLayer {
        let mut layer = ViewLayer::new("ViewLayer");
        layer.layer_collection.children.push(LayerCollection::new("Props"));
        layer.layer_collection.children.push(LayerCollection::new("Lights"));
        layer
    }

    #[test]
    fn master_collection_ignores_flag_writes() {
        let mut layer = layer_with_children();
        layer.layer_collection.set_exclude(true);
        assert!(!layer.layer_collection.exclude());
        layer.layer_collection.children[0].set_exclude(true);
        assert!(layer.layer_collection.children[0].exclude());
        layer.layer_collection.children[0].set_holdout(true);
        layer.layer_collection.children[0].set_indirect_only(true);
        layer.layer_collection.children[0].set_hide_viewport(true);
        let props = &layer.layer_collection.children[0];
        assert!(props.holdout() && props.indirect_only() && props.hide_viewport());
    }

    #[test]
    fn active_collection_and_object_rules() {
        let mut layer = layer_with_children();
        assert!(layer.set_active_layer_collection("Lights"));
        assert_eq!(layer.active_layer_collection().name(), "Lights");
        assert!(!layer.set_active_layer_collection("Missing"));
        layer.bases.push(ObjectBase { object_name: "Cube".into(), flag: BASE_SELECTED });
        layer.bases.push(ObjectBase { object_name: "Lamp".into(), flag: 0 });
        assert_eq!(layer.selected_objects(), ["Cube"]);
        assert!(layer.set_active_object(Some("Lamp")).is_ok());
        assert_eq!(layer.active_object(), Some("Lamp"));
        assert!(layer.set_active_object(Some("Ghost")).is_err());
        assert_eq!(layer.active_object(), Some("Lamp"));
        assert!(layer.set_active_object(None).is_ok());
        assert_eq!(layer.active_object(), None);
    }

    #[test]
    fn visibility_and_lookups() {
        let mut lc = LayerCollection::new("Props");
        lc.runtime_flag |= LAYER_COLLECTION_VISIBLE_VIEW_LAYER;
        assert!(lc.visible_get(None));
        lc.local_collections_bits = 0b10;
        assert!(lc.visible_get(Some(0b10)));
        assert!(!lc.visible_get(Some(0b01)));
        lc.runtime_flag |= LAYER_COLLECTION_HIDE_VIEWPORT;
        assert!(!lc.visible_get(Some(0b10)));
        let layer = layer_with_children();
        assert_eq!(layer.layer_collection.child_by_index(1).unwrap().name(), "Lights");
        assert!(layer.layer_collection.child_by_index(-1).is_none());
        assert_eq!(layer.layer_collection.child_by_name("Props").unwrap().name(), "Props");
        assert_eq!(layer.path(), "view_layers[\"ViewLayer\"]");
    }

    #[test]
    fn aov_removal_and_update_guard() {
        let mut layer = layer_with_children();
        layer.aovs.push("AO".into());
        assert!(layer.remove_aov("AO").is_ok());
        assert!(layer.remove_aov("AO").is_err());
        assert!(layer.update_tagged(true).is_err());
        assert!(layer.update_tagged(false).is_ok());
        assert_eq!(struct_def("ViewLayer").unwrap().path_func, "rna_ViewLayer_path");
        assert!(property_def("LayerCollection", "exclude").is_some());
    }
}
