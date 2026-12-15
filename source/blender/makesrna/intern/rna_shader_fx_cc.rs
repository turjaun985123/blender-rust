//! Port of `source/blender/makesrna/intern/rna_shader_fx.cc`.
//!
//! Struct/property/function definitions and enum tables are transcribed
//! from the upstream builder calls; runtime accessors are implemented
//! over local stand-in types in the second half of the file.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_shader_fx.cc";
pub const ORIGINAL_LINES: usize = 775;
pub const STATUS: &str = "written-partial: depsgraph tagging, WM notifier and animation/dynamic-override path fixing on rename recorded as events; name uniquification modelled locally";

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

/// Enum items from `rna_enum_object_shaderfx_type_items_data`.
pub const RNA_ENUM_OBJECT_SHADERFX_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 1, identifier: "FX_BLUR", icon: "ICON_SHADERFX", name: "Blur", description: "Apply Gaussian Blur to object" },
    EnumItem { value: 8, identifier: "FX_COLORIZE", icon: "ICON_SHADERFX", name: "Colorize", description: "Apply different tint effects" },
    EnumItem { value: 2, identifier: "FX_FLIP", icon: "ICON_SHADERFX", name: "Flip", description: "Flip image" },
    EnumItem { value: 10, identifier: "FX_GLOW", icon: "ICON_SHADERFX", name: "Glow", description: "Create a glow effect" },
    EnumItem { value: 4, identifier: "FX_PIXEL", icon: "ICON_SHADERFX", name: "Pixelate", description: "Pixelate image" },
    EnumItem { value: 7, identifier: "FX_RIM", icon: "ICON_SHADERFX", name: "Rim", description: "Add a rim to the image" },
    EnumItem { value: 9, identifier: "FX_SHADOW", icon: "ICON_SHADERFX", name: "Shadow", description: "Create a shadow effect" },
    EnumItem { value: 5, identifier: "FX_SWIRL", icon: "ICON_SHADERFX", name: "Swirl", description: "Create a rotation distortion" },
    EnumItem { value: 6, identifier: "FX_WAVE", icon: "ICON_SHADERFX", name: "Wave Distortion", description: "Apply sinusoidal deformation" },
];

/// Enum items from `rna_enum_shaderfx_rim_modes_items`.
pub const RNA_ENUM_SHADERFX_RIM_MODES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "NORMAL", icon: "0", name: "Regular", description: "" },
    EnumItem { value: 1, identifier: "OVERLAY", icon: "0", name: "Overlay", description: "" },
    EnumItem { value: 2, identifier: "ADD", icon: "0", name: "Add", description: "" },
    EnumItem { value: 3, identifier: "SUBTRACT", icon: "0", name: "Subtract", description: "" },
    EnumItem { value: 4, identifier: "MULTIPLY", icon: "0", name: "Multiply", description: "" },
    EnumItem { value: 5, identifier: "DIVIDE", icon: "0", name: "Divide", description: "" },
];

/// Enum items from `rna_enum_shaderfx_glow_modes_items`.
pub const RNA_ENUM_SHADERFX_GLOW_MODES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "LUMINANCE", icon: "0", name: "Luminance", description: "" },
    EnumItem { value: 1, identifier: "COLOR", icon: "0", name: "Color", description: "" },
];

/// Enum items from `rna_enum_shaderfx_colorize_modes_items`.
pub const RNA_ENUM_SHADERFX_COLORIZE_MODES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "GRAYSCALE", icon: "0", name: "Gray Scale", description: "" },
    EnumItem { value: 1, identifier: "SEPIA", icon: "0", name: "Sepia", description: "" },
    EnumItem { value: 2, identifier: "DUOTONE", icon: "0", name: "Duotone", description: "" },
    EnumItem { value: 4, identifier: "TRANSPARENT", icon: "0", name: "Transparent", description: "" },
    EnumItem { value: 3, identifier: "CUSTOM", icon: "0", name: "Custom", description: "" },
];

