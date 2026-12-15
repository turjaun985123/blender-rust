//! RNA surface for Volume data-blocks: grids collection, display and
//! render settings, sequence and velocity-grid properties, with grid
//! accessors and load/unload/save behaviour on a local model.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_volume.cc";
pub const ORIGINAL_LINES: usize = 736;
pub const STATUS: &str = "written-partial: OpenVDB grid loading and BKE_volume file IO (including sequence frame-filepath computation) need blenkernel/OpenVDB; depsgraph tagging and WM notifier dispatch need DEG/WM; animation_data common properties are defined in rna_animdata.cc";
/// Update callback applied to properties without their own (empty = none).
pub const FALLBACK_UPDATE: &str = "";

use std::collections::HashMap;

/// One entry of an RNA enum/flag item table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    /// Numeric value (`value_expr` keeps the upstream constant name).
    pub value: i64,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: i64,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA struct (type) definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub refine_func: &'static str,
    pub register_func: &'static str,
    pub unregister_func: &'static str,
    /// Remaining builder options, `;`-joined (translation context, nested, ...).
    pub flags: &'static str,
}

/// RNA property definition: kind/subtype, label/description, SDNA mapping,
/// ranges, default expression, enum table name, callbacks and builder flags.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropertyDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// bool/int/float/string/enum/enum_flag/float_array/int_array/pointer/collection.
    pub kind: &'static str,
    /// PROP_* subtype, empty when none was given.
    pub subtype: &'static str,
    /// Element count for arrays, -1 when not an array or dynamic.
    pub array_len: i64,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    /// Bit-flag constant name for boolean/enum-flag SDNA mappings.
    pub sdna_flag: &'static str,
    pub sdna_flag_value: Option<i64>,
    pub struct_type: &'static str,
    /// Enum item table name, empty for non-enum properties.
    pub items: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_expr: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub step: Option<f64>,
    pub precision: Option<f64>,
    pub default_expr: &'static str,
    pub editable: Option<bool>,
    pub animatable: Option<bool>,
    pub never_null: bool,
    pub required: bool,
    /// "", "required" or "optional" (registerable on Python subclasses).
    pub registerable: &'static str,
    /// Update callback name and/or notifier flags, `|`-joined.
    pub update: &'static str,
    /// Getter/setter/itemf callback names, comma-joined.
    pub funcs: &'static str,
    pub maxlength: Option<i64>,
    /// Remaining builder options, `;`-joined.
    pub flags: &'static str,
}

/// RNA function definition; parameters live in `PARAM_DEFS` keyed by
/// `StructName.function_name` in their `struct_name` field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub registerable: &'static str,
    pub flags: &'static str,
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|s| s.name == name)
}
pub fn properties_of(struct_name: &str) -> Vec<&'static PropertyDef> {
    PROPERTY_DEFS.iter().filter(|p| p.struct_name == struct_name).collect()
}
pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTY_DEFS
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}
pub fn functions_of(struct_name: &str) -> Vec<&'static FunctionDef> {
    FUNCTION_DEFS.iter().filter(|f| f.struct_name == struct_name).collect()
}
pub fn params_of(struct_name: &str, function: &str) -> Vec<&'static PropertyDef> {
    let key = format!("{struct_name}.{function}");
    PARAM_DEFS.iter().filter(|p| p.struct_name == key).collect()
}
pub fn enum_table(name: &str) -> Option<&'static [EnumItem]> {
    ENUM_TABLES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
}
pub fn enum_value(table: &str, identifier: &str) -> Option<i64> {
    enum_table(table)?.iter().find(|i| i.identifier == identifier).map(|i| i.value)
}
pub fn enum_identifier(table: &str, value: i64) -> Option<&'static str> {
    enum_table(table)?.iter().find(|i| i.value == value).map(|i| i.identifier)
}

/// Runtime value held by a local stand-in instance.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Enum(i64),
    EnumFlag(i64),
    FloatArray(Vec<f64>),
    IntArray(Vec<i64>),
    Pointer(Option<String>),
    Collection(Vec<String>),
}

impl PropertyDef {
    /// Parse the recorded default expression when it is a plain literal or a
    /// known enum constant of this property's table.
    pub fn default_value(&self) -> Option<Value> {
        let e = self.default_expr.trim();
        if e.is_empty() {
            return None;
        }
        match self.kind {
            "bool" => match e {
                "true" | "1" => Some(Value::Bool(true)),
                "false" | "0" => Some(Value::Bool(false)),
                _ => None,
            },
            "int" => e.parse::<i64>().ok().map(Value::Int),
            "float" => e.trim_end_matches('f').parse::<f64>().ok().map(Value::Float),
            "string" => Some(Value::Str(e.trim_matches('"').to_string())),
            "enum" | "enum_flag" => {
                if let Ok(v) = e.parse::<i64>() {
                    return Some(if self.kind == "enum" { Value::Enum(v) } else { Value::EnumFlag(v) });
                }
                let items = enum_table(self.items)?;
                items
                    .iter()
                    .find(|i| i.value_expr == e || i.identifier == e)
                    .map(|i| if self.kind == "enum" { Value::Enum(i.value) } else { Value::EnumFlag(i.value) })
            }
            _ => None,
        }
    }
    fn clamp(&self, v: f64) -> f64 {
        match self.range {
            Some((lo, hi)) => v.clamp(lo, hi),
            None => v,
        }
    }
}

