// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_cachefile.cc";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written-partial: all definitions plus active-layer, hide-flag, layer new/remove and lookup-frame logic ported; omissions: Alembic archive loading/reload via evaluated depsgraph, depsgraph tagging and notifiers (returned as UpdateEffect), object-path collection iterator over DNA listbase, RNA runtime registration and Python binding";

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

/// Enum item table `rna_enum_velocity_unit_items_data` (2 items).
pub const RNA_ENUM_VELOCITY_UNIT_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "CACHEFILE_VELOCITY_UNIT_SECOND", identifier: "SECOND", icon: "0", name: "Second", description: "" },
    EnumItem { value: 0, value_expr: "CACHEFILE_VELOCITY_UNIT_FRAME", identifier: "FRAME", icon: "0", name: "Frame", description: "" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "CacheObjectPath", parent: None, sdna: Some("CacheObjectPath"), label: Some("Object Path"), description: Some("Path of an object inside of an Alembic archive"), icon: Some("ICON_NONE"),
        extra: &["sdna(\"CacheObjectPath\")", "label(\"Object Path\")", "description(\"Path of an object inside of an Alembic archive\")", "icon(ICON_NONE)"],
        properties: &[
            PropDef { identifier: "path", kind: "string", subtype: None, label: Some("Path"), description: Some("Object path"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Path\")", "description(\"Object path\")", "translation_context(BLT_I18NCONTEXT_EDITOR_FILEBROWSER)", "name_property()"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CacheObjectPaths", parent: None, sdna: Some("CacheFile"), label: Some("Object Paths"), description: Some("Collection of object paths"), icon: None,
        extra: &["sdna(\"CacheFile\")", "label(\"Object Paths\")", "description(\"Collection of object paths\")"],
        properties: &[
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CacheFileLayer", parent: None, sdna: Some("CacheFileLayer"), label: Some("Cache Layer"), description: Some("Layer of the cache, used to load or override data from the first the first layer"), icon: None,
        extra: &["sdna(\"CacheFileLayer\")", "label(\"Cache Layer\")", "description(\"Layer of the cache, used to load or override data from the first the first layer\")"],
        properties: &[
            PropDef { identifier: "filepath", kind: "string", subtype: Some("PROP_FILEPATH"), label: Some("File Path"), description: Some("Path to the archive"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFileLayer_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["label(\"File Path\")", "description(\"Path to the archive\")", "path_supports_blend_relative()", "update(\"rna_CacheFileLayer_update\")"] },
            PropDef { identifier: "hide_layer", kind: "bool", subtype: None, label: Some("Hide Layer"), description: Some("Do not load data from this layer"), sdna: Some("flag"), sdna_flag: Some("CACHEFILE_LAYER_HIDDEN"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFileLayer_update"), funcs: Some("nullptr, \"rna_CacheFileLayer_hidden_flag_set\""), items: None, struct_type: Some("CacheFileLayers"), lib_overridable: Some(false), extra: &["sdna(\"flag\", CACHEFILE_LAYER_HIDDEN)", "funcs(nullptr, \"rna_CacheFileLayer_hidden_flag_set\")", "icon(ICON_HIDE_OFF, -1)", "label(\"Hide Layer\")", "description(\"Do not load data from this layer\")", "update(\"rna_CacheFileLayer_update\")", "collection_srna(\"CacheFileLayers\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CacheFileLayers", parent: None, sdna: Some("CacheFile"), label: Some("Cache Layers"), description: Some("Collection of cache layers"), icon: None,
        extra: &["sdna(\"CacheFile\")", "label(\"Cache Layers\")", "description(\"Collection of cache layers\")"],
        properties: &[
            PropDef { identifier: "active", kind: "pointer", subtype: None, label: Some("Active Layer"), description: Some("Active layer of the CacheFile"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_CacheFile_active_layer_get\", \"rna_CacheFile_active_layer_set\""), items: None, struct_type: Some("CacheFileLayer"), lib_overridable: Some(false), extra: &["struct_type(\"CacheFileLayer\")", "funcs(\"rna_CacheFile_active_layer_get\", \"rna_CacheFile_active_layer_set\")", "editable()", "label(\"Active Layer\")", "description(\"Active layer of the CacheFile\")"] },
        ],
        functions: &[
            FuncDef { identifier: "new", callback: "rna_CacheFile_layer_new", description: Some("Add a new layer"), extra: &["use_reports()", "use_context()", "description(\"Add a new layer\")"], params: &[
                PropDef { identifier: "filepath", kind: "string", subtype: None, label: Some(""), description: Some("File path to the archive used as a layer"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("\"File Path\""), update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["label(\"\")", "description(\"File path to the archive used as a layer\")", "default_value(\"File Path\")", "required()"] },
                PropDef { identifier: "layer", kind: "pointer", subtype: None, label: Some(""), description: Some("Newly created layer"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CacheFileLayer"), lib_overridable: Some(false), extra: &["struct_type(\"CacheFileLayer\")", "label(\"\")", "description(\"Newly created layer\")", "never_null()", "function_return()"] },
            ] },
            FuncDef { identifier: "remove", callback: "rna_CacheFile_layer_remove", description: Some("Remove an existing layer from the cache file"), extra: &["use_context()", "description(\"Remove an existing layer from the cache file\")"], params: &[
                PropDef { identifier: "layer", kind: "pointer", subtype: None, label: Some(""), description: Some("Layer to remove"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CacheFileLayer"), lib_overridable: Some(false), extra: &["struct_type(\"CacheFileLayer\")", "label(\"\")", "description(\"Layer to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
            ] },
        ],
    },
    StructDef {
        name: "CacheFile", parent: Some("ID"), sdna: Some("CacheFile"), label: Some("CacheFile"), description: None, icon: Some("ICON_FILE"),
        extra: &["sdna(\"CacheFile\")", "label(\"CacheFile\")", "icon(ICON_FILE)", "animdata_common"],
        properties: &[
            PropDef { identifier: "filepath", kind: "string", subtype: Some("PROP_FILEPATH"), label: Some("File Path"), description: Some("Path to external displacements file"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"File Path\")", "description(\"Path to external displacements file\")", "path_supports_blend_relative()", "update(\"rna_CacheFile_update\")"] },
            PropDef { identifier: "is_sequence", kind: "bool", subtype: None, label: Some("Sequence"), description: Some("Whether the cache is separated in a series of files"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Sequence\")", "description(\"Whether the cache is separated in a series of files\")", "update(\"rna_CacheFile_update\")"] },
            PropDef { identifier: "override_frame", kind: "bool", subtype: None, label: Some("Override Frame"), description: Some("Whether to use a custom frame for looking up data in the cache file, instead of using the current scene frame"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Override Frame\")", "description(\"Whether to use a custom frame for looking up data in the cache file,\" \" instead of using the current scene frame\")", "update(\"rna_CacheFile_update\")"] },
            PropDef { identifier: "frame", kind: "float", subtype: None, label: Some("Frame"), description: Some("The time to use for looking up the data in the cache file, or to determine which file to use in a file sequence"), sdna: Some("frame"), sdna_flag: None, range: Some((-1048574.0, 1048574.0)), range_raw: Some("-MAXFRAME, MAXFRAME"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"frame\")", "range(-MAXFRAME, MAXFRAME)", "label(\"Frame\")", "description(\"The time to use for looking up the data in the cache file,\" \" or to determine which file to use in a file sequence\")", "update(\"rna_CacheFile_update\")"] },
            PropDef { identifier: "frame_offset", kind: "float", subtype: None, label: Some("Frame Offset"), description: Some("Subtracted from the current frame to use for looking up the data in the cache file, or to determine which file to use in a file sequence"), sdna: Some("frame_offset"), sdna_flag: None, range: Some((-1048574.0, 1048574.0)), range_raw: Some("-MAXFRAME, MAXFRAME"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"frame_offset\")", "range(-MAXFRAME, MAXFRAME)", "label(\"Frame Offset\")", "description(\"Subtracted from the current frame to use for \" \"looking up the data in the cache file, or to \" \"determine which file to use in a file sequence\")", "update(\"rna_CacheFile_update\")"] },
            PropDef { identifier: "forward_axis", kind: "enum", subtype: None, label: Some("Forward"), description: None, sdna: Some("forward_axis"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: Some("rna_enum_object_axis_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"forward_axis\")", "items(rna_enum_object_axis_items)", "label(\"Forward\")", "update(\"rna_CacheFile_update\")"] },
            PropDef { identifier: "up_axis", kind: "enum", subtype: None, label: Some("Up"), description: None, sdna: Some("up_axis"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: Some("rna_enum_object_axis_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"up_axis\")", "items(rna_enum_object_axis_items)", "label(\"Up\")", "update(\"rna_CacheFile_update\")"] },
            PropDef { identifier: "scale", kind: "float", subtype: None, label: Some("Scale"), description: Some("Value by which to enlarge or shrink the object with respect to the world's origin (only applicable through a Transform Cache constraint)"), sdna: Some("scale"), sdna_flag: None, range: Some((0.0001, 1000.0)), range_raw: Some("0.0001f, 1000.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"scale\")", "range(0.0001f, 1000.0f)", "label(\"Scale\")", "description(\"Value by which to enlarge or shrink the object with respect to the world's origin\" \" (only applicable through a Transform Cache constraint)\")", "update(\"rna_CacheFile_update\")"] },
            PropDef { identifier: "object_paths", kind: "collection", subtype: None, label: Some("Object Paths"), description: Some("Paths of the objects inside the Alembic archive"), sdna: Some("object_paths"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_CacheFile_object_paths_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_iterator_listbase_get\""), items: None, struct_type: Some("CacheObjectPaths"), lib_overridable: Some(true), extra: &["sdna(\"object_paths\")", "funcs(\"rna_CacheFile_object_paths_begin\", \"rna_iterator_listbase_next\", \"rna_iterator_listbase_end\", \"rna_iterator_listbase_get\")", "struct_type(\"CacheObjectPath\")", "srna(\"CacheObjectPaths\")", "label(\"Object Paths\")", "description(\"Paths of the objects inside the Alembic archive\")"] },
            PropDef { identifier: "velocity_name", kind: "string", subtype: None, label: Some("Velocity Attribute"), description: Some("Name of the Alembic attribute used for generating motion blur data"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Velocity Attribute\")", "description(\"Name of the Alembic attribute used for generating motion blur data\")", "update(\"rna_CacheFile_update\")", "animatable(false)"] },
            PropDef { identifier: "velocity_unit", kind: "enum", subtype: None, label: Some("Velocity Unit"), description: Some("Define how the velocity vectors are interpreted with regard to time, 'frame' means the delta time is 1 frame, 'second' means the delta time is 1 / FPS"), sdna: Some("velocity_unit"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_CacheFile_update"), funcs: None, items: Some("rna_enum_velocity_unit_items"), struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"velocity_unit\")", "items(rna_enum_velocity_unit_items)", "label(\"Velocity Unit\")", "description(\"Define how the velocity vectors are interpreted with regard to time, 'frame' means \" \"the delta time is 1 frame, 'second' means the delta time is 1 / FPS\")", "translation_context(BLT_I18NCONTEXT_UNIT)", "update(\"rna_CacheFile_update\")", "animatable(false)"] },
            PropDef { identifier: "layers", kind: "collection", subtype: None, label: Some("Cache Layers"), description: Some("Layers of the cache"), sdna: Some("layers"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("CacheFileLayer"), lib_overridable: Some(true), extra: &["sdna(\"layers\")", "struct_type(\"CacheFileLayer\")", "overridable_library(false)", "label(\"Cache Layers\")", "description(\"Layers of the cache\")"] },
            PropDef { identifier: "active_index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: None, description: None, sdna: Some("active_layer"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_CacheFile_active_layer_index_get\", \"rna_CacheFile_active_layer_index_set\", \"rna_CacheFile_active_layer_index_range\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["animatable(false)", "sdna(\"active_layer\")", "funcs(\"rna_CacheFile_active_layer_index_get\", \"rna_CacheFile_active_layer_index_set\", \"rna_CacheFile_active_layer_index_range\")"] },
        ],
        functions: &[
        ],
    },
];

// ---------------------------------------------------------------------------
// Hand-written accessor logic over a local stand-in for the DNA types.
// Update callbacks that only tag the depsgraph / post notifiers are
// represented by the `UpdateEffect` they request; actually performing
// those tags needs the depsgraph and window manager (see STATUS).
// ---------------------------------------------------------------------------

/// Side effect an update callback asks the host to perform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateEffect {
    /// Tag the ID for sync-to-eval and post an object-draw notifier.
    SyncToEvalAndDraw,
    /// Reload the cache through the evaluated depsgraph, then redraw.
    ReloadAndDraw,
}

pub const CACHEFILE_LAYER_HIDDEN: i32 = 1 << 0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CacheFileLayer {
    pub filepath: String,
    pub flag: i32,
}

impl CacheFileLayer {
    pub fn hide_layer(&self) -> bool {
        self.flag & CACHEFILE_LAYER_HIDDEN != 0
    }
    /// `rna_CacheFileLayer_hidden_flag_set`.
    pub fn set_hide_layer(&mut self, value: bool) {
        if value {
            self.flag |= CACHEFILE_LAYER_HIDDEN;
        } else {
            self.flag &= !CACHEFILE_LAYER_HIDDEN;
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CacheObjectPath {
    pub path: String,
}

/// Stand-in for the `CacheFile` ID data-block. `active_layer` keeps the
/// upstream 1-based storage (0 means "no active layer"); the RNA
/// `active_index` property exposes it 0-based.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CacheFile {
    pub name: String,
    pub filepath: String,
    pub is_sequence: bool,
    pub override_frame: bool,
    pub frame: f32,
    pub frame_offset: f32,
    pub forward_axis: i32,
    pub up_axis: i32,
    pub scale: f32,
    pub object_paths: Vec<CacheObjectPath>,
    pub velocity_name: String,
    pub velocity_unit: i32,
    pub layers: Vec<CacheFileLayer>,
    pub active_layer: i32,
}

impl CacheFile {
    /// `rna_CacheFile_update` / `rna_CacheFileLayer_update`.
    pub fn update_effect() -> UpdateEffect {
        UpdateEffect::SyncToEvalAndDraw
    }

    /// Active layer: the 1-based index selects a layer, anything
    /// out of range yields none.
    pub fn active_layer(&self) -> Option<&CacheFileLayer> {
        if self.active_layer >= 1 {
            self.layers.get((self.active_layer - 1) as usize)
        } else {
            None
        }
    }

    /// `rna_CacheFile_active_layer_set`: the layer is identified by
    /// identity upstream; here by position. An unknown layer reports
    /// an error naming the layer path and the cache file, and leaves
    /// the active index untouched.
    pub fn set_active_layer(
        &mut self,
        layer_index: Option<usize>,
        layer_filepath: &str,
    ) -> Result<(), String> {
        match layer_index {
            Some(index) if index < self.layers.len() => {
                self.active_layer = index as i32 + 1;
                Ok(())
            }
            _ => Err(format!(
                "Layer '{}' not found in object '{}'",
                layer_filepath, self.name
            )),
        }
    }

    /// `rna_CacheFile_active_layer_index_get`.
    pub fn active_layer_index(&self) -> i32 {
        self.active_layer - 1
    }

    /// `rna_CacheFile_active_layer_index_set` (no clamping upstream;
    /// the declared range callback keeps the UI in bounds).
    pub fn set_active_layer_index(&mut self, value: i32) {
        self.active_layer = value + 1;
    }

    /// `rna_CacheFile_active_layer_index_range`: 0..=max(0, count-1).
    pub fn active_layer_index_range(&self) -> (i32, i32) {
        (0, (self.layers.len() as i32 - 1).max(0))
    }

    /// `rna_CacheFile_layer_new`: append a layer for `filepath`.
    /// Upstream can fail inside Alembic layer creation; the local
    /// model only fails on an empty path. On success the host must
    /// reload the cache (returned effect).
    pub fn layer_new(&mut self, filepath: &str) -> Result<(usize, UpdateEffect), String> {
        if filepath.is_empty() {
            return Err(format!("Cannot add a layer to CacheFile '{}'", self.name));
        }
        self.layers.push(CacheFileLayer {
            filepath: filepath.to_string(),
            flag: 0,
        });
        Ok((self.layers.len() - 1, UpdateEffect::ReloadAndDraw))
    }

    /// `rna_CacheFile_layer_remove`: remove by position; upstream
    /// removal also clears the active layer selection.
    pub fn layer_remove(&mut self, index: usize) -> Option<UpdateEffect> {
        if index >= self.layers.len() {
            return None;
        }
        self.layers.remove(index);
        self.active_layer = 0;
        Some(UpdateEffect::ReloadAndDraw)
    }

    /// Frame used for cache lookup: the override frame when enabled,
    /// otherwise the scene frame minus the offset.
    pub fn lookup_frame(&self, scene_frame: f32) -> f32 {
        if self.override_frame {
            self.frame
        } else {
            scene_frame - self.frame_offset
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> CacheFile {
        let mut cf = CacheFile {
            name: "Cache".into(),
            ..Default::default()
        };
        cf.layer_new("/a.abc").unwrap();
        cf.layer_new("/b.abc").unwrap();
        cf
    }

    #[test]
    fn active_index_is_zero_based_over_one_based_storage() {
        let mut cf = sample();
        assert_eq!(cf.active_layer_index(), -1);
        cf.set_active_layer_index(1);
        assert_eq!(cf.active_layer, 2);
        assert_eq!(cf.active_layer().unwrap().filepath, "/b.abc");
        assert_eq!(cf.active_layer_index_range(), (0, 1));
    }

    #[test]
    fn unknown_active_layer_reports_and_keeps_index() {
        let mut cf = sample();
        cf.set_active_layer_index(0);
        let err = cf.set_active_layer(None, "/nope.abc").unwrap_err();
        assert!(err.contains("/nope.abc") && err.contains("Cache"));
        assert_eq!(cf.active_layer_index(), 0);
    }

    #[test]
    fn hide_layer_flag_roundtrip() {
        let mut layer = CacheFileLayer::default();
        assert!(!layer.hide_layer());
        layer.set_hide_layer(true);
        assert!(layer.hide_layer());
        layer.set_hide_layer(false);
        assert!(!layer.hide_layer());
    }

    #[test]
    fn remove_clears_active_and_empty_range_clamps() {
        let mut cf = sample();
        cf.set_active_layer_index(1);
        cf.layer_remove(0);
        assert_eq!(cf.active_layer, 0);
        assert!(cf.active_layer().is_none());
        assert_eq!(CacheFile::default().active_layer_index_range(), (0, 0));
    }

    #[test]
    fn velocity_unit_enum_values() {
        // DNA order is FRAME = 0, SECOND = 1 despite table order.
        assert_eq!(enum_by_identifier(RNA_ENUM_VELOCITY_UNIT_ITEMS_DATA, "FRAME").unwrap().value, 0);
        assert_eq!(enum_by_identifier(RNA_ENUM_VELOCITY_UNIT_ITEMS_DATA, "SECOND").unwrap().value, 1);
    }

    #[test]
    fn definitions_cover_expected_structs_and_props() {
        let cf = find_struct("CacheFile").unwrap();
        assert_eq!(cf.parent, Some("ID"));
        let scale = cf.property("scale").unwrap();
        assert_eq!(scale.range, Some((0.0001, 1000.0)));
        assert_eq!(clamp_to_range(scale, 5000.0), 1000.0);
        let layers = find_struct("CacheFileLayers").unwrap();
        assert!(layers.function("new").is_some());
        assert!(layers.function("remove").is_some());
        // Element type, not the collection wrapper: upstream
        // rna_cachefile.cc layers collection is
        // .struct_type("CacheFileLayer").
        assert_eq!(cf.property("layers").unwrap().struct_type, Some("CacheFileLayer"));
    }
}
