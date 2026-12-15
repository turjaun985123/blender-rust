//! Port of `source/blender/makesrna/intern/rna_sequencer.cc`.
//!
//! Struct/property/function definitions and enum tables are transcribed
//! from the upstream builder calls; runtime accessors are implemented
//! over local stand-in types in the second half of the file.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_sequencer.cc";
pub const ORIGINAL_LINES: usize = 4931;
pub const STATUS: &str = "written-partial: cache invalidation, depsgraph tagging, notifiers, prefetch, animation-path fixing, movie metadata/reload, retiming internals and compositor node-tree interface sync recorded as events or modelled locally; helper property groups keep <helper> owners with HELPER_STRUCTS expansion map; effect strip structs expanded from the def_effects table";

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

/// Enum items from `rna_enum_strip_modifier_type_items_data`.
pub const RNA_ENUM_STRIP_MODIFIER_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 4, identifier: "BRIGHT_CONTRAST", icon: "ICON_MOD_BRIGHTNESS_CONTRAST", name: "Brightness/Contrast", description: "" },
    EnumItem { value: 1, identifier: "COLOR_BALANCE", icon: "ICON_MOD_COLOR_BALANCE", name: "Color Balance", description: "" },
    EnumItem { value: 9, identifier: "COMPOSITOR", icon: "ICON_NODE_COMPOSITING", name: "Compositor", description: "" },
    EnumItem { value: 2, identifier: "CURVES", icon: "ICON_MOD_CURVES", name: "Curves", description: "" },
    EnumItem { value: 3, identifier: "HUE_CORRECT", icon: "ICON_MOD_HUE_CORRECT", name: "Hue Correct", description: "" },
    EnumItem { value: 5, identifier: "MASK", icon: "ICON_MOD_MASK", name: "Mask", description: "" },
    EnumItem { value: 7, identifier: "TONEMAP", icon: "ICON_MOD_TONEMAP", name: "Tone Map", description: "" },
    EnumItem { value: 6, identifier: "WHITE_BALANCE", icon: "ICON_MOD_WHITE_BALANCE", name: "White Balance", description: "" },
    EnumItem { value: 8, identifier: "SOUND_EQUALIZER", icon: "ICON_NONE", name: "Sound Equalizer", description: "" },
    EnumItem { value: 10, identifier: "PITCH", icon: "ICON_NONE", name: "Pitch", description: "" },
    EnumItem { value: 11, identifier: "ECHO", icon: "ICON_NONE", name: "Echo", description: "" },
    EnumItem { value: 12, identifier: "COMPRESSOR", icon: "ICON_NONE", name: "Compressor", description: "" },
];

/// Enum items from `rna_enum_strip_video_modifier_type_items_data`.
pub const RNA_ENUM_STRIP_VIDEO_MODIFIER_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 4, identifier: "BRIGHT_CONTRAST", icon: "ICON_MOD_BRIGHTNESS_CONTRAST", name: "Brightness/Contrast", description: "" },
    EnumItem { value: 1, identifier: "COLOR_BALANCE", icon: "ICON_MOD_COLOR_BALANCE", name: "Color Balance", description: "" },
    EnumItem { value: 9, identifier: "COMPOSITOR", icon: "ICON_NODE_COMPOSITING", name: "Compositor", description: "" },
    EnumItem { value: 2, identifier: "CURVES", icon: "ICON_MOD_CURVES", name: "Curves", description: "" },
    EnumItem { value: 3, identifier: "HUE_CORRECT", icon: "ICON_MOD_HUE_CORRECT", name: "Hue Correct", description: "" },
    EnumItem { value: 5, identifier: "MASK", icon: "ICON_MOD_MASK", name: "Mask", description: "" },
    EnumItem { value: 7, identifier: "TONEMAP", icon: "ICON_MOD_TONEMAP", name: "Tone Map", description: "" },
    EnumItem { value: 6, identifier: "WHITE_BALANCE", icon: "ICON_MOD_WHITE_BALANCE", name: "White Balance", description: "" },
];

/// Enum items from `rna_enum_strip_sound_modifier_type_items_data`.
pub const RNA_ENUM_STRIP_SOUND_MODIFIER_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 8, identifier: "SOUND_EQUALIZER", icon: "ICON_NONE", name: "Sound Equalizer", description: "" },
    EnumItem { value: 10, identifier: "PITCH", icon: "ICON_NONE", name: "Pitch", description: "" },
    EnumItem { value: 11, identifier: "ECHO", icon: "ICON_NONE", name: "Echo", description: "" },
    EnumItem { value: 12, identifier: "COMPRESSOR", icon: "ICON_NONE", name: "Compressor", description: "" },
];

/// Enum items from `rna_enum_strip_color_items_data`.
pub const RNA_ENUM_STRIP_COLOR_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: -1, identifier: "NONE", icon: "ICON_X", name: "None", description: "Assign no color tag to the collection" },
    EnumItem { value: 0, identifier: "COLOR_01", icon: "ICON_STRIP_COLOR_01", name: "Color 01", description: "" },
    EnumItem { value: 1, identifier: "COLOR_02", icon: "ICON_STRIP_COLOR_02", name: "Color 02", description: "" },
    EnumItem { value: 2, identifier: "COLOR_03", icon: "ICON_STRIP_COLOR_03", name: "Color 03", description: "" },
    EnumItem { value: 3, identifier: "COLOR_04", icon: "ICON_STRIP_COLOR_04", name: "Color 04", description: "" },
    EnumItem { value: 4, identifier: "COLOR_05", icon: "ICON_STRIP_COLOR_05", name: "Color 05", description: "" },
    EnumItem { value: 5, identifier: "COLOR_06", icon: "ICON_STRIP_COLOR_06", name: "Color 06", description: "" },
    EnumItem { value: 6, identifier: "COLOR_07", icon: "ICON_STRIP_COLOR_07", name: "Color 07", description: "" },
    EnumItem { value: 7, identifier: "COLOR_08", icon: "ICON_STRIP_COLOR_08", name: "Color 08", description: "" },
    EnumItem { value: 8, identifier: "COLOR_09", icon: "ICON_STRIP_COLOR_09", name: "Color 09", description: "" },
];

/// Enum items from `rna_enum_strip_scale_method_items_data`.
pub const RNA_ENUM_STRIP_SCALE_METHOD_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "FIT", icon: "0", name: "Scale to Fit", description: "Fits the image bounds inside the canvas, avoiding crops while maintaining aspect ratio" },
    EnumItem { value: 1, identifier: "FILL", icon: "0", name: "Scale to Fill", description: "Fills the canvas edge-to-edge, cropping if needed, while maintaining aspect ratio" },
    EnumItem { value: 2, identifier: "STRETCH", icon: "0", name: "Stretch to Fill", description: "Stretches image bounds to the canvas without preserving aspect ratio" },
    EnumItem { value: 3, identifier: "ORIGINAL", icon: "0", name: "Use Original Size", description: "Display image at its original size" },
];

/// Enum items from `rna_enum_strip_overlap_mode_items_data`.
pub const RNA_ENUM_STRIP_OVERLAP_MODE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "RIPPLE", icon: "ICON_SEQ_OVERLAP_RIPPLE", name: "Ripple", description: "Push the strips that are in the way further along the timeline, keeping the spacing between them intact" },
    EnumItem { value: 1, identifier: "OVERWRITE", icon: "ICON_SEQ_OVERLAP_OVERWRITE", name: "Overwrite", description: "Replace the covered part of the strips that are in the way, trimming or splitting them" },
    EnumItem { value: 2, identifier: "SHUFFLE", icon: "ICON_SEQ_OVERLAP_SHUFFLE", name: "Shuffle", description: "Move the transformed strips to the nearest free space, leaving every other strip where it is" },
];

/// Enum items from `rna_enum_pitch_mode_items`.
pub const RNA_ENUM_PITCH_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "SEMITONES", icon: "0", name: "Semitones", description: "Shift pitch using semitones and cents" },
    EnumItem { value: 1, identifier: "RATIO", icon: "0", name: "Ratio", description: "Shift pitch using a direct ratio" },
];

/// Enum items from `rna_enum_pitch_quality_items`.
pub const RNA_ENUM_PITCH_QUALITY_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "HIGH", icon: "0", name: "High", description: "Prioritize high-quality pitch processing" },
    EnumItem { value: 1, identifier: "FAST", icon: "0", name: "Fast", description: "Prioritize speed over audio quality" },
    EnumItem { value: 2, identifier: "CONSISTENT", icon: "0", name: "Consistent", description: "Prioritize consistency for dynamic pitch changes" },
];

/// Enum items from `transform_filter_items`.
pub const TRANSFORM_FILTER_ITEMS: &[EnumItem] = &[
    EnumItem { value: -1, identifier: "AUTO", icon: "0", name: "Auto", description: "Automatically choose filter based on scaling factor" },
    EnumItem { value: 0, identifier: "NEAREST", icon: "0", name: "Nearest", description: "Use nearest sample" },
    EnumItem { value: 1, identifier: "BILINEAR", icon: "0", name: "Bilinear", description: "Interpolate between 2×2 samples" },
    EnumItem { value: 4, identifier: "CUBIC_MITCHELL", icon: "0", name: "Cubic Mitchell", description: "Cubic Mitchell filter on 44 samples" },
    EnumItem { value: 3, identifier: "CUBIC_BSPLINE", icon: "0", name: "Cubic B-Spline", description: "Cubic B-Spline filter (blurry but no ringing) on 44 samples" },
    EnumItem { value: 2, identifier: "BOX", icon: "0", name: "Box", description: "Averages source image samples that fall under destination pixel" },
];

/// Enum items from `method_items`.
pub const METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "LIFT_GAMMA_GAIN", icon: "0", name: "Lift/Gamma/Gain", description: "" },
    EnumItem { value: 1, identifier: "OFFSET_POWER_SLOPE", icon: "0", name: "Offset/Power/Slope (ASC-CDL)", description: "ASC-CDL standard color correction" },
];

/// Enum items from `blend_mode_items`.
pub const BLEND_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "REPLACE", icon: "0", name: "Replace", description: "" },
    EnumItem { value: 8, identifier: "CROSS", icon: "0", name: "Cross", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 46, identifier: "DARKEN", icon: "0", name: "Darken", description: "" },
    EnumItem { value: 14, identifier: "MULTIPLY", icon: "0", name: "Multiply", description: "" },
    EnumItem { value: 47, identifier: "BURN", icon: "0", name: "Color Burn", description: "" },
    EnumItem { value: 48, identifier: "LINEAR_BURN", icon: "0", name: "Linear Burn", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 44, identifier: "LIGHTEN", icon: "0", name: "Lighten", description: "" },
    EnumItem { value: 43, identifier: "SCREEN", icon: "0", name: "Screen", description: "" },
    EnumItem { value: 45, identifier: "DODGE", icon: "0", name: "Color Dodge", description: "" },
    EnumItem { value: 9, identifier: "ADD", icon: "0", name: "Add", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 49, identifier: "OVERLAY", icon: "0", name: "Overlay", description: "" },
    EnumItem { value: 51, identifier: "SOFT_LIGHT", icon: "0", name: "Soft Light", description: "" },
    EnumItem { value: 50, identifier: "HARD_LIGHT", icon: "0", name: "Hard Light", description: "" },
    EnumItem { value: 54, identifier: "VIVID_LIGHT", icon: "0", name: "Vivid Light", description: "" },
    EnumItem { value: 53, identifier: "LINEAR_LIGHT", icon: "0", name: "Linear Light", description: "" },
    EnumItem { value: 52, identifier: "PIN_LIGHT", icon: "0", name: "Pin Light", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 59, identifier: "DIFFERENCE", icon: "0", name: "Difference", description: "" },
    EnumItem { value: 60, identifier: "EXCLUSION", icon: "0", name: "Exclusion", description: "" },
    EnumItem { value: 10, identifier: "SUBTRACT", icon: "0", name: "Subtract", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 55, identifier: "HUE", icon: "0", name: "Hue", description: "" },
    EnumItem { value: 56, identifier: "SATURATION", icon: "0", name: "Saturation", description: "" },
    EnumItem { value: 58, identifier: "COLOR", icon: "0", name: "Color", description: "" },
    EnumItem { value: 57, identifier: "VALUE", icon: "0", name: "Value", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 11, identifier: "ALPHA_OVER", icon: "0", name: "Alpha Over", description: "" },
    EnumItem { value: 12, identifier: "ALPHA_UNDER", icon: "0", name: "Alpha Under", description: "" },
    EnumItem { value: 13, identifier: "GAMMA_CROSS", icon: "0", name: "Gamma Cross", description: "" },
];

/// Enum items from `strip_type_items`.
pub const STRIP_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "IMAGE", icon: "0", name: "Image", description: "" },
    EnumItem { value: 1, identifier: "META", icon: "0", name: "Meta", description: "" },
    EnumItem { value: 2, identifier: "SCENE", icon: "0", name: "Scene", description: "" },
    EnumItem { value: 3, identifier: "MOVIE", icon: "0", name: "Movie", description: "" },
    EnumItem { value: 6, identifier: "MOVIECLIP", icon: "0", name: "Clip", description: "" },
    EnumItem { value: 7, identifier: "MASK", icon: "0", name: "Mask", description: "" },
    EnumItem { value: 4, identifier: "SOUND", icon: "0", name: "Sound", description: "" },
    EnumItem { value: 8, identifier: "CROSS", icon: "0", name: "Crossfade", description: "" },
    EnumItem { value: 9, identifier: "ADD", icon: "0", name: "Add", description: "" },
    EnumItem { value: 10, identifier: "SUBTRACT", icon: "0", name: "Subtract", description: "" },
    EnumItem { value: 11, identifier: "ALPHA_OVER", icon: "0", name: "Alpha Over", description: "" },
    EnumItem { value: 12, identifier: "ALPHA_UNDER", icon: "0", name: "Alpha Under", description: "" },
    EnumItem { value: 13, identifier: "GAMMA_CROSS", icon: "0", name: "Gamma Crossfade", description: "" },
    EnumItem { value: 16, identifier: "COMPOSITOR", icon: "0", name: "Compositor", description: "" },
    EnumItem { value: 14, identifier: "MULTIPLY", icon: "0", name: "Multiply", description: "" },
    EnumItem { value: 25, identifier: "WIPE", icon: "0", name: "Wipe", description: "" },
    EnumItem { value: 26, identifier: "GLOW", icon: "0", name: "Glow", description: "" },
    EnumItem { value: 28, identifier: "COLOR", icon: "0", name: "Color", description: "" },
    EnumItem { value: 29, identifier: "SPEED", icon: "0", name: "Speed", description: "" },
    EnumItem { value: 30, identifier: "MULTICAM", icon: "0", name: "Multicam Selector", description: "" },
    EnumItem { value: 31, identifier: "ADJUSTMENT", icon: "0", name: "Adjustment Layer", description: "" },
    EnumItem { value: 40, identifier: "GAUSSIAN_BLUR", icon: "0", name: "Gaussian Blur", description: "" },
    EnumItem { value: 41, identifier: "TEXT", icon: "0", name: "Text", description: "" },
    EnumItem { value: 42, identifier: "COLORMIX", icon: "0", name: "Color Mix", description: "" },
];

/// Enum items from `editing_storage_items`.
pub const EDITING_STORAGE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "PER_STRIP", icon: "0", name: "Per Strip", description: "Store proxies using per strip settings" },
    EnumItem { value: 1, identifier: "PROJECT", icon: "0", name: "Project", description: "Store proxies using project directory" },
];

/// Enum items from `alpha_mode_items`.
pub const ALPHA_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "STRAIGHT", icon: "0", name: "Straight", description: "RGB channels in transparent pixels are unaffected by the alpha channel" },
    EnumItem { value: 1, identifier: "PREMUL", icon: "0", name: "Premultiplied", description: "RGB channels in transparent pixels are multiplied by the alpha channel" },
];

/// Enum items from `scene_input_items`.
pub const SCENE_INPUT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "CAMERA", icon: "ICON_VIEW3D", name: "Camera", description: "Use the Scene's 3D camera as input" },
    EnumItem { value: 1073741824, identifier: "SEQUENCER", icon: "ICON_SEQUENCE", name: "Sequencer", description: "Use the Scene's Sequencer timeline as input" },
];

/// Enum items from `wipe_type_items`.
pub const WIPE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "SINGLE", icon: "0", name: "Single", description: "" },
    EnumItem { value: 1, identifier: "DOUBLE", icon: "0", name: "Double", description: "" },
    EnumItem { value: 2, identifier: "IRIS", icon: "0", name: "Iris", description: "" },
    EnumItem { value: 3, identifier: "CLOCK", icon: "0", name: "Clock", description: "" },
];

/// Enum items from `wipe_direction_items`.
pub const WIPE_DIRECTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "OUT", icon: "0", name: "Out", description: "" },
    EnumItem { value: 1, identifier: "IN", icon: "0", name: "In", description: "" },
];

/// Enum items from `speed_control_items`.
pub const SPEED_CONTROL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "STRETCH", icon: "0", name: "Stretch", description: "Adjust input playback speed, so its duration fits strip length" },
    EnumItem { value: 1, identifier: "MULTIPLY", icon: "0", name: "Multiply", description: "Multiply with the speed factor" },
    EnumItem { value: 3, identifier: "FRAME_NUMBER", icon: "0", name: "Frame Number", description: "Frame number of the input strip" },
    EnumItem { value: 2, identifier: "LENGTH", icon: "0", name: "Length", description: "Percentage of the input strip length" },
];

/// Enum items from `text_alignment_x_items`.
pub const TEXT_ALIGNMENT_X_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "LEFT", icon: "ICON_ALIGN_LEFT", name: "Left", description: "" },
    EnumItem { value: 1, identifier: "CENTER", icon: "ICON_ALIGN_CENTER", name: "Center", description: "" },
    EnumItem { value: 2, identifier: "RIGHT", icon: "ICON_ALIGN_RIGHT", name: "Right", description: "" },
];

/// Enum items from `text_anchor_x_items`.
pub const TEXT_ANCHOR_X_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "LEFT", icon: "ICON_ANCHOR_LEFT", name: "Left", description: "" },
    EnumItem { value: 1, identifier: "CENTER", icon: "ICON_ANCHOR_CENTER", name: "Center", description: "" },
    EnumItem { value: 2, identifier: "RIGHT", icon: "ICON_ANCHOR_RIGHT", name: "Right", description: "" },
];