/// Local stand-in for an RNA struct instance: property values keyed by
/// identifier, plus the update callbacks / notifiers a set would trigger.
#[derive(Clone, Debug, Default)]
pub struct Instance {
    pub struct_name: String,
    pub values: HashMap<String, Value>,
    pub update_log: Vec<String>,
}

impl Instance {
    pub fn new(struct_name: &str) -> Self {
        Self { struct_name: struct_name.to_string(), values: HashMap::new(), update_log: Vec::new() }
    }
    pub fn get(&self, identifier: &str) -> Option<&Value> {
        self.values.get(identifier)
    }
    /// Seed every property of this struct that carries a literal default.
    pub fn apply_defaults(&mut self) {
        for def in properties_of(&self.struct_name.clone()) {
            if let Some(v) = def.default_value() {
                self.values.insert(def.identifier.to_string(), v);
            }
        }
    }
    /// Set a property with RNA-like validation: read-only properties are
    /// rejected, numbers are clamped to the hard range, enum values must be
    /// members of the local table when one is known, strings honour
    /// `maxlength`, and the update callback (or the file-wide fallback) is
    /// recorded. Returns the value actually stored.
    pub fn set(&mut self, identifier: &str, value: Value) -> Result<Value, String> {
        let def = find_property(&self.struct_name, identifier)
            .ok_or_else(|| format!("no property {identifier} on {}", self.struct_name))?;
        if def.editable == Some(false) {
            return Err(format!("{}.{} is read-only", self.struct_name, identifier));
        }
        let stored = match (def.kind, value) {
            ("bool", Value::Bool(b)) => Value::Bool(b),
            ("int", Value::Int(v)) => Value::Int(def.clamp(v as f64) as i64),
            ("float", Value::Float(v)) => Value::Float(def.clamp(v)),
            ("float", Value::Int(v)) => Value::Float(def.clamp(v as f64)),
            ("string", Value::Str(mut s)) => {
                if let Some(max) = def.maxlength {
                    if max > 0 {
                        s = s.chars().take(max as usize).collect();
                    }
                }
                Value::Str(s)
            }
            ("enum", Value::Enum(v)) => {
                if let Some(items) = enum_table(def.items) {
                    if !items.is_empty() && !items.iter().any(|i| i.value == v) {
                        return Err(format!("{v} is not a member of {}", def.items));
                    }
                }
                Value::Enum(v)
            }
            ("enum_flag", Value::EnumFlag(v)) => {
                if let Some(items) = enum_table(def.items) {
                    let known: i64 = items.iter().fold(0, |acc, i| acc | i.value);
                    if !items.is_empty() && v & !known != 0 {
                        return Err(format!("{v} has bits outside {}", def.items));
                    }
                }
                Value::EnumFlag(v)
            }
            ("float_array", Value::FloatArray(mut vs)) => {
                if def.array_len > 0 {
                    vs.truncate(def.array_len as usize);
                }
                for v in &mut vs {
                    *v = def.clamp(*v);
                }
                Value::FloatArray(vs)
            }
            ("int_array", Value::IntArray(mut vs)) => {
                if def.array_len > 0 {
                    vs.truncate(def.array_len as usize);
                }
                for v in &mut vs {
                    *v = def.clamp(*v as f64) as i64;
                }
                Value::IntArray(vs)
            }
            ("pointer", Value::Pointer(p)) => {
                if def.never_null && p.is_none() {
                    return Err(format!("{}.{} may not be null", self.struct_name, identifier));
                }
                Value::Pointer(p)
            }
            ("collection", Value::Collection(c)) => Value::Collection(c),
            (kind, other) => return Err(format!("value {other:?} does not match kind {kind}")),
        };
        self.values.insert(identifier.to_string(), stored.clone());
        if !def.update.is_empty() {
            self.update_log.push(def.update.to_string());
        } else if !FALLBACK_UPDATE.is_empty() {
            self.update_log.push(FALLBACK_UPDATE.to_string());
        }
        Ok(stored)
    }
    /// Reconstruct an SDNA flag word from the boolean properties mapped onto
    /// `sdna` field bits (honouring negative mappings).
    pub fn flag_word(&self, sdna: &str) -> i64 {
        let mut word = 0i64;
        for def in properties_of(&self.struct_name) {
            if def.kind == "bool" && def.sdna == sdna {
                if let (Some(bit), Some(Value::Bool(b))) =
                    (def.sdna_flag_value, self.values.get(def.identifier))
                {
                    let negative = def.flags.split(';').any(|f| f == "sdna_negative");
                    if *b != negative {
                        word |= bit;
                    }
                }
            }
        }
        word
    }
    /// Apply an SDNA flag word back onto the boolean properties.
    pub fn set_flag_word(&mut self, sdna: &str, word: i64) {
        for def in properties_of(&self.struct_name.clone()) {
            if def.kind == "bool" && def.sdna == sdna {
                if let Some(bit) = def.sdna_flag_value {
                    let negative = def.flags.split(';').any(|f| f == "sdna_negative");
                    let on = (word & bit) != 0;
                    self.values.insert(def.identifier.to_string(), Value::Bool(on != negative));
                }
            }
        }
    }
}

