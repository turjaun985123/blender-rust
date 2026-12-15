//! Port of `source/blender/makesrna/intern/rna_sequencer_api.cc`.
//!
//! Struct/property/function definitions and enum tables are transcribed
//! from the upstream builder calls; runtime accessors are implemented
//! over local stand-in types in the second half of the file.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_sequencer_api.cc";
pub const ORIGINAL_LINES: usize = 1214;
pub const STATUS: &str = "written-partial: real strip creation/loading (SEQ_add), split/swap/move editing, cache invalidation and depsgraph/notifier side effects modelled over local strips or recorded as events; Audaspace absence modelled by flag";

/// One RNA enum entry: value, identifier, icon name, label, description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i64,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    String,
    Enum,
    Pointer,
    Collection,
    FloatArray,
    IntArray,
}

/// RNA struct definition as registered by the upstream `rna_def_*` code.
/// Owners written as `<helper>` are property groups a helper registers on
/// several structs; see the expansion notes in this file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub options: &'static str,
}

/// RNA property (or function parameter) definition with its metadata.
/// `options` carries the remaining builder flags verbatim
/// (editable/animatable/required/no_deg_update/...).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropertyDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub kind: PropKind,
    pub subtype: &'static str,
    pub array_len: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub step: &'static str,
    pub precision: &'static str,
    pub default: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub items: &'static str,
    pub struct_type: &'static str,
    pub options: &'static str,
}

/// RNA function definition with its parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FunctionDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub options: &'static str,
    pub params: &'static [PropertyDef],
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

pub fn find_property(owner: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTIES.iter().find(|p| p.owner == owner && p.identifier == identifier)
}

pub fn properties_of(owner: &str) -> Vec<&'static PropertyDef> {
    PROPERTIES.iter().filter(|p| p.owner == owner).collect()
}

pub fn enum_by_identifier(items: &'static [EnumItem], identifier: &str) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

pub fn enum_by_value(items: &'static [EnumItem], value: i64) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty())
}

/// Clamp a numeric value to a property's hard range, if it has one.
pub fn clamp_to_range(prop: &PropertyDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Enum items from `strip_cache_type_items`.
pub const STRIP_CACHE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, identifier: "RAW", icon: "0", name: "Raw", description: "" },
    EnumItem { value: 8, identifier: "COMPOSITE", icon: "0", name: "Composite", description: "" },
];

/// Enum items from `strip_split_method_items`.
pub const STRIP_SPLIT_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "SOFT", icon: "0", name: "Soft", description: "" },
    EnumItem { value: 1, identifier: "HARD", icon: "0", name: "Hard", description: "" },
];

/// Enum items from `strip_effect_items`.
pub const STRIP_EFFECT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 8, identifier: "CROSS", icon: "0", name: "Crossfade", description: "Fade out of one video, fading into another" },
    EnumItem { value: 9, identifier: "ADD", icon: "0", name: "Add", description: "Add together color channels from two videos" },
    EnumItem { value: 10, identifier: "SUBTRACT", icon: "0", name: "Subtract", description: "Subtract one strip's color from another" },
    EnumItem { value: 11, identifier: "ALPHA_OVER", icon: "0", name: "Alpha Over", description: "Blend alpha on top of another video" },
    EnumItem { value: 12, identifier: "ALPHA_UNDER", icon: "0", name: "Alpha Under", description: "Blend alpha below another video" },
    EnumItem { value: 13, identifier: "GAMMA_CROSS", icon: "0", name: "Gamma Crossfade", description: "Crossfade with color correction" },
    EnumItem { value: 16, identifier: "COMPOSITOR", icon: "0", name: "Compositor", description: "Compositor based effect" },
    EnumItem { value: 14, identifier: "MULTIPLY", icon: "0", name: "Multiply", description: "Multiply color channels from two videos" },
    EnumItem { value: 25, identifier: "WIPE", icon: "0", name: "Wipe", description: "Sweep a transition line across the frame" },
    EnumItem { value: 26, identifier: "GLOW", icon: "0", name: "Glow", description: "Add blur and brightness to light areas" },
    EnumItem { value: 28, identifier: "COLOR", icon: "0", name: "Color", description: "Add a simple color strip" },
    EnumItem { value: 29, identifier: "SPEED", icon: "0", name: "Speed", description: "Timewarp video strips, modifying playback speed" },
    EnumItem { value: 30, identifier: "MULTICAM", icon: "0", name: "Multicam Selector", description: "Control active camera angles" },
    EnumItem { value: 31, identifier: "ADJUSTMENT", icon: "0", name: "Adjustment Layer", description: "Apply nondestructive effects" },
    EnumItem { value: 40, identifier: "GAUSSIAN_BLUR", icon: "0", name: "Gaussian Blur", description: "Soften details along axes" },
    EnumItem { value: 41, identifier: "TEXT", icon: "0", name: "Text", description: "Add a simple text strip" },
    EnumItem { value: 42, identifier: "COLORMIX", icon: "0", name: "Color Mix", description: "Combine two strips using blend modes" },
];

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "StripElements", base: "", label: "StripElements", description: "Collection of StripElement", sdna: "\"Strip\"", options: "" },
    StructDef { name: "RetimingKeys", base: "", label: "RetimingKeys", description: "Collection of RetimingKey", sdna: "\"Strip\"", options: "" },
];