/// Enum items from `rna_enum_glow_blend_modes_items`.
pub const RNA_ENUM_GLOW_BLEND_MODES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "REGULAR", icon: "0", name: "Regular", description: "" },
    EnumItem { value: 2, identifier: "ADD", icon: "0", name: "Add", description: "" },
    EnumItem { value: 3, identifier: "SUBTRACT", icon: "0", name: "Subtract", description: "" },
    EnumItem { value: 4, identifier: "MULTIPLY", icon: "0", name: "Multiply", description: "" },
    EnumItem { value: 5, identifier: "DIVIDE", icon: "0", name: "Divide", description: "" },
];

/// Enum items from `prop_shaderfx_wave_type_items`.
pub const PROP_SHADERFX_WAVE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "HORIZONTAL", icon: "0", name: "Horizontal", description: "" },
    EnumItem { value: 1, identifier: "VERTICAL", icon: "0", name: "Vertical", description: "" },
];

/// Enum items from `prop_shaderfx_shadow_type_items`.
pub const PROP_SHADERFX_SHADOW_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "HORIZONTAL", icon: "0", name: "Horizontal", description: "" },
    EnumItem { value: 1, identifier: "VERTICAL", icon: "0", name: "Vertical", description: "" },
];

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "ShaderFxBlur", base: "ShaderFx", label: "Gaussian Blur Effect", description: "Gaussian Blur effect", sdna: "\"BlurShaderFxData\"", options: "icon(ICON_SHADERFX)" },
    StructDef { name: "ShaderFxColorize", base: "ShaderFx", label: "Colorize Effect", description: "Colorize effect", sdna: "\"ColorizeShaderFxData\"", options: "icon(ICON_SHADERFX)" },
    StructDef { name: "ShaderFxWave", base: "ShaderFx", label: "Wave Deformation Effect", description: "Wave Deformation effect", sdna: "\"WaveShaderFxData\"", options: "icon(ICON_SHADERFX)" },
    StructDef { name: "ShaderFxPixel", base: "ShaderFx", label: "Pixelate Effect", description: "Pixelate effect", sdna: "\"PixelShaderFxData\"", options: "icon(ICON_SHADERFX)" },
    StructDef { name: "ShaderFxRim", base: "ShaderFx", label: "Rim Effect", description: "Rim effect", sdna: "\"RimShaderFxData\"", options: "icon(ICON_SHADERFX)" },
    StructDef { name: "ShaderFxShadow", base: "ShaderFx", label: "Shadow Effect", description: "Shadow effect", sdna: "\"ShadowShaderFxData\"", options: "icon(ICON_SHADERFX)" },
    StructDef { name: "ShaderFxGlow", base: "ShaderFx", label: "Glow Effect", description: "Glow effect", sdna: "\"GlowShaderFxData\"", options: "icon(ICON_SHADERFX)" },
    StructDef { name: "ShaderFxSwirl", base: "ShaderFx", label: "Swirl Effect", description: "Swirl effect", sdna: "\"SwirlShaderFxData\"", options: "icon(ICON_SHADERFX)" },
    StructDef { name: "ShaderFxFlip", base: "ShaderFx", label: "Flip Effect", description: "Flip effect", sdna: "\"FlipShaderFxData\"", options: "icon(ICON_SHADERFX)" },
    StructDef { name: "ShaderFx", base: "", label: "ShaderFx", description: "Effect affecting the Grease Pencil object", sdna: "\"ShaderFxData\"", options: "refine_func(\"rna_ShaderFx_refine\"); path_func(\"rna_ShaderFx_path\")" },
];

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { owner: "ShaderFxBlur", identifier: "size", kind: PropKind::FloatArray, subtype: "PROP_XYZ", array_len: "2", label: "Size", description: "Factor of Blur", sdna: "\"radius\"", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxBlur", identifier: "samples", kind: PropKind::Int, subtype: "", array_len: "", label: "Samples", description: "Number of Blur Samples (zero, disable blur)", sdna: "\"samples\"", range: Some((0.0, 32.0)), soft_range: None, step: "2", precision: "", default: "4", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxBlur", identifier: "rotation", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Rotation", description: "Rotation of the effect", sdna: "\"rotation\"", range: Some((-3.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxBlur", identifier: "use_dof_mode", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use as Depth Of Field", description: "Blur using camera depth of field", sdna: "\"flag\", FX_BLUR_DOF_MODE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxColorize", identifier: "factor", kind: PropKind::Float, subtype: "", array_len: "", label: "Factor", description: "Mix factor", sdna: "\"factor\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxColorize", identifier: "low_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR", array_len: "4", label: "Low Color", description: "First color used for effect", sdna: "\"low_color\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxColorize", identifier: "high_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR", array_len: "4", label: "High Color", description: "Second color used for effect", sdna: "\"high_color\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxColorize", identifier: "mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Mode", description: "Effect mode", sdna: "\"mode\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "rna_enum_shaderfx_colorize_modes_items", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxWave", identifier: "orientation", kind: PropKind::Enum, subtype: "", array_len: "", label: "Orientation", description: "Direction of the wave", sdna: "\"orientation\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "prop_shaderfx_wave_type_items", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxWave", identifier: "amplitude", kind: PropKind::Float, subtype: "", array_len: "", label: "Amplitude", description: "Amplitude of Wave", sdna: "\"amplitude\"", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxWave", identifier: "period", kind: PropKind::Float, subtype: "", array_len: "", label: "Period", description: "Period of Wave", sdna: "\"period\"", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxWave", identifier: "phase", kind: PropKind::Float, subtype: "", array_len: "", label: "Phase", description: "Phase Shift of Wave", sdna: "\"phase\"", range: Some((-3.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxPixel", identifier: "size", kind: PropKind::IntArray, subtype: "PROP_PIXEL", array_len: "2", label: "Size", description: "Pixel size", sdna: "\"size\"", range: Some((1.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxPixel", identifier: "use_antialiasing", kind: PropKind::Bool, subtype: "", array_len: "", label: "Antialiasing", description: "Antialias pixels", sdna: "\"flag\", FX_PIXEL_FILTER_NEAREST", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"flag\", FX_PIXEL_FILTER_NEAREST)" },
    PropertyDef { owner: "ShaderFxRim", identifier: "offset", kind: PropKind::IntArray, subtype: "PROP_PIXEL", array_len: "2", label: "Offset", description: "Offset of the rim", sdna: "\"offset\"", range: Some((1.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxRim", identifier: "rim_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR", array_len: "3", label: "Rim Color", description: "Color used for Rim", sdna: "\"rim_rgb\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxRim", identifier: "mask_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR", array_len: "3", label: "Mask Color", description: "Color that must be kept", sdna: "\"mask_rgb\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxRim", identifier: "mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Mode", description: "Blend mode", sdna: "\"mode\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "rna_enum_shaderfx_rim_modes_items", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxRim", identifier: "blur", kind: PropKind::IntArray, subtype: "PROP_PIXEL", array_len: "2", label: "Blur", description: "Number of pixels for blurring rim (set to 0 to disable)", sdna: "\"blur\"", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxRim", identifier: "samples", kind: PropKind::Int, subtype: "", array_len: "", label: "Samples", description: "Number of Blur Samples (zero, disable blur)", sdna: "\"samples\"", range: Some((0.0, 32.0)), soft_range: None, step: "2", precision: "", default: "4", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "object", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Object", description: "Object to determine center of rotation", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_ShaderFx_dependency_update\"", funcs: "nullptr, \"rna_ShadowShaderFx_object_set\"", items: "", struct_type: "", options: "editable(); id_self_check()" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "offset", kind: PropKind::IntArray, subtype: "PROP_PIXEL", array_len: "2", label: "Offset", description: "Offset of the shadow", sdna: "\"offset\"", range: Some((1.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "scale", kind: PropKind::FloatArray, subtype: "PROP_XYZ", array_len: "2", label: "Scale", description: "Scale of the shadow", sdna: "\"scale\"", range: Some((-3.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "shadow_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR", array_len: "4", label: "Shadow Color", description: "Color used for Shadow", sdna: "\"shadow_rgba\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "orientation", kind: PropKind::Enum, subtype: "", array_len: "", label: "Orientation", description: "Direction of the wave", sdna: "\"orientation\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "prop_shaderfx_shadow_type_items", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "amplitude", kind: PropKind::Float, subtype: "", array_len: "", label: "Amplitude", description: "Amplitude of Wave", sdna: "\"amplitude\"", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "period", kind: PropKind::Float, subtype: "", array_len: "", label: "Period", description: "Period of Wave", sdna: "\"period\"", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "phase", kind: PropKind::Float, subtype: "", array_len: "", label: "Phase", description: "Phase Shift of Wave", sdna: "\"phase\"", range: Some((-3.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "rotation", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Rotation", description: "Rotation around center or object", sdna: "\"rotation\"", range: None, soft_range: None, step: "5", precision: "2", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "range(DEG2RAD(-360), DEG2RAD(360))" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "blur", kind: PropKind::IntArray, subtype: "PROP_PIXEL", array_len: "2", label: "Blur", description: "Number of pixels for blurring shadow (set to 0 to disable)", sdna: "\"blur\"", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "samples", kind: PropKind::Int, subtype: "", array_len: "", label: "Samples", description: "Number of Blur Samples (zero, disable blur)", sdna: "\"samples\"", range: Some((0.0, 32.0)), soft_range: None, step: "2", precision: "", default: "4", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "use_object", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Object", description: "Use object as center of rotation", sdna: "\"flag\", FX_SHADOW_USE_OBJECT", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxShadow", identifier: "use_wave", kind: PropKind::Bool, subtype: "", array_len: "", label: "Wave", description: "Use wave effect", sdna: "\"flag\", FX_SHADOW_USE_WAVE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "glow_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR", array_len: "3", label: "Glow Color", description: "Color used for generated glow", sdna: "\"glow_color\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "opacity", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Opacity", description: "Effect Opacity", sdna: "\"glow_color[3]\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "select_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR", array_len: "3", label: "Select Color", description: "Color selected to apply glow", sdna: "\"select_color\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Mode", description: "Glow mode", sdna: "\"mode\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "rna_enum_shaderfx_glow_modes_items", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "threshold", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Threshold", description: "Limit to select color for glow effect", sdna: "\"threshold\"", range: Some((0.0, 1.0)), soft_range: None, step: "0.1f", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "size", kind: PropKind::FloatArray, subtype: "PROP_XYZ", array_len: "2", label: "Size", description: "Size of the effect", sdna: "\"blur\"", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "samples", kind: PropKind::Int, subtype: "", array_len: "", label: "Samples", description: "Number of Blur Samples", sdna: "\"samples\"", range: Some((1.0, 32.0)), soft_range: None, step: "2", precision: "", default: "4", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "use_glow_under", kind: PropKind::Bool, subtype: "", array_len: "", label: "Glow Under", description: "Glow only areas with alpha (not supported with Regular blend mode)", sdna: "\"flag\", FX_GLOW_USE_ALPHA", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "rotation", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Rotation", description: "Rotation of the effect", sdna: "\"rotation\"", range: Some((-3.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxGlow", identifier: "blend_mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Blend Mode", description: "Blend mode", sdna: "\"blend_mode\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "rna_enum_glow_blend_modes_items", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxSwirl", identifier: "radius", kind: PropKind::Int, subtype: "PROP_PIXEL", array_len: "", label: "Radius", description: "Radius to apply", sdna: "\"radius\"", range: Some((0.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxSwirl", identifier: "angle", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Angle", description: "Angle of rotation", sdna: "\"angle\"", range: None, soft_range: None, step: "5", precision: "2", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "range(DEG2RAD(-5 * 360), DEG2RAD(5 * 360))" },
    PropertyDef { owner: "ShaderFxSwirl", identifier: "use_transparent", kind: PropKind::Bool, subtype: "", array_len: "", label: "Transparent", description: "Make image transparent outside of radius", sdna: "\"flag\", FX_SWIRL_MAKE_TRANSPARENT", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxSwirl", identifier: "object", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Object", description: "Object to determine center location", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_ShaderFx_dependency_update\"", funcs: "nullptr, \"rna_SwirlShaderFx_object_set\"", items: "", struct_type: "", options: "editable(); id_self_check()" },
    PropertyDef { owner: "ShaderFxFlip", identifier: "use_flip_x", kind: PropKind::Bool, subtype: "", array_len: "", label: "Horizontal", description: "Flip image horizontally", sdna: "\"flag\", FX_FLIP_HORIZONTAL", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFxFlip", identifier: "use_flip_y", kind: PropKind::Bool, subtype: "", array_len: "", label: "Vertical", description: "Flip image vertically", sdna: "\"flag\", FX_FLIP_VERTICAL", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "" },
    PropertyDef { owner: "ShaderFx", identifier: "name", kind: PropKind::String, subtype: "", array_len: "", label: "Name", description: "Effect name", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX | NA_RENAME", funcs: "nullptr, nullptr, \"rna_ShaderFx_name_set\"", items: "", struct_type: "", options: "editable_func(\"rna_ID_owner_editable_if_in_bmain\"); name_property()" },
    PropertyDef { owner: "ShaderFx", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Type", description: "", sdna: "\"type\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "rna_enum_object_shaderfx_type_items", struct_type: "", options: "editable(false); translation_context(BLT_I18NCONTEXT_ID_ID)" },
    PropertyDef { owner: "ShaderFx", identifier: "show_viewport", kind: PropKind::Bool, subtype: "", array_len: "", label: "Realtime", description: "Display effect in viewport", sdna: "\"mode\", eShaderFxMode_Realtime", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "library_editable(); overridable_library(); icon(ICON_RESTRICT_VIEW_ON, 1)" },
    PropertyDef { owner: "ShaderFx", identifier: "show_render", kind: PropKind::Bool, subtype: "", array_len: "", label: "Render", description: "Use effect during render", sdna: "\"mode\", eShaderFxMode_Render", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX", funcs: "", items: "", struct_type: "", options: "overridable_library(); icon(ICON_RESTRICT_RENDER_ON, 1)" },
    PropertyDef { owner: "ShaderFx", identifier: "show_in_editmode", kind: PropKind::Bool, subtype: "", array_len: "", label: "Edit Mode", description: "Display effect in Edit mode", sdna: "\"mode\", eShaderFxMode_Editmode", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_SHADERFX, \"rna_ShaderFx_update\"", funcs: "", items: "", struct_type: "", options: "icon(ICON_EDITMODE_HLT)" },
    PropertyDef { owner: "ShaderFx", identifier: "show_expanded", kind: PropKind::Bool, subtype: "", array_len: "", label: "Expanded", description: "Set effect expansion in the user interface", sdna: "\"ui_expand_flag\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update(); overridable_library(); icon(ICON_RIGHTARROW, 1)" },
];

pub const FUNCTIONS: &[FunctionDef] = &[
];

// ---------------------------------------------------------------------------
// Local stand-in model + accessor logic ported from the runtime half.
// Depsgraph/notifier/animdata side effects are recorded as events.
// ---------------------------------------------------------------------------

pub const FX_NONE: i32 = 0;
pub const FX_BLUR: i32 = 1;
pub const FX_FLIP: i32 = 2;
pub const FX_PIXEL: i32 = 4;
pub const FX_SWIRL: i32 = 5;
pub const FX_WAVE: i32 = 6;
pub const FX_RIM: i32 = 7;
pub const FX_COLORIZE: i32 = 8;
pub const FX_SHADOW: i32 = 9;
pub const FX_GLOW: i32 = 10;
pub const NUM_SHADER_FX_TYPES: i32 = 11;
pub const OB_EMPTY: i32 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShaderFxEvent {
    GeometryTag,
    ShaderFxNotifier,
    RelationsTag,
    AnimPathFix { old_name: String, new_name: String },
}

/// `rna_ShaderFx_refine`: concrete struct name for an effect type.
pub fn shader_fx_refine(fx_type: i32) -> &'static str {
    match fx_type {
        FX_BLUR => "ShaderFxBlur",
        FX_COLORIZE => "ShaderFxColorize",
        FX_WAVE => "ShaderFxWave",
        FX_PIXEL => "ShaderFxPixel",
        FX_RIM => "ShaderFxRim",
        FX_SHADOW => "ShaderFxShadow",
        FX_SWIRL => "ShaderFxSwirl",
        FX_FLIP => "ShaderFxFlip",
        FX_GLOW => "ShaderFxGlow",
        _ => "ShaderFx",
    }
}

#[derive(Debug, Clone)]
pub struct ShaderFxData {
    pub fx_type: i32,
    pub name: String,
    /// Referenced object (shadow/swirl), as (id, object type).
    pub object: Option<(u64, i32)>,
    pub events: Vec<ShaderFxEvent>,
}

impl Default for ShaderFxData {
    fn default() -> Self {
        Self { fx_type: FX_NONE, name: String::new(), object: None, events: Vec::new() }
    }
}

impl ShaderFxData {
    /// `rna_ShaderFx_name_set`: rename, uniquify against siblings, and
    /// record the animation-path fix the real code performs.
    pub fn set_name(&mut self, value: &str, siblings: &[String], has_owner: bool) {
        let old_name = self.name.clone();
        self.name = value.to_string();
        if has_owner {
            self.name = unique_name(&self.name, siblings);
            self.events.push(ShaderFxEvent::AnimPathFix { old_name, new_name: self.name.clone() });
        }
    }
    /// `rna_ShaderFx_path`.
    pub fn path(&self) -> String {
        format!("shader_effects[\"{}\"]", escape_name(&self.name))
    }
    /// `rna_ShaderFx_update` / `rna_ShaderFx_dependency_update`.
    pub fn update(&mut self) {
        self.events.push(ShaderFxEvent::GeometryTag);
        self.events.push(ShaderFxEvent::ShaderFxNotifier);
    }
    pub fn dependency_update(&mut self) {
        self.update();
        self.events.push(ShaderFxEvent::RelationsTag);
    }
    /// `shaderfx_object_set`: refuse self-reference and wrong object types;
    /// `OB_EMPTY` as the required type accepts any object.
    pub fn set_object(&mut self, owner_id: Option<u64>, required_type: i32, value: Option<(u64, i32)>) {
        let is_self = matches!((owner_id, value), (Some(owner), Some((id, _))) if owner == id);
        if is_self {
            return;
        }
        let accepted = match value {
            None => true,
            Some((_, ob_type)) => required_type == OB_EMPTY || ob_type == required_type,
        };
        if accepted {
            self.object = value;
        }
    }
}

/// Make `name` unique against `siblings` by appending `.001`, `.002`, ...
pub fn unique_name(name: &str, siblings: &[String]) -> String {
    if !siblings.iter().any(|s| s == name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !siblings.iter().any(|s| s == &candidate) {
            return candidate;
        }
    }
    name.to_string()
}

/// Escape backslashes and quotes for an RNA path infix.
pub fn escape_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refine_mapping() {
        assert_eq!(shader_fx_refine(FX_BLUR), "ShaderFxBlur");
        assert_eq!(shader_fx_refine(FX_GLOW), "ShaderFxGlow");
        assert_eq!(shader_fx_refine(FX_NONE), "ShaderFx");
        assert_eq!(shader_fx_refine(99), "ShaderFx");
    }

    #[test]
    fn name_and_path() {
        let mut fx = ShaderFxData { name: "Blur".into(), ..Default::default() };
        fx.set_name("Glow", &["Glow".to_string()], true);
        assert_eq!(fx.name, "Glow.001");
        assert_eq!(fx.path(), "shader_effects[\"Glow.001\"]");
    }

    #[test]
    fn object_set_rules() {
        let mut fx = ShaderFxData::default();
        fx.set_object(Some(1), OB_EMPTY, Some((1, 0))); // self: refused
        assert_eq!(fx.object, None);
        fx.set_object(Some(1), OB_EMPTY, Some((2, 11))); // any type ok
        assert_eq!(fx.object, Some((2, 11)));
        fx.set_object(Some(1), 11, Some((3, 1))); // wrong type: refused
        assert_eq!(fx.object, Some((2, 11)));
        fx.set_object(Some(1), 11, None); // clearing always ok
        assert_eq!(fx.object, None);
    }

    #[test]
    fn metadata_present() {
        assert!(find_struct("ShaderFxBlur").is_some());
        assert!(find_property("ShaderFxBlur", "samples").is_some());
        assert_eq!(enum_by_identifier(RNA_ENUM_OBJECT_SHADERFX_TYPE_ITEMS_DATA, "FX_GLOW").unwrap().value, 10);
    }
}