/// Enum items from `text_anchor_y_items`.
pub const TEXT_ANCHOR_Y_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "TOP", icon: "ICON_ANCHOR_TOP", name: "Top", description: "" },
    EnumItem { value: 1, identifier: "CENTER", icon: "ICON_ANCHOR_CENTER", name: "Center", description: "" },
    EnumItem { value: 2, identifier: "BOTTOM", icon: "ICON_ANCHOR_BOTTOM", name: "Bottom", description: "" },
];

/// Enum items from `blend_color_items`.
pub const BLEND_COLOR_ITEMS: &[EnumItem] = &[
    EnumItem { value: 46, identifier: "DARKEN", icon: "0", name: "Darken", description: "" },
    EnumItem { value: 14, identifier: "MULTIPLY", icon: "0", name: "Multiply", description: "" },
    EnumItem { value: 47, identifier: "BURN", icon: "0", name: "Color Burn", description: "" },
    EnumItem { value: 48, identifier: "LINEAR_BURN", icon: "0", name: "Linear Burn", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 44, identifier: "LIGHTEN", icon: "0", name: "Lighten", description: "" },
    EnumItem { value: 43, identifier: "SCREEN", icon: "0", name: "Screen", description: "" },
    EnumItem { value: 45, identifier: "DODGE", icon: "0", name: "Color Dodge", description: "" },
    EnumItem { value: 9, identifier: "ADD", icon: "0", name: "Add", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 49, identifier: "OVERLAY", icon: "0", name: "Overlay", description: "" },
    EnumItem { value: 51, identifier: "SOFT_LIGHT", icon: "0", name: "Soft Light", description: "" },
    EnumItem { value: 50, identifier: "HARD_LIGHT", icon: "0", name: "Hard Light", description: "" },
    EnumItem { value: 54, identifier: "VIVID_LIGHT", icon: "0", name: "Vivid Light", description: "" },
    EnumItem { value: 53, identifier: "LINEAR_LIGHT", icon: "0", name: "Linear Light", description: "" },
    EnumItem { value: 52, identifier: "PIN_LIGHT", icon: "0", name: "Pin Light", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 59, identifier: "DIFFERENCE", icon: "0", name: "Difference", description: "" },
    EnumItem { value: 60, identifier: "EXCLUSION", icon: "0", name: "Exclusion", description: "" },
    EnumItem { value: 10, identifier: "SUBTRACT", icon: "0", name: "Subtract", description: "" },
    EnumItem { value: 0, identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 55, identifier: "HUE", icon: "0", name: "Hue", description: "" },
    EnumItem { value: 56, identifier: "SATURATION", icon: "0", name: "Saturation", description: "" },
    EnumItem { value: 58, identifier: "COLOR", icon: "0", name: "Color", description: "" },
    EnumItem { value: 57, identifier: "VALUE", icon: "0", name: "Value", description: "" },
];

/// Enum items from `mask_input_type_items`.
pub const MASK_INPUT_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "STRIP", icon: "0", name: "Strip", description: "Use sequencer strip as mask input" },
    EnumItem { value: 1, identifier: "ID", icon: "0", name: "Mask", description: "Use mask ID as mask input" },
];

/// Enum items from `mask_time_items`.
pub const MASK_TIME_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "RELATIVE", icon: "0", name: "Relative", description: "Mask animation is offset to start of strip" },
    EnumItem { value: 1, identifier: "ABSOLUTE", icon: "0", name: "Absolute", description: "Mask animation is in sync with scene frame" },
];