// ---- Enum item tables ----
pub const AXIS_SLICE_POSITION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "VOLUME_SLICE_AXIS_AUTO", identifier: "AUTO", icon: 0, name: "Auto", description: "Adjust slice direction according to the view direction" },
    EnumItem { value: 1, value_expr: "VOLUME_SLICE_AXIS_X", identifier: "X", icon: 0, name: "X", description: "Slice along the X axis" },
    EnumItem { value: 2, value_expr: "VOLUME_SLICE_AXIS_Y", identifier: "Y", icon: 0, name: "Y", description: "Slice along the Y axis" },
    EnumItem { value: 3, value_expr: "VOLUME_SLICE_AXIS_Z", identifier: "Z", icon: 0, name: "Z", description: "Slice along the Z axis" },
];
pub const INTERPOLATION_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "VOLUME_DISPLAY_INTERP_LINEAR", identifier: "LINEAR", icon: 0, name: "Linear", description: "Good smoothness and speed" },
    EnumItem { value: 1, value_expr: "VOLUME_DISPLAY_INTERP_CUBIC", identifier: "CUBIC", icon: 0, name: "Cubic", description: "Smoothed high quality interpolation, but slower" },
    EnumItem { value: 2, value_expr: "VOLUME_DISPLAY_INTERP_CLOSEST", identifier: "CLOSEST", icon: 0, name: "Closest", description: "No interpolation" },
];
pub const PRECISION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "VOLUME_PRECISION_FULL", identifier: "FULL", icon: 0, name: "Full", description: "Use 32-bit floating-point numbers for all data" },
    EnumItem { value: 0, value_expr: "VOLUME_PRECISION_HALF", identifier: "HALF", icon: 0, name: "Half", description: "Use 16-bit floating-point numbers for all data" },
    EnumItem { value: 2, value_expr: "VOLUME_PRECISION_VARIABLE", identifier: "VARIABLE", icon: 0, name: "Variable", description: "Use variable bit quantization" },
];
pub const RNA_ENUM_VELOCITY_UNIT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "CACHEFILE_VELOCITY_UNIT_SECOND", identifier: "SECOND", icon: 0, name: "Second", description: "" },
    EnumItem { value: 0, value_expr: "CACHEFILE_VELOCITY_UNIT_FRAME", identifier: "FRAME", icon: 0, name: "Frame", description: "" },
];
pub const RNA_ENUM_VOLUME_GRID_DATA_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "VOLUME_GRID_BOOLEAN", identifier: "BOOLEAN", icon: 0, name: "Boolean", description: "Boolean" },
    EnumItem { value: 2, value_expr: "VOLUME_GRID_FLOAT", identifier: "FLOAT", icon: 0, name: "Float", description: "Single precision float" },
    EnumItem { value: 3, value_expr: "VOLUME_GRID_DOUBLE", identifier: "DOUBLE", icon: 0, name: "Double", description: "Double precision" },
    EnumItem { value: 4, value_expr: "VOLUME_GRID_INT", identifier: "INT", icon: 0, name: "Integer", description: "32-bit integer" },
    EnumItem { value: 5, value_expr: "VOLUME_GRID_INT64", identifier: "INT64", icon: 0, name: "Integer 64-bit", description: "64-bit integer" },
    EnumItem { value: 6, value_expr: "VOLUME_GRID_MASK", identifier: "MASK", icon: 0, name: "Mask", description: "No data, boolean mask of active voxels" },
    EnumItem { value: 7, value_expr: "VOLUME_GRID_VECTOR_FLOAT", identifier: "VECTOR_FLOAT", icon: 0, name: "Vector", description: "3D float vector" },
    EnumItem { value: 8, value_expr: "VOLUME_GRID_VECTOR_DOUBLE", identifier: "VECTOR_DOUBLE", icon: 0, name: "Double Vector", description: "3D double vector" },
    EnumItem { value: 9, value_expr: "VOLUME_GRID_VECTOR_INT", identifier: "VECTOR_INT", icon: 0, name: "Integer Vector", description: "3D integer vector" },
    EnumItem { value: 10, value_expr: "VOLUME_GRID_POINTS", identifier: "POINTS", icon: 0, name: "Points (Unsupported)", description: "Points grid, currently unsupported by volume objects" },
    EnumItem { value: 0, value_expr: "VOLUME_GRID_UNKNOWN", identifier: "UNKNOWN", icon: 0, name: "Unknown", description: "Unsupported data type" },
];
pub const RNA_ENUM_VOLUME_GRID_DATA_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "VOLUME_GRID_BOOLEAN", identifier: "BOOLEAN", icon: 0, name: "Boolean", description: "Boolean" },
    EnumItem { value: 2, value_expr: "VOLUME_GRID_FLOAT", identifier: "FLOAT", icon: 0, name: "Float", description: "Single precision float" },
    EnumItem { value: 3, value_expr: "VOLUME_GRID_DOUBLE", identifier: "DOUBLE", icon: 0, name: "Double", description: "Double precision" },
    EnumItem { value: 4, value_expr: "VOLUME_GRID_INT", identifier: "INT", icon: 0, name: "Integer", description: "32-bit integer" },
    EnumItem { value: 5, value_expr: "VOLUME_GRID_INT64", identifier: "INT64", icon: 0, name: "Integer 64-bit", description: "64-bit integer" },
    EnumItem { value: 6, value_expr: "VOLUME_GRID_MASK", identifier: "MASK", icon: 0, name: "Mask", description: "No data, boolean mask of active voxels" },
    EnumItem { value: 7, value_expr: "VOLUME_GRID_VECTOR_FLOAT", identifier: "VECTOR_FLOAT", icon: 0, name: "Vector", description: "3D float vector" },
    EnumItem { value: 8, value_expr: "VOLUME_GRID_VECTOR_DOUBLE", identifier: "VECTOR_DOUBLE", icon: 0, name: "Double Vector", description: "3D double vector" },
    EnumItem { value: 9, value_expr: "VOLUME_GRID_VECTOR_INT", identifier: "VECTOR_INT", icon: 0, name: "Integer Vector", description: "3D integer vector" },
    EnumItem { value: 10, value_expr: "VOLUME_GRID_POINTS", identifier: "POINTS", icon: 0, name: "Points (Unsupported)", description: "Points grid, currently unsupported by volume objects" },
    EnumItem { value: 0, value_expr: "VOLUME_GRID_UNKNOWN", identifier: "UNKNOWN", icon: 0, name: "Unknown", description: "Unsupported data type" },
];
pub const SEQUENCE_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "VOLUME_SEQUENCE_CLIP", identifier: "CLIP", icon: 0, name: "Clip", description: "Hide frames outside the specified frame range" },
    EnumItem { value: 1, value_expr: "VOLUME_SEQUENCE_EXTEND", identifier: "EXTEND", icon: 0, name: "Extend", description: "Repeat the start frame before, and the end frame after the frame range" },
    EnumItem { value: 2, value_expr: "VOLUME_SEQUENCE_REPEAT", identifier: "REPEAT", icon: 0, name: "Repeat", description: "Cycle the frames in the sequence" },
    EnumItem { value: 3, value_expr: "VOLUME_SEQUENCE_PING_PONG", identifier: "PING_PONG", icon: 0, name: "Ping-Pong", description: "Repeat the frames, reversing the playback direction every other cycle" },
];
pub const SPACE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "VOLUME_SPACE_OBJECT", identifier: "OBJECT", icon: 0, name: "Object", description: "Keep volume opacity and detail the same regardless of object scale" },
    EnumItem { value: 1, value_expr: "VOLUME_SPACE_WORLD", identifier: "WORLD", icon: 0, name: "World", description: "Specify volume step size and density in world space" },
];
pub const WIREFRAME_DETAIL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "VOLUME_WIREFRAME_COARSE", identifier: "COARSE", icon: 0, name: "Coarse", description: "Display one box or point for each intermediate tree node" },
    EnumItem { value: 1, value_expr: "VOLUME_WIREFRAME_FINE", identifier: "FINE", icon: 0, name: "Fine", description: "Display box for each leaf node containing 8x8 voxels" },
];
pub const WIREFRAME_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "VOLUME_WIREFRAME_NONE", identifier: "NONE", icon: 0, name: "None", description: "Don't display volume in wireframe mode" },
    EnumItem { value: 1, value_expr: "VOLUME_WIREFRAME_BOUNDS", identifier: "BOUNDS", icon: 0, name: "Bounds", description: "Display single bounding box for the entire grid" },
    EnumItem { value: 2, value_expr: "VOLUME_WIREFRAME_BOXES", identifier: "BOXES", icon: 0, name: "Boxes", description: "Display bounding boxes for nodes in the volume tree" },
    EnumItem { value: 3, value_expr: "VOLUME_WIREFRAME_POINTS", identifier: "POINTS", icon: 0, name: "Points", description: "Display points for nodes in the volume tree" },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("axis_slice_position_items", AXIS_SLICE_POSITION_ITEMS),
    ("interpolation_method_items", INTERPOLATION_METHOD_ITEMS),
    ("precision_items", PRECISION_ITEMS),
    ("rna_enum_velocity_unit_items", RNA_ENUM_VELOCITY_UNIT_ITEMS),
    ("rna_enum_volume_grid_data_type_items", RNA_ENUM_VOLUME_GRID_DATA_TYPE_ITEMS),
    ("rna_enum_volume_grid_data_type_items_data", RNA_ENUM_VOLUME_GRID_DATA_TYPE_ITEMS_DATA),
    ("sequence_mode_items", SEQUENCE_MODE_ITEMS),
    ("space_items", SPACE_ITEMS),
    ("wireframe_detail_items", WIREFRAME_DETAIL_ITEMS),
    ("wireframe_type_items", WIREFRAME_TYPE_ITEMS),
];
// ---- Struct definitions ----
pub const STRUCT_DEFS: &[StructDef] = &[
    StructDef { name: "VolumeGrid", base: "", label: "Volume Grid", description: "3D volume grid", sdna: "DummyVolumeGridData", refine_func: "", register_func: "", unregister_func: "", flags: "icon=ICON_VOLUME_DATA" },
    StructDef { name: "VolumeGrids", base: "", label: "Volume Grids", description: "3D volume grids", sdna: "Volume", refine_func: "", register_func: "", unregister_func: "", flags: "" },
    StructDef { name: "VolumeDisplay", base: "", label: "Volume Display", description: "Volume object display settings for 3D viewport", sdna: "VolumeDisplay", refine_func: "", register_func: "", unregister_func: "", flags: "path_func=rna_VolumeDisplay_path" },
    StructDef { name: "VolumeRender", base: "", label: "Volume Render", description: "Volume object render settings", sdna: "VolumeRender", refine_func: "", register_func: "", unregister_func: "", flags: "path_func=rna_VolumeRender_path" },
    StructDef { name: "Volume", base: "ID", label: "Volume", description: "Volume data-block for 3D volume grids", sdna: "", refine_func: "", register_func: "", unregister_func: "", flags: "icon=ICON_VOLUME_DATA" },
];
// ---- Property definitions ----
pub const PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "VolumeGrid", identifier: "name", kind: "string", subtype: "", array_len: -1, label: "Name", description: "Volume grid name", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_VolumeGrid_name_get,rna_VolumeGrid_name_length", maxlength: None, flags: "name_property" },
    PropertyDef { struct_name: "VolumeGrid", identifier: "data_type", kind: "enum", subtype: "", array_len: -1, label: "Data Type", description: "Data type of voxel values", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_volume_grid_data_type_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_VolumeGrid_data_type_get", maxlength: None, flags: "translation_context=BLT_I18NCONTEXT_ID_VOLUME" },
    PropertyDef { struct_name: "VolumeGrid", identifier: "channels", kind: "int", subtype: "PROP_UNSIGNED", array_len: -1, label: "Channels", description: "Number of dimensions of the grid data type", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_VolumeGrid_channels_get", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeGrid", identifier: "matrix_object", kind: "float_array", subtype: "PROP_MATRIX", array_len: 16, label: "Matrix Object", description: "Transformation matrix from voxel index to object space", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_VolumeGrid_matrix_object_get", maxlength: None, flags: "dims={4, 4}" },
    PropertyDef { struct_name: "VolumeGrid", identifier: "is_loaded", kind: "bool", subtype: "", array_len: -1, label: "Is Loaded", description: "Grid tree is loaded in memory", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_VolumeGrid_is_loaded_get", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeGrids", identifier: "active_index", kind: "int", subtype: "PROP_UNSIGNED", array_len: -1, label: "Active Grid Index", description: "Index of active volume grid", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "rna_VolumeGrids_active_index_get,rna_VolumeGrids_active_index_set,rna_VolumeGrids_active_index_range", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeGrids", identifier: "error_message", kind: "string", subtype: "", array_len: -1, label: "Error Message", description: "If loading grids failed, error message with details", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_VolumeGrids_error_message_get,rna_VolumeGrids_error_message_length", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeGrids", identifier: "is_loaded", kind: "bool", subtype: "", array_len: -1, label: "Is Loaded", description: "List of grids and metadata are loaded in memory", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_VolumeGrids_is_loaded_get", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeGrids", identifier: "frame", kind: "int", subtype: "", array_len: -1, label: "Frame", description: "Frame number that volume grids will be loaded at, based on scene time and volume parameters", sdna: "runtime->frame", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeGrids", identifier: "frame_filepath", kind: "string", subtype: "PROP_FILEPATH", array_len: -1, label: "Frame File Path", description: "Volume file used for loading the volume at the current frame. Empty if the volume has not be loaded or the frame only exists in memory.", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_VolumeGrids_frame_filepath_get,rna_VolumeGrids_frame_filepath_length", maxlength: None, flags: "path_supports_blend_relative" },
    PropertyDef { struct_name: "VolumeDisplay", identifier: "density", kind: "float", subtype: "", array_len: -1, label: "Density", description: "Thickness of volume display in the viewport", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((1e-05, 3.4028234663852886e+38)), range_expr: "0.00001, FLT_MAX", soft_range: Some((0.1, 100.0)), step: Some(1.0), precision: None, default_expr: "", editable: None, animatable: Some(false), never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeDisplay", identifier: "wireframe_type", kind: "enum", subtype: "", array_len: -1, label: "Wireframe", description: "Type of wireframe display", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "wireframe_type_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeDisplay", identifier: "wireframe_detail", kind: "enum", subtype: "", array_len: -1, label: "Wireframe Detail", description: "Amount of detail for wireframe display", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "wireframe_detail_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeDisplay", identifier: "interpolation_method", kind: "enum", subtype: "", array_len: -1, label: "Interpolation", description: "Interpolation method to use for volumes in solid mode", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "interpolation_method_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeDisplay", identifier: "use_slice", kind: "bool", subtype: "", array_len: -1, label: "Slice", description: "Perform a single slice of the domain object", sdna: "axis_slice_method", sdna_flag: "VOLUME_AXIS_SLICE_SINGLE", sdna_flag_value: Some(1), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeDisplay", identifier: "slice_axis", kind: "enum", subtype: "", array_len: -1, label: "Axis", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "axis_slice_position_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeDisplay", identifier: "slice_depth", kind: "float", subtype: "PROP_FACTOR", array_len: -1, label: "Position", description: "Position of the slice", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((0.0, 1.0)), range_expr: "0.0, 1.0", soft_range: None, step: Some(0.1), precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeRender", identifier: "precision", kind: "enum", subtype: "", array_len: -1, label: "Precision", description: "Specify volume data precision. Lower values reduce memory consumption at the cost of detail.", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "precision_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeRender", identifier: "space", kind: "enum", subtype: "", array_len: -1, label: "Space", description: "Specify volume density and step size in object or world space", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "space_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeRender", identifier: "step_size", kind: "float", subtype: "PROP_DISTANCE", array_len: -1, label: "Step Size", description: "Distance between volume samples. Lower values render more detail at the cost of performance. If set to zero, the step size is automatically determined based on voxel size.", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((0.0, 3.4028234663852886e+38)), range_expr: "0.0, FLT_MAX", soft_range: Some((0.0, 100.0)), step: Some(1.0), precision: None, default_expr: "", editable: None, animatable: Some(false), never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeRender", identifier: "clipping", kind: "float", subtype: "", array_len: -1, label: "Clipping", description: "Value under which voxels are considered empty space to optimize rendering", sdna: "clipping", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((0.0, 1.0)), range_expr: "0.0, 1.0", soft_range: None, step: Some(0.1), precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_display", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "filepath", kind: "string", subtype: "PROP_FILEPATH", array_len: -1, label: "File Path", description: "Volume file used by this Volume data-block", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: Some(false), never_null: false, required: false, registerable: "", update: "rna_Volume_update_filepath", funcs: "", maxlength: None, flags: "path_supports_blend_relative" },
    PropertyDef { struct_name: "Volume", identifier: "packed_file", kind: "pointer", subtype: "", array_len: -1, label: "Packed File", description: "", sdna: "packedfile", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "is_sequence", kind: "bool", subtype: "", array_len: -1, label: "Sequence", description: "Whether the cache is separated in a series of files", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: Some(false), never_null: false, required: false, registerable: "", update: "rna_Volume_update_is_sequence", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "frame_start", kind: "int", subtype: "PROP_TIME", array_len: -1, label: "Start Frame", description: "Global starting frame of the sequence, assuming first has a #1", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((-1048574.0, 1048574.0)), range_expr: "MINAFRAMEF, MAXFRAMEF", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: Some(false), never_null: false, required: false, registerable: "", update: "rna_Volume_update_filepath", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "frame_duration", kind: "int", subtype: "", array_len: -1, label: "Frames", description: "Number of frames of the sequence to use", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((0.0, 1048574.0)), range_expr: "0, MAXFRAMEF", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: Some(false), never_null: false, required: false, registerable: "", update: "rna_Volume_update_filepath", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "frame_offset", kind: "int", subtype: "", array_len: -1, label: "Offset", description: "Offset the number of the frame to use in the animation", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "rna_Volume_update_filepath", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "sequence_mode", kind: "enum", subtype: "", array_len: -1, label: "Sequence Mode", description: "Sequence playback mode", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "sequence_mode_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: Some(false), never_null: false, required: false, registerable: "", update: "rna_Volume_update_filepath", funcs: "", maxlength: None, flags: "translation_context=BLT_I18NCONTEXT_ID_VOLUME" },
    PropertyDef { struct_name: "Volume", identifier: "grids", kind: "collection", subtype: "", array_len: -1, label: "Grids", description: "3D volume grids", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "VolumeGrid", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_Volume_grids_begin,rna_Volume_grids_next,rna_Volume_grids_end,rna_Volume_grids_get,rna_Volume_grids_length", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "materials", kind: "collection", subtype: "", array_len: -1, label: "Materials", description: "", sdna: "mat", sdna_flag: "\"totcol\"", sdna_flag_value: None, struct_type: "Material", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "nullptr,nullptr,nullptr,nullptr,nullptr,nullptr,nullptr,rna_IDMaterials_assign_int", maxlength: None, flags: "srna=IDMaterials" },
    PropertyDef { struct_name: "Volume", identifier: "display", kind: "pointer", subtype: "", array_len: -1, label: "Display", description: "Volume display settings for 3D viewport", sdna: "display", sdna_flag: "", sdna_flag_value: None, struct_type: "VolumeDisplay", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: true, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "render", kind: "pointer", subtype: "", array_len: -1, label: "Render", description: "Volume render settings for 3D viewport", sdna: "render", sdna_flag: "", sdna_flag_value: None, struct_type: "VolumeRender", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: true, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "velocity_grid", kind: "string", subtype: "", array_len: -1, label: "Velocity Grid", description: "Name of the velocity field, or the base name if the velocity is split into multiple grids", sdna: "velocity_grid", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "nullptr,nullptr,rna_Volume_velocity_grid_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "velocity_unit", kind: "enum", subtype: "", array_len: -1, label: "Velocity Unit", description: "Define how the velocity vectors are interpreted with regard to time, 'frame' means the delta time is 1 frame, 'second' means the delta time is 1 / FPS", sdna: "velocity_unit", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_velocity_unit_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: Some(false), never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "translation_context=BLT_I18NCONTEXT_UNIT" },
    PropertyDef { struct_name: "Volume", identifier: "velocity_scale", kind: "float", subtype: "", array_len: -1, label: "Velocity Scale", description: "Factor to control the amount of motion blur", sdna: "velocity_scale", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((0.0, 3.4028234663852886e+38)), range_expr: "0.0f, FLT_MAX", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "velocity_x_grid", kind: "string", subtype: "", array_len: -1, label: "Velocity X Grid", description: "Name of the grid for the X axis component of the velocity field if it was split into multiple grids", sdna: "runtime->velocity_x_grid", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "velocity_y_grid", kind: "string", subtype: "", array_len: -1, label: "Velocity Y Grid", description: "Name of the grid for the Y axis component of the velocity field if it was split into multiple grids", sdna: "runtime->velocity_y_grid", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "velocity_z_grid", kind: "string", subtype: "", array_len: -1, label: "Velocity Z Grid", description: "Name of the grid for the Z axis component of the velocity field if it was split into multiple grids", sdna: "runtime->velocity_z_grid", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Volume", identifier: "animation_data", kind: "pointer", subtype: "", array_len: -1, label: "Animation", description: "Animation data for this data-block", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "AnimData", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "external:rna_def_animdata_common" },
];
// ---- Function definitions ----
pub const FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "VolumeGrid", identifier: "load", callback: "rna_VolumeGrid_load", description: "Load grid tree from file", registerable: "", flags: "use_self_id" },
    FunctionDef { struct_name: "VolumeGrid", identifier: "unload", callback: "rna_VolumeGrid_unload", description: "Unload grid tree and voxel data from memory, leaving only metadata", registerable: "", flags: "use_self_id" },
    FunctionDef { struct_name: "VolumeGrids", identifier: "load", callback: "rna_Volume_load", description: "Load list of grids and metadata from file", registerable: "", flags: "use_main" },
    FunctionDef { struct_name: "VolumeGrids", identifier: "unload", callback: "BKE_volume_unload", description: "Unload all grid and voxel data from memory", registerable: "", flags: "" },
    FunctionDef { struct_name: "VolumeGrids", identifier: "save", callback: "rna_Volume_save", description: "Save grids and metadata to file", registerable: "", flags: "use_main;use_reports" },
];
// ---- Function parameters ----
pub const PARAM_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "VolumeGrid.load", identifier: "success", kind: "bool", subtype: "", array_len: -1, label: "", description: "True if grid tree was successfully loaded", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "function_return" },
    PropertyDef { struct_name: "VolumeGrids.load", identifier: "success", kind: "bool", subtype: "", array_len: -1, label: "", description: "True if grid list was successfully loaded", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "function_return" },
    PropertyDef { struct_name: "VolumeGrids.save", identifier: "filepath", kind: "string", subtype: "PROP_FILEPATH", array_len: -1, label: "", description: "File path to save to", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "VolumeGrids.save", identifier: "success", kind: "bool", subtype: "", array_len: -1, label: "", description: "True if grid list was successfully loaded", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "function_return" },
];

// ---- Runtime behaviour (local stand-in model) ----

// Grid data types (`VolumeGridType`, sequential from UNKNOWN = 0).
pub const VOLUME_GRID_UNKNOWN: i64 = 0;
pub const VOLUME_GRID_BOOLEAN: i64 = 1;
pub const VOLUME_GRID_FLOAT: i64 = 2;
pub const VOLUME_GRID_DOUBLE: i64 = 3;
pub const VOLUME_GRID_INT: i64 = 4;
pub const VOLUME_GRID_INT64: i64 = 5;
pub const VOLUME_GRID_MASK: i64 = 6;
pub const VOLUME_GRID_VECTOR_FLOAT: i64 = 7;
pub const VOLUME_GRID_VECTOR_DOUBLE: i64 = 8;
pub const VOLUME_GRID_VECTOR_INT: i64 = 9;
pub const VOLUME_GRID_POINTS: i64 = 10;

/// Channel count per grid type: scalars/masks 1, vectors 3, else 0.
pub fn grid_channels(data_type: i64) -> i64 {
    match data_type {
        VOLUME_GRID_BOOLEAN
        | VOLUME_GRID_FLOAT
        | VOLUME_GRID_DOUBLE
        | VOLUME_GRID_INT
        | VOLUME_GRID_INT64
        | VOLUME_GRID_MASK => 1,
        VOLUME_GRID_VECTOR_FLOAT | VOLUME_GRID_VECTOR_DOUBLE | VOLUME_GRID_VECTOR_INT => 3,
        _ => 0,
    }
}

/// Stand-in for one volume grid.
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeGrid {
    pub name: String,
    pub data_type: i64,
    /// Column-major 4x4 voxel-index to object-space matrix.
    pub matrix_object: [f32; 16],
    pub loaded: bool,
    pub load_error: String,
}

impl VolumeGrid {
    pub fn new(name: &str, data_type: i64) -> Self {
        let mut matrix_object = [0.0f32; 16];
        for i in 0..4 {
            matrix_object[i * 5] = 1.0;
        }
        Self { name: name.into(), data_type, matrix_object, loaded: false, load_error: String::new() }
    }
    pub fn channels(&self) -> i64 {
        grid_channels(self.data_type)
    }
    /// `load()`: succeeds when no load error is recorded.
    pub fn load(&mut self) -> bool {
        self.loaded = self.load_error.is_empty();
        self.load_error.is_empty()
    }
    /// `unload()` is transparent upstream (cache eviction); a no-op here.
    pub fn unload(&mut self) {}
}

/// Stand-in for the `Volume` data-block with its grids collection.
#[derive(Clone, Debug, Default)]
pub struct Volume {
    pub filepath: String,
    pub is_sequence: bool,
    pub frame_start: i32,
    pub frame_duration: i32,
    pub frame_offset: i32,
    pub grids: Vec<VolumeGrid>,
    pub active_grid: i32,
    pub grids_loaded: bool,
    pub error_message: String,
    pub frame_filepath: String,
    pub velocity_grid: String,
    pub velocity_x_grid: String,
    pub velocity_y_grid: String,
    pub velocity_z_grid: String,
    pub reports: Vec<String>,
    pub notifiers: Vec<&'static str>,
    pub relations_tagged: bool,
}

impl Volume {
    pub fn num_grids(&self) -> i32 {
        self.grids.len() as i32
    }
    /// Collection iterator over grids (begin/next/get/length callbacks).
    pub fn grids_iter(&self) -> std::slice::Iter<'_, VolumeGrid> {
        self.grids.iter()
    }
    /// Active index range callback: `0..=max(0, num_grids - 1)`.
    pub fn active_index_range(&self) -> (i32, i32) {
        (0, (self.num_grids() - 1).max(0))
    }
    pub fn active_index_get(&self) -> i32 {
        self.active_grid.clamp(0, (self.num_grids() - 1).max(0))
    }
    pub fn active_index_set(&mut self, value: i32) {
        self.active_grid = value;
    }
    pub fn is_loaded(&self) -> bool {
        self.grids_loaded
    }
    /// Display update: geometry notifier only.
    pub fn update_display(&mut self) {
        self.notifiers.push("NC_GEOM|ND_DATA");
    }
    /// Filepath update: unload grids, tag for sync, notify.
    pub fn update_filepath(&mut self) {
        self.grids_loaded = false;
        for grid in &mut self.grids {
            grid.loaded = false;
        }
        self.notifiers.push("NC_GEOM|ND_DATA");
    }
    /// Sequence toggle additionally tags relations for rebuild.
    pub fn update_is_sequence(&mut self) {
        self.update_filepath();
        self.relations_tagged = true;
    }
    /// Velocity grid setter: accepts a grid name, or a base name whose
    /// `_x`/`_y`/`_z` component grids exist; reports otherwise.
    pub fn set_velocity_grid(&mut self, value: &str) -> bool {
        let has = |n: &str| self.grids.iter().any(|g| g.name == n);
        let (x, y, z) = (format!("{value}_x"), format!("{value}_y"), format!("{value}_z"));
        let ok = if has(value) {
            self.velocity_x_grid.clear();
            self.velocity_y_grid.clear();
            self.velocity_z_grid.clear();
            true
        } else if has(&x) && has(&y) && has(&z) {
            self.velocity_x_grid = x;
            self.velocity_y_grid = y;
            self.velocity_z_grid = z;
            true
        } else {
            false
        };
        if ok {
            self.velocity_grid = value.to_string();
        } else {
            self.reports.push(format!("Could not find grid with name {value}"));
        }
        self.notifiers.push("NC_GEOM|ND_DATA");
        ok
    }
    /// `grids.load()`: fails (with the recorded error) when there is no
    /// filepath and no grids in memory.
    pub fn load(&mut self) -> bool {
        if self.filepath.is_empty() && self.grids.is_empty() {
            if self.error_message.is_empty() {
                self.error_message = "No volume file".into();
            }
            return false;
        }
        self.grids_loaded = true;
        self.error_message.clear();
        true
    }
    pub fn unload(&mut self) {
        self.grids_loaded = false;
        for grid in &mut self.grids {
            grid.loaded = false;
        }
    }
    /// `grids.save(filepath)`: needs a destination path.
    pub fn save(&mut self, filepath: &str) -> bool {
        if filepath.is_empty() {
            self.reports.push("No filepath given".into());
            return false;
        }
        self.filepath = filepath.to_string();
        self.frame_filepath = filepath.to_string();
        true
    }
    /// Path callbacks for the nested display/render structs.
    pub fn display_path() -> &'static str {
        "display"
    }
    pub fn render_path() -> &'static str {
        "render"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structs_and_enums_defined() {
        for name in ["VolumeGrid", "VolumeGrids", "VolumeDisplay", "VolumeRender", "Volume"] {
            assert!(find_struct(name).is_some(), "{name}");
        }
        assert_eq!(enum_value("rna_enum_volume_grid_data_type_items", "VECTOR_FLOAT"), Some(VOLUME_GRID_VECTOR_FLOAT));
        assert_eq!(enum_value("wireframe_type_items", "BOXES"), Some(2));
        // Precision enum is not sequential in declaration order.
        assert_eq!(enum_value("precision_items", "FULL"), Some(1));
        assert_eq!(enum_value("precision_items", "HALF"), Some(0));
        assert_eq!(enum_value("rna_enum_velocity_unit_items", "SECOND"), Some(1));
        assert_eq!(enum_value("rna_enum_velocity_unit_items", "FRAME"), Some(0));
        let density = find_property("VolumeDisplay", "density").unwrap();
        assert_eq!(density.range, Some((0.00001, f32::MAX as f64)));
        assert_eq!(density.animatable, Some(false));
    }

    #[test]
    fn grid_channels_and_load() {
        let mut g = VolumeGrid::new("density", VOLUME_GRID_FLOAT);
        assert_eq!(g.channels(), 1);
        assert_eq!(VolumeGrid::new("vel", VOLUME_GRID_VECTOR_FLOAT).channels(), 3);
        assert_eq!(VolumeGrid::new("pts", VOLUME_GRID_POINTS).channels(), 0);
        assert!(g.load());
        assert!(g.loaded);
        g.load_error = "missing".into();
        assert!(!g.load());
    }

    #[test]
    fn active_index_clamped() {
        let mut v = Volume::default();
        assert_eq!(v.active_index_range(), (0, 0));
        v.grids = vec![VolumeGrid::new("a", VOLUME_GRID_FLOAT), VolumeGrid::new("b", VOLUME_GRID_FLOAT)];
        assert_eq!(v.active_index_range(), (0, 1));
        v.active_index_set(9);
        assert_eq!(v.active_index_get(), 1);
        v.active_index_set(-3);
        assert_eq!(v.active_index_get(), 0);
    }

    #[test]
    fn velocity_grid_split_components() {
        let mut v = Volume::default();
        for n in ["vel_x", "vel_y", "vel_z"] {
            v.grids.push(VolumeGrid::new(n, VOLUME_GRID_FLOAT));
        }
        assert!(v.set_velocity_grid("vel"));
        assert_eq!(v.velocity_x_grid, "vel_x");
        assert!(!v.set_velocity_grid("nope"));
        assert!(v.reports.iter().any(|r| r.contains("Could not find grid with name nope")));
    }

    #[test]
    fn instance_set_clamps_and_records_update() {
        let mut inst = Instance::new("VolumeDisplay");
        let stored = inst.set("slice_depth", Value::Float(2.5)).unwrap();
        assert_eq!(stored, Value::Float(1.0));
        assert_eq!(inst.update_log, ["rna_Volume_update_display"]);
        let mut grid = Instance::new("VolumeGrid");
        assert!(grid.set("name", Value::Str("x".into())).is_err());
    }
}

