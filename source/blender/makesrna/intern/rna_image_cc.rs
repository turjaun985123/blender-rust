//! RNA definitions for Image, UDIM tiles, render slots and image users.
//!
//! Port of the upstream makesrna file: struct/property/function
//! definitions as data tables, plus the runtime accessor behaviour
//! implemented over local stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_image.cc";
pub const ORIGINAL_LINES: usize = 1445;
pub const STATUS: &str = "written-partial: ImBuf/movie loading and BKE_image signals, GPU texture cache and color management are recorded as events over a local buffer model; ImageUser path for node-tree/camera/screen owners needs the real owners";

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

/// Enum item table `rna_enum_image_generated_type_items_data`.
pub const RNA_ENUM_IMAGE_GENERATED_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "IMA_GENTYPE_BLANK", identifier: "BLANK", icon: "0", name: "Blank", description: "Generate a blank image" },
    EnumItem { value: Some(1), value_expr: "IMA_GENTYPE_GRID", identifier: "UV_GRID", icon: "0", name: "UV Grid", description: "Generated grid to test UV mappings" },
    EnumItem { value: Some(2), value_expr: "IMA_GENTYPE_GRID_COLOR", identifier: "COLOR_GRID", icon: "0", name: "Color Grid", description: "Generated improved UV grid to test UV mappings" },
];

/// Enum item table `image_source_items`.
pub const IMAGE_SOURCE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(1), value_expr: "IMA_SRC_FILE", identifier: "FILE", icon: "0", name: "Single Image", description: "Single image file" },
    EnumItem { value: Some(2), value_expr: "IMA_SRC_SEQUENCE", identifier: "SEQUENCE", icon: "0", name: "Image Sequence", description: "Multiple image files, as a sequence" },
    EnumItem { value: Some(3), value_expr: "IMA_SRC_MOVIE", identifier: "MOVIE", icon: "0", name: "Movie", description: "Movie file" },
    EnumItem { value: Some(4), value_expr: "IMA_SRC_GENERATED", identifier: "GENERATED", icon: "0", name: "Generated", description: "Generated image" },
    EnumItem { value: Some(5), value_expr: "IMA_SRC_VIEWER", identifier: "VIEWER", icon: "0", name: "Viewer", description: "Compositing node viewer" },
    EnumItem { value: Some(6), value_expr: "IMA_SRC_TILED", identifier: "TILED", icon: "0", name: "UDIM Tiles", description: "Tiled UDIM image texture" },
];

/// Enum item table `prop_type_items`.
pub const PROP_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "IMA_TYPE_IMAGE", identifier: "IMAGE", icon: "0", name: "Image", description: "" },
    EnumItem { value: Some(1), value_expr: "IMA_TYPE_MULTILAYER", identifier: "MULTILAYER", icon: "0", name: "Multilayer", description: "" },
    EnumItem { value: Some(2), value_expr: "IMA_TYPE_UV_TEST", identifier: "UV_TEST", icon: "0", name: "UV Test", description: "" },
    EnumItem { value: Some(4), value_expr: "IMA_TYPE_R_RESULT", identifier: "RENDER_RESULT", icon: "0", name: "Render Result", description: "" },
    EnumItem { value: Some(5), value_expr: "IMA_TYPE_COMPOSITE", identifier: "COMPOSITING", icon: "0", name: "Compositing", description: "" },
];