/// Enum items from `type_items`.
pub const TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, identifier: "RD_PHOTORECEPTOR", icon: "0", name: "R/D Photoreceptor", description: "" },
    EnumItem { value: 0, identifier: "RH_SIMPLE", icon: "0", name: "Rh Simple", description: "" },
];

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "StripElement", base: "", label: "Strip Element", description: "Sequence strip data for a single frame", sdna: "\"StripElem\"", options: "" },
    StructDef { name: "RetimingKey", base: "", label: "Retiming Key", description: "Key mapped to particular frame that can be moved to change playback speed", sdna: "\"SeqRetimingKey\"", options: "path_func(\"rna_Strip_retiming_key_path\")" },
    StructDef { name: "StripCrop", base: "", label: "Strip Crop", description: "Cropping parameters for a sequence strip", sdna: "\"StripCrop\"", options: "path_func(\"rna_StripCrop_path\")" },
    StructDef { name: "StripTransform", base: "", label: "Strip Transform", description: "Transform parameters for a sequence strip", sdna: "\"StripTransform\"", options: "path_func(\"rna_StripTransform_path\")" },
    StructDef { name: "StripProxy", base: "", label: "Strip Proxy", description: "Proxy parameters for a sequence strip", sdna: "\"StripProxy\"", options: "" },
    StructDef { name: "StripColorBalanceData", base: "", label: "Strip Color Balance Data", description: "Color balance parameters for a sequence strip and its modifiers", sdna: "\"StripColorBalance\"", options: "path_func(\"rna_StripColorBalance_path\")" },
    StructDef { name: "StripColorBalance", base: "StripColorBalanceData", label: "Strip Color Balance", description: "Color balance parameters for a sequence strip", sdna: "\"StripColorBalance\"", options: "" },
    StructDef { name: "StripModifiers", base: "", label: "Strip Modifiers", description: "Collection of strip modifiers", sdna: "\"Strip\"", options: "" },
    StructDef { name: "Strip", base: "", label: "Strip", description: "A single container for content in the Video Sequence Editor", sdna: "", options: "refine_func(\"rna_Strip_refine\"); path_func(\"rna_Strip_path\"); icon(ICON_SEQ_STRIP); idprops_func(\"rna_Strip_idprops\"); system_idprops_func(\"rna_Strip_system_idprops\")" },
    StructDef { name: "SequenceTimelineChannel", base: "", label: "Channel", description: "", sdna: "\"SeqTimelineChannel\"", options: "path_func(\"rna_SeqTimelineChannel_path\")" },
    StructDef { name: "StripsTopLevel", base: "", label: "Strips", description: "Collection of Strips", sdna: "\"Editing\"", options: "" },
    StructDef { name: "SequenceEditor", base: "", label: "Sequence Editor", description: "Sequence editing data for a Scene data-block", sdna: "\"Editing\"", options: "path_func(\"rna_SequenceEditor_path\"); icon(ICON_SEQUENCE)" },
    StructDef { name: "ImageStrip", base: "Strip", label: "Image Strip", description: "Sequence strip to load one or more images", sdna: "\"Strip\"", options: "" },
    StructDef { name: "StripsMeta", base: "", label: "Strips", description: "Collection of Strips", sdna: "\"Strip\"", options: "" },
    StructDef { name: "MetaStrip", base: "Strip", label: "Meta Strip", description: "Sequence strip to group other strips as a single sequence strip", sdna: "\"Strip\"", options: "" },
    StructDef { name: "SceneStrip", base: "Strip", label: "Scene Strip", description: "Sequence strip using the rendered image of a scene", sdna: "\"Strip\"", options: "" },
    StructDef { name: "MovieStrip", base: "Strip", label: "Movie Strip", description: "Sequence strip to load a video", sdna: "\"Strip\"", options: "" },
    StructDef { name: "MovieClipStrip", base: "Strip", label: "MovieClip Strip", description: "Sequence strip to load a video from the clip editor", sdna: "\"Strip\"", options: "" },
    StructDef { name: "MaskStrip", base: "Strip", label: "Mask Strip", description: "Sequence strip to load a video from a mask", sdna: "\"Strip\"", options: "" },
    StructDef { name: "SoundStrip", base: "Strip", label: "Sound Strip", description: "Sequence strip defining a sound to be played over a period of time", sdna: "\"Strip\"", options: "" },
    StructDef { name: "EffectStrip", base: "Strip", label: "Effect Strip", description: "Sequence strip applying an effect on the images created by other strips", sdna: "\"GlowVars\", \"effectdata\"", options: "sdna_from(\"WipeVars\", \"effectdata\"); sdna_from(\"GlowVars\", \"effectdata\")" },
    StructDef { name: "SequencerCompositorEffectProperties", base: "", label: "Sequencer Compositor Effect Properties", description: "", sdna: "", options: "refine_func(\"rna_SequencerCompositorEffectProperties_refine\"); system_idprops_func(\"rna_SequencerCompositorEffect_idprops\"); path_func(\"rna_SequencerCompositorEffectProperties_path\")" },
    StructDef { name: "SequencerCompositorEffectPropertiesEmpty", base: "", label: "Sequencer Compositor Effect Empty Properties", description: "", sdna: "\"Strip\"", options: "system_idprops_func(\"rna_SequencerCompositorEffect_idprops\"); path_func(\"rna_SequencerCompositorEffectProperties_path\"); sdna_from(\"CompositorEffectVars\", \"effectdata\"); sdna_from(\"SolidColorVars\", \"effectdata\"); sdna_from(\"SpeedControlVars\", \"effectdata\"); sdna_from(\"GaussianBlurVars\", \"effectdata\"); sdna_from(\"TextVars\", \"effectdata\"); sdna_from(\"ColorMixVars\", \"effectdata\")" },
    StructDef { name: "StripModifier", base: "", label: "Strip Modifier", description: "Modifier for sequence strip", sdna: "\"StripModifierData\"", options: "refine_func(\"rna_StripModifier_refine\"); path_func(\"rna_StripModifier_path\")" },
    StructDef { name: "ColorBalanceModifier", base: "StripModifier", label: "ColorBalanceModifier", description: "Color balance modifier for sequence strip", sdna: "\"ColorBalanceModifierData\"", options: "icon(ICON_MOD_COLOR_BALANCE)" },
    StructDef { name: "WhiteBalanceModifier", base: "StripModifier", label: "WhiteBalanceModifier", description: "White balance modifier for sequence strip", sdna: "\"WhiteBalanceModifierData\"", options: "icon(ICON_MOD_WHITE_BALANCE)" },
    StructDef { name: "CurvesModifier", base: "StripModifier", label: "CurvesModifier", description: "RGB curves modifier for sequence strip", sdna: "\"CurvesModifierData\"", options: "icon(ICON_MOD_CURVES)" },
    StructDef { name: "HueCorrectModifier", base: "StripModifier", label: "HueCorrectModifier", description: "Hue correction modifier for sequence strip", sdna: "\"HueCorrectModifierData\"", options: "icon(ICON_MOD_HUE_CORRECT)" },
    StructDef { name: "MaskStripModifier", base: "StripModifier", label: "Mask Modifier", description: "Mask modifier for sequence strip", sdna: "", options: "icon(ICON_MOD_MASK)" },
    StructDef { name: "BrightContrastModifier", base: "StripModifier", label: "BrightContrastModifier", description: "Bright/contrast modifier data for sequence strip", sdna: "\"BrightContrastModifierData\"", options: "icon(ICON_MOD_BRIGHTNESS_CONTRAST)" },
    StructDef { name: "SequencerTonemapModifierData", base: "StripModifier", label: "SequencerTonemapModifierData", description: "Tone mapping modifier", sdna: "\"SequencerTonemapModifierData\"", options: "icon(ICON_MOD_TONEMAP)" },
    StructDef { name: "SequencerCompositorModifierProperties", base: "", label: "Sequencer Compositor Modifier Properties", description: "", sdna: "", options: "refine_func(\"rna_SequencerCompositorModifierProperties_refine\"); system_idprops_func(\"rna_SequencerCompositorModifier_idprops\"); path_func(\"rna_SequencerCompositorModifierProperties_path\")" },
    StructDef { name: "SequencerCompositorModifierPropertiesEmpty", base: "", label: "SequencerCompositorModifierData", description: "Compositor Modifier", sdna: "\"SequencerCompositorModifierData\"", options: "system_idprops_func(\"rna_SequencerCompositorModifier_idprops\"); path_func(\"rna_SequencerCompositorModifierProperties_path\"); icon(ICON_NODE_COMPOSITING)" },
    StructDef { name: "EQCurveMappingData", base: "", label: "EQCurveMappingData", description: "EQCurveMappingData", sdna: "\"EQCurveMappingData\"", options: "" },
    StructDef { name: "SoundEqualizerModifier", base: "StripModifier", label: "SoundEqualizerModifier", description: "Equalize audio", sdna: "\"SoundEqualizerModifierData\"", options: "" },
    StructDef { name: "PitchModifier", base: "StripModifier", label: "PitchModifier", description: "Shift Audio Pitch", sdna: "\"PitchModifierData\"", options: "" },
    StructDef { name: "EchoModifier", base: "StripModifier", label: "EchoModifier", description: "Tooltip", sdna: "\"EchoModifierData\"", options: "" },
    StructDef { name: "CompressorModifier", base: "StripModifier", label: "CompressorModifier", description: "Compress the dynamic range of audio", sdna: "\"CompressorModifierData\"", options: "" },
    StructDef { name: "AddStrip", base: "EffectStrip", label: "Add Strip", description: "Add Strip", sdna: "\"Strip\"", options: "" },
    StructDef { name: "AdjustmentStrip", base: "EffectStrip", label: "Adjustment Layer Strip", description: "Sequence strip to perform filter adjustments to layers below", sdna: "\"Strip\"", options: "" },
    StructDef { name: "AlphaOverStrip", base: "EffectStrip", label: "Alpha Over Strip", description: "Alpha Over Strip", sdna: "\"Strip\"", options: "" },
    StructDef { name: "AlphaUnderStrip", base: "EffectStrip", label: "Alpha Under Strip", description: "Alpha Under Strip", sdna: "\"Strip\"", options: "" },
    StructDef { name: "ColorStrip", base: "EffectStrip", label: "Color Strip", description: "Sequence strip creating an image filled with a single color", sdna: "\"Strip\"", options: "" },
    StructDef { name: "CrossStrip", base: "EffectStrip", label: "Crossfade Strip", description: "Crossfade Strip", sdna: "\"Strip\"", options: "" },
    StructDef { name: "GammaCrossStrip", base: "EffectStrip", label: "Gamma Crossfade Strip", description: "Gamma Crossfade Strip", sdna: "\"Strip\"", options: "" },
    StructDef { name: "CompositorStrip", base: "EffectStrip", label: "Compositor Strip", description: "Compositor Strip", sdna: "\"Strip\"", options: "" },
    StructDef { name: "GlowStrip", base: "EffectStrip", label: "Glow Strip", description: "Sequence strip creating a glow effect", sdna: "\"Strip\"", options: "" },
    StructDef { name: "MulticamStrip", base: "EffectStrip", label: "Multicam Select Strip", description: "Sequence strip to perform multicam editing", sdna: "\"Strip\"", options: "" },
    StructDef { name: "MultiplyStrip", base: "EffectStrip", label: "Multiply Strip", description: "Multiply Strip", sdna: "\"Strip\"", options: "" },
    StructDef { name: "SpeedControlStrip", base: "EffectStrip", label: "SpeedControl Strip", description: "Sequence strip to control the speed of other strips", sdna: "\"Strip\"", options: "" },
    StructDef { name: "SubtractStrip", base: "EffectStrip", label: "Subtract Strip", description: "Subtract Strip", sdna: "\"Strip\"", options: "" },
    StructDef { name: "WipeStrip", base: "EffectStrip", label: "Wipe Strip", description: "Sequence strip creating a wipe transition", sdna: "\"Strip\"", options: "" },
    StructDef { name: "GaussianBlurStrip", base: "EffectStrip", label: "Gaussian Blur Strip", description: "Sequence strip creating a gaussian blur", sdna: "\"Strip\"", options: "" },
    StructDef { name: "TextStrip", base: "EffectStrip", label: "Text Strip", description: "Sequence strip creating text", sdna: "\"Strip\"", options: "" },
    StructDef { name: "ColorMixStrip", base: "EffectStrip", label: "Color Mix Strip", description: "Color Mix Strip", sdna: "\"Strip\"", options: "" },
];

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { owner: "StripElement", identifier: "filename", kind: PropKind::String, subtype: "PROP_FILENAME", array_len: "", label: "Filename", description: "Name of the source file", sdna: "\"filename\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripElement_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripElement", identifier: "orig_width", kind: PropKind::Int, subtype: "", array_len: "", label: "Orig Width", description: "Original image width", sdna: "\"orig_width\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "StripElement", identifier: "orig_height", kind: PropKind::Int, subtype: "", array_len: "", label: "Orig Height", description: "Original image height", sdna: "\"orig_height\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "StripElement", identifier: "orig_fps", kind: PropKind::Float, subtype: "", array_len: "", label: "Orig FPS", description: "Original frames per second", sdna: "\"orig_fps\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "RetimingKey", identifier: "timeline_frame", kind: PropKind::Int, subtype: "", array_len: "", label: "Timeline Frame", description: "Position of retiming key in timeline", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_retiming_key_frame_get\", \"rna_Strip_retiming_key_frame_set\"", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripCrop", identifier: "max_y", kind: PropKind::Int, subtype: "PROP_PIXEL", array_len: "", label: "Top", description: "Number of pixels to crop from the top", sdna: "\"top\"", range: None, soft_range: Some((0.0, 4096.0)), step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripCrop_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripCrop", identifier: "min_y", kind: PropKind::Int, subtype: "PROP_PIXEL", array_len: "", label: "Bottom", description: "Number of pixels to crop from the bottom", sdna: "\"bottom\"", range: None, soft_range: Some((0.0, 4096.0)), step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripCrop_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripCrop", identifier: "min_x", kind: PropKind::Int, subtype: "PROP_PIXEL", array_len: "", label: "Left", description: "Number of pixels to crop from the left side", sdna: "\"left\"", range: None, soft_range: Some((0.0, 4096.0)), step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripCrop_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripCrop", identifier: "max_x", kind: PropKind::Int, subtype: "PROP_PIXEL", array_len: "", label: "Right", description: "Number of pixels to crop from the right side", sdna: "\"right\"", range: None, soft_range: Some((0.0, 4096.0)), step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripCrop_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripTransform", identifier: "scale_x", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Scale X", description: "Scale along X axis", sdna: "\"scale_x\"", range: None, soft_range: Some((0.0, 3.0)), step: "3", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripTransform_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripTransform", identifier: "scale_y", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Scale Y", description: "Scale along Y axis", sdna: "\"scale_y\"", range: None, soft_range: Some((0.0, 3.0)), step: "3", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripTransform_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripTransform", identifier: "offset_x", kind: PropKind::Float, subtype: "PROP_PIXEL", array_len: "", label: "Translate X", description: "Move along X axis", sdna: "\"xofs\"", range: None, soft_range: Some((-3.0, 3.0)), step: "100", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripTransform_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripTransform", identifier: "offset_y", kind: PropKind::Float, subtype: "PROP_PIXEL", array_len: "", label: "Translate Y", description: "Move along Y axis", sdna: "\"yofs\"", range: None, soft_range: Some((-3.0, 3.0)), step: "100", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripTransform_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripTransform", identifier: "rotation", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Rotation", description: "Rotate around image center", sdna: "\"rotation\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripTransform_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripTransform", identifier: "origin", kind: PropKind::FloatArray, subtype: "", array_len: "2", label: "Origin", description: "Origin of image for transformation", sdna: "\"origin\"", range: None, soft_range: Some((0.0, 1.0)), step: "1", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripTransform_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripTransform", identifier: "filter", kind: PropKind::Enum, subtype: "", array_len: "", label: "Filter", description: "Type of filter to use for image transformation", sdna: "\"filter\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripTransform_update\"", funcs: "", items: "transform_filter_items", struct_type: "", options: "" },
    PropertyDef { owner: "StripProxy", identifier: "directory", kind: PropKind::String, subtype: "PROP_DIRPATH", array_len: "", label: "Directory", description: "Location to store the proxy files", sdna: "\"dirpath\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripProxy_update\"", funcs: "", items: "", struct_type: "", options: "path_supports_blend_relative()" },
    PropertyDef { owner: "StripProxy", identifier: "filepath", kind: PropKind::String, subtype: "PROP_FILEPATH", array_len: "", label: "Path", description: "Location of custom proxy file", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripProxy_update\"", funcs: "\"rna_Strip_proxy_filepath_get\", \"rna_Strip_proxy_filepath_length\", \"rna_Strip_proxy_filepath_set\"", items: "", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_EDITOR_FILEBROWSER); path_supports_blend_relative()" },
    PropertyDef { owner: "StripProxy", identifier: "use_overwrite", kind: PropKind::Bool, subtype: "", array_len: "", label: "Overwrite", description: "Overwrite existing proxy files when building", sdna: "\"build_flags\", SEQ_PROXY_SKIP_EXISTING", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"build_flags\", SEQ_PROXY_SKIP_EXISTING)" },
    PropertyDef { owner: "StripProxy", identifier: "build_25", kind: PropKind::Bool, subtype: "", array_len: "", label: "25%", description: "Build 25% proxy resolution", sdna: "\"build_size_flags\", SEQ_PROXY_IMAGE_SIZE_25", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripProxy", identifier: "build_50", kind: PropKind::Bool, subtype: "", array_len: "", label: "50%", description: "Build 50% proxy resolution", sdna: "\"build_size_flags\", SEQ_PROXY_IMAGE_SIZE_50", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripProxy", identifier: "build_75", kind: PropKind::Bool, subtype: "", array_len: "", label: "75%", description: "Build 75% proxy resolution", sdna: "\"build_size_flags\", SEQ_PROXY_IMAGE_SIZE_75", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripProxy", identifier: "build_100", kind: PropKind::Bool, subtype: "", array_len: "", label: "100%", description: "Build 100% proxy resolution", sdna: "\"build_size_flags\", SEQ_PROXY_IMAGE_SIZE_100", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripProxy", identifier: "quality", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Quality", description: "Quality of proxies to build", sdna: "\"quality\"", range: None, soft_range: Some((1.0, 100.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripProxy", identifier: "use_proxy_custom_directory", kind: PropKind::Bool, subtype: "", array_len: "", label: "Proxy Custom Directory", description: "Use a custom directory to store data", sdna: "\"storage\", SEQ_STORAGE_PROXY_CUSTOM_DIR", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripProxy", identifier: "use_proxy_custom_file", kind: PropKind::Bool, subtype: "", array_len: "", label: "Proxy Custom File", description: "Use a custom file to read proxy data from", sdna: "\"storage\", SEQ_STORAGE_PROXY_CUSTOM_FILE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "correction_method", kind: PropKind::Enum, subtype: "", array_len: "", label: "Correction Method", description: "", sdna: "\"method\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "method_items", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "lift", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "3", label: "Lift", description: "Color balance lift (shadows)", sdna: "", range: None, soft_range: Some((0.0, 2.0)), step: "0.1", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "gamma", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "3", label: "Gamma", description: "Color balance gamma (midtones)", sdna: "", range: None, soft_range: Some((0.0, 2.0)), step: "0.1", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "gain", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "3", label: "Gain", description: "Color balance gain (highlights)", sdna: "", range: None, soft_range: Some((0.0, 2.0)), step: "0.1", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "slope", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "3", label: "Slope", description: "Correction for highlights", sdna: "", range: None, soft_range: Some((0.0, 2.0)), step: "0.1", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "offset", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "3", label: "Offset", description: "Correction for entire tonal range", sdna: "", range: None, soft_range: Some((0.0, 2.0)), step: "0.1", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "power", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "3", label: "Power", description: "Correction for midtones", sdna: "", range: None, soft_range: Some((0.0, 2.0)), step: "0.1", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_MOVIECLIP)" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "invert_lift", kind: PropKind::Bool, subtype: "", array_len: "", label: "Inverse Lift", description: "Invert the lift color", sdna: "\"flag\", SEQ_COLOR_BALANCE_INVERSE_LIFT", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "invert_gamma", kind: PropKind::Bool, subtype: "", array_len: "", label: "Inverse Gamma", description: "Invert the gamma color", sdna: "\"flag\", SEQ_COLOR_BALANCE_INVERSE_GAMMA", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "invert_gain", kind: PropKind::Bool, subtype: "", array_len: "", label: "Inverse Gain", description: "Invert the gain color", sdna: "\"flag\", SEQ_COLOR_BALANCE_INVERSE_GAIN", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "invert_slope", kind: PropKind::Bool, subtype: "", array_len: "", label: "Inverse Slope", description: "Invert the slope color", sdna: "\"flag\", SEQ_COLOR_BALANCE_INVERSE_SLOPE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "invert_offset", kind: PropKind::Bool, subtype: "", array_len: "", label: "Inverse Offset", description: "Invert the offset color", sdna: "\"flag\", SEQ_COLOR_BALANCE_INVERSE_OFFSET", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripColorBalanceData", identifier: "invert_power", kind: PropKind::Bool, subtype: "", array_len: "", label: "Inverse Power", description: "Invert the power color", sdna: "\"flag\", SEQ_COLOR_BALANCE_INVERSE_POWER", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripColorBalance_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripModifiers", identifier: "active", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Active Modifier", description: "The active strip modifier in the list", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "\"rna_Strip_active_modifier_get\", \"rna_Strip_active_modifier_set\"", items: "", struct_type: "StripModifier", options: "editable(); no_deg_update(); overridable_library()" },
    PropertyDef { owner: "Strip", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "Name", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "\"rna_Strip_name_get\", \"rna_Strip_name_length\", \"rna_Strip_name_set\"", items: "", struct_type: "", options: "editable_func(\"rna_ID_owner_editable_if_in_bmain\"); maxlength(sizeof(Strip::name) - 2); name_property()" },
    PropertyDef { owner: "Strip", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Type", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "strip_type_items", struct_type: "", options: "editable(false); translation_context(BLT_I18NCONTEXT_ID_SEQUENCE)" },
    PropertyDef { owner: "Strip", identifier: "select", kind: PropKind::Bool, subtype: "", array_len: "", label: "Select", description: "Whether the strip is selected", sdna: "\"flag\", SELECT", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER | NA_SELECTED", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Strip", identifier: "select_left_handle", kind: PropKind::Bool, subtype: "", array_len: "", label: "Left Handle Selected", description: "Whether the left handle is selected", sdna: "\"flag\", SEQ_LEFTSEL", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER | NA_SELECTED", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Strip", identifier: "select_right_handle", kind: PropKind::Bool, subtype: "", array_len: "", label: "Right Handle Selected", description: "Whether the right handle is selected", sdna: "\"flag\", SEQ_RIGHTSEL", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER | NA_SELECTED", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Strip", identifier: "mute", kind: PropKind::Bool, subtype: "", array_len: "", label: "Mute", description: "Disable strip so that it does not contribute any output", sdna: "\"flag\", SEQ_MUTE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_mute_update\"", funcs: "", items: "", struct_type: "", options: "icon(ICON_CHECKBOX_HLT, -1); context_update()" },
    PropertyDef { owner: "Strip", identifier: "lock", kind: PropKind::Bool, subtype: "", array_len: "", label: "Lock", description: "Lock strip so that it cannot be transformed", sdna: "\"flag\", SEQ_LOCK", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "\"rna_Strip_lock_get\"", items: "", struct_type: "", options: "animatable(false); icon(ICON_UNLOCKED, true)" },
    PropertyDef { owner: "Strip", identifier: "frame_final_duration", kind: PropKind::Int, subtype: "PROP_TIME", array_len: "", label: "Length", description: "The length of the contents of this strip after the handles are applied", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "\"rna_Strip_duration_get\", \"rna_Strip_duration_set\", \"rna_Strip_duration_range\"", items: "", struct_type: "", options: "animatable(false); default_func(\"rna_Strip_duration_default\"); editable_func(\"rna_Strip_time_editable\"); deprecated(\"Replaced by '.duration'.\", 501, 600)" },
    PropertyDef { owner: "Strip", identifier: "duration", kind: PropKind::Int, subtype: "PROP_TIME", array_len: "", label: "Strip Duration", description: "Length of the strip in frames from left handle to right handle", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "\"rna_Strip_duration_get\", \"rna_Strip_duration_set\", \"rna_Strip_duration_range\"", items: "", struct_type: "", options: "animatable(false); default_func(\"rna_Strip_duration_default\"); editable_func(\"rna_Strip_time_editable\")" },
    PropertyDef { owner: "Strip", identifier: "frame_duration", kind: PropKind::Int, subtype: "PROP_TIME", array_len: "", label: "Length", description: "The length of the contents of this strip before the handles are applied", sdna: "", range: Some((1.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_content_duration_get\"", items: "", struct_type: "", options: "editable(false); animatable(false); deprecated(\"Replaced by '.content_duration'.\", 501, 600)" },
    PropertyDef { owner: "Strip", identifier: "content_duration", kind: PropKind::Int, subtype: "PROP_TIME", array_len: "", label: "Content Duration", description: "Number of timeline frames spanned by the underlying strip source, after adjusting for frame rate differences and retiming, excluding handles", sdna: "", range: Some((1.0, 1048574.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_content_duration_get\"", items: "", struct_type: "", options: "editable(false); animatable(false)" },
    PropertyDef { owner: "Strip", identifier: "frame_start", kind: PropKind::Float, subtype: "PROP_TIME", array_len: "", label: "Start Frame", description: "X position where the strip begins", sdna: "\"start\"", range: None, soft_range: Some((-1048574.0, 1048574.0)), step: "100.0f", precision: "0", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "nullptr, \"rna_Strip_content_start_set\"", items: "", struct_type: "", options: "animatable(false); editable_func(\"rna_Strip_time_editable\"); deprecated(\"Replaced by '.content_start'.\", 501, 600)" },
    PropertyDef { owner: "Strip", identifier: "content_start", kind: PropKind::Float, subtype: "PROP_TIME", array_len: "", label: "Content Start", description: "Timeline frame where underlying strip source begins", sdna: "\"start\"", range: None, soft_range: Some((-1048574.0, 1048574.0)), step: "100.0f", precision: "0", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "nullptr, \"rna_Strip_content_start_set\"", items: "", struct_type: "", options: "animatable(false); editable_func(\"rna_Strip_time_editable\")" },
    PropertyDef { owner: "Strip", identifier: "content_end", kind: PropKind::Int, subtype: "PROP_TIME", array_len: "", label: "Content End", description: "Timeline frame where underlying strip source ends", sdna: "", range: None, soft_range: Some((-1048574.0, 1048574.0)), step: "100.0f", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "\"rna_Strip_content_end_get\"", items: "", struct_type: "", options: "editable(false); animatable(false)" },
    PropertyDef { owner: "Strip", identifier: "frame_final_start", kind: PropKind::Int, subtype: "PROP_TIME", array_len: "", label: "Start Frame", description: "Start frame displayed in the sequence editor after offsets are applied, setting this is equivalent to moving the handle, not the actual start frame", sdna: "\"startdisp\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "\"rna_Strip_left_handle_get\", \"rna_Strip_left_handle_set\"", items: "", struct_type: "", options: "default_func(\"rna_Strip_left_handle_default\"); editable_func(\"rna_Strip_time_editable\"); animatable(false); deprecated(\"Replaced by '.left_handle'.\", 501, 600)" },
    PropertyDef { owner: "Strip", identifier: "left_handle", kind: PropKind::Int, subtype: "PROP_TIME", array_len: "", label: "Left Handle", description: "Timeline frame of the left handle and the start frame of the strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "\"rna_Strip_left_handle_get\", \"rna_Strip_left_handle_set\", \"rna_Strip_left_handle_range\"", items: "", struct_type: "", options: "default_func(\"rna_Strip_left_handle_default\"); editable_func(\"rna_Strip_time_editable\"); animatable(false)" },
    PropertyDef { owner: "Strip", identifier: "frame_final_end", kind: PropKind::Int, subtype: "PROP_TIME", array_len: "", label: "End Frame", description: "End frame displayed in the sequence editor after offsets are applied", sdna: "\"enddisp\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "\"rna_Strip_right_handle_get\", \"rna_Strip_right_handle_set\", \"rna_Strip_right_handle_range\"", items: "", struct_type: "", options: "default_func(\"rna_Strip_right_handle_default\"); editable_func(\"rna_Strip_time_editable\"); animatable(false); deprecated(\"Replaced by '.right_handle'.\", 501, 600)" },
    PropertyDef { owner: "Strip", identifier: "right_handle", kind: PropKind::Int, subtype: "PROP_TIME", array_len: "", label: "End Frame", description: "Timeline frame of the right handle, which is the first frame where the strip no longer contributes to the output", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "\"rna_Strip_right_handle_get\", \"rna_Strip_right_handle_set\", \"rna_Strip_right_handle_range\"", items: "", struct_type: "", options: "default_func(\"rna_Strip_right_handle_default\"); editable_func(\"rna_Strip_time_editable\"); animatable(false)" },
    PropertyDef { owner: "Strip", identifier: "frame_offset_start", kind: PropKind::Float, subtype: "PROP_TIME", array_len: "", label: "Start Offset", description: "Offset from the start of the strip in frames", sdna: "\"startofs\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_frame_change_update\"", funcs: "nullptr, \"rna_Strip_left_handle_offset_set\", \"rna_Strip_left_handle_offset_range\"", items: "", struct_type: "", options: "deprecated(\"Replaced by '.left_handle_offset'.\", 501, 600)" },
    PropertyDef { owner: "Strip", identifier: "left_handle_offset", kind: PropKind::Float, subtype: "PROP_TIME", array_len: "", label: "Left Handle Offset", description: "Rightward frame offset of the left handle from the start of the strip content", sdna: "\"startofs\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_frame_change_update\"", funcs: "nullptr, \"rna_Strip_left_handle_offset_set\", \"rna_Strip_left_handle_offset_range\"", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Strip", identifier: "frame_offset_end", kind: PropKind::Float, subtype: "PROP_TIME", array_len: "", label: "End Offset", description: "Offset from the end of the strip in frames", sdna: "\"endofs\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_frame_change_update\"", funcs: "nullptr, \"rna_Strip_right_handle_offset_set\", \"rna_Strip_right_handle_offset_range\"", items: "", struct_type: "", options: "deprecated(\"Replaced by '.right_handle_offset'.\", 501, 600)" },
    PropertyDef { owner: "Strip", identifier: "right_handle_offset", kind: PropKind::Float, subtype: "PROP_TIME", array_len: "", label: "Right Handle Offset", description: "Leftward frame offset of the right handle from the end of the strip content", sdna: "\"endofs\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_frame_change_update\"", funcs: "nullptr, \"rna_Strip_right_handle_offset_set\", \"rna_Strip_right_handle_offset_range\"", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Strip", identifier: "channel", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Channel", description: "Vertical position of the strip", sdna: "\"channel\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "nullptr, \"rna_Strip_channel_set\"", items: "", struct_type: "", options: "animatable(false); range(1, seq::MAX_CHANNELS)" },
    PropertyDef { owner: "Strip", identifier: "blend_type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Blending Mode", description: "Method for controlling how the strip combines with other strips", sdna: "\"blend_mode\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "", items: "blend_mode_items", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_COLOR)" },
    PropertyDef { owner: "Strip", identifier: "blend_alpha", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Blend Opacity", description: "Percentage of how much the strip's colors affect other strips", sdna: "", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "1.0f", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "\"rna_Strip_opacity_get\", \"rna_Strip_opacity_set\"", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Strip", identifier: "effect_fader", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Effect Fader Position", description: "Custom fade value", sdna: "\"effect_fader\"", range: Some((0.0, 1.0)), soft_range: None, step: "0.1", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Strip", identifier: "use_default_fade", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Default Fade", description: "Fade effect using the built-in default (usually makes the transition as long as the effect strip)", sdna: "\"flag\", SEQ_USE_EFFECT_DEFAULT_FADE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "Strip", identifier: "color_tag", kind: PropKind::Enum, subtype: "", array_len: "", label: "Strip Color", description: "Color tag for a strip", sdna: "\"color_tag\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "\"rna_Strip_color_tag_get\", \"rna_Strip_color_tag_set\"", items: "rna_enum_strip_color_items", struct_type: "", options: "" },
    PropertyDef { owner: "Strip", identifier: "modifiers", kind: PropKind::Collection, subtype: "", array_len: "", label: "Modifiers", description: "Modifiers affecting this strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "StripModifier", options: "" },
    PropertyDef { owner: "Strip", identifier: "show_retiming_keys", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show Retiming Keys", description: "Show retiming keys, so they can be moved", sdna: "\"flag\", SEQ_SHOW_RETIMING", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "editable_func(\"rna_Strip_retimable\")" },
    PropertyDef { owner: "Strip", identifier: "connections", kind: PropKind::Collection, subtype: "", array_len: "", label: "Connected Strips", description: "Other strips currently connected to this strip", sdna: "\"connections\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, nullptr, nullptr, \"rna_Strip_connections_get\"", items: "", struct_type: "Strip", options: "" },
    PropertyDef { owner: "SequenceTimelineChannel", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "Name", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "nullptr, nullptr, \"rna_SequenceTimelineChannel_name_set\"", items: "", struct_type: "", options: "maxlength(sizeof(SeqTimelineChannel::name)); name_property()" },
    PropertyDef { owner: "SequenceTimelineChannel", identifier: "number", kind: PropKind::Int, subtype: "", array_len: "", label: "Number", description: "Channel number", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_SequenceTimelineChannel_number_get\"", items: "", struct_type: "", options: "editable(false); animatable(false)" },
    PropertyDef { owner: "SequenceTimelineChannel", identifier: "lock", kind: PropKind::Bool, subtype: "", array_len: "", label: "Lock channel", description: "", sdna: "\"flag\", SEQ_CHANNEL_LOCK", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequenceTimelineChannel", identifier: "mute", kind: PropKind::Bool, subtype: "", array_len: "", label: "Mute channel", description: "", sdna: "\"flag\", SEQ_CHANNEL_MUTE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_SequenceTimelineChannel_mute_update\"", funcs: "", items: "", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "SequenceEditor", identifier: "strips", kind: PropKind::Collection, subtype: "", array_len: "", label: "Strips", description: "Top-level strips only", sdna: "\"seqbase\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "srna(\"StripsTopLevel\")" },
    PropertyDef { owner: "SequenceEditor", identifier: "strips_all", kind: PropKind::Collection, subtype: "", array_len: "", label: "All Strips", description: "All strips, recursively including those inside metastrips", sdna: "\"seqbase\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_SequenceEditor_strips_all_begin\", \"rna_SequenceEditor_strips_all_next\", \"rna_SequenceEditor_strips_all_end\", \"rna_SequenceEditor_strips_all_get\", nullptr, nullptr, \"rna_SequenceEditor_strips_all_lookup_string\"", items: "", struct_type: "Strip", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "meta_stack", kind: PropKind::Collection, subtype: "", array_len: "", label: "Meta Stack", description: "Meta strip stack, last is currently edited meta strip", sdna: "\"metastack\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, nullptr, nullptr, \"rna_SequenceEditor_meta_stack_get\"", items: "", struct_type: "Strip", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "channels", kind: PropKind::Collection, subtype: "", array_len: "", label: "Channels", description: "", sdna: "\"channels\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "SequenceTimelineChannel", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "active_strip", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Active Strip", description: "Sequencer's active strip", sdna: "\"act_strip\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable()" },
    PropertyDef { owner: "SequenceEditor", identifier: "selected_retiming_keys", kind: PropKind::Bool, subtype: "", array_len: "", label: "Retiming Key Selection Status", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_SequenceEditor_selected_retiming_key_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "SequenceEditor", identifier: "show_overlay_frame", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show Overlay", description: "Partial overlay on top of the sequencer with a frame offset", sdna: "\"overlay_frame_flag\", SEQ_EDIT_OVERLAY_FRAME_SHOW", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_SEQUENCER", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "use_overlay_frame_lock", kind: PropKind::Bool, subtype: "", array_len: "", label: "Overlay Lock", description: "", sdna: "\"overlay_frame_flag\", SEQ_EDIT_OVERLAY_FRAME_ABS", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_SEQUENCER", funcs: "nullptr, \"rna_SequenceEditor_overlay_lock_set\"", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "show_missing_media", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show Missing Media", description: "Render missing images/movies with a solid magenta color", sdna: "\"show_missing_media_flag\", SEQ_EDIT_SHOW_MISSING_MEDIA", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_SEQUENCER, \"rna_SequenceEditor_update_cache\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "overlay_frame", kind: PropKind::Int, subtype: "", array_len: "", label: "Overlay Offset", description: "Number of frames to offset", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_SEQUENCER", funcs: "\"rna_SequenceEditor_overlay_frame_get\", \"rna_SequenceEditor_overlay_frame_set\"", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "proxy_storage", kind: PropKind::Enum, subtype: "", array_len: "", label: "Proxy Storage", description: "How to store proxies for this project", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_SEQUENCER, \"rna_SequenceEditor_update_cache\"", funcs: "", items: "editing_storage_items", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_SEQUENCE)" },
    PropertyDef { owner: "SequenceEditor", identifier: "proxy_dir", kind: PropKind::String, subtype: "PROP_DIRPATH", array_len: "", label: "Proxy Directory", description: "", sdna: "\"proxy_dir\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_SEQUENCER, \"rna_SequenceEditor_update_cache\"", funcs: "", items: "", struct_type: "", options: "path_supports_blend_relative()" },
    PropertyDef { owner: "SequenceEditor", identifier: "use_cache_raw", kind: PropKind::Bool, subtype: "", array_len: "", label: "Cache Raw", description: "Cache raw images read from disk, for faster tweaking of strip parameters at the cost of memory usage", sdna: "\"cache_flag\", SEQ_CACHE_STORE_RAW", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_SEQUENCER, \"rna_SequenceEditor_cache_settings_changed\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "use_cache_final", kind: PropKind::Bool, subtype: "", array_len: "", label: "Cache Final", description: "Cache final image for each frame", sdna: "\"cache_flag\", SEQ_CACHE_STORE_FINAL_OUT", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SPACE | ND_SPACE_SEQUENCER, \"rna_SequenceEditor_cache_settings_changed\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "use_prefetch", kind: PropKind::Bool, subtype: "", array_len: "", label: "Prefetch Frames", description: "Render frames ahead of current frame in the background for faster playback", sdna: "\"cache_flag\", SEQ_CACHE_PREFETCH_ENABLE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequenceEditor", identifier: "cache_raw_size", kind: PropKind::Int, subtype: "", array_len: "", label: "Raw Cache Size", description: "Size of raw source images cache in megabytes", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_SequenceEditor_get_cache_raw_size\"", items: "", struct_type: "", options: "editable(false); animatable(false)" },
    PropertyDef { owner: "SequenceEditor", identifier: "cache_final_size", kind: PropKind::Int, subtype: "", array_len: "", label: "Final Cache Size", description: "Size of final rendered images cache in megabytes", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_SequenceEditor_get_cache_final_size\"", items: "", struct_type: "", options: "editable(false); animatable(false)" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "use_deinterlace", kind: PropKind::Bool, subtype: "", array_len: "", label: "Deinterlace", description: "Remove fields from video movies", sdna: "\"flag\", SEQ_DEINTERLACE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_reopen_files_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "alpha_mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Alpha Mode", description: "Representation of alpha information in the RGBA pixels", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "alpha_mode_items", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "use_flip_x", kind: PropKind::Bool, subtype: "", array_len: "", label: "Flip X", description: "Flip on the X axis", sdna: "\"flag\", SEQ_FLIPX", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "use_flip_y", kind: PropKind::Bool, subtype: "", array_len: "", label: "Flip Y", description: "Flip on the Y axis", sdna: "\"flag\", SEQ_FLIPY", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "use_float", kind: PropKind::Bool, subtype: "", array_len: "", label: "Convert Float", description: "Convert input to float data", sdna: "\"flag\", SEQ_MAKE_FLOAT", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "use_reverse_frames", kind: PropKind::Bool, subtype: "", array_len: "", label: "Reverse Frames", description: "Reverse frame order", sdna: "\"flag\", SEQ_REVERSE_FRAMES", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "color_multiply", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Multiply Colors", description: "", sdna: "\"mul\"", range: Some((0.0, 20.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "multiply_alpha", kind: PropKind::Bool, subtype: "", array_len: "", label: "Multiply Alpha", description: "Multiply alpha along with color channels", sdna: "\"flag\", SEQ_MULTIPLY_ALPHA", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "color_saturation", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Saturation", description: "Adjust the intensity of the input's color", sdna: "\"sat\"", range: Some((0.0, 20.0)), soft_range: Some((0.0, 2.0)), step: "3", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "strobe", kind: PropKind::Float, subtype: "", array_len: "", label: "Strobe", description: "Only display every nth frame", sdna: "", range: Some((1.0, 30.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "transform", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Transform", description: "", sdna: "\"data->transform\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_filter_video>", identifier: "crop", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Crop", description: "", sdna: "\"data->crop\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_proxy>", identifier: "use_proxy", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Proxy", description: "Use a preview proxy for this strip", sdna: "\"flag\", SEQ_USE_PROXY", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "nullptr, \"rna_Strip_use_proxy_set\"", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_proxy>", identifier: "proxy", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Proxy", description: "", sdna: "\"data->proxy\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "<rna_def_input>", identifier: "animation_offset_start", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Animation Start Offset", description: "Animation start offset (trim start)", sdna: "\"anim_startofs\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "nullptr, \"rna_Strip_content_trim_start_set\", \"rna_Strip_content_trim_start_range\"", items: "", struct_type: "", options: "animatable(false); deprecated(\"Replaced by '.content_trim_start'.\", 501, 600)" },
    PropertyDef { owner: "<rna_def_input>", identifier: "content_trim_start", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Content Trim Start", description: "Number of frames to ignore from the start of the underlying source. The source content is trimmed, and previous frames are turned into holds", sdna: "\"anim_startofs\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "nullptr, \"rna_Strip_content_trim_start_set\", \"rna_Strip_content_trim_start_range\"", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "<rna_def_input>", identifier: "animation_offset_end", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Animation End Offset", description: "Animation end offset (trim end)", sdna: "\"anim_endofs\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "nullptr, \"rna_Strip_content_trim_end_set\", \"rna_Strip_content_trim_end_range\"", items: "", struct_type: "", options: "animatable(false); deprecated(\"Replaced by '.content_trim_end'.\", 501, 600)" },
    PropertyDef { owner: "<rna_def_input>", identifier: "content_trim_end", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Content Trim End", description: "Number of frames to ignore from the end of the underlying source. The source content is trimmed, and future frames are turned into holds", sdna: "\"anim_endofs\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_preprocessed_update\"", funcs: "nullptr, \"rna_Strip_content_trim_end_set\", \"rna_Strip_content_trim_end_range\"", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "<rna_def_effect_inputs>", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "<rna_def_effect_inputs>", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "", options: "editable(); never_null()" },
    PropertyDef { owner: "<rna_def_effect_inputs>", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "", options: "editable(); never_null()" },
    PropertyDef { owner: "<rna_def_color_management>", identifier: "colorspace_settings", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Color Space Settings", description: "Input color space settings", sdna: "\"data->colorspace_settings\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "ColorManagedInputColorspaceSettings", options: "never_null()" },
    PropertyDef { owner: "<rna_def_movie_types>", identifier: "fps", kind: PropKind::Float, subtype: "", array_len: "", label: "FPS", description: "Frames per second", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_fps_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "<rna_def_retiming_keys>", identifier: "retiming_keys", kind: PropKind::Collection, subtype: "", array_len: "", label: "Retiming Keys", description: "", sdna: "\"retiming_keys\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_retiming_keys_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_Strip_retiming_keys_length\"", items: "", struct_type: "RetimingKey", options: "srna(\"RetimingKeys\")" },
    PropertyDef { owner: "ImageStrip", identifier: "directory", kind: PropKind::String, subtype: "PROP_DIRPATH", array_len: "", label: "Directory", description: "", sdna: "\"data->dirpath\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "path_supports_blend_relative()" },
    PropertyDef { owner: "ImageStrip", identifier: "elements", kind: PropKind::Collection, subtype: "", array_len: "", label: "Elements", description: "", sdna: "\"data->stripdata\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_elements_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_Strip_elements_length\"", items: "", struct_type: "StripElement", options: "" },
    PropertyDef { owner: "ImageStrip", identifier: "use_multiview", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Multi-View", description: "Use Multiple Views (when available)", sdna: "\"flag\", SEQ_USE_VIEWS", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_views_format_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ImageStrip", identifier: "views_format", kind: PropKind::Enum, subtype: "", array_len: "", label: "Views Format", description: "Mode to load image views", sdna: "\"views_format\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_IMAGE | ND_DISPLAY, \"rna_Strip_views_format_update\"", funcs: "", items: "rna_enum_views_format_items", struct_type: "", options: "" },
    PropertyDef { owner: "ImageStrip", identifier: "stereo_3d_format", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Stereo 3D Format", description: "Settings for stereo 3D", sdna: "\"stereo3d_format\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Stereo3dFormat", options: "never_null()" },
    PropertyDef { owner: "<rna_def_audio_options>", identifier: "volume", kind: PropKind::Float, subtype: "", array_len: "", label: "Volume", description: "Playback volume of the sound", sdna: "\"volume\"", range: Some((0.0, 100.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_audio_update\"", funcs: "", items: "", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_SOUND)" },
    PropertyDef { owner: "MetaStrip", identifier: "strips", kind: PropKind::Collection, subtype: "", array_len: "", label: "Strips", description: "Strips nested in meta strip", sdna: "\"seqbase\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "srna(\"StripsMeta\")" },
    PropertyDef { owner: "MetaStrip", identifier: "channels", kind: PropKind::Collection, subtype: "", array_len: "", label: "Channels", description: "", sdna: "\"channels\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "SequenceTimelineChannel", options: "" },
    PropertyDef { owner: "SceneStrip", identifier: "scene", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Scene", description: "Scene that this strip uses", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_scene_sync_update\"", funcs: "nullptr, \"rna_SceneStrip_scene_set\"", items: "", struct_type: "", options: "editable(); id_self_check(); context_update()" },
    PropertyDef { owner: "SceneStrip", identifier: "scene_camera", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Camera Override", description: "Override the scene's active camera", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_scene_sync_update\"", funcs: "nullptr, nullptr, nullptr, \"rna_Camera_object_poll\"", items: "", struct_type: "", options: "editable(); context_update()" },
    PropertyDef { owner: "SceneStrip", identifier: "view_layer", kind: PropKind::Pointer, subtype: "", array_len: "", label: "View Layer", description: "View Layer of the scene to render (uses the default if unset)", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_scene_sync_update\"", funcs: "\"rna_SceneStrip_view_layer_get\", \"rna_SceneStrip_view_layer_set\", nullptr, \"rna_SceneStrip_view_layer_poll\"", items: "", struct_type: "ViewLayer", options: "editable(); context_update()" },
    PropertyDef { owner: "SceneStrip", identifier: "scene_input", kind: PropKind::Enum, subtype: "", array_len: "", label: "Input", description: "Input type to use for the Scene strip", sdna: "\"flag\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_use_strip\"", funcs: "", items: "scene_input_items", struct_type: "", options: "sdna_bitflag(\"flag\")" },
    PropertyDef { owner: "SceneStrip", identifier: "use_annotations", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Annotations", description: "Show Annotations in OpenGL previews", sdna: "\"flag\", SEQ_SCENE_NO_ANNOTATION", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"flag\", SEQ_SCENE_NO_ANNOTATION)" },
    PropertyDef { owner: "MovieStrip", identifier: "stream_index", kind: PropKind::Int, subtype: "", array_len: "", label: "Stream Index", description: "For files with several movie streams, use the stream with the given index", sdna: "\"streamindex\"", range: Some((0.0, 20.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_reopen_files_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "MovieStrip", identifier: "elements", kind: PropKind::Collection, subtype: "", array_len: "", label: "Elements", description: "", sdna: "\"data->stripdata\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_elements_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_Strip_elements_length\"", items: "", struct_type: "StripElement", options: "" },
    PropertyDef { owner: "MovieStrip", identifier: "filepath", kind: PropKind::String, subtype: "PROP_FILEPATH", array_len: "", label: "File", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_filepath_update\"", funcs: "\"rna_Strip_filepath_get\", \"rna_Strip_filepath_length\", \"rna_Strip_filepath_set\"", items: "", struct_type: "", options: "path_supports_blend_relative()" },
    PropertyDef { owner: "MovieStrip", identifier: "use_multiview", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Multi-View", description: "Use Multiple Views (when available)", sdna: "\"flag\", SEQ_USE_VIEWS", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_views_format_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "MovieStrip", identifier: "views_format", kind: PropKind::Enum, subtype: "", array_len: "", label: "Views Format", description: "Mode to load movie views", sdna: "\"views_format\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_IMAGE | ND_DISPLAY, \"rna_Strip_views_format_update\"", funcs: "", items: "rna_enum_views_format_items", struct_type: "", options: "" },
    PropertyDef { owner: "MovieStrip", identifier: "stereo_3d_format", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Stereo 3D Format", description: "Settings for stereo 3D", sdna: "\"stereo3d_format\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Stereo3dFormat", options: "never_null()" },
    PropertyDef { owner: "MovieClipStrip", identifier: "clip", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Movie Clip", description: "Movie clip that this strip uses", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "editable()" },
    PropertyDef { owner: "MovieClipStrip", identifier: "undistort", kind: PropKind::Bool, subtype: "", array_len: "", label: "Undistort Clip", description: "Use the undistorted version of the clip", sdna: "\"clip_flag\", SEQ_MOVIECLIP_RENDER_UNDISTORTED", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "MovieClipStrip", identifier: "stabilize2d", kind: PropKind::Bool, subtype: "", array_len: "", label: "Stabilize 2D Clip", description: "Use the 2D stabilized version of the clip", sdna: "\"clip_flag\", SEQ_MOVIECLIP_RENDER_STABILIZED", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "MaskStrip", identifier: "mask", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Mask", description: "Mask that this strip uses", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "editable()" },
    PropertyDef { owner: "SoundStrip", identifier: "sound", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Sound", description: "Sound data-block used by this strip", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_sound_update\"", funcs: "", items: "", struct_type: "Sound", options: "editable()" },
    PropertyDef { owner: "SoundStrip", identifier: "pan", kind: PropKind::Float, subtype: "", array_len: "", label: "Pan", description: "Playback panning of the sound (only for Mono sources)", sdna: "\"pan\"", range: Some((-3.0, 3.0)), soft_range: Some((-2.0, 2.0)), step: "1", precision: "2", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_audio_update\"", funcs: "nullptr, nullptr, \"rna_Strip_pan_range\"", items: "", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_SOUND)" },
    PropertyDef { owner: "SoundStrip", identifier: "sound_offset", kind: PropKind::Float, subtype: "PROP_TIME_ABSOLUTE", array_len: "", label: "Sound Offset", description: "Subframe offset of the sound source start expressed in seconds", sdna: "\"sound_offset\"", range: Some((-3.0, 3.0)), soft_range: None, step: "1", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_audio_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false); translation_context(BLT_I18NCONTEXT_ID_SOUND)" },
    PropertyDef { owner: "SoundStrip", identifier: "show_waveform", kind: PropKind::Bool, subtype: "", array_len: "", label: "Display Waveform", description: "Display the audio waveform inside the strip", sdna: "\"flag\", SEQ_AUDIO_DRAW_WAVEFORM", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SoundStrip", identifier: "pitch_correction", kind: PropKind::Bool, subtype: "", array_len: "", label: "Preserve Pitch", description: "Maintain the original pitch of the audio when changing playback speed", sdna: "\"flag\", SEQ_AUDIO_PITCH_CORRECTION", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_sound_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "MulticamStrip", identifier: "multicam_source", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Multicam Source Channel", description: "", sdna: "\"multicam_source\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "range(0, seq::MAX_CHANNELS - 1)" },
    PropertyDef { owner: "WipeStrip", identifier: "blur_width", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Blur Width", description: "Width of the blur for the transition, in percentage relative to the image size", sdna: "\"edgeWidth\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "WipeStrip", identifier: "angle", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Angle", description: "Angle of the transition", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "range(DEG2RADF(-90.0f), DEG2RADF(90.0f))" },
    PropertyDef { owner: "WipeStrip", identifier: "direction", kind: PropKind::Enum, subtype: "", array_len: "", label: "Direction", description: "Whether to fade in or out", sdna: "\"forward\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "wipe_direction_items", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_SEQUENCE)" },
    PropertyDef { owner: "WipeStrip", identifier: "transition_type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Transition Type", description: "", sdna: "\"wipetype\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "wipe_type_items", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_SEQUENCE)" },
    PropertyDef { owner: "GlowStrip", identifier: "threshold", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Threshold", description: "Minimum intensity to trigger a glow", sdna: "\"fMini\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "GlowStrip", identifier: "clamp", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Clamp", description: "Brightness limit of intensity", sdna: "\"fClamp\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "GlowStrip", identifier: "boost_factor", kind: PropKind::Float, subtype: "", array_len: "", label: "Boost Factor", description: "Brightness multiplier", sdna: "\"fBoost\"", range: Some((0.0, 10.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "GlowStrip", identifier: "blur_radius", kind: PropKind::Float, subtype: "", array_len: "", label: "Blur Distance", description: "Radius of glow effect", sdna: "\"dDist\"", range: Some((0.5, 20.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "GlowStrip", identifier: "quality", kind: PropKind::Int, subtype: "", array_len: "", label: "Quality", description: "Accuracy of the blur effect", sdna: "\"dQuality\"", range: Some((1.0, 5.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "GlowStrip", identifier: "use_only_boost", kind: PropKind::Bool, subtype: "", array_len: "", label: "Only Boost", description: "Show the glow buffer only", sdna: "\"bNoComp\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "CompositorStrip", identifier: "node_group", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Node Group", description: "Node group that controls what this effect does", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_CompositorEffect_node_group_update\"", funcs: "nullptr, nullptr, nullptr, \"rna_CompositorEffect_node_group_poll\"", items: "", struct_type: "", options: "editable()" },
    PropertyDef { owner: "CompositorStrip", identifier: "properties", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Properties", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_SequencerCompositorEffectProperties_get\"", items: "", struct_type: "SequencerCompositorEffectProperties", options: "" },
    PropertyDef { owner: "ColorStrip", identifier: "color", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "3", label: "Color", description: "Effect Strip color", sdna: "\"col\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ColorStrip", identifier: "width", kind: PropKind::Int, subtype: "PROP_PIXEL", array_len: "", label: "Width", description: "Width of the color strip in pixels", sdna: "\"width\"", range: Some((1.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "default_func(\"rna_ColorStrip_width_default\")" },
    PropertyDef { owner: "ColorStrip", identifier: "height", kind: PropKind::Int, subtype: "PROP_PIXEL", array_len: "", label: "Height", description: "Height of the color strip in pixels", sdna: "\"height\"", range: Some((1.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "default_func(\"rna_ColorStrip_height_default\")" },
    PropertyDef { owner: "SpeedControlStrip", identifier: "speed_control", kind: PropKind::Enum, subtype: "", array_len: "", label: "Speed Control", description: "Speed control method", sdna: "\"speed_control_type\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "speed_control_items", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "SpeedControlStrip", identifier: "speed_factor", kind: PropKind::Float, subtype: "", array_len: "", label: "Multiply Factor", description: "Multiply the current speed of the strip with this number or remap current frame to this frame", sdna: "\"speed_fader\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SpeedControlStrip", identifier: "speed_frame_number", kind: PropKind::Float, subtype: "", array_len: "", label: "Frame Number", description: "Frame number of input strip", sdna: "\"speed_fader_frame_number\"", range: None, soft_range: Some((0.0, 1048574.0)), step: "1.0", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SpeedControlStrip", identifier: "speed_length", kind: PropKind::Float, subtype: "PROP_PERCENTAGE", array_len: "", label: "Length", description: "Percentage of input strip length", sdna: "\"speed_fader_length\"", range: None, soft_range: Some((0.0, 100.0)), step: "1", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SpeedControlStrip", identifier: "use_frame_interpolate", kind: PropKind::Bool, subtype: "", array_len: "", label: "Frame Interpolation", description: "Do crossfade blending between current and next frame", sdna: "\"flags\", SEQ_SPEED_USE_INTERPOLATION", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "GaussianBlurStrip", identifier: "size_x", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Size X", description: "Size of the blur along X axis", sdna: "", range: None, soft_range: Some((0.0, 3.0)), step: "1", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "GaussianBlurStrip", identifier: "size_y", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Size Y", description: "Size of the blur along Y axis", sdna: "", range: None, soft_range: Some((0.0, 3.0)), step: "1", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "font", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Font", description: "Font of the text. Falls back to the UI font by default.", sdna: "\"text_font\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "nullptr, \"rna_Strip_text_font_set\"", items: "", struct_type: "", options: "icon(ICON_FILE_FONT); editable()" },
    PropertyDef { owner: "TextStrip", identifier: "font_size", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Size", description: "Size of the text", sdna: "\"text_size\"", range: Some((0.0, 2000.0)), soft_range: None, step: "", precision: "1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "space_line", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Line Spacing", description: "Distance between lines of text in proportion to text size", sdna: "\"space_line\"", range: Some((0.0, 50.0)), soft_range: Some((0.0, 10.0)), step: "1.0f", precision: "1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "abs_space_line", kind: PropKind::Float, subtype: "PROP_PIXEL", array_len: "", label: "Absolute Line Spacing", description: "Distance between lines of text in pixels", sdna: "\"abs_space_line\"", range: Some((0.0, 5000.0)), soft_range: Some((0.0, 500.0)), step: "50.0f", precision: "1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "use_absolute_line_spacing", kind: PropKind::Bool, subtype: "", array_len: "", label: "Absolute Line Spacing", description: "Define spacing using pixel values instead of relative scaling based on font size", sdna: "\"flag\", SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "color", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "4", label: "Color", description: "Text color", sdna: "\"color\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "shadow_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "4", label: "Shadow Color", description: "", sdna: "\"shadow_color\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "shadow_angle", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Shadow Angle", description: "", sdna: "\"shadow_angle\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "range(0, M_PI * 2)" },
    PropertyDef { owner: "TextStrip", identifier: "shadow_offset", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Shadow Offset", description: "", sdna: "\"shadow_offset\"", range: Some((0.0, 1.0)), soft_range: None, step: "1.0f", precision: "2", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "shadow_blur", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Shadow Blur", description: "", sdna: "\"shadow_blur\"", range: Some((0.0, 1.0)), soft_range: None, step: "1.0f", precision: "2", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "outline_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "4", label: "Outline Color", description: "", sdna: "\"outline_color\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "outline_width", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Outline Width", description: "", sdna: "\"outline_width\"", range: Some((0.0, 1.0)), soft_range: None, step: "1.0f", precision: "2", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "box_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "4", label: "Box Color", description: "", sdna: "\"box_color\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "location", kind: PropKind::FloatArray, subtype: "PROP_XYZ", array_len: "2", label: "Location", description: "Location of the text", sdna: "\"loc\"", range: Some((-3.0, 3.0)), soft_range: Some((-10.0, 10.0)), step: "1", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "wrap_width", kind: PropKind::Float, subtype: "", array_len: "", label: "Wrap Width", description: "Word wrap width as factor, zero disables", sdna: "\"wrap_width\"", range: Some((0.0, 3.0)), soft_range: Some((0.0, 1.0)), step: "1", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "box_margin", kind: PropKind::Float, subtype: "", array_len: "", label: "Box Margin", description: "Box margin as factor of image width", sdna: "\"box_margin\"", range: Some((0.0, 1.0)), soft_range: None, step: "1", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "box_roundness", kind: PropKind::Float, subtype: "", array_len: "", label: "Box Roundness", description: "Box corner radius as a factor of box height", sdna: "\"box_roundness\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "alignment_x", kind: PropKind::Enum, subtype: "", array_len: "", label: "Align X", description: "Horizontal text alignment", sdna: "\"align\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "text_alignment_x_items", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "anchor_x", kind: PropKind::Enum, subtype: "", array_len: "", label: "Anchor X", description: "Horizontal position of the text box relative to Location", sdna: "\"anchor_x\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "text_anchor_x_items", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "anchor_y", kind: PropKind::Enum, subtype: "", array_len: "", label: "Anchor Y", description: "Vertical position of the text box relative to Location", sdna: "\"anchor_y\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "text_anchor_y_items", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "text", kind: PropKind::String, subtype: "", array_len: "", label: "Text", description: "Text that will be displayed", sdna: "\"text_ptr\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "\"rna_Strip_text_get\", \"rna_Strip_text_length\", \"rna_Strip_text_set\"", items: "", struct_type: "", options: "textedit_update()" },
    PropertyDef { owner: "TextStrip", identifier: "use_shadow", kind: PropKind::Bool, subtype: "", array_len: "", label: "Shadow", description: "Display shadow behind text", sdna: "\"flag\", SEQ_TEXT_SHADOW", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "use_outline", kind: PropKind::Bool, subtype: "", array_len: "", label: "Outline", description: "Display outline around text", sdna: "\"flag\", SEQ_TEXT_OUTLINE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "use_box", kind: PropKind::Bool, subtype: "", array_len: "", label: "Box", description: "Display colored box behind text", sdna: "\"flag\", SEQ_TEXT_BOX", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_SEQUENCE)" },
    PropertyDef { owner: "TextStrip", identifier: "use_bold", kind: PropKind::Bool, subtype: "", array_len: "", label: "Bold", description: "Display text as bold", sdna: "\"flag\", SEQ_TEXT_BOLD", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "use_italic", kind: PropKind::Bool, subtype: "", array_len: "", label: "Italic", description: "Display text as italic", sdna: "\"flag\", SEQ_TEXT_ITALIC", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "TextStrip", identifier: "textbox_state", kind: PropKind::Pointer, subtype: "", array_len: "", label: "UI Textbox State", description: "Textbox state in the UI", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "TextboxState", options: "never_null()" },
    PropertyDef { owner: "ColorMixStrip", identifier: "blend_effect", kind: PropKind::Enum, subtype: "", array_len: "", label: "Blending Mode", description: "Method for controlling how the strip combines with other strips", sdna: "\"blend_effect\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "blend_color_items", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_COLOR)" },
    PropertyDef { owner: "ColorMixStrip", identifier: "factor", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Blend Factor", description: "Percentage of how much the strip's colors affect other strips", sdna: "", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_Strip_invalidate_raw_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "StripModifier", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "Name", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "nullptr, nullptr, \"rna_StripModifier_name_set\"", items: "", struct_type: "", options: "editable_func(\"rna_ID_owner_editable_if_in_bmain\"); name_property()" },
    PropertyDef { owner: "StripModifier", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Type", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "rna_enum_strip_modifier_type_items", struct_type: "", options: "editable(false); translation_context(BLT_I18NCONTEXT_ID_SEQUENCE)" },
    PropertyDef { owner: "StripModifier", identifier: "mute", kind: PropKind::Bool, subtype: "", array_len: "", label: "Mute", description: "Mute this modifier", sdna: "\"flag\", STRIP_MODIFIER_FLAG_MUTE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "icon(ICON_HIDE_OFF, -1)" },
    PropertyDef { owner: "StripModifier", identifier: "enable", kind: PropKind::Bool, subtype: "", array_len: "", label: "Render", description: "Use modifier during render", sdna: "\"flag\", STRIP_MODIFIER_FLAG_MUTE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"flag\", STRIP_MODIFIER_FLAG_MUTE); icon(ICON_RESTRICT_RENDER_ON, 1)" },
    PropertyDef { owner: "StripModifier", identifier: "show_preview", kind: PropKind::Bool, subtype: "", array_len: "", label: "Preview", description: "Display modifier in preview", sdna: "\"flag\", STRIP_MODIFIER_FLAG_SHOW_PREVIEW", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "icon(ICON_RESTRICT_VIEW_ON, 1)" },
    PropertyDef { owner: "StripModifier", identifier: "show_expanded", kind: PropKind::Bool, subtype: "", array_len: "", label: "Expanded", description: "Mute expanded settings for the modifier", sdna: "\"layout_panel_open_flag\", UI_PANEL_DATA_EXPAND_ROOT", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "StripModifier", identifier: "input_mask_type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Type", description: "Type of input data used for mask", sdna: "\"mask_input_type\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "mask_input_type_items", struct_type: "", options: "" },
    PropertyDef { owner: "StripModifier", identifier: "mask_time", kind: PropKind::Enum, subtype: "", array_len: "", label: "Mask Time", description: "Time to use for the Mask animation", sdna: "\"mask_time\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "mask_time_items", struct_type: "", options: "" },
    PropertyDef { owner: "StripModifier", identifier: "input_mask_strip", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Mask Strip", description: "Strip used as mask input for the modifier", sdna: "\"mask_strip\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "nullptr, \"rna_StripModifier_strip_set\", nullptr, \"rna_StripModifier_otherStrip_poll\"", items: "", struct_type: "", options: "editable()" },
    PropertyDef { owner: "StripModifier", identifier: "input_mask_id", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Mask", description: "Mask ID used as mask input for the modifier", sdna: "\"mask_id\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "editable()" },
    PropertyDef { owner: "StripModifier", identifier: "is_active", kind: PropKind::Bool, subtype: "", array_len: "", label: "Is Active", description: "This modifier is active", sdna: "\"flag\", STRIP_MODIFIER_FLAG_ACTIVE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "nullptr, \"rna_StripModifier_is_active_set\"", items: "", struct_type: "", options: "no_deg_update(); animatable(false); overridable_library()" },
    PropertyDef { owner: "ColorBalanceModifier", identifier: "color_balance", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "StripColorBalanceData", options: "never_null()" },
    PropertyDef { owner: "ColorBalanceModifier", identifier: "color_multiply", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Multiply Colors", description: "Multiply the intensity of each pixel", sdna: "\"color_multiply\"", range: Some((0.0, 20.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ColorBalanceModifier", identifier: "open_mask_input_panel", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "", sdna: "\"modifier.layout_panel_open_flag\", (1 << 1)", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "WhiteBalanceModifier", identifier: "white_value", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "3", label: "White Value", description: "This color defines white in the strip", sdna: "\"white_value\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "WhiteBalanceModifier", identifier: "open_mask_input_panel", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "", sdna: "\"modifier.layout_panel_open_flag\", (1 << 1)", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "CurvesModifier", identifier: "curve_mapping", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Curve Mapping", description: "", sdna: "\"curve_mapping\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "CurveMapping", options: "never_null()" },
    PropertyDef { owner: "CurvesModifier", identifier: "open_mask_input_panel", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "", sdna: "\"modifier.layout_panel_open_flag\", (1 << 1)", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "HueCorrectModifier", identifier: "curve_mapping", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Curve Mapping", description: "", sdna: "\"curve_mapping\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "CurveMapping", options: "never_null()" },
    PropertyDef { owner: "HueCorrectModifier", identifier: "open_mask_input_panel", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "", sdna: "\"modifier.layout_panel_open_flag\", (1 << 1)", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "BrightContrastModifier", identifier: "bright", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Brightness", description: "Adjust the luminosity of the colors", sdna: "\"bright\"", range: Some((-3.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "BrightContrastModifier", identifier: "contrast", kind: PropKind::Float, subtype: "PROP_UNSIGNED", array_len: "", label: "Contrast", description: "Adjust the difference in luminosity between pixels", sdna: "\"contrast\"", range: Some((-100.0, 100.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "BrightContrastModifier", identifier: "open_mask_input_panel", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "", sdna: "\"modifier.layout_panel_open_flag\", (1 << 1)", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "SequencerTonemapModifierData", identifier: "tonemap_type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Tonemap Type", description: "Tone mapping algorithm", sdna: "\"type\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "type_items", struct_type: "", options: "" },
    PropertyDef { owner: "SequencerTonemapModifierData", identifier: "key", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Key", description: "The value the average luminance is mapped to", sdna: "", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequencerTonemapModifierData", identifier: "offset", kind: PropKind::Float, subtype: "", array_len: "", label: "Offset", description: "Normally always 1, but can be used as an extra control to alter the brightness curve", sdna: "", range: Some((0.001, 10.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequencerTonemapModifierData", identifier: "gamma", kind: PropKind::Float, subtype: "", array_len: "", label: "Gamma", description: "If not used, set to 1", sdna: "", range: Some((0.001, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequencerTonemapModifierData", identifier: "intensity", kind: PropKind::Float, subtype: "", array_len: "", label: "Intensity", description: "If less than zero, darkens image; otherwise, makes it brighter", sdna: "", range: Some((-8.0, 8.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequencerTonemapModifierData", identifier: "contrast", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Contrast", description: "Set to 0 to use estimate from input image", sdna: "", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequencerTonemapModifierData", identifier: "adaptation", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Adaptation", description: "If 0, global; if 1, based on pixel intensity", sdna: "", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequencerTonemapModifierData", identifier: "correction", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Color Correction", description: "If 0, same for all channels; if 1, each independent", sdna: "", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "SequencerTonemapModifierData", identifier: "open_mask_input_panel", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "", sdna: "\"modifier.layout_panel_open_flag\", (1 << 1)", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "SequencerCompositorModifierPropertiesEmpty", identifier: "node_group", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Node Group", description: "Node group that controls what this modifier does", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_CompositorModifier_node_group_update\"", funcs: "nullptr, nullptr, nullptr, \"rna_CompositorModifier_node_group_poll\"", items: "", struct_type: "", options: "editable()" },
    PropertyDef { owner: "SequencerCompositorModifierPropertiesEmpty", identifier: "show_group_selector", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show Node Group", description: "", sdna: "\"flag\", SEQ_COMP_MOD_HIDE_DATABLOCK_SELECTOR", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"flag\", SEQ_COMP_MOD_HIDE_DATABLOCK_SELECTOR); no_deg_update()" },
    PropertyDef { owner: "SequencerCompositorModifierPropertiesEmpty", identifier: "open_mask_input_panel", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "", sdna: "\"modifier.layout_panel_open_flag\", (1 << 1)", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "SequencerCompositorModifierPropertiesEmpty", identifier: "properties", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Properties", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_SequencerCompositorModifierProperties_get\"", items: "", struct_type: "SequencerCompositorModifierProperties", options: "" },
    PropertyDef { owner: "EQCurveMappingData", identifier: "curve_mapping", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Curve Mapping", description: "", sdna: "\"curve_mapping\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_EQCurveMapping_update\"", funcs: "", items: "", struct_type: "CurveMapping", options: "never_null()" },
    PropertyDef { owner: "SoundEqualizerModifier", identifier: "graphics", kind: PropKind::Collection, subtype: "", array_len: "", label: "Graphical definition equalization", description: "Graphical definition equalization", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "EQCurveMappingData", options: "" },
    PropertyDef { owner: "PitchModifier", identifier: "mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Mode", description: "Mode of the pitch shift", sdna: "\"mode\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_Pitch_mode_update\"", funcs: "", items: "rna_enum_pitch_mode_items", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "PitchModifier", identifier: "semitones", kind: PropKind::Int, subtype: "PROP_FACTOR", array_len: "", label: "Semitones", description: "Number of semitones to shift the pitch.", sdna: "\"semitones\"", range: Some((-12.0, 12.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_Pitch_semitones_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "PitchModifier", identifier: "cents", kind: PropKind::Int, subtype: "PROP_FACTOR", array_len: "", label: "Cents", description: "A cent is one one-hundredth of a semi-tone.", sdna: "\"cents\"", range: Some((-100.0, 100.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_Pitch_semitones_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "PitchModifier", identifier: "ratio", kind: PropKind::Float, subtype: "", array_len: "", label: "Ratio", description: "Factor by which the audio pitch is scaled.", sdna: "\"ratio\"", range: Some((0.5, 2.0)), soft_range: None, step: "0.1f", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "PitchModifier", identifier: "preserve_formant", kind: PropKind::Bool, subtype: "", array_len: "", label: "Preserve Vocal Formants", description: "Whether to preserve the vocal formants when shifting the pitch.", sdna: "\"preserve_formant\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "PitchModifier", identifier: "quality", kind: PropKind::Enum, subtype: "", array_len: "", label: "Quality", description: "Quality of the pitch shifting", sdna: "\"quality\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "rna_enum_pitch_quality_items", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "EchoModifier", identifier: "delay", kind: PropKind::Float, subtype: "", array_len: "", label: "Delay", description: "The delay of the effect in seconds", sdna: "\"delay\"", range: Some((0.05, 5.0)), soft_range: None, step: "0.2f", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "EchoModifier", identifier: "feedback", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Feedback", description: "The feedback of the effect", sdna: "\"feedback\"", range: Some((0.0, 1.0)), soft_range: None, step: "0.1f", precision: "2", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "EchoModifier", identifier: "mix", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Mix", description: "The wet/dry mix of the effect", sdna: "\"mix\"", range: Some((0.0, 1.0)), soft_range: None, step: "0.1f", precision: "2", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "CompressorModifier", identifier: "threshold", kind: PropKind::Float, subtype: "", array_len: "", label: "Threshold", description: "Signal level in dB above which compression starts", sdna: "\"threshold\"", range: Some((-60.0, 0.0)), soft_range: None, step: "0.5f", precision: "1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "CompressorModifier", identifier: "ratio", kind: PropKind::Float, subtype: "", array_len: "", label: "Ratio", description: "Ratio by which the signal is reduced once it exceeds the threshold", sdna: "\"ratio\"", range: Some((1.0, 30.0)), soft_range: None, step: "0.1f", precision: "1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "CompressorModifier", identifier: "knee", kind: PropKind::Float, subtype: "", array_len: "", label: "Knee", description: "Transition width in dB around the threshold (0 dB for hard knee)", sdna: "\"knee\"", range: Some((0.0, 30.0)), soft_range: None, step: "0.5f", precision: "1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "CompressorModifier", identifier: "attack", kind: PropKind::Float, subtype: "PROP_TIME_ABSOLUTE", array_len: "", label: "Attack", description: "Time in ms for compression to apply once threshold is exceeded", sdna: "\"attack\"", range: Some((0.0001, 0.4)), soft_range: None, step: "0.001f", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "CompressorModifier", identifier: "release", kind: PropKind::Float, subtype: "PROP_TIME_ABSOLUTE", array_len: "", label: "Release", description: "Time in ms for compression to stop after signal drops below threshold", sdna: "\"release\"", range: Some((0.001, 4.0)), soft_range: None, step: "0.01f", precision: "-1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "CompressorModifier", identifier: "makeup_gain", kind: PropKind::Float, subtype: "", array_len: "", label: "Makeup Gain", description: "Gain in dB added to compensate for compressed volume", sdna: "\"makeup_gain\"", range: Some((0.0, 30.0)), soft_range: None, step: "0.5f", precision: "1", default: "", update: "NC_SCENE | ND_SEQUENCER, \"rna_StripModifier_update\"", funcs: "", items: "", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "AddStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "AddStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "AddStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "AdjustmentStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "AlphaOverStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "AlphaOverStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "AlphaOverStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "AlphaUnderStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "AlphaUnderStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "AlphaUnderStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "ColorStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "CrossStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "CrossStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "CrossStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "GammaCrossStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "GammaCrossStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "GammaCrossStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "CompositorStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "CompositorStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "CompositorStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "GlowStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "GlowStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "MulticamStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "MultiplyStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "MultiplyStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "MultiplyStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "SpeedControlStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "SpeedControlStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "SubtractStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "SubtractStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "SubtractStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "WipeStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "WipeStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "WipeStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "GaussianBlurStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "GaussianBlurStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "TextStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "ColorMixStrip", identifier: "input_count", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_Strip_input_count_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "ColorMixStrip", identifier: "input_1", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 1", description: "First input for the effect strip", sdna: "\"input1\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_1_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
    PropertyDef { owner: "ColorMixStrip", identifier: "input_2", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Input 2", description: "Second input for the effect strip", sdna: "\"input2\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_Strip_input_2_set\"", items: "", struct_type: "Strip", options: "editable(); never_null()" },
];

const PARAMS_1: &[PropertyDef] = &[
    PropertyDef { owner: "StripModifiers::new", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "", description: "New name for the modifier", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "\"Name\"", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "StripModifiers::new", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "", description: "Modifier type to add", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "eSeqModifierType_ColorBalance", update: "", funcs: "", items: "rna_enum_strip_modifier_type_items", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_SEQUENCE); required()" },
    PropertyDef { owner: "StripModifiers::new", identifier: "modifier", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Newly created modifier", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "StripModifier", options: "never_null(); function_return()" },
];
const PARAMS_2: &[PropertyDef] = &[
    PropertyDef { owner: "StripModifiers::remove", identifier: "modifier", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Modifier to remove", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "StripModifier", options: "never_null(); required(); rna_pointer_ref()" },
];
const PARAMS_4: &[PropertyDef] = &[
    PropertyDef { owner: "SequenceEditor::display_stack", identifier: "meta_sequence", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Meta Strip", description: "Meta to display its stack", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "Strip", options: "required()" },
];
const PARAMS_6: &[PropertyDef] = &[
    PropertyDef { owner: "MovieStrip::reload_if_needed", identifier: "can_produce_frames", kind: PropKind::Bool, subtype: "", array_len: "", label: "Can Produce Frames", description: "True if the strip can produce frames, False otherwise", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "function_return()" },
];
const PARAMS_7: &[PropertyDef] = &[
    PropertyDef { owner: "MovieStrip::metadata", identifier: "metadata", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Dict-like object containing the metadata", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "IDPropertyWrapPtr", options: "rna_pointer(); function_return()" },
];
const PARAMS_8: &[PropertyDef] = &[
    PropertyDef { owner: "SoundEqualizerModifier::new_graphic", identifier: "min_freq", kind: PropKind::Float, subtype: "", array_len: "", label: "Minimum Frequency", description: "Minimum Frequency", sdna: "", range: None, soft_range: None, step: "1", precision: "", default: "SOUND_EQUALIZER_DEFAULT_MIN_FREQ", update: "", funcs: "", items: "", struct_type: "", options: "range(0.0, SOUND_EQUALIZER_DEFAULT_MAX_FREQ); required()" },
    PropertyDef { owner: "SoundEqualizerModifier::new_graphic", identifier: "max_freq", kind: PropKind::Float, subtype: "", array_len: "", label: "Maximum Frequency", description: "Maximum Frequency", sdna: "", range: None, soft_range: None, step: "1", precision: "", default: "SOUND_EQUALIZER_DEFAULT_MAX_FREQ", update: "", funcs: "", items: "", struct_type: "", options: "range(0.0, SOUND_EQUALIZER_DEFAULT_MAX_FREQ); required()" },
    PropertyDef { owner: "SoundEqualizerModifier::new_graphic", identifier: "graphic_eqs", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "Newly created graphical Equalizer definition", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "EQCurveMappingData", options: "function_return()" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { owner: "RetimingKey", identifier: "remove", callback: "rna_Strip_retiming_key_remove", description: "Remove retiming key", options: "use_self_id()", params: &[] },
    FunctionDef { owner: "StripModifiers", identifier: "new", callback: "rna_Strip_modifier_new", description: "Add a new modifier", options: "use_self_id(); use_reports()", params: PARAMS_1 },
    FunctionDef { owner: "StripModifiers", identifier: "remove", callback: "rna_Strip_modifier_remove", description: "Remove an existing modifier from the strip", options: "use_self_id(); use_reports()", params: PARAMS_2 },
    FunctionDef { owner: "StripModifiers", identifier: "clear", callback: "rna_Strip_modifier_clear", description: "Remove all modifiers from the strip", options: "use_self_id()", params: &[] },
    FunctionDef { owner: "SequenceEditor", identifier: "display_stack", callback: "rna_SequenceEditor_display_stack", description: "Display strips stack", options: "use_self_id(); use_reports()", params: PARAMS_4 },
    FunctionDef { owner: "MetaStrip", identifier: "separate", callback: "rna_Strip_separate", description: "Separate meta", options: "use_self_id(); use_main()", params: &[] },
    FunctionDef { owner: "MovieStrip", identifier: "reload_if_needed", callback: "rna_MovieStrip_reload_if_needed", description: "", options: "use_self_id(); use_main()", params: PARAMS_6 },
    FunctionDef { owner: "MovieStrip", identifier: "metadata", callback: "rna_MovieStrip_metadata_get", description: "Retrieve metadata of the movie file", options: "use_self_id()", params: PARAMS_7 },
    FunctionDef { owner: "SoundEqualizerModifier", identifier: "new_graphic", callback: "rna_Strip_SoundEqualizer_Curve_add", description: "Add a new EQ band", options: "use_context()", params: PARAMS_8 },
    FunctionDef { owner: "SoundEqualizerModifier", identifier: "clear_soundeqs", callback: "rna_Strip_SoundEqualizer_Curve_clear", description: "Remove all graphical equalizers from the Equalizer modifier", options: "use_context()", params: &[] },
];


/// Property groups registered by helper functions, and the structs each
/// helper is applied to (owners in PROPERTIES written as `<helper>`).
pub const HELPER_STRUCTS: &[(&str, &[&str])] = &[
    ("<rna_def_filter_video>", &["ImageStrip", "MetaStrip", "MovieStrip", "MovieClipStrip", "MaskStrip", "EffectStrip"]),
    ("<rna_def_proxy>", &["ImageStrip", "MetaStrip", "MovieStrip", "EffectStrip"]),
    ("<rna_def_input>", &["ImageStrip", "MetaStrip", "MovieStrip", "MovieClipStrip", "MaskStrip", "SoundStrip", "EffectStrip", "AdjustmentStrip"]),
    ("<rna_def_color_management>", &["ImageStrip", "MovieClipStrip"]),
    ("<rna_def_movie_types>", &["MovieStrip", "MovieClipStrip", "MaskStrip"]),
    ("<rna_def_retiming_keys>", &["ImageStrip", "SceneStrip", "MovieStrip", "EffectStrip"]),
    ("<rna_def_audio_options>", &["MetaStrip", "SceneStrip", "SoundStrip"]),
    ("<rna_def_effect_inputs>", &["EffectStrip subclasses, by input count"]),
];

/// One row of the effect-strip definition table driving struct creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectStripDef {
    pub struct_name: &'static str,
    pub ui_name: &'static str,
    pub ui_description: &'static str,
    pub define_func: &'static str,
    pub inputs: i32,
}

pub const EFFECT_STRIPS: &[EffectStripDef] = &[
    EffectStripDef { struct_name: "AddStrip", ui_name: "Add Strip", ui_description: "Add Strip", define_func: "", inputs: 2 },
    EffectStripDef { struct_name: "AdjustmentStrip", ui_name: "Adjustment Layer Strip", ui_description: "Sequence strip to perform filter adjustments to layers below", define_func: "rna_def_input", inputs: 0 },
    EffectStripDef { struct_name: "AlphaOverStrip", ui_name: "Alpha Over Strip", ui_description: "Alpha Over Strip", define_func: "", inputs: 2 },
    EffectStripDef { struct_name: "AlphaUnderStrip", ui_name: "Alpha Under Strip", ui_description: "Alpha Under Strip", define_func: "", inputs: 2 },
    EffectStripDef { struct_name: "ColorStrip", ui_name: "Color Strip", ui_description: "Sequence strip creating an image filled with a single color", define_func: "rna_def_solid_color", inputs: 0 },
    EffectStripDef { struct_name: "CrossStrip", ui_name: "Crossfade Strip", ui_description: "Crossfade Strip", define_func: "", inputs: 2 },
    EffectStripDef { struct_name: "GammaCrossStrip", ui_name: "Gamma Crossfade Strip", ui_description: "Gamma Crossfade Strip", define_func: "", inputs: 2 },
    EffectStripDef { struct_name: "CompositorStrip", ui_name: "Compositor Strip", ui_description: "Compositor Strip", define_func: "rna_def_compositor_effect", inputs: 2 },
    EffectStripDef { struct_name: "GlowStrip", ui_name: "Glow Strip", ui_description: "Sequence strip creating a glow effect", define_func: "rna_def_glow", inputs: 1 },
    EffectStripDef { struct_name: "MulticamStrip", ui_name: "Multicam Select Strip", ui_description: "Sequence strip to perform multicam editing", define_func: "rna_def_multicam", inputs: 0 },
    EffectStripDef { struct_name: "MultiplyStrip", ui_name: "Multiply Strip", ui_description: "Multiply Strip", define_func: "", inputs: 2 },
    EffectStripDef { struct_name: "SpeedControlStrip", ui_name: "SpeedControl Strip", ui_description: "Sequence strip to control the speed of other strips", define_func: "rna_def_speed_control", inputs: 1 },
    EffectStripDef { struct_name: "SubtractStrip", ui_name: "Subtract Strip", ui_description: "Subtract Strip", define_func: "", inputs: 2 },
    EffectStripDef { struct_name: "WipeStrip", ui_name: "Wipe Strip", ui_description: "Sequence strip creating a wipe transition", define_func: "rna_def_wipe", inputs: 2 },
    EffectStripDef { struct_name: "GaussianBlurStrip", ui_name: "Gaussian Blur Strip", ui_description: "Sequence strip creating a gaussian blur", define_func: "rna_def_gaussian_blur", inputs: 1 },
    EffectStripDef { struct_name: "TextStrip", ui_name: "Text Strip", ui_description: "Sequence strip creating text", define_func: "rna_def_text", inputs: 0 },
    EffectStripDef { struct_name: "ColorMixStrip", ui_name: "Color Mix Strip", ui_description: "Color Mix Strip", define_func: "rna_def_color_mix", inputs: 2 },
];

// ---------------------------------------------------------------------------
// Local stand-in model + accessor logic ported from the runtime half.
// Cache invalidation, depsgraph tagging, notifiers, prefetch and node-tree
// interface sync are recorded as events (named in STATUS).
// ---------------------------------------------------------------------------

pub const MAX_CHANNELS: i32 = 128;
pub const SEQ_EDIT_OVERLAY_FRAME_ABS: i32 = 2;
pub const STRIP_MODIFIER_FLAG_ACTIVE: i32 = 1 << 2;
pub const PITCH_MODE_SEMITONES: i32 = 0;
pub const PITCH_MODE_RATIO: i32 = 1;

pub mod strip_type {
    pub const IMAGE: i32 = 0;
    pub const META: i32 = 1;
    pub const SCENE: i32 = 2;
    pub const MOVIE: i32 = 3;
    pub const SOUND: i32 = 4;
    pub const SOUND_HD: i32 = 5;
    pub const MOVIECLIP: i32 = 6;
    pub const MASK: i32 = 7;
    pub const CROSS: i32 = 8;
    pub const ADD: i32 = 9;
    pub const SUB: i32 = 10;
    pub const ALPHAOVER: i32 = 11;
    pub const ALPHAUNDER: i32 = 12;
    pub const GAMCROSS: i32 = 13;
    pub const MUL: i32 = 14;
    pub const COMPOSITOR: i32 = 16;
    pub const WIPE: i32 = 25;
    pub const GLOW: i32 = 26;
    pub const COLOR: i32 = 28;
    pub const SPEED: i32 = 29;
    pub const MULTICAM: i32 = 30;
    pub const ADJUSTMENT: i32 = 31;
    pub const GAUSSIAN_BLUR: i32 = 40;
    pub const TEXT: i32 = 41;
    pub const COLORMIX: i32 = 42;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqEvent {
    CacheInvalidateRaw,
    CacheInvalidateFinal,
    TemporaryFrameTag,
    SceneSyncStrip,
    AudioTag,
    SequencerStripsTag,
    RelationsTag,
    SyncToEvalTag,
    SequencerNotifier,
    ShuffleVertical { channel_delta: i32 },
    PrefetchStop,
    AnimPathFix { old_name: String, new_name: String },
    FreeImbuf,
    CacheCleanup,
    CacheSettingsChanged,
    MovieMetadataInvalidate,
    SoundBoundsUpdate,
    ReloadNewFile,
    LookupInvalidate,
    CompositorInterfaceUpdate,
    ActiveStripCleared,
}

/// `rna_Strip_refine`.
pub fn strip_refine(strip_type_value: i32) -> &'static str {
    use strip_type as t;
    match strip_type_value {
        t::IMAGE => "ImageStrip",
        t::META => "MetaStrip",
        t::SCENE => "SceneStrip",
        t::MOVIE => "MovieStrip",
        t::MOVIECLIP => "MovieClipStrip",
        t::MASK => "MaskStrip",
        t::SOUND => "SoundStrip",
        t::CROSS => "CrossStrip",
        t::ADD => "AddStrip",
        t::SUB => "SubtractStrip",
        t::ALPHAOVER => "AlphaOverStrip",
        t::ALPHAUNDER => "AlphaUnderStrip",
        t::GAMCROSS => "GammaCrossStrip",
        t::COMPOSITOR => "CompositorStrip",
        t::MUL => "MultiplyStrip",
        t::MULTICAM => "MulticamStrip",
        t::ADJUSTMENT => "AdjustmentStrip",
        t::WIPE => "WipeStrip",
        t::GLOW => "GlowStrip",
        t::COLOR => "ColorStrip",
        t::SPEED => "SpeedControlStrip",
        t::GAUSSIAN_BLUR => "GaussianBlurStrip",
        t::TEXT => "TextStrip",
        t::COLORMIX => "ColorMixStrip",
        _ => "Strip",
    }
}

/// Number of inputs an effect strip type consumes.
pub fn effect_num_inputs(strip_type_value: i32) -> i32 {
    use strip_type as t;
    match strip_type_value {
        t::COLOR | t::MULTICAM | t::ADJUSTMENT | t::TEXT => 0,
        t::GLOW | t::SPEED | t::GAUSSIAN_BLUR => 1,
        t::CROSS | t::ADD | t::SUB | t::ALPHAOVER | t::ALPHAUNDER | t::GAMCROSS | t::MUL
        | t::COMPOSITOR | t::WIPE | t::COLORMIX => 2,
        _ => 0,
    }
}

#[derive(Debug, Clone, Default)]
pub struct StripModifier {
    pub name: String,
    pub modifier_type: i32,
    pub flag: i32,
    pub mask_strip: Option<String>,
    pub layout_panel_open_flag: i64,
}

/// `rna_StripModifier_refine` (modifier type values from DNA).
pub fn strip_modifier_refine(modifier_type: i32) -> &'static str {
    match modifier_type {
        1 => "ColorBalanceModifier",
        2 => "CurvesModifier",
        3 => "HueCorrectModifier",
        4 => "BrightContrastModifier",
        5 => "MaskStripModifier",
        6 => "WhiteBalanceModifier",
        7 => "SequencerTonemapModifierData",
        8 => "SoundEqualizerModifier",
        9 => "SequencerCompositorModifierData",
        10 => "PitchModifier",
        11 => "EchoModifier",
        12 => "CompressorModifier",
        _ => "StripModifier",
    }
}

#[derive(Debug, Clone)]
pub struct Strip {
    /// Stored with the two-character ID prefix, like DNA `Strip.name`.
    pub name: String,
    pub strip_type: i32,
    pub flag: i32,
    pub channel: i32,
    pub start: f32,
    pub startofs: f32,
    pub endofs: f32,
    pub len: i32,
    pub anim_startofs: i32,
    pub anim_endofs: i32,
    pub speed_factor: f32,
    pub blend_opacity: f32,
    pub color_tag: i32,
    pub scene: Option<String>,
    pub scene_view_layers: Vec<String>,
    pub scene_view_layer_name: Option<String>,
    pub input1: Option<String>,
    pub input2: Option<String>,
    pub children: Vec<Strip>,
    pub modifiers: Vec<StripModifier>,
    pub elements: Vec<String>,
    pub retiming_keys: Vec<i32>,
    pub dirpath: String,
    pub filename: String,
    pub text: String,
    pub text_cursor_offset: usize,
    pub text_selection: (usize, usize),
    pub single_image: bool,
    pub retimable: bool,
    pub use_proxy: bool,
    pub media_playback_rate: f32,
    pub transform_id: u64,
    pub crop_id: u64,
    pub proxy_id: u64,
    pub events: Vec<SeqEvent>,
}

impl Default for Strip {
    fn default() -> Self {
        Self {
            name: "SEStrip".into(), strip_type: strip_type::IMAGE, flag: 0, channel: 1,
            start: 0.0, startofs: 0.0, endofs: 0.0, len: 0, anim_startofs: 0, anim_endofs: 0,
            speed_factor: 1.0, blend_opacity: 100.0, color_tag: 0, scene: None,
            scene_view_layers: Vec::new(), scene_view_layer_name: None, input1: None,
            input2: None, children: Vec::new(), modifiers: Vec::new(), elements: Vec::new(),
            retiming_keys: Vec::new(), dirpath: String::new(), filename: String::new(),
            text: String::new(), text_cursor_offset: 0, text_selection: (0, 0),
            single_image: false, retimable: true, use_proxy: false, media_playback_rate: 0.0,
            transform_id: 0, crop_id: 0, proxy_id: 0, events: Vec::new(),
        }
    }
}

impl Strip {
    pub fn display_name(&self) -> &str {
        self.name.get(2..).unwrap_or("")
    }
    pub fn content_start(&self) -> f32 {
        self.start
    }
    pub fn content_duration(&self) -> i32 {
        if self.speed_factor == 0.0 { self.len } else { (self.len as f32 / self.speed_factor).round() as i32 }
    }
    pub fn content_end(&self) -> f32 {
        self.start + self.content_duration() as f32
    }
    pub fn source_duration(&self) -> i32 {
        self.len
    }
    pub fn left_handle(&self) -> i32 {
        (self.start + self.startofs) as i32
    }
    pub fn right_handle(&self) -> i32 {
        (self.content_end() - self.endofs) as i32
    }
    pub fn end_offset(&self) -> f32 {
        self.endofs
    }
    pub fn duration(&self) -> i32 {
        self.right_handle() - self.left_handle()
    }
    pub fn is_effect_with_inputs(&self) -> bool {
        effect_num_inputs(self.strip_type) != 0
    }
    fn frame_change_update(&mut self) {
        self.events.push(SeqEvent::ShuffleVertical { channel_delta: 1 });
        if self.strip_type == strip_type::SOUND {
            self.events.push(SeqEvent::SequencerStripsTag);
        }
    }
    pub fn set_left_handle(&mut self, value: i32) {
        self.startofs = value as f32 - self.start;
        self.frame_change_update();
        self.events.push(SeqEvent::CacheInvalidateFinal);
    }
    pub fn set_right_handle(&mut self, value: i32) {
        self.endofs = self.content_end() - value as f32;
        self.frame_change_update();
        self.events.push(SeqEvent::CacheInvalidateFinal);
    }
    pub fn set_duration(&mut self, value: i32) {
        let target = self.left_handle() + value;
        self.set_right_handle(target);
    }
    /// `rna_Strip_content_start_set`: translate the whole strip.
    pub fn set_content_start(&mut self, value: f32) {
        self.start = value;
        self.frame_change_update();
        self.events.push(SeqEvent::CacheInvalidateFinal);
    }
    pub fn set_left_handle_offset(&mut self, value: f32) {
        self.events.push(SeqEvent::CacheInvalidateFinal);
        self.startofs = value;
    }
    pub fn set_right_handle_offset(&mut self, value: f32) {
        self.events.push(SeqEvent::CacheInvalidateFinal);
        self.endofs = value;
    }
    fn content_trim_max(&self, anim_offset: i32) -> i32 {
        self.source_duration() + anim_offset
            - (self.startofs as i32).max(0)
            - (self.end_offset() as i32).max(0)
            - 1
    }
    pub fn set_content_trim_start(&mut self, value: i32) {
        let value = value.clamp(0, self.content_trim_max(self.anim_startofs).max(0));
        self.start += (value - self.anim_startofs) as f32;
        self.anim_startofs = value;
        self.frame_change_update();
    }
    pub fn set_content_trim_end(&mut self, value: i32) {
        self.anim_endofs = value.clamp(0, self.content_trim_max(self.anim_endofs).max(0));
        self.frame_change_update();
    }
    pub fn content_trim_start_range(&self) -> (i32, i32) {
        (0, self.content_trim_max(self.anim_startofs))
    }
    pub fn content_trim_end_range(&self) -> (i32, i32) {
        (0, self.content_trim_max(self.anim_endofs))
    }
    /// (min, max, softmin, softmax) tuples mirroring the range callbacks.
    pub fn left_handle_range(&self) -> (i32, i32, i32) {
        let softmin = if self.single_image { i32::MIN } else { self.content_start() as i32 };
        (i32::MIN, self.right_handle() - 1, softmin)
    }
    pub fn right_handle_range(&self) -> (i32, i32, i32) {
        let softmax = if self.single_image { i32::MAX } else { self.content_end() as i32 };
        (self.left_handle() + 1, i32::MAX, softmax)
    }
    pub fn duration_range(&self) -> (i32, i32, i32) {
        (1, i32::MAX, self.content_duration() - self.startofs as i32)
    }
    pub fn left_handle_offset_range(&self) -> (f32, f32) {
        (i32::MIN as f32, (self.source_duration() as f32 - self.end_offset() - 1.0))
    }
    pub fn right_handle_offset_range(&self) -> (f32, f32) {
        (i32::MIN as f32, (self.source_duration() as f32 - self.startofs - 1.0))
    }
    pub fn default_duration(&self, scene_fps: f32) -> i32 {
        if self.single_image { default_strip_length(scene_fps) } else { self.content_duration() }
    }
    pub fn left_handle_default(&self) -> i32 {
        self.content_start() as i32
    }
    pub fn right_handle_default(&self, scene_fps: f32) -> i32 {
        self.content_start() as i32 + self.default_duration(scene_fps)
    }
    /// Editable callbacks: effect inputs lock timing; retiming is gated.
    pub fn time_editable(&self) -> bool {
        !self.is_effect_with_inputs()
    }
    pub fn retiming_editable(&self) -> bool {
        self.retimable
    }
    pub fn set_channel(&mut self, value: i32) {
        let delta = if value >= self.channel { 1 } else { -1 };
        self.channel = value.clamp(1, MAX_CHANNELS);
        self.events.push(SeqEvent::ShuffleVertical { channel_delta: delta });
        self.events.push(SeqEvent::CacheInvalidateFinal);
    }
    /// Lock comes from the strip flag or a locked channel.
    pub fn is_locked(&self, channel_locked: bool, lock_flag: i32) -> bool {
        channel_locked || self.flag & lock_flag != 0
    }
    pub fn set_use_proxy(&mut self, value: bool) {
        self.use_proxy = value;
    }
    pub fn opacity(&self) -> f32 {
        self.blend_opacity / 100.0
    }
    pub fn set_opacity(&mut self, value: f32) {
        self.blend_opacity = value.clamp(0.0, 1.0) * 100.0;
    }
    pub fn set_color_tag(&mut self, value: i32) {
        self.color_tag = value;
    }
    /// `rna_Strip_name_set` (uniqueness handled by the caller-supplied list).
    pub fn set_name(&mut self, value: &str, siblings: &[String]) {
        self.events.push(SeqEvent::PrefetchStop);
        let old_name = self.display_name().to_string();
        let mut candidate = value.to_string();
        if siblings.iter().any(|s| s == &candidate) {
            for i in 1..1000 {
                let next = format!("{value}.{i:03}");
                if !siblings.iter().any(|s| s == &next) {
                    candidate = next;
                    break;
                }
            }
        }
        self.name = format!("SE{candidate}");
        self.events.push(SeqEvent::AnimPathFix { old_name, new_name: candidate });
    }
    pub fn path(&self) -> String {
        format!("sequence_editor.strips_all[\"{}\"]", escape_name(self.display_name()))
    }
    pub fn set_text(&mut self, value: &str) {
        self.text = value.to_string();
        self.text_cursor_offset = value.chars().count();
        self.text_selection = (0, 0);
    }
    pub fn text_length(&self) -> usize {
        self.text.len()
    }
    pub fn filepath(&self) -> String {
        join_path(&self.dirpath, &self.filename)
    }
    pub fn set_filepath(&mut self, value: &str) {
        let (dir, file) = split_dir_file(value);
        self.dirpath = dir;
        self.filename = file;
    }
    pub fn input_count(&self) -> i32 {
        effect_num_inputs(self.strip_type)
    }
    /// Input assignment with the recursion guard, by strip name.
    pub fn set_input(&mut self, input_num: i32, input: Option<&str>, creates_loop: bool) -> Result<(), &'static str> {
        if creates_loop {
            return Err("Cannot reassign inputs: recursion detected");
        }
        match input_num {
            1 => self.input1 = input.map(str::to_string),
            2 => self.input2 = input.map(str::to_string),
            _ => {}
        }
        self.events.push(SeqEvent::LookupInvalidate);
        Ok(())
    }
    // -- update callbacks -------------------------------------------------
    pub fn invalidate_raw_update(&mut self) {
        self.events.push(SeqEvent::CacheInvalidateRaw);
        self.events.push(SeqEvent::TemporaryFrameTag);
    }
    pub fn invalidate_preprocessed_update(&mut self) {
        self.events.push(SeqEvent::CacheInvalidateFinal);
        self.events.push(SeqEvent::TemporaryFrameTag);
    }
    pub fn mute_update(&mut self) {
        self.events.push(SeqEvent::SceneSyncStrip);
        self.invalidate_raw_update();
    }
    pub fn scene_sync_update(&mut self) {
        self.events.push(SeqEvent::SceneSyncStrip);
        self.invalidate_raw_update();
        self.events.push(SeqEvent::AudioTag);
        self.events.push(SeqEvent::SequencerStripsTag);
        self.events.push(SeqEvent::RelationsTag);
    }
    pub fn use_strip_update(&mut self) {
        self.invalidate_raw_update();
        if self.scene.is_some() {
            self.events.push(SeqEvent::SyncToEvalTag);
        }
        self.events.push(SeqEvent::SequencerStripsTag);
        self.events.push(SeqEvent::RelationsTag);
    }
    pub fn views_format_update(&mut self) {
        if self.strip_type == strip_type::MOVIE {
            self.events.push(SeqEvent::MovieMetadataInvalidate);
        }
        self.invalidate_raw_update();
    }
    pub fn audio_update(&mut self) {
        self.events.push(SeqEvent::SequencerStripsTag);
        self.events.push(SeqEvent::AudioTag);
    }
    pub fn sound_update(&mut self) {
        self.audio_update();
        self.events.push(SeqEvent::RelationsTag);
    }
    pub fn reopen_files_update(&mut self) {
        self.events.push(SeqEvent::FreeImbuf);
        self.invalidate_raw_update();
        if self.strip_type == strip_type::SOUND {
            self.events.push(SeqEvent::SoundBoundsUpdate);
        }
    }
    pub fn filepath_update(&mut self) {
        self.events.push(SeqEvent::ReloadNewFile);
        self.invalidate_raw_update();
    }
    /// Pan soft range widens for surround audio.
    pub fn pan_range(audio_channels: i32) -> (f32, f32, f32, f32) {
        let softmax = 1.0 + if audio_channels > 2 { 1.0 } else { 0.0 };
        (-f32::MAX, f32::MAX, -softmax, softmax)
    }
    pub fn fps(&self) -> f32 {
        self.media_playback_rate
    }
    // -- scene strip ------------------------------------------------------
    pub fn set_scene(&mut self, scene: Option<&str>, default_view_layer: Option<&str>) {
        if self.scene.as_deref() == scene {
            return;
        }
        self.scene = scene.map(str::to_string);
        self.scene_view_layer_name = if scene.is_some() {
            default_view_layer.map(str::to_string)
        } else {
            None
        };
    }
    pub fn view_layer(&self) -> Option<&str> {
        self.scene.as_ref()?;
        if let Some(name) = &self.scene_view_layer_name {
            if self.scene_view_layers.iter().any(|v| v == name) {
                return Some(name);
            }
        }
        self.scene_view_layers.first().map(String::as_str)
    }
    pub fn view_layer_poll(&self, owner_scene: Option<&str>, view_layer: Option<&str>) -> bool {
        let (Some(scene), Some(layer)) = (&self.scene, view_layer) else { return false };
        if let Some(owner) = owner_scene {
            if owner != scene {
                return false;
            }
        }
        self.scene_view_layers.iter().any(|v| v == layer)
    }
    pub fn set_view_layer(&mut self, owner_scene: Option<&str>, view_layer: Option<&str>) {
        if self.scene.is_none() {
            return;
        }
        match view_layer {
            None => {
                self.scene_view_layer_name = self.scene_view_layers.first().cloned();
            }
            Some(layer) => {
                if self.view_layer_poll(owner_scene, Some(layer)) {
                    self.scene_view_layer_name = Some(layer.to_string());
                }
            }
        }
    }
    // -- modifiers --------------------------------------------------------
    pub fn active_modifier(&self) -> Option<&StripModifier> {
        self.modifiers.iter().find(|m| m.flag & STRIP_MODIFIER_FLAG_ACTIVE != 0)
    }
    pub fn set_active_modifier(&mut self, name: Option<&str>) -> Result<(), String> {
        self.events.push(SeqEvent::SequencerNotifier);
        let Some(name) = name else {
            for modifier in &mut self.modifiers {
                modifier.flag &= !STRIP_MODIFIER_FLAG_ACTIVE;
            }
            return Ok(());
        };
        if !self.modifiers.iter().any(|m| m.name == name) {
            return Err(format!("Modifier \"{name}\" is not in the strip's modifier list"));
        }
        for modifier in &mut self.modifiers {
            if modifier.name == name {
                modifier.flag |= STRIP_MODIFIER_FLAG_ACTIVE;
            } else {
                modifier.flag &= !STRIP_MODIFIER_FLAG_ACTIVE;
            }
        }
        Ok(())
    }
    pub fn supports_modifiers(&self) -> bool {
        self.strip_type != strip_type::SOUND
    }
    pub fn modifier_new(&mut self, name: &str, modifier_type: i32, supported: bool) -> Result<usize, &'static str> {
        if !supported {
            return Err("Strip type does not support modifiers");
        }
        self.modifiers.push(StripModifier {
            name: name.to_string(), modifier_type, ..StripModifier::default()
        });
        self.events.push(SeqEvent::CacheInvalidateFinal);
        self.events.push(SeqEvent::SequencerNotifier);
        Ok(self.modifiers.len() - 1)
    }
    pub fn modifier_remove(&mut self, name: &str) -> Result<(), &'static str> {
        let Some(index) = self.modifiers.iter().position(|m| m.name == name) else {
            return Err("Modifier was not found in the stack");
        };
        self.modifiers.remove(index);
        self.events.push(SeqEvent::CacheInvalidateFinal);
        self.events.push(SeqEvent::SequencerNotifier);
        Ok(())
    }
    pub fn modifier_clear(&mut self) {
        self.modifiers.clear();
        self.events.push(SeqEvent::CacheInvalidateFinal);
        self.events.push(SeqEvent::SequencerNotifier);
    }
}

/// Default length for single-image strips: one second of frames.
pub fn default_strip_length(scene_fps: f32) -> i32 {
    scene_fps.round().max(1.0) as i32
}

pub fn escape_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn split_dir_file(path: &str) -> (String, String) {
    match path.rfind('/') {
        Some(index) => (path[..=index].to_string(), path[index + 1..].to_string()),
        None => (String::new(), path.to_string()),
    }
}

pub fn join_path(dir: &str, file: &str) -> String {
    if dir.is_empty() || dir.ends_with('/') {
        format!("{dir}{file}")
    } else {
        format!("{dir}/{file}")
    }
}

/// Flatten a sequence base depth-first (`strips_all` iterator order).
pub fn strips_all<'a>(seqbase: &'a [Strip], out: &mut Vec<&'a Strip>) {
    for strip in seqbase {
        out.push(strip);
        if strip.strip_type == strip_type::META {
            strips_all(&strip.children, out);
        }
    }
}

pub fn lookup_strip_by_name<'a>(seqbase: &'a [Strip], name: &str) -> Option<&'a Strip> {
    let mut all = Vec::new();
    strips_all(seqbase, &mut all);
    all.into_iter().find(|s| s.display_name() == name)
}

/// Search helpers mirroring the `strip_get_by_*` family.
pub fn strip_by_transform<'a>(seqbase: &'a [Strip], transform_id: u64) -> Option<&'a Strip> {
    let mut all = Vec::new();
    strips_all(seqbase, &mut all);
    all.into_iter().find(|s| s.transform_id == transform_id && transform_id != 0)
}
pub fn strip_by_crop<'a>(seqbase: &'a [Strip], crop_id: u64) -> Option<&'a Strip> {
    let mut all = Vec::new();
    strips_all(seqbase, &mut all);
    all.into_iter().find(|s| s.crop_id == crop_id && crop_id != 0)
}
pub fn strip_by_proxy<'a>(seqbase: &'a [Strip], proxy_id: u64) -> Option<&'a Strip> {
    let mut all = Vec::new();
    strips_all(seqbase, &mut all);
    all.into_iter().find(|s| s.proxy_id == proxy_id && proxy_id != 0)
}
pub fn strip_by_modifier<'a>(seqbase: &'a [Strip], modifier_name: &str) -> Option<&'a Strip> {
    let mut all = Vec::new();
    strips_all(seqbase, &mut all);
    all.into_iter().find(|s| s.modifiers.iter().any(|m| m.name == modifier_name))
}

pub fn transform_path(strip: Option<&Strip>) -> String {
    match strip {
        Some(s) => format!("sequence_editor.strips_all[\"{}\"].transform", escape_name(s.display_name())),
        None => String::new(),
    }
}
pub fn crop_path(strip: Option<&Strip>) -> String {
    match strip {
        Some(s) => format!("sequence_editor.strips_all[\"{}\"].crop", escape_name(s.display_name())),
        None => String::new(),
    }
}
pub fn modifier_path(strip: Option<&Strip>, modifier_name: &str) -> String {
    match strip {
        Some(s) => format!(
            "sequence_editor.strips_all[\"{}\"].modifiers[\"{}\"]",
            escape_name(s.display_name()),
            escape_name(modifier_name)
        ),
        None => String::new(),
    }
}
pub fn color_balance_path(strip: Option<&Strip>, modifier_name: Option<&str>) -> String {
    let Some(s) = strip else { return String::new() };
    match modifier_name {
        None => format!("sequence_editor.strips_all[\"{}\"].color_balance", escape_name(s.display_name())),
        Some(m) => format!(
            "sequence_editor.strips_all[\"{}\"].modifiers[\"{}\"].color_balance",
            escape_name(s.display_name()),
            escape_name(m)
        ),
    }
}
pub fn retiming_key_path(strip: Option<&Strip>, key_index: usize) -> String {
    match strip {
        Some(s) => format!(
            "sequence_editor.strips_all[\"{}\"].retiming_keys[{}]",
            escape_name(s.display_name()),
            key_index
        ),
        None => String::new(),
    }
}

/// Sequence editor overlay frame state and its lock conversion.
#[derive(Debug, Clone, Default)]
pub struct SequenceEditor {
    pub overlay_frame_flag: i32,
    pub overlay_frame_abs: i32,
    pub overlay_frame_ofs: i32,
    pub events: Vec<SeqEvent>,
}

impl SequenceEditor {
    pub fn path() -> &'static str {
        "sequence_editor"
    }
    pub fn set_overlay_lock(&mut self, current_frame: i32, value: bool) {
        let absolute = self.overlay_frame_flag & SEQ_EDIT_OVERLAY_FRAME_ABS != 0;
        if !absolute && value {
            self.overlay_frame_abs = current_frame + self.overlay_frame_ofs;
            self.overlay_frame_flag |= SEQ_EDIT_OVERLAY_FRAME_ABS;
        } else if absolute && !value {
            self.overlay_frame_ofs = self.overlay_frame_abs - current_frame;
            self.overlay_frame_flag &= !SEQ_EDIT_OVERLAY_FRAME_ABS;
        }
    }
    pub fn overlay_frame(&self, current_frame: i32) -> i32 {
        if self.overlay_frame_flag & SEQ_EDIT_OVERLAY_FRAME_ABS != 0 {
            self.overlay_frame_abs - current_frame
        } else {
            self.overlay_frame_ofs
        }
    }
    pub fn set_overlay_frame(&mut self, current_frame: i32, value: i32) {
        if self.overlay_frame_flag & SEQ_EDIT_OVERLAY_FRAME_ABS != 0 {
            self.overlay_frame_abs = current_frame + value;
        } else {
            self.overlay_frame_ofs = value;
        }
    }
    pub fn update_cache(&mut self) {
        self.events.push(SeqEvent::FreeImbuf);
        self.events.push(SeqEvent::CacheCleanup);
    }
    pub fn cache_settings_changed(&mut self) {
        self.events.push(SeqEvent::CacheSettingsChanged);
    }
    /// Cache sizes are reported in mebibytes.
    pub fn cache_size_mb(bytes: usize) -> i32 {
        (bytes / 1024 / 1024) as i32
    }
    /// `display_stack` validation.
    pub fn display_stack(strip: Option<&Strip>, in_seqbase: bool) -> Result<Vec<SeqEvent>, &'static str> {
        if let Some(strip) = strip {
            if strip.strip_type != strip_type::META && in_seqbase {
                return Err("Strip type must be 'META'");
            }
        }
        Ok(vec![SeqEvent::ActiveStripCleared, SeqEvent::SequencerNotifier])
    }
}

/// Modifier `is_active` setter: activating one clears the rest; clearing
/// through this setter is a no-op upstream.
pub fn modifier_set_is_active(modifiers: &mut [StripModifier], index: usize, value: bool) -> Vec<SeqEvent> {
    if !value || index >= modifiers.len() {
        return Vec::new();
    }
    for (i, modifier) in modifiers.iter_mut().enumerate() {
        if i == index {
            modifier.flag |= STRIP_MODIFIER_FLAG_ACTIVE;
        } else {
            modifier.flag &= !STRIP_MODIFIER_FLAG_ACTIVE;
        }
    }
    vec![SeqEvent::SequencerNotifier]
}

/// Pitch modifier conversions between ratio and semitones/cents.
#[derive(Debug, Clone)]
pub struct PitchModifier {
    pub mode: i32,
    pub semitones: i32,
    pub cents: i32,
    pub ratio: f64,
}

impl Default for PitchModifier {
    fn default() -> Self {
        Self { mode: PITCH_MODE_SEMITONES, semitones: 0, cents: 0, ratio: 1.0 }
    }
}

impl PitchModifier {
    pub fn semitones_update(&mut self) {
        if self.semitones >= 12 && self.cents > 0 {
            self.cents = 0;
        } else if self.semitones <= -12 && self.cents < 0 {
            self.cents = 0;
        }
    }
    pub fn mode_update(&mut self) {
        if self.mode == PITCH_MODE_SEMITONES {
            let total = 12.0 * self.ratio.log2();
            self.semitones = total.floor() as i32;
            self.cents = ((total - self.semitones as f64) * 100.0) as i32;
        } else if self.mode == PITCH_MODE_RATIO {
            self.ratio = 2f64.powf((self.semitones as f64 + self.cents as f64 / 100.0) / 12.0);
        }
    }
}

/// Mask-strip poll/set for modifiers.
pub fn modifier_other_strip_poll(owner_name: &str, candidate: &Strip) -> bool {
    owner_name != candidate.display_name() && candidate.strip_type != strip_type::SOUND
}
pub fn modifier_set_mask_strip(
    modifier: &mut StripModifier,
    target: Option<&str>,
    creates_loop: bool,
) -> Result<(), &'static str> {
    if target.is_some() && creates_loop {
        return Err("Recursion detected, cannot use this strip");
    }
    modifier.mask_strip = target.map(str::to_string);
    Ok(())
}

/// Separate a meta strip: children move out, the meta itself is removed.
pub fn separate_meta(seqbase: &mut Vec<Strip>, meta_name: &str) -> Result<(), &'static str> {
    let Some(index) = seqbase.iter().position(|s| s.display_name() == meta_name) else {
        return Err("Meta strip not found");
    };
    let meta = seqbase.remove(index);
    for (offset, child) in meta.children.into_iter().enumerate() {
        seqbase.insert(index + offset, child);
    }
    Ok(())
}

#[derive(Debug, Clone, Default)]
pub struct TimelineChannel {
    pub name: String,
    pub index: i32,
}

impl TimelineChannel {
    pub fn number(&self) -> i32 {
        self.index
    }
    pub fn set_name(&mut self, value: &str, siblings: &[String]) {
        let mut candidate = value.to_string();
        if siblings.iter().any(|s| s == &candidate) {
            for i in 1..1000 {
                let next = format!("{value}.{i:03}");
                if !siblings.iter().any(|s| s == &next) {
                    candidate = next;
                    break;
                }
            }
        }
        self.name = candidate;
    }
    pub fn path(&self, owner_strip: Option<&Strip>) -> String {
        match owner_strip {
            None => format!("sequence_editor.channels[\"{}\"]", escape_name(&self.name)),
            Some(owner) => format!(
                "sequence_editor.strips_all[\"{}\"].channels[\"{}\"]",
                escape_name(owner.display_name()),
                escape_name(&self.name)
            ),
        }
    }
}

/// Sound equalizer graph list (`graphics` collection add/clear).
#[derive(Debug, Clone, Default)]
pub struct SoundEqualizer {
    pub graphs: Vec<(f32, f32)>,
    pub events: Vec<SeqEvent>,
}

impl SoundEqualizer {
    pub fn curve_add(&mut self, min_freq: f32, max_freq: f32) -> usize {
        self.graphs.push((min_freq, max_freq));
        self.events.push(SeqEvent::SequencerNotifier);
        self.graphs.len() - 1
    }
    pub fn curve_clear(&mut self) {
        self.graphs.clear();
        self.events.push(SeqEvent::SequencerNotifier);
    }
}

/// Compositor node-group polls.
pub fn compositor_modifier_node_group_poll(
    is_compositor_tree: bool,
    asset_traits_flag: Option<i32>,
    strip_modifier_trait: i32,
) -> bool {
    if !is_compositor_tree {
        return false;
    }
    if let Some(flag) = asset_traits_flag {
        if flag & strip_modifier_trait == 0 {
            return false;
        }
    }
    true
}
pub fn compositor_effect_node_group_poll(is_compositor_tree: bool) -> bool {
    is_compositor_tree
}

/// Properties struct refinement for compositor effect/modifier data.
pub fn compositor_properties_refine(has_node_group: bool, empty_struct: &'static str, full_struct: &'static str) -> &'static str {
    if has_node_group { full_struct } else { empty_struct }
}

/// Color strip default size comes from the scene resolution.
pub fn color_strip_default_size(scene_width: i32, scene_height: i32) -> (i32, i32) {
    (scene_width, scene_height)
}

/// Movie strip reload outcome handling.
pub fn movie_reload_if_needed(has_reloaded: bool, can_produce_frames: bool) -> (bool, Vec<SeqEvent>) {
    let events = if has_reloaded && can_produce_frames {
        vec![SeqEvent::CacheInvalidateRaw, SeqEvent::SequencerStripsTag, SeqEvent::SequencerNotifier]
    } else {
        Vec::new()
    };
    (can_produce_frames, events)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Strip {
        Strip { start: 10.0, startofs: 2.0, endofs: 3.0, len: 20, ..Strip::default() }
    }

    #[test]
    fn timing_math() {
        let mut strip = sample();
        assert_eq!(strip.left_handle(), 12);
        assert_eq!(strip.right_handle(), 27);
        assert_eq!(strip.duration(), 15);
        strip.set_duration(10);
        assert_eq!(strip.right_handle(), 22);
        strip.set_left_handle(10);
        assert_eq!(strip.startofs, 0.0);
        assert_eq!(strip.left_handle_range().1, strip.right_handle() - 1);
    }

    #[test]
    fn trim_and_opacity() {
        let mut strip = sample();
        strip.set_content_trim_start(5);
        assert_eq!(strip.anim_startofs, 5);
        assert_eq!(strip.start, 15.0);
        strip.set_opacity(1.5);
        assert_eq!(strip.opacity(), 1.0);
        strip.set_opacity(0.25);
        assert_eq!(strip.blend_opacity, 25.0);
    }

    #[test]
    fn refine_and_inputs() {
        assert_eq!(strip_refine(strip_type::MOVIE), "MovieStrip");
        assert_eq!(strip_refine(999), "Strip");
        assert_eq!(effect_num_inputs(strip_type::CROSS), 2);
        assert_eq!(effect_num_inputs(strip_type::COLOR), 0);
        assert!(!sample().time_editable() == false);
    }

    #[test]
    fn overlay_lock_conversion() {
        let mut editor = SequenceEditor { overlay_frame_ofs: 5, ..Default::default() };
        editor.set_overlay_lock(100, true);
        assert_eq!(editor.overlay_frame_abs, 105);
        assert_eq!(editor.overlay_frame(110), -5);
        editor.set_overlay_lock(110, false);
        assert_eq!(editor.overlay_frame_ofs, -5);
    }

    #[test]
    fn pitch_conversions() {
        let mut pitch = PitchModifier { mode: PITCH_MODE_SEMITONES, ratio: 2.0, ..Default::default() };
        pitch.mode_update();
        assert_eq!(pitch.semitones, 12);
        assert_eq!(pitch.cents, 0);
        pitch.mode = PITCH_MODE_RATIO;
        pitch.semitones = 12;
        pitch.mode_update();
        assert!((pitch.ratio - 2.0).abs() < 1e-9);
        let mut clamped = PitchModifier { semitones: 12, cents: 50, ..Default::default() };
        clamped.semitones_update();
        assert_eq!(clamped.cents, 0);
    }

    #[test]
    fn meta_flatten_and_separate() {
        let mut meta = Strip { name: "SEMeta".into(), strip_type: strip_type::META, ..Strip::default() };
        meta.children.push(Strip { name: "SEChild".into(), ..Strip::default() });
        let mut seqbase = vec![meta];
        let mut all = Vec::new();
        strips_all(&seqbase, &mut all);
        assert_eq!(all.len(), 2);
        assert_eq!(lookup_strip_by_name(&seqbase, "Child").unwrap().display_name(), "Child");
        separate_meta(&mut seqbase, "Meta").unwrap();
        assert_eq!(seqbase.len(), 1);
        assert_eq!(seqbase[0].display_name(), "Child");
    }

    #[test]
    fn metadata_present() {
        assert!(find_struct("Strip").is_some());
        assert!(find_property("Strip", "frame_final_duration").is_some());
        assert_eq!(enum_by_identifier(STRIP_TYPE_ITEMS, "MOVIE").unwrap().value, 3);
        assert!(!EFFECT_STRIPS.is_empty());
    }
}