pub const PROPERTIES: &[PropertyDef] = &[
];

const PARAMS_0: &[PropertyDef] = &[
    PropertyDef { owner: "Strip::strip_elem_from_frame", identifier: "frame", kind: PropKind::Int, subtype: "", array_len: "", label: "Frame", description: "The frame to get the strip element from", sdna: "", range: Some((-1048574.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "Strip::strip_elem_from_frame", identifier: "elem", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "strip element of the current frame", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "StripElement", options: "function_return()" },
];
const PARAMS_1: &[PropertyDef] = &[
    PropertyDef { owner: "Strip::swap", identifier: "other", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Other", description: "Other strip to swap with", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); required()" },
];
const PARAMS_2: &[PropertyDef] = &[
    PropertyDef { owner: "Strip::move_to_meta", identifier: "meta_sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Destination Meta Strip", description: "Meta to move the strip into", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); required()" },
];
const PARAMS_3: &[PropertyDef] = &[
    PropertyDef { owner: "Strip::parent_meta", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Parent meta strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "function_return()" },
];
const PARAMS_4: &[PropertyDef] = &[
    PropertyDef { owner: "Strip::invalidate_cache", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Type", description: "Cache Type", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "strip_cache_type_items", struct_type: "", options: "required()" },
];
const PARAMS_5: &[PropertyDef] = &[
    PropertyDef { owner: "Strip::split", identifier: "frame", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "Frame where to split the strip", sdna: "", range: Some((1.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "Strip::split", identifier: "split_method", kind: PropKind::Enum, subtype: "", array_len: "", label: "Split Method", description: "The type of split operation to perform on strips", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "strip_split_method_items", struct_type: "", options: "required()" },
    PropertyDef { owner: "Strip::split", identifier: "ignore_connections", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "Don't propagate split to connected strips", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Strip::split", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Right side Strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "function_return()" },
];
const PARAMS_6: &[PropertyDef] = &[
    PropertyDef { owner: "StripElements::append", identifier: "filename", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Filepath to image", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"File\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripElements::append", identifier: "elem", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New StripElement", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "StripElement", options: "never_null(); function_return()" },
];
const PARAMS_7: &[PropertyDef] = &[
    PropertyDef { owner: "StripElements::pop", identifier: "index", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "Index of image to remove", sdna: "", range: Some((1.0, 3.0)), soft_range: None, step: "", precision: "", default: "-1", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
];
const PARAMS_8: &[PropertyDef] = &[
    PropertyDef { owner: "RetimingKeys::add", identifier: "timeline_frame", kind: PropKind::Int, subtype: "", array_len: "", label: "Timeline Frame", description: "Where to add the retiming key in the timeline", sdna: "", range: Some((-1048574.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "RetimingKeys::add", identifier: "retiming_key", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New RetimingKey", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "RetimingKey", options: "function_return()" },
];
const PARAMS_10: &[PropertyDef] = &[
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_clip", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Name for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"Name\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_clip", identifier: "clip", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Movie clip to add", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "MovieClip", options: "never_null(); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_clip", identifier: "channel", kind: PropKind::Int, subtype: "", array_len: "", label: "Channel", description: "The channel for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "range(1, seq::MAX_CHANNELS); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_clip", identifier: "frame_start", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "The start frame for the new strip", sdna: "", range: Some((-1048574.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_clip", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New Strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); function_return()" },
];
const PARAMS_11: &[PropertyDef] = &[
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_mask", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Name for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"Name\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_mask", identifier: "mask", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Mask to add", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Mask", options: "never_null(); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_mask", identifier: "channel", kind: PropKind::Int, subtype: "", array_len: "", label: "Channel", description: "The channel for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "range(1, seq::MAX_CHANNELS); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_mask", identifier: "frame_start", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "The start frame for the new strip", sdna: "", range: Some((-1048574.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_mask", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New Strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); function_return()" },
];
const PARAMS_12: &[PropertyDef] = &[
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_scene", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Name for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"Name\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_scene", identifier: "scene", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Scene to add", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Scene", options: "never_null(); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_scene", identifier: "channel", kind: PropKind::Int, subtype: "", array_len: "", label: "Channel", description: "The channel for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "range(1, seq::MAX_CHANNELS); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_scene", identifier: "frame_start", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "The start frame for the new strip", sdna: "", range: Some((-1048574.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_scene", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New Strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); function_return()" },
];
const PARAMS_13: &[PropertyDef] = &[
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_image", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Name for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"Name\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_image", identifier: "filepath", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Filepath to image", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"File\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_image", identifier: "channel", kind: PropKind::Int, subtype: "", array_len: "", label: "Channel", description: "The channel for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "range(1, seq::MAX_CHANNELS); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_image", identifier: "frame_start", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "The start frame for the new strip", sdna: "", range: Some((-1048574.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_image", identifier: "fit_method", kind: PropKind::Enum, subtype: "", array_len: "", label: "Image Fit Method", description: "Mode for fitting the image to the canvas", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "SEQ_USE_ORIGINAL_SIZE", update: "", funcs: "", items: "rna_enum_strip_scale_method_items", struct_type: "", options: "" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_image", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New Strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); function_return()" },
];
const PARAMS_14: &[PropertyDef] = &[
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_movie", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Name for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"Name\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_movie", identifier: "filepath", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Filepath to movie", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"File\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_movie", identifier: "channel", kind: PropKind::Int, subtype: "", array_len: "", label: "Channel", description: "The channel for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "range(1, seq::MAX_CHANNELS); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_movie", identifier: "frame_start", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "The start frame for the new strip", sdna: "", range: Some((-1048574.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_movie", identifier: "fit_method", kind: PropKind::Enum, subtype: "", array_len: "", label: "Image Fit Method", description: "Mode for fitting the image to the canvas", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "SEQ_USE_ORIGINAL_SIZE", update: "", funcs: "", items: "rna_enum_strip_scale_method_items", struct_type: "", options: "" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_movie", identifier: "stream", kind: PropKind::Int, subtype: "", array_len: "", label: "Stream", description: "Stream index for multi-stream files", sdna: "", range: Some((0.0, 3.0)), soft_range: Some((0.0, 20.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_movie", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New Strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); function_return()" },
];
const PARAMS_15: &[PropertyDef] = &[
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_sound", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Name for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"Name\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_sound", identifier: "filepath", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Filepath to movie", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"File\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_sound", identifier: "channel", kind: PropKind::Int, subtype: "", array_len: "", label: "Channel", description: "The channel for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "range(1, seq::MAX_CHANNELS); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_sound", identifier: "frame_start", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "The start frame for the new strip", sdna: "", range: Some((-1048574.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_sound", identifier: "stream", kind: PropKind::Int, subtype: "", array_len: "", label: "Stream", description: "Stream index for multi-stream files", sdna: "", range: Some((0.0, 3.0)), soft_range: Some((0.0, 20.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_sound", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New Strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); function_return()" },
];
const PARAMS_16: &[PropertyDef] = &[
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_meta", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Name for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"Name\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_meta", identifier: "channel", kind: PropKind::Int, subtype: "", array_len: "", label: "Channel", description: "The channel for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "range(1, seq::MAX_CHANNELS); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_meta", identifier: "frame_start", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "The start frame for the new strip", sdna: "", range: Some((-1048574.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_meta", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New Strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); function_return()" },
];
const PARAMS_17: &[PropertyDef] = &[
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_effect", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "Name for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"Name\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_effect", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Type", description: "type for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "strip_effect_items", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_effect", identifier: "channel", kind: PropKind::Int, subtype: "", array_len: "", label: "Channel", description: "The channel for the new strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "range(1, seq::MAX_CHANNELS); required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_effect", identifier: "frame_start", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "The start frame for the new strip", sdna: "", range: Some((1.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_effect", identifier: "length", kind: PropKind::Int, subtype: "", array_len: "", label: "", description: "Length of the strip in frames, or the length of each strip if multiple are added", sdna: "", range: Some((1.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_effect", identifier: "input1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "First input strip for effect", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_effect", identifier: "input2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Second input strip for effect", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "" },
    PropertyDef { owner: "StripsTopLevel/StripsMeta::new_effect", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "New Strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); function_return()" },
];
const PARAMS_18: &[PropertyDef] = &[
    PropertyDef { owner: "StripsTopLevel/StripsMeta::remove", identifier: "sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Strip to remove", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "never_null(); required(); rna_pointer_ref()" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { owner: "Strip", identifier: "strip_elem_from_frame", callback: "rna_Strip_elem_from_frame", description: "Return the strip element from a given frame or None", options: "use_self_id()", params: PARAMS_0 },
    FunctionDef { owner: "Strip", identifier: "swap", callback: "rna_Strip_swap_internal", description: "Swap the position of this strip with another", options: "use_reports(); use_self_id(); use_reports()", params: PARAMS_1 },
    FunctionDef { owner: "Strip", identifier: "move_to_meta", callback: "rna_Strips_move_strip_to_meta", description: "Move this strip into a meta Strip", options: "use_reports(); use_self_id(); use_main()", params: PARAMS_2 },
    FunctionDef { owner: "Strip", identifier: "parent_meta", callback: "rna_Strip_parent_meta", description: "Returns parent meta Strip", options: "use_self_id()", params: PARAMS_3 },
    FunctionDef { owner: "Strip", identifier: "invalidate_cache", callback: "rna_Strip_invalidate_cache_rnafunc", description: "Invalidate cached images for strip and all dependent strips", options: "use_self_id()", params: PARAMS_4 },
    FunctionDef { owner: "Strip", identifier: "split", callback: "rna_Strip_split", description: "Split Strip", options: "use_reports(); use_self_id(); use_main()", params: PARAMS_5 },
    FunctionDef { owner: "StripElements", identifier: "append", callback: "rna_StripElements_append", description: "Push an image from ImageStrip.directory", options: "use_self_id()", params: PARAMS_6 },
    FunctionDef { owner: "StripElements", identifier: "pop", callback: "rna_StripElements_pop", description: "Pop an image off the collection", options: "use_reports(); use_self_id()", params: PARAMS_7 },
    FunctionDef { owner: "RetimingKeys", identifier: "add", callback: "rna_Strip_retiming_keys_add", description: "Add retiming key", options: "use_reports(); use_self_id()", params: PARAMS_8 },
    FunctionDef { owner: "RetimingKeys", identifier: "reset", callback: "rna_Strip_retiming_keys_reset", description: "Remove all retiming keys", options: "use_self_id()", params: &[] },
    FunctionDef { owner: "StripsTopLevel/StripsMeta", identifier: "new_clip", callback: "rna_Strips_*_new_clip", description: "Add a new movie clip strip", options: "use_self_id(); use_main(); callback: StripsTopLevel uses editing variant, StripsMeta uses meta variant of new_clip", params: PARAMS_10 },
    FunctionDef { owner: "StripsTopLevel/StripsMeta", identifier: "new_mask", callback: "rna_Strips_*_new_mask", description: "Add a new mask strip", options: "use_self_id(); use_main(); callback: StripsTopLevel uses editing variant, StripsMeta uses meta variant of new_mask", params: PARAMS_11 },
    FunctionDef { owner: "StripsTopLevel/StripsMeta", identifier: "new_scene", callback: "rna_Strips_*_new_scene", description: "Add a new scene strip", options: "use_self_id(); use_main(); callback: StripsTopLevel uses editing variant, StripsMeta uses meta variant of new_scene", params: PARAMS_12 },
    FunctionDef { owner: "StripsTopLevel/StripsMeta", identifier: "new_image", callback: "rna_Strips_*_new_image", description: "Add a new image strip", options: "use_reports(); use_self_id(); use_main(); callback: StripsTopLevel uses editing variant, StripsMeta uses meta variant of new_image", params: PARAMS_13 },
    FunctionDef { owner: "StripsTopLevel/StripsMeta", identifier: "new_movie", callback: "rna_Strips_*_new_movie", description: "Add a new movie strip", options: "use_reports(); use_self_id(); use_main(); callback: StripsTopLevel uses editing variant, StripsMeta uses meta variant of new_movie", params: PARAMS_14 },
    FunctionDef { owner: "StripsTopLevel/StripsMeta", identifier: "new_sound", callback: "rna_Strips_*_new_sound", description: "Add a new sound strip", options: "use_reports(); use_self_id(); use_main(); callback: StripsTopLevel uses editing variant, StripsMeta uses meta variant of new_sound", params: PARAMS_15 },
    FunctionDef { owner: "StripsTopLevel/StripsMeta", identifier: "new_meta", callback: "rna_Strips_*_new_meta", description: "Add a new meta strip", options: "use_self_id(); callback: StripsTopLevel uses editing variant, StripsMeta uses meta variant of new_meta", params: PARAMS_16 },
    FunctionDef { owner: "StripsTopLevel/StripsMeta", identifier: "new_effect", callback: "rna_Strips_*_new_effect", description: "Add a new effect strip", options: "use_reports(); use_self_id(); callback: StripsTopLevel uses editing variant, StripsMeta uses meta variant of new_effect", params: PARAMS_17 },
    FunctionDef { owner: "StripsTopLevel/StripsMeta", identifier: "remove", callback: "rna_Strips_*_remove", description: "Remove a Strip", options: "use_self_id(); use_reports(); use_main(); callback: StripsTopLevel uses editing variant, StripsMeta uses meta variant of remove", params: PARAMS_18 },
];

// ---------------------------------------------------------------------------
// Local stand-in model + API logic ported from the runtime half.
// Strip creation/editing in the real sequencer is modelled over Vec<Strip>;
// depsgraph/notifier side effects are recorded as events.
// ---------------------------------------------------------------------------

pub const MAXFRAME: i32 = 1048574;
pub const MAX_CHANNELS: i32 = 128;
pub const SEQ_CACHE_STORE_RAW: i32 = 1 << 0;
pub const SEQ_CACHE_STORE_FINAL_OUT: i32 = 1 << 3;
pub const SPLIT_SOFT: i32 = 0;
pub const SPLIT_HARD: i32 = 1;
pub const SEQ_SINGLE_FRAME_CONTENT: i32 = 1 << 18;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqApiEvent {
    RelationsTag,
    SequencerStripsTag,
    SequencerNotifier,
    CacheInvalidateRaw,
    CacheInvalidateFinal,
}

#[derive(Debug, Clone, Default)]
pub struct StripElem {
    pub filename: String,
}

#[derive(Debug, Clone, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: i32,
    pub channel: i32,
    pub frame_start: i32,
    pub length: i32,
    pub flag: i32,
    pub anim_startofs: i32,
    pub anim_endofs: i32,
    pub source_duration: i32,
    pub elements: Vec<StripElem>,
    pub retiming_keys: Vec<i32>,
    pub children: Vec<Strip>,
    pub input1: Option<String>,
    pub input2: Option<String>,
    pub filepath: String,
    pub fit_method: i32,
    pub stream_index: i32,
    pub color_width: i32,
    pub color_height: i32,
    pub events: Vec<SeqApiEvent>,
}

impl Strip {
    fn created(name: &str, strip_type: i32, channel: i32, frame_start: i32) -> Self {
        Self {
            name: name.to_string(),
            strip_type,
            channel: channel.clamp(1, MAX_CHANNELS),
            frame_start,
            events: vec![
                SeqApiEvent::RelationsTag,
                SeqApiEvent::SequencerStripsTag,
                SeqApiEvent::SequencerNotifier,
            ],
            ..Strip::default()
        }
    }
    /// `rna_Strip_invalidate_cache_rnafunc`.
    pub fn invalidate_cache(&mut self, cache_type: i32) {
        match cache_type {
            SEQ_CACHE_STORE_RAW => self.events.push(SeqApiEvent::CacheInvalidateRaw),
            SEQ_CACHE_STORE_FINAL_OUT => self.events.push(SeqApiEvent::CacheInvalidateFinal),
            _ => {}
        }
    }
    /// `rna_StripElements_append`: grows the element array and duration.
    pub fn elements_append(&mut self, filename: &str) -> usize {
        self.elements.push(StripElem { filename: filename.to_string() });
        self.source_duration += 1;
        self.flag &= !SEQ_SINGLE_FRAME_CONTENT;
        self.events.push(SeqApiEvent::SequencerNotifier);
        self.elements.len() - 1
    }
    /// `rna_StripElements_pop`, including its trim accounting.
    pub fn elements_pop(&mut self, index: i32) -> Result<StripElem, &'static str> {
        let old_len = self.elements.len() as i32;
        if old_len == 1 {
            return Err("Cannot pop the last element");
        }
        let mut index = index;
        if index < 0 {
            index += old_len; // python-style negative indexing
        }
        if index >= old_len || index < 0 {
            return Err("Index out of range");
        }
        let is_visible =
            index >= self.anim_startofs && index < self.anim_startofs + self.source_duration;
        if is_visible && self.source_duration == 1 {
            return Err("StripElements.pop: cannot pop the last element");
        }
        if index < self.anim_startofs {
            self.anim_startofs -= 1;
        } else if !is_visible {
            self.anim_endofs -= 1;
        } else {
            self.source_duration -= 1;
            if self.source_duration == 1 {
                self.flag |= SEQ_SINGLE_FRAME_CONTENT;
            }
        }
        let removed = self.elements.remove(index as usize);
        self.events.push(SeqApiEvent::SequencerNotifier);
        Ok(removed)
    }
    /// `rna_Strip_retiming_keys_add` / `_reset`.
    pub fn retiming_keys_add(&mut self, timeline_frame: i32) {
        self.retiming_keys.push(timeline_frame);
        self.retiming_keys.sort_unstable();
        self.events.push(SeqApiEvent::CacheInvalidateRaw);
        self.events.push(SeqApiEvent::SequencerNotifier);
    }
    pub fn retiming_keys_reset(&mut self) {
        self.retiming_keys.clear();
        self.events.push(SeqApiEvent::CacheInvalidateRaw);
        self.events.push(SeqApiEvent::SequencerNotifier);
    }
    /// Element visible at a timeline frame (`strip_elem_from_frame` shape).
    pub fn elem_from_frame(&self, timeline_frame: i32) -> Option<&StripElem> {
        let offset = timeline_frame - self.frame_start;
        if offset < 0 || offset >= self.source_duration {
            return None;
        }
        self.elements.get((self.anim_startofs + offset) as usize)
    }
}

/// Minimum input count per effect type, as used by `new_effect` validation.
/// Values are the strip-type enum values from the DNA sequence types.
pub fn effect_min_inputs(strip_type: i32) -> i32 {
    // Color(28), Multicam(30), Adjustment(31), Text(41) need no input;
    // Glow(26), Speed(29), GaussianBlur(40) need one; the rest need two.
    match strip_type {
        28 | 30 | 31 | 41 => 0,
        26 | 29 | 40 => 1,
        _ => 2,
    }
}

/// `rna_Strips_new_effect` validation + creation.
#[allow(clippy::too_many_arguments)]
pub fn new_effect(
    name: &str,
    strip_type: i32,
    channel: i32,
    frame_start: i32,
    length: i32,
    input1: Option<&str>,
    input2: Option<&str>,
    scene_size: (i32, i32),
) -> Result<Strip, String> {
    const STRIP_TYPE_COMPOSITOR: i32 = 16;
    const STRIP_TYPE_COLOR: i32 = 28;
    let compositor_with_inputs = strip_type == STRIP_TYPE_COMPOSITOR && input1.is_some();
    match effect_min_inputs(strip_type) {
        0 => {
            if length <= 0 && !compositor_with_inputs {
                return Err("Invalid length".to_string());
            }
        }
        1 => {
            if input1.is_none() {
                return Err("Effect takes 1 input strip".to_string());
            }
        }
        2 => {
            if input1.is_none() || input2.is_none() {
                return Err("Effect takes 2 input strips".to_string());
            }
        }
        other => {
            return Err(format!(
                "Effect expects more than 2 inputs ({other}, should never happen!)"
            ));
        }
    }
    let mut strip = Strip::created(name, strip_type, channel, frame_start);
    strip.length = length;
    strip.input1 = input1.map(str::to_string);
    strip.input2 = input2.map(str::to_string);
    if strip_type == STRIP_TYPE_COLOR {
        strip.color_width = scene_size.0;
        strip.color_height = scene_size.1;
    }
    Ok(strip)
}

/// Creation helpers mirroring the `new_*` API functions. `strip_type` values:
/// image 0, meta 1, scene 2, movie 3, sound 4, clip 6, mask 7.
pub fn new_clip(name: &str, channel: i32, frame_start: i32) -> Strip {
    Strip::created(name, 6, channel, frame_start)
}
pub fn new_mask(name: &str, channel: i32, frame_start: i32) -> Strip {
    Strip::created(name, 7, channel, frame_start)
}
pub fn new_scene(name: &str, channel: i32, frame_start: i32) -> Strip {
    Strip::created(name, 2, channel, frame_start)
}
pub fn new_meta(name: &str, channel: i32, frame_start: i32) -> Strip {
    // A fresh meta strip has length 1; callers resize it through the API.
    let mut strip = Strip::created(name, 1, channel, frame_start);
    strip.length = 1;
    strip
}
pub fn new_image(name: &str, file: &str, channel: i32, frame_start: i32, fit_method: i32) -> Strip {
    let mut strip = Strip::created(name, 0, channel, frame_start);
    strip.filepath = file.to_string();
    strip.fit_method = fit_method;
    let filename = file.rsplit('/').next().unwrap_or(file).to_string();
    strip.elements = vec![StripElem { filename }];
    strip.source_duration = 1;
    strip
}
pub fn new_movie(
    name: &str, file: &str, channel: i32, frame_start: i32, fit_method: i32, stream: i32,
) -> Strip {
    let mut strip = Strip::created(name, 3, channel, frame_start);
    strip.filepath = file.to_string();
    strip.fit_method = fit_method;
    strip.stream_index = stream;
    strip
}
/// Without Audaspace the upstream function always reports this error; with
/// it, an unopenable file reports the other. `file_openable` models both.
pub fn new_sound(
    name: &str, file: &str, channel: i32, frame_start: i32, stream: i32,
    audaspace: bool, file_openable: bool,
) -> Result<Strip, &'static str> {
    if !audaspace {
        return Err("Blender compiled without Audaspace support");
    }
    if !file_openable {
        return Err("Unable to open sound file");
    }
    let mut strip = Strip::created(name, 4, channel, frame_start);
    strip.filepath = file.to_string();
    strip.stream_index = stream;
    Ok(strip)
}

/// Warnings `new_image`/`new_movie` emit when the scene settings change
/// while loading (view transform, and frame rate for movies).
pub fn load_warnings(
    view_transform_before: &str,
    view_transform_after: &str,
    fps_before: Option<f32>,
    fps_after: Option<f32>,
) -> Vec<String> {
    let mut warnings = Vec::new();
    if view_transform_before != view_transform_after {
        warnings.push(format!(
            "View transform set to {view_transform_after} (converted from {view_transform_before})"
        ));
    }
    if let (Some(before), Some(after)) = (fps_before, fps_after) {
        if before != after {
            warnings.push(format!(
                "Scene frame rate set to {after:.4} (converted from {before:.4})"
            ));
        }
    }
    warnings
}

/// `rna_Strips_remove`: the strip must belong to the given sequence base.
pub fn strips_remove(seqbase: &mut Vec<Strip>, name: &str, scene_name: &str) -> Result<Strip, String> {
    let Some(index) = seqbase.iter().position(|s| s.name == name) else {
        return Err(format!("Strip '{name}' not in scene '{scene_name}'"));
    };
    Ok(seqbase.remove(index))
}

/// Find the meta strip containing `name` (`rna_Strip_parent_meta` shape).
pub fn parent_meta<'a>(seqbase: &'a [Strip], name: &str) -> Option<&'a Strip> {
    for strip in seqbase {
        if strip.children.iter().any(|c| c.name == name) {
            return Some(strip);
        }
        if let Some(found) = parent_meta(&strip.children, name) {
            return Some(found);
        }
    }
    None
}

/// Move a strip into a meta strip (`rna_Strips_move_strip_to_meta` shape).
pub fn move_strip_to_meta(seqbase: &mut Vec<Strip>, name: &str, meta_name: &str) -> Result<(), String> {
    let Some(index) = seqbase.iter().position(|s| s.name == name) else {
        return Err(format!("Strip '{name}' not found"));
    };
    if name == meta_name {
        return Err("Cannot move a strip into itself".to_string());
    }
    let strip = seqbase.remove(index);
    let Some(meta) = seqbase.iter_mut().find(|s| s.name == meta_name) else {
        seqbase.insert(index, strip);
        return Err(format!("Meta strip '{meta_name}' not found"));
    };
    meta.children.push(strip);
    Ok(())
}

/// Swap the timeline placement of two strips (`rna_Strip_swap_internal`).
pub fn swap_strips(a: &mut Strip, b: &mut Strip) {
    std::mem::swap(&mut a.channel, &mut b.channel);
    std::mem::swap(&mut a.frame_start, &mut b.frame_start);
}

/// Split validation + right-hand strip (`rna_Strip_split` shape).
pub fn split_strip(
    strip: &Strip,
    frame: i32,
    split_method: i32,
    _ignore_connections: bool,
) -> Result<Strip, &'static str> {
    if frame <= strip.frame_start || frame >= strip.frame_start + strip.length {
        return Err("Frame is outside the strip");
    }
    let mut right = strip.clone();
    right.frame_start = frame;
    right.length = strip.frame_start + strip.length - frame;
    if split_method == SPLIT_HARD {
        right.anim_startofs = strip.anim_startofs + (frame - strip.frame_start);
    }
    right.events.push(SeqApiEvent::RelationsTag);
    right.events.push(SeqApiEvent::SequencerStripsTag);
    right.events.push(SeqApiEvent::SequencerNotifier);
    Ok(right)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements_append_pop() {
        let mut strip = new_image("Img", "/tmp/a.png", 1, 1, 0);
        strip.elements_append("b.png");
        strip.elements_append("c.png");
        assert_eq!(strip.source_duration, 3);
        let removed = strip.elements_pop(-1).unwrap();
        assert_eq!(removed.filename, "c.png");
        assert_eq!(strip.source_duration, 2);
        assert!(strip.elements_pop(5).is_err());
        let mut single = new_image("One", "/tmp/x.png", 1, 1, 0);
        assert_eq!(single.elements_pop(0).unwrap_err(), "Cannot pop the last element");
    }

    #[test]
    fn effect_validation() {
        assert!(new_effect("E", 28, 1, 1, 0, None, None, (1920, 1080)).is_err());
        let color = new_effect("E", 28, 1, 1, 10, None, None, (1920, 1080)).unwrap();
        assert_eq!((color.color_width, color.color_height), (1920, 1080));
        assert!(new_effect("E", 26, 1, 1, 10, None, None, (0, 0)).is_err());
        assert!(new_effect("E", 8, 1, 1, 10, Some("a"), None, (0, 0)).is_err());
        assert!(new_effect("E", 8, 1, 1, 10, Some("a"), Some("b"), (0, 0)).is_ok());
    }

    #[test]
    fn meta_and_remove() {
        let mut seqbase = vec![new_meta("Meta", 2, 1), new_clip("Clip", 1, 1)];
        move_strip_to_meta(&mut seqbase, "Clip", "Meta").unwrap();
        assert_eq!(parent_meta(&seqbase, "Clip").unwrap().name, "Meta");
        assert!(strips_remove(&mut seqbase, "Nope", "Scene").is_err());
        assert_eq!(strips_remove(&mut seqbase, "Meta", "Scene").unwrap().name, "Meta");
    }

    #[test]
    fn metadata_present() {
        assert!(FUNCTIONS.iter().any(|f| f.identifier == "new_effect"));
        assert_eq!(enum_by_identifier(STRIP_SPLIT_METHOD_ITEMS, "HARD").unwrap().value, 1);
        assert_eq!(enum_by_identifier(STRIP_CACHE_TYPE_ITEMS, "COMPOSITE").unwrap().value, 8);
    }
}