/// Enum item table `alpha_mode_items`.
pub const ALPHA_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "IMA_ALPHA_STRAIGHT", identifier: "STRAIGHT", icon: "0", name: "Straight", description: "Store RGB and alpha channels separately with alpha acting as a mask, also known as unassociated alpha. Commonly used by image editing applications and file formats like PNG." },
    EnumItem { value: Some(1), value_expr: "IMA_ALPHA_PREMUL", identifier: "PREMUL", icon: "0", name: "Premultiplied", description: "Store RGB channels with alpha multiplied in, also known as associated alpha. The natural format for renders and used by file formats like OpenEXR." },
    EnumItem { value: Some(2), value_expr: "IMA_ALPHA_CHANNEL_PACKED", identifier: "CHANNEL_PACKED", icon: "0", name: "Channel Packed", description: "Different images are packed in the RGB and alpha channels, and they should not affect each other. Channel packing is commonly used by game engines to save memory." },
    EnumItem { value: Some(3), value_expr: "IMA_ALPHA_IGNORE", identifier: "NONE", icon: "0", name: "None", description: "Ignore alpha channel from the file and make image fully opaque" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "ImageUser",
        base: None,
        label: "Image User",
        description: "Parameters defining how an Image data-block is used by another data-block",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "rna_ImageUser_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "use_auto_refresh",
                kind: "bool",
                label: "Auto Refresh",
                description: "Always refresh image on frame changes",
                sdna: "flag",
                sdna_flag: "IMA_ANIM_ALWAYS",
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
                flags: &["animatable(false)", "lib_overridable"],
                funcs: &[],
                update: "\"rna_ImageUser_relations_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "frame_current",
                kind: "int",
                label: "Current Frame",
                description: "Current frame number in image sequence or movie",
                sdna: "framenr",
                sdna_flag: "",
                subtype: "PROP_TIME",
                array_dims: "",
                range: Some((-1048574.0, 1048574.0)),
                range_raw: "MINAFRAME, MAXFRAME",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["lib_overridable"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_cyclic",
                kind: "bool",
                label: "Cyclic",
                description: "Cycle the images in the movie",
                sdna: "cycl",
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
                flags: &["animatable(false)", "lib_overridable"],
                funcs: &[],
                update: "\"rna_ImageUser_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "frame_duration",
                kind: "int",
                label: "Frames",
                description: "Number of images of a movie to use",
                sdna: "frames",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 1048574.0)),
                range_raw: "0, MAXFRAMEF",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["animatable(false)", "lib_overridable"],
                funcs: &[],
                update: "\"rna_ImageUser_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "frame_offset",
                kind: "int",
                label: "Offset",
                description: "Offset the number of the frame to use in the animation",
                sdna: "offset",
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
                update: "\"rna_ImageUser_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "frame_start",
                kind: "int",
                label: "Start Frame",
                description: "Global starting frame of the movie/sequence, assuming first picture has a #1",
                sdna: "sfra",
                sdna_flag: "",
                subtype: "PROP_TIME",
                array_dims: "",
                range: Some((-1048574.0, 1048574.0)),
                range_raw: "MINAFRAMEF, MAXFRAMEF",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["animatable(false)", "lib_overridable"],
                funcs: &[],
                update: "\"rna_ImageUser_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "multilayer_layer",
                kind: "int",
                label: "Layer",
                description: "Layer in multilayer image",
                sdna: "layer",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "lib_overridable"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "multilayer_pass",
                kind: "int",
                label: "Pass",
                description: "Pass in multilayer image",
                sdna: "pass",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "lib_overridable"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "multilayer_view",
                kind: "int",
                label: "View",
                description: "View in multilayer image",
                sdna: "view",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)", "lib_overridable"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "tile",
                kind: "int",
                label: "Tile",
                description: "Tile in tiled image",
                sdna: "tile",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["animatable(false)", "lib_overridable"],
                funcs: &[],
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
        name: "ImagePackedFile",
        base: None,
        label: "",
        description: "",
        sdna: "ImagePackedFile",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &["RNA_api_image_packed_file(srna)"],
        properties: &[
            PropDef {
                identifier: "packed_file",
                kind: "pointer",
                label: "Packed File",
                description: "",
                sdna: "packedfile",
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
                flags: &["editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "filepath",
                kind: "string",
                label: "",
                description: "",
                sdna: "filepath",
                sdna_flag: "",
                subtype: "PROP_FILEPATH",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["path_supports_blend_relative", "name_property"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "view",
                kind: "int",
                label: "View Index",
                description: "",
                sdna: "view",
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
                flags: &["editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "tile_number",
                kind: "int",
                label: "Tile Number",
                description: "",
                sdna: "tile_number",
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
                flags: &["editable(false)"],
                funcs: &[],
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
        name: "RenderSlot",
        base: None,
        label: "Render Slot",
        description: "Parameters defining the render slot",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "name",
                kind: "string",
                label: "Name",
                description: "Render slot name",
                sdna: "name",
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
                update: "NC_IMAGE | ND_DISPLAY",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "clear",
                call: "rna_RenderSlot_clear",
                description: "Clear the render slot",
                flags: &["use_self_id"],
                params: &[
                    PropDef {
                        identifier: "iuser",
                        kind: "pointer",
                        label: "ImageUser",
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
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "ImageUser",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
        ],
    },
    StructDef {
        name: "RenderSlots",
        base: None,
        label: "Render Layers",
        description: "Collection of render layers",
        sdna: "Image",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "active_index",
                kind: "int",
                label: "Active",
                description: "Active render slot of the image",
                sdna: "render_slot",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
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
                funcs: &["rna_render_slots_active_index_get", "rna_render_slots_active_index_set", "rna_render_slots_active_index_range"],
                update: "NC_IMAGE | ND_DISPLAY",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "active",
                kind: "pointer",
                label: "Active",
                description: "Active render slot of the image",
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
                flags: &["editable"],
                funcs: &["rna_render_slots_active_get", "rna_render_slots_active_set"],
                update: "NC_IMAGE | ND_DISPLAY",
                enum_items: "",
                struct_type: "RenderSlot",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "new",
                call: "BKE_image_add_renderslot",
                description: "Add a render slot to the image",
                flags: &[],
                params: &[
                    PropDef {
                        identifier: "name",
                        kind: "string",
                        label: "Name",
                        description: "New name for the render slot",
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
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "result",
                        kind: "pointer",
                        label: "",
                        description: "Newly created render layer",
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
                        flags: &["never_null", "function_return"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "RenderSlot",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
        ],
    },
    StructDef {
        name: "UDIMTile",
        base: None,
        label: "UDIM Tile",
        description: "Properties of the UDIM tile",
        sdna: "ImageTile",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "label",
                kind: "string",
                label: "Label",
                description: "Tile label",
                sdna: "label",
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
                funcs: &["rna_UDIMTile_label_get", "rna_UDIMTile_label_length"],
                update: "NC_IMAGE | ND_DISPLAY",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "number",
                kind: "int",
                label: "Number",
                description: "Number of the position that this tile covers",
                sdna: "tile_number",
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
                funcs: &["", "rna_UDIMTile_tile_number_set"],
                update: "NC_IMAGE | ND_DISPLAY",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "size",
                kind: "int_array",
                label: "Size",
                description: "Width and height of the tile buffer in pixels, zero when image data cannot be loaded",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_PIXEL",
                array_dims: "2",
                range: None,
                range_raw: "",
                soft_range: Some((0.0, 0.0)),
                soft_range_raw: "0, 0",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_UDIMTile_size_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "channels",
                kind: "int",
                label: "Channels",
                description: "Number of channels in the tile pixels buffer",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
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
                funcs: &["rna_UDIMTile_channels_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "generated_type",
                kind: "enum",
                label: "Generated Type",
                description: "Generated image type",
                sdna: "gen_type",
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
                flags: &["animatable(false)"],
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_UDIMTile_generated_update\"",
                enum_items: "rna_enum_image_generated_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "generated_width",
                kind: "int",
                label: "Generated Width",
                description: "Generated image width",
                sdna: "gen_x",
                sdna_flag: "",
                subtype: "PROP_PIXEL",
                array_dims: "",
                range: Some((1.0, 65536.0)),
                range_raw: "1, 65536",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["proportional", "animatable(false)"],
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_UDIMTile_generated_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "generated_height",
                kind: "int",
                label: "Generated Height",
                description: "Generated image height",
                sdna: "gen_y",
                sdna_flag: "",
                subtype: "PROP_PIXEL",
                array_dims: "",
                range: Some((1.0, 65536.0)),
                range_raw: "1, 65536",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["proportional", "animatable(false)"],
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_UDIMTile_generated_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_generated_float",
                kind: "bool",
                label: "Float Buffer",
                description: "Generate floating-point buffer",
                sdna: "gen_flag",
                sdna_flag: "IMA_GEN_FLOAT",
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
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_UDIMTile_generated_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_generated_tile",
                kind: "bool",
                label: "Is Generated Tile",
                description: "Is this image tile generated",
                sdna: "gen_flag",
                sdna_flag: "IMA_GEN_TILE",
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
                identifier: "generated_color",
                kind: "float_array",
                label: "Color",
                description: "Fill color for the generated image",
                sdna: "gen_color",
                sdna_flag: "",
                subtype: "PROP_COLOR_GAMMA",
                array_dims: "4",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["animatable(false)"],
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_UDIMTile_generated_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "UDIMTiles",
        base: None,
        label: "UDIM Tiles",
        description: "Collection of UDIM tiles",
        sdna: "Image",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "active_index",
                kind: "int",
                label: "Active Tile Index",
                description: "Active index in tiles array",
                sdna: "active_tile_index",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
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
                funcs: &["rna_Image_active_tile_index_get", "rna_Image_active_tile_index_set", "rna_Image_active_tile_index_range"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "active",
                kind: "pointer",
                label: "Active Image Tile",
                description: "Active Image Tile",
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
                funcs: &["rna_Image_active_tile_get", "rna_Image_active_tile_set"],
                update: "",
                enum_items: "",
                struct_type: "UDIMTile",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "new",
                call: "rna_UDIMTile_new",
                description: "Add a tile to the image",
                flags: &[],
                params: &[
                    PropDef {
                        identifier: "tile_number",
                        kind: "int",
                        label: "",
                        description: "Number of the newly created tile",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: Some((1.0, 2147483647.0)),
                        range_raw: "1, INT_MAX",
                        soft_range: Some((1.0, 100.0)),
                        soft_range_raw: "1, 100",
                        default_raw: "1",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "label",
                        kind: "string",
                        label: "",
                        description: "Optional label for the tile",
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
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "result",
                        kind: "pointer",
                        label: "",
                        description: "Newly created image tile",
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
                        struct_type: "UDIMTile",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "get",
                call: "BKE_image_get_tile",
                description: "Get a tile based on its tile number",
                flags: &[],
                params: &[
                    PropDef {
                        identifier: "tile_number",
                        kind: "int",
                        label: "",
                        description: "Number of the tile",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: Some((0.0, 2147483647.0)),
                        range_raw: "0, INT_MAX",
                        soft_range: Some((0.0, 100.0)),
                        soft_range_raw: "0, 100",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "result",
                        kind: "pointer",
                        label: "",
                        description: "The tile",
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
                        struct_type: "UDIMTile",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "remove",
                call: "rna_UDIMTile_remove",
                description: "Remove an image tile",
                flags: &[],
                params: &[
                    PropDef {
                        identifier: "tile",
                        kind: "pointer",
                        label: "",
                        description: "Image tile to remove",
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
                        flags: &["never_null", "required", "rna_pointer_ref"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "UDIMTile",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
        ],
    },
    StructDef {
        name: "Image",
        base: Some("ID"),
        label: "Image",
        description: "Image data-block referencing an external or packed image",
        sdna: "",
        icon: "ICON_IMAGE_DATA",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &["rna_def_render_slots(brna, prop)", "rna_def_udim_tiles(brna, prop)", "RNA_api_image(srna)"],
        properties: &[
            PropDef {
                identifier: "filepath",
                kind: "string",
                label: "File Name",
                description: "Image/Movie file name",
                sdna: "filepath",
                sdna_flag: "",
                subtype: "PROP_FILEPATH",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library", "path_supports_blend_relative"],
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_reload_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "filepath_raw",
                kind: "string",
                label: "File Name",
                description: "Image/Movie file name (without data refreshing)",
                sdna: "filepath",
                sdna_flag: "",
                subtype: "PROP_FILEPATH",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["path_supports_blend_relative"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "file_format",
                kind: "enum",
                label: "File Format",
                description: "Format used for re-saving this file",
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
                funcs: &["rna_Image_file_format_get", "rna_Image_file_format_set"],
                update: "",
                enum_items: "rna_enum_image_type_all_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "source",
                kind: "enum",
                label: "Source",
                description: "Where the image comes from",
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
                flags: &["editable_func(\"rna_ID_owner_editable_if_in_bmain\")"],
                funcs: &["", "rna_Image_source_set", "rna_Image_source_itemf"],
                update: "NC_IMAGE | ND_DISPLAY",
                enum_items: "image_source_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "type",
                kind: "enum",
                label: "Type",
                description: "How to generate the image",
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
                flags: &["editable(false)"],
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY",
                enum_items: "prop_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "packed_file",
                kind: "pointer",
                label: "Packed File",
                description: "First packed file of the image",
                sdna: "packedfile",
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
                funcs: &["rna_Image_packed_file_get"],
                update: "",
                enum_items: "",
                struct_type: "PackedFile",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "packed_files",
                kind: "collection",
                label: "Packed Files",
                description: "Collection of packed images",
                sdna: "packedfiles",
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
                flags: &["editable(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "ImagePackedFile",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_view_as_render",
                kind: "bool",
                label: "View as Render",
                description: "Apply render part of display transformation when displaying this image on the screen",
                sdna: "flag",
                sdna_flag: "IMA_VIEW_AS_RENDER",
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
                update: "NC_IMAGE | ND_DISPLAY",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_deinterlace",
                kind: "bool",
                label: "Deinterlace",
                description: "Deinterlace movie file on load",
                sdna: "flag",
                sdna_flag: "IMA_DEINTERLACE",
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
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_reload_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_multiview",
                kind: "bool",
                label: "Use Multi-View",
                description: "Use Multiple Views (when available)",
                sdna: "flag",
                sdna_flag: "IMA_USE_VIEWS",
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
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_views_format_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_stereo_3d",
                kind: "bool",
                label: "Stereo 3D",
                description: "Image has left and right views",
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
                flags: &["overridable_library", "editable(false)"],
                funcs: &["rna_Image_is_stereo_3d_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_multiview",
                kind: "bool",
                label: "Multiple Views",
                description: "Image has more than one view",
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
                flags: &["overridable_library", "editable(false)"],
                funcs: &["rna_Image_is_multiview_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_dirty",
                kind: "bool",
                label: "Dirty",
                description: "Image has changed and is not saved",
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
                flags: &["overridable_library", "editable(false)"],
                funcs: &["rna_Image_dirty_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "generated_type",
                kind: "enum",
                label: "Generated Type",
                description: "Generated image type",
                sdna: "gen_type",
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
                flags: &["animatable(false)"],
                funcs: &["rna_Image_generated_type_get", "rna_Image_generated_type_set"],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_generated_update\"",
                enum_items: "rna_enum_image_generated_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "generated_width",
                kind: "int",
                label: "Generated Width",
                description: "Generated image width",
                sdna: "gen_x",
                sdna_flag: "",
                subtype: "PROP_PIXEL",
                array_dims: "",
                range: Some((1.0, 65536.0)),
                range_raw: "1, 65536",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["proportional", "animatable(false)"],
                funcs: &["rna_Image_generated_width_get", "rna_Image_generated_width_set"],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_generated_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "generated_height",
                kind: "int",
                label: "Generated Height",
                description: "Generated image height",
                sdna: "gen_y",
                sdna_flag: "",
                subtype: "PROP_PIXEL",
                array_dims: "",
                range: Some((1.0, 65536.0)),
                range_raw: "1, 65536",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["proportional", "animatable(false)"],
                funcs: &["rna_Image_generated_height_get", "rna_Image_generated_height_set"],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_generated_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_generated_float",
                kind: "bool",
                label: "Float Buffer",
                description: "Generate floating-point buffer",
                sdna: "gen_flag",
                sdna_flag: "IMA_GEN_FLOAT",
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
                funcs: &["rna_Image_generated_float_get", "rna_Image_generated_float_set"],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_generated_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "generated_color",
                kind: "float_array",
                label: "Color",
                description: "Fill color for the generated image",
                sdna: "gen_color",
                sdna_flag: "",
                subtype: "PROP_COLOR_GAMMA",
                array_dims: "4",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["animatable(false)"],
                funcs: &["rna_Image_generated_color_get", "rna_Image_generated_color_set"],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_generated_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "display_aspect",
                kind: "float_array",
                label: "Display Aspect",
                description: "Display Aspect for this image, does not affect rendering",
                sdna: "aspx",
                sdna_flag: "",
                subtype: "PROP_XYZ",
                array_dims: "2",
                range: Some((0.1, 3.4028234663852886e+38)),
                range_raw: "0.1f, FLT_MAX",
                soft_range: Some((0.1, 5000.0)),
                soft_range_raw: "0.1f, 5000.0f",
                default_raw: "",
                step: "1",
                precision: "2",
                maxlength: "",
                flags: &["overridable_library"],
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "render_slots",
                kind: "collection",
                label: "Render Slots",
                description: "Render slots of the image",
                sdna: "renderslots",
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
                struct_type: "RenderSlot",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "tiles",
                kind: "collection",
                label: "Image Tiles",
                description: "Tiles of the image",
                sdna: "tiles",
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
                struct_type: "UDIMTile",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "has_data",
                kind: "bool",
                label: "Has Data",
                description: "True if the image data is loaded into memory",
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
                flags: &["editable(false)"],
                funcs: &["rna_Image_has_data_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "depth",
                kind: "int",
                label: "Depth",
                description: "Image bit depth",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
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
                funcs: &["rna_Image_depth_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "size",
                kind: "int_array",
                label: "Size",
                description: "Width and height of the image buffer in pixels, zero when image data cannot be loaded",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_PIXEL",
                array_dims: "2",
                range: None,
                range_raw: "",
                soft_range: Some((0.0, 0.0)),
                soft_range_raw: "0, 0",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Image_size_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "resolution",
                kind: "float_array",
                label: "Resolution",
                description: "X/Y pixels per meter, for the image buffer",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_XYZ",
                array_dims: "2",
                range: None,
                range_raw: "",
                soft_range: Some((0.0, 0.0)),
                soft_range_raw: "0, 0",
                default_raw: "",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &["overridable_library"],
                funcs: &["rna_Image_resolution_get", "rna_Image_resolution_set"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "frame_duration",
                kind: "int",
                label: "Duration",
                description: "Duration (in frames) of the image (1 when not a video/sequence)",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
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
                funcs: &["rna_Image_frame_duration_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "pixels",
                kind: "float_array",
                label: "Pixels",
                description: "Image buffer pixels in floating-point values",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "0",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["dynamic(\"rna_Image_pixels_get_length\")"],
                funcs: &["rna_Image_pixels_get", "rna_Image_pixels_set"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "channels",
                kind: "int",
                label: "Channels",
                description: "Number of channels in pixels buffer",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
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
                funcs: &["rna_Image_channels_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_float",
                kind: "bool",
                label: "Is Float",
                description: "True if this image is stored in floating-point buffer",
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
                flags: &["editable(false)"],
                funcs: &["rna_Image_is_float_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "colorspace_settings",
                kind: "pointer",
                label: "Color Space Settings",
                description: "Input color space settings",
                sdna: "colorspace_settings",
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
                struct_type: "ColorManagedInputColorspaceSettings",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "alpha_mode",
                kind: "enum",
                label: "Alpha Mode",
                description: "Representation of alpha in the image file, to convert to and from when saving and loading the image",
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
                flags: &["overridable_library"],
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_alpha_mode_update\"",
                enum_items: "alpha_mode_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_half_precision",
                kind: "bool",
                label: "Half Float Precision",
                description: "Use 16 bits per channel to lower the memory usage during rendering.\nNote: Not supported by Cycles",
                sdna: "flag",
                sdna_flag: "IMA_HIGH_BITDEPTH",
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
                flags: &["sdna_negative"],
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_gpu_texture_update\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "seam_margin",
                kind: "int",
                label: "Seam Margin",
                description: "Margin to take into account when fixing UV seams during painting. Higher number would improve seam-fixes for mipmaps, but decreases performance.",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: Some((1.0, 100.0)),
                soft_range_raw: "1, 100",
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
                identifier: "views_format",
                kind: "enum",
                label: "Views Format",
                description: "Mode to load image views",
                sdna: "views_format",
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
                funcs: &[],
                update: "NC_IMAGE | ND_DISPLAY, \"rna_Image_views_format_update\"",
                enum_items: "rna_enum_views_format_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "stereo_3d_format",
                kind: "pointer",
                label: "Stereo 3D Format",
                description: "Settings for stereo 3d",
                sdna: "stereo3d_format",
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
                struct_type: "Stereo3dFormat",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
];

// ---- Local model and runtime behaviour ----

/// DNA image sources (`eImageSource`).
pub const IMA_SRC_FILE: i32 = 1;
pub const IMA_SRC_SEQUENCE: i32 = 2;
pub const IMA_SRC_MOVIE: i32 = 3;
pub const IMA_SRC_GENERATED: i32 = 4;
pub const IMA_SRC_VIEWER: i32 = 5;
pub const IMA_SRC_TILED: i32 = 6;
/// DNA image types (`eImageType`).
pub const IMA_TYPE_IMAGE: i32 = 0;
pub const IMA_TYPE_MULTILAYER: i32 = 1;
pub const IMA_TYPE_UV_TEST: i32 = 2;
pub const IMA_TYPE_R_RESULT: i32 = 4;
pub const IMA_TYPE_COMPOSITE: i32 = 5;
/// DNA generated-image types and tile generation flags.
pub const IMA_GENTYPE_BLANK: i32 = 0;
pub const IMA_GENTYPE_GRID: i32 = 1;
pub const IMA_GENTYPE_GRID_COLOR: i32 = 2;
pub const IMA_GEN_FLOAT: i32 = 1 << 0;
pub const IMA_GEN_TILE: i32 = 1 << 1;
/// DNA image-user flag: always refresh the frame from the scene.
pub const IMA_ANIM_ALWAYS: i32 = 1 << 0;

/// Stand-in for a DNA `ImageTile`.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageTile {
    pub tile_number: i32,
    pub label: String,
    pub gen_type: i32,
    pub gen_x: i32,
    pub gen_y: i32,
    pub gen_flag: i32,
    pub gen_color: [f32; 4],
}

impl ImageTile {
    pub fn new(tile_number: i32, label: &str) -> Self {
        Self {
            tile_number,
            label: label.to_string(),
            gen_type: IMA_GENTYPE_BLANK,
            gen_x: 1024,
            gen_y: 1024,
            gen_flag: 0,
            gen_color: [0.0, 0.0, 0.0, 1.0],
        }
    }

    /// Tile label: the stored label, or the tile number when unset.
    pub fn label_or_number(&self) -> String {
        if self.label.is_empty() {
            self.tile_number.to_string()
        } else {
            self.label.clone()
        }
    }

    pub fn generated_float(&self) -> bool {
        self.gen_flag & IMA_GEN_FLOAT != 0
    }
    pub fn set_generated_float(&mut self, value: bool) {
        set_bit(&mut self.gen_flag, IMA_GEN_FLOAT, value);
    }
    pub fn is_generated_tile(&self) -> bool {
        self.gen_flag & IMA_GEN_TILE != 0
    }
    pub fn set_generated_width(&mut self, value: i32) {
        self.gen_x = value.clamp(1, 65536);
    }
    pub fn set_generated_height(&mut self, value: i32) {
        self.gen_y = value.clamp(1, 65536);
    }
    pub fn set_generated_color(&mut self, values: [f32; 4]) {
        for (dst, src) in self.gen_color.iter_mut().zip(values.iter()) {
            *dst = src.clamp(0.0, f32::MAX);
        }
    }
}

/// Pixel storage of the loaded image buffer.
#[derive(Debug, Clone, PartialEq)]
pub enum PixelData {
    Byte(Vec<u8>),
    Float(Vec<f32>),
}

/// Stand-in for a loaded `ImBuf`.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageBuffer {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    /// Channels implied by the color mode, used for the depth property.
    pub color_mode_channels: i32,
    /// Resolution in pixels per meter.
    pub ppm: [f32; 2],
    pub pixels: PixelData,
    pub dirty: bool,
}

impl ImageBuffer {
    pub fn pixel_count(&self) -> usize {
        (self.x.max(0) as usize) * (self.y.max(0) as usize)
    }
    pub fn is_float(&self) -> bool {
        matches!(self.pixels, PixelData::Float(_))
    }
    /// `rna_Image_depth_get` for a loaded buffer.
    pub fn depth(&self) -> i32 {
        if self.is_float() {
            self.color_mode_channels * 8 * 4
        } else {
            self.color_mode_channels * 8
        }
    }
    /// `rna_Image_pixels_get`: float pixels verbatim, byte pixels
    /// normalized to 0..=1.
    pub fn pixels_get(&self) -> Vec<f32> {
        match &self.pixels {
            PixelData::Float(data) => data.clone(),
            PixelData::Byte(data) => data.iter().map(|&b| b as f32 / 255.0).collect(),
        }
    }
    /// `rna_Image_pixels_set`: writes back in the buffer's own format,
    /// clamping byte values, and marks the buffer dirty.
    pub fn pixels_set(&mut self, values: &[f32]) {
        match &mut self.pixels {
            PixelData::Float(data) => {
                for (dst, src) in data.iter_mut().zip(values.iter()) {
                    *dst = *src;
                }
            }
            PixelData::Byte(data) => {
                for (dst, src) in data.iter_mut().zip(values.iter()) {
                    *dst = (src.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
        self.dirty = true;
    }
}

/// Stand-in for a DNA `RenderSlot`.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderSlot {
    pub name: String,
}

/// Stand-in for a DNA `ImagePackedFile`.
#[derive(Debug, Clone, PartialEq)]
pub struct ImagePackedFile {
    pub filepath: String,
    pub view: i32,
    pub tile_number: i32,
}

/// Stand-in for the DNA `Image` data-block.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub source: i32,
    pub image_type: i32,
    pub filepath: String,
    pub tiles: Vec<ImageTile>,
    pub active_tile_index: i32,
    pub renderslots: Vec<RenderSlot>,
    pub render_slot: i32,
    pub packed_files: Vec<ImagePackedFile>,
    /// Loaded buffer, when the image data is in memory.
    pub buffer: Option<ImageBuffer>,
    pub is_stereo: bool,
    pub is_multiview: bool,
    pub dirty: bool,
    /// Movie frame count when the image has animation data.
    pub anim_duration: Option<i32>,
    /// File format enum value of the loaded buffer.
    pub file_format: i32,
    /// Signals and notifications recorded by the RNA callbacks.
    pub events: Vec<&'static str>,
}

impl Default for Image {
    fn default() -> Self {
        Self {
            source: IMA_SRC_FILE,
            image_type: IMA_TYPE_IMAGE,
            filepath: String::new(),
            tiles: vec![ImageTile::new(1001, "")],
            active_tile_index: 0,
            renderslots: Vec::new(),
            render_slot: 0,
            packed_files: Vec::new(),
            buffer: None,
            is_stereo: false,
            is_multiview: false,
            dirty: false,
            anim_duration: None,
            file_format: 0,
            events: Vec::new(),
        }
    }
}

impl Image {
    /// Poll used for image pointers that must not be render results or
    /// compositor viewers.
    pub fn no_renderresult_or_viewer_poll(&self) -> bool {
        self.image_type != IMA_TYPE_R_RESULT && self.image_type != IMA_TYPE_COMPOSITE
    }

    /// Base tile (tile 0 upstream), backing the generated_* properties.
    pub fn base_tile(&mut self) -> &mut ImageTile {
        if self.tiles.is_empty() {
            self.tiles.push(ImageTile::new(1001, ""));
        }
        &mut self.tiles[0]
    }

    /// `rna_Image_source_set`: only a real change signals and tags.
    pub fn set_source(&mut self, value: i32) {
        if value != self.source {
            self.source = value;
            self.events.push("IMA_SIGNAL_SRC_CHANGE");
            if self.source == IMA_SRC_TILED {
                self.events.push("IMA_SIGNAL_RELOAD");
            }
            self.events.push("DEG_id_tag_update(0)");
            self.events.push("DEG_id_tag_update(ID_RECALC_EDITORS|ID_RECALC_SOURCE)");
            self.events.push("DEG_relations_tag_update");
        }
    }

    /// Enum items offered for `source`: a viewer image only offers the
    /// viewer item, everything else offers the file-like sources.
    pub fn source_items(&self) -> Vec<&'static EnumItem> {
        let wanted: &[i32] = if self.source == IMA_SRC_VIEWER {
            &[IMA_SRC_VIEWER]
        } else {
            &[IMA_SRC_FILE, IMA_SRC_SEQUENCE, IMA_SRC_MOVIE, IMA_SRC_GENERATED, IMA_SRC_TILED]
        };
        wanted
            .iter()
            .filter_map(|v| IMAGE_SOURCE_ITEMS.iter().find(|i| i.value == Some(*v)))
            .collect()
    }

    pub fn reload_update(&mut self) {
        self.events.push("IMA_SIGNAL_RELOAD");
        self.events.push("NC_IMAGE|NA_EDITED");
        self.events.push("DEG_id_tag_update(0)");
        self.events.push("DEG_id_tag_update(ID_RECALC_EDITORS|ID_RECALC_SOURCE)");
    }
    pub fn generated_update(&mut self) {
        self.events.push("IMA_SIGNAL_FREE");
        self.events.push("DEG_id_tag_update(ID_RECALC_EDITORS|ID_RECALC_SOURCE)");
    }
    pub fn colormanage_update(&mut self) {
        self.events.push("IMA_SIGNAL_COLORMANAGE");
        self.events.push("DEG_id_tag_update(0)");
        self.events.push("DEG_id_tag_update(ID_RECALC_EDITORS|ID_RECALC_SOURCE)");
        self.events.push("NC_IMAGE|ND_DISPLAY");
        self.events.push("NC_IMAGE|NA_EDITED");
    }
    /// Alpha-mode changes on generated images need no color update.
    pub fn alpha_mode_update(&mut self) {
        if self.source == IMA_SRC_GENERATED {
            return;
        }
        self.colormanage_update();
    }
    pub fn views_format_update(&mut self) {
        if self.buffer.is_some() {
            self.events.push("IMA_SIGNAL_FREE");
        }
        self.events.push("DEG_id_tag_update(ID_RECALC_EDITORS|ID_RECALC_SOURCE)");
    }
    pub fn gpu_texture_update(&mut self) {
        self.events.push("BKE_image_free_gpu_texture_caches");
        self.events.push("NC_IMAGE|ND_DISPLAY");
    }

    /// `rna_Image_file_format_set`: movie formats are rejected silently.
    pub fn set_file_format(&mut self, value: i32, is_movie: bool) {
        if !is_movie {
            self.file_format = value;
        }
    }

    // -- Loaded-buffer properties (zero/false without a buffer) --
    pub fn has_data(&self) -> bool {
        self.buffer.is_some()
    }
    pub fn size(&self) -> [i32; 2] {
        self.buffer.as_ref().map_or([0, 0], |b| [b.x, b.y])
    }
    pub fn resolution(&self) -> [f32; 2] {
        self.buffer.as_ref().map_or([0.0, 0.0], |b| b.ppm)
    }
    pub fn set_resolution(&mut self, values: [f32; 2]) {
        if let Some(buffer) = &mut self.buffer {
            buffer.ppm = values;
        }
    }
    pub fn depth(&self) -> i32 {
        self.buffer.as_ref().map_or(0, |b| b.depth())
    }
    pub fn channels(&self) -> i32 {
        self.buffer.as_ref().map_or(0, |b| b.channels)
    }
    pub fn is_float(&self) -> bool {
        self.buffer.as_ref().map_or(false, |b| b.is_float())
    }
    pub fn pixels_length(&self) -> usize {
        self.buffer
            .as_ref()
            .map_or(0, |b| b.pixel_count() * b.channels.max(0) as usize)
    }
    pub fn frame_duration(&self) -> i32 {
        self.anim_duration.unwrap_or(1)
    }
    pub fn packed_file(&self) -> Option<&ImagePackedFile> {
        self.packed_files.first()
    }

    // -- UDIM tiles --
    pub fn tile(&self, tile_number: i32) -> Option<&ImageTile> {
        self.tiles.iter().find(|t| t.tile_number == tile_number)
    }
    /// `rna_UDIMTile_new`.
    pub fn add_tile(&mut self, tile_number: i32, label: &str) -> usize {
        self.tiles.push(ImageTile::new(tile_number, label));
        self.events.push("NC_IMAGE|ND_DRAW");
        self.tiles.len() - 1
    }
    /// `rna_UDIMTile_remove` by tile index.
    pub fn remove_tile(&mut self, index: usize) -> bool {
        if index < self.tiles.len() {
            self.tiles.remove(index);
            self.events.push("NC_IMAGE|ND_DRAW");
            true
        } else {
            false
        }
    }
    /// Renumber a tile, only when the target number is still free.
    pub fn set_tile_number(&mut self, index: usize, value: i32) {
        if self.tile(value).is_none() {
            if let Some(tile) = self.tiles.get_mut(index) {
                tile.tile_number = value;
            }
        }
    }
    /// Generated-tile update: refill generated tiles on change.
    pub fn tile_generated_update(&mut self, index: usize) {
        if self.tiles.get(index).map_or(false, |t| t.is_generated_tile()) {
            self.events.push("BKE_image_fill_tile");
        }
    }

    pub fn active_tile_index_range(&self) -> (i32, i32) {
        (0, (self.tiles.len() as i32 - 1).max(0))
    }
    /// Upstream only caps the index from above.
    pub fn set_active_tile_index(&mut self, value: i32) {
        self.active_tile_index = value.min(self.tiles.len() as i32 - 1);
    }
    pub fn active_tile(&self) -> Option<&ImageTile> {
        if self.active_tile_index < 0 {
            None
        } else {
            self.tiles.get(self.active_tile_index as usize)
        }
    }
    pub fn set_active_tile(&mut self, tile_number: i32) {
        if let Some(index) = self.tiles.iter().position(|t| t.tile_number == tile_number) {
            self.active_tile_index = index as i32;
        }
    }

    // -- Render slots --
    pub fn add_renderslot(&mut self, name: &str) -> usize {
        self.renderslots.push(RenderSlot { name: name.to_string() });
        self.renderslots.len() - 1
    }
    pub fn clear_renderslot(&mut self, index: usize) {
        if index < self.renderslots.len() {
            self.events.push("BKE_image_clear_renderslot");
            self.events.push("NC_IMAGE|ND_DISPLAY");
        }
    }
    pub fn active_renderslot(&self) -> Option<&RenderSlot> {
        if self.render_slot < 0 {
            None
        } else {
            self.renderslots.get(self.render_slot as usize)
        }
    }
    pub fn set_active_renderslot(&mut self, name: &str) {
        if let Some(index) = self.renderslots.iter().position(|s| s.name == name) {
            self.render_slot = index as i32;
        }
    }
    pub fn render_slot_index_range(&self) -> (i32, i32) {
        (0, (self.renderslots.len() as i32 - 1).max(0))
    }
    pub fn set_render_slot_index(&mut self, value: i32) {
        let num_slots = self.renderslots.len() as i32;
        self.render_slot = value.clamp(0, num_slots - 1);
    }
}

/// Stand-in for a DNA `ImageUser`.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageUser {
    pub flag: i32,
    pub frame_current: i32,
    pub frame_duration: i32,
    pub frame_offset: i32,
    pub frame_start: i32,
    pub tile: i32,
}

impl Default for ImageUser {
    fn default() -> Self {
        Self {
            flag: 0,
            frame_current: 1,
            frame_duration: 0,
            frame_offset: 0,
            frame_start: 1,
            tile: 0,
        }
    }
}

impl ImageUser {
    /// Frame calculation for cyclic/auto-refresh users: wrap the scene
    /// frame into the user frame range when cyclic playback is on.
    pub fn calc_frame(&mut self, scene_frame: i32, cyclic: bool) {
        let mut frame = scene_frame - self.frame_start + 1 + self.frame_offset;
        if cyclic && self.frame_duration > 0 {
            frame = (frame - 1).rem_euclid(self.frame_duration) + 1;
        }
        self.frame_current = frame.max(1);
    }

    /// Update bookkeeping: refresh the frame when auto-refresh is on and
    /// tag the owner (node trees get their dedicated tag).
    pub fn update(&mut self, scene_frame: Option<i32>, owner_is_node_tree: bool) -> Vec<&'static str> {
        let mut events = Vec::new();
        if let Some(frame) = scene_frame {
            if self.flag & IMA_ANIM_ALWAYS != 0 {
                self.calc_frame(frame, false);
                events.push("BKE_image_user_frame_calc");
            }
        }
        if owner_is_node_tree {
            events.push("BKE_ntree_update_tag_image_user_changed");
        } else {
            events.push("DEG_id_tag_update(0)");
            events.push("DEG_id_tag_update(ID_RECALC_EDITORS)");
        }
        events
    }
}

/// Owner kinds that determine the RNA path of an image user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageUserOwner {
    Object,
    Texture,
    NodeTree,
    Camera,
    MaterialStroke,
    MaterialFill,
    Screen,
    Other,
}

/// `rna_ImageUser_path` routing. Node-tree, camera and screen owners need
/// data only the real owners have, so they return a marker path here.
pub fn image_user_path(owner: ImageUserOwner) -> &'static str {
    match owner {
        ImageUserOwner::Object | ImageUserOwner::Texture => "image_user",
        ImageUserOwner::MaterialStroke => "grease_pencil.stroke_image_user",
        ImageUserOwner::MaterialFill => "grease_pencil.fill_image_user",
        ImageUserOwner::Screen => " ... image_user",
        ImageUserOwner::NodeTree | ImageUserOwner::Camera | ImageUserOwner::Other => "",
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
    fn source_change_signals_only_on_change() {
        let mut image = Image::default();
        image.set_source(IMA_SRC_FILE);
        assert!(image.events.is_empty());
        image.set_source(IMA_SRC_TILED);
        assert!(image.events.contains(&"IMA_SIGNAL_SRC_CHANGE"));
        assert!(image.events.contains(&"IMA_SIGNAL_RELOAD"));
        assert_eq!(image.source_items().len(), 5);
        image.source = IMA_SRC_VIEWER;
        let items = image.source_items();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].identifier, "VIEWER");
        assert!(image.no_renderresult_or_viewer_poll());
        image.image_type = IMA_TYPE_R_RESULT;
        assert!(!image.no_renderresult_or_viewer_poll());
    }

    #[test]
    fn generated_tile_accessors_clamp() {
        let mut image = Image::default();
        image.base_tile().set_generated_width(0);
        assert_eq!(image.tiles[0].gen_x, 1);
        image.base_tile().set_generated_height(100_000);
        assert_eq!(image.tiles[0].gen_y, 65536);
        image.base_tile().set_generated_color([-1.0, 0.5, 2.0, 1.0]);
        assert_eq!(image.tiles[0].gen_color, [0.0, 0.5, 2.0, 1.0]);
        image.base_tile().set_generated_float(true);
        assert!(image.tiles[0].generated_float());
    }

    #[test]
    fn buffer_properties_and_pixels() {
        let mut image = Image::default();
        assert_eq!(image.size(), [0, 0]);
        assert_eq!(image.depth(), 0);
        image.buffer = Some(ImageBuffer {
            x: 2,
            y: 1,
            channels: 4,
            color_mode_channels: 4,
            ppm: [100.0, 100.0],
            pixels: PixelData::Byte(vec![0, 128, 255, 255, 255, 0, 0, 255]),
            dirty: false,
        });
        assert!(image.has_data());
        assert_eq!(image.size(), [2, 1]);
        assert_eq!(image.depth(), 32);
        assert_eq!(image.pixels_length(), 8);
        let pixels = image.buffer.as_ref().unwrap().pixels_get();
        assert!((pixels[1] - 128.0 / 255.0).abs() < 1e-6);
        image.buffer.as_mut().unwrap().pixels_set(&[2.0, -1.0]);
        let buffer = image.buffer.as_ref().unwrap();
        assert!(buffer.dirty);
        assert_eq!(buffer.pixels, PixelData::Byte(vec![255, 0, 255, 255, 255, 0, 0, 255]));
        assert_eq!(image.frame_duration(), 1);
    }

    #[test]
    fn tiles_and_render_slots() {
        let mut image = Image::default();
        image.add_tile(1002, "");
        assert_eq!(image.tiles[1].label_or_number(), "1002");
        image.set_tile_number(1, 1001);
        assert_eq!(image.tiles[1].tile_number, 1002, "occupied number is refused");
        image.set_tile_number(1, 1003);
        assert_eq!(image.tiles[1].tile_number, 1003);
        image.set_active_tile_index(99);
        assert_eq!(image.active_tile_index, 1);
        assert_eq!(image.active_tile().unwrap().tile_number, 1003);
        image.add_renderslot("Slot 1");
        image.add_renderslot("Slot 2");
        image.set_render_slot_index(99);
        assert_eq!(image.render_slot, 1);
        image.set_active_renderslot("Slot 1");
        assert_eq!(image.active_renderslot().unwrap().name, "Slot 1");
    }

    #[test]
    fn image_user_frame_and_path() {
        let mut user = ImageUser::default();
        user.frame_start = 10;
        user.frame_duration = 5;
        user.calc_frame(17, true);
        assert_eq!(user.frame_current, 3);
        assert_eq!(image_user_path(ImageUserOwner::Object), "image_user");
        assert_eq!(
            image_user_path(ImageUserOwner::MaterialFill),
            "grease_pencil.fill_image_user"
        );
        assert_eq!(struct_def("Image").unwrap().base, Some("ID"));
        assert_eq!(enum_item(ALPHA_MODE_ITEMS, "PREMUL").unwrap().value, Some(1));
    }
}
