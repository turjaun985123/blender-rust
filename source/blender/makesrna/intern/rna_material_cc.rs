//! RNA definition of `Material`, `MaterialGPencilStyle`,
//! `MaterialLineArt` and `TexPaintSlot`, plus the shared MTex
//! texture-slot collection definition.
//!
//! Ports every struct/property/function definition (enum tables with
//! DNA-verified values, ranges, defaults, SDNA fields and flag bits,
//! deprecations, update callbacks) and the accessor logic over local
//! stand-ins: legacy blend-method/render-method synchronisation,
//! transparent-shadow legacy sync, deprecated `use_nodes`, grease
//! pencil style setters that lazily create image users / gradients,
//! stroke/fill visibility thresholds, texpaint slot name/icon/UV
//! accessors, and MTex slot add/create/clear with its error reports.
//! Node-tree/active-texture synchronisation, preview rendering and
//! DEG/WM notification are recorded rather than performed live.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_material.cc";
pub const ORIGINAL_LINES: u32 = 1540;
pub const STATUS: &str = "written-partial: all Material/MaterialGPencilStyle/MaterialLineArt/TexPaintSlot/texture-slot metadata, enum tables (incl. ramp blend) and accessors ported over local models; omitted live-kernel effects: DEG shading/geometry tagging and WM notifiers beyond counters, grease-pencil object cache invalidation walk, texpaint active-slot node/image/attribute synchronisation beyond recorded state, BKE_colorband_add gradient contents (presence modelled), ID user-count changes on image assignment beyond recorded counts, give_active_mtex owner dispatch (modelled owner struct), animdata common properties, RNA_api_material body (separate file, no-op)";

// DNA-verified constants (DNA_material_types.h unless noted) -------------
pub const MAX_MTEX: usize = 18;
pub const MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX: usize = 64; // DNA_customdata_types.h
pub const GPENCIL_ALPHA_OPACITY_THRESH: f32 = 0.001;
pub const IMA_ANIM_ALWAYS: i32 = 1 << 0; // DNA_image_types.h

pub const GP_MATERIAL_HIDE: i32 = 1 << 1;
pub const GP_MATERIAL_LOCKED: i32 = 1 << 2;
pub const GP_MATERIAL_HIDE_ONIONSKIN: i32 = 1 << 3;
pub const GP_MATERIAL_TEX_CLAMP: i32 = 1 << 4;
pub const GP_MATERIAL_FLIP_FILL: i32 = 1 << 6;
pub const GP_MATERIAL_STROKE_SHOW: i32 = 1 << 8;
pub const GP_MATERIAL_FILL_SHOW: i32 = 1 << 9;
pub const GP_MATERIAL_DISABLE_STENCIL: i32 = 1 << 12;
pub const GP_MATERIAL_IS_STROKE_HOLDOUT: i32 = 1 << 13;
pub const GP_MATERIAL_IS_FILL_HOLDOUT: i32 = 1 << 14;
pub const GP_MATERIAL_USE_DOTS_RANDOMIZATION: i32 = 1 << 15;
pub const GP_MATERIAL_MODE_LINE: i32 = 0;
pub const GP_MATERIAL_MODE_DOT: i32 = 1;
pub const GP_MATERIAL_MODE_SQUARE: i32 = 2;
pub const GP_MATERIAL_STROKE_STYLE_SOLID: i32 = 0;
pub const GP_MATERIAL_STROKE_STYLE_TEXTURE: i32 = 1;
pub const GP_MATERIAL_FILL_STYLE_SOLID: i32 = 0;
pub const GP_MATERIAL_FILL_STYLE_GRADIENT: i32 = 1;
pub const GP_MATERIAL_FILL_STYLE_TEXTURE: i32 = 3;
pub const GP_MATERIAL_GRADIENT_LINEAR: i32 = 0;
pub const GP_MATERIAL_GRADIENT_RADIAL: i32 = 1;
pub const GP_MATERIAL_FOLLOW_PATH: i32 = 0;
pub const GP_MATERIAL_FOLLOW_OBJ: i32 = 1;
pub const GP_MATERIAL_FOLLOW_FIXED: i32 = 2;
pub const GP_MATERIAL_PLACEMENT_COUNT: i32 = 0;
pub const GP_MATERIAL_PLACEMENT_RADIUS: i32 = 1;
pub const GP_MATERIAL_PLACEMENT_DENSITY: i32 = 2;
pub const LRT_MATERIAL_MASK_ENABLED: i32 = 1 << 0;
pub const LRT_MATERIAL_CUSTOM_INTERSECTION_PRIORITY: i32 = 1 << 2;

pub const MA_RAMP_BLEND: i32 = 0;
pub const MA_RAMP_ADD: i32 = 1;
pub const MA_RAMP_MULT: i32 = 2;
pub const MA_RAMP_SUB: i32 = 3;
pub const MA_RAMP_SCREEN: i32 = 4;
pub const MA_RAMP_DIV: i32 = 5;
pub const MA_RAMP_DIFF: i32 = 6;
pub const MA_RAMP_DARK: i32 = 7;
pub const MA_RAMP_LIGHT: i32 = 8;
pub const MA_RAMP_OVERLAY: i32 = 9;
pub const MA_RAMP_DODGE: i32 = 10;
pub const MA_RAMP_BURN: i32 = 11;
pub const MA_RAMP_HUE: i32 = 12;
pub const MA_RAMP_SAT: i32 = 13;
pub const MA_RAMP_VAL: i32 = 14;
pub const MA_RAMP_COLOR: i32 = 15;
pub const MA_RAMP_SOFT: i32 = 16;
pub const MA_RAMP_LINEAR: i32 = 17;
pub const MA_RAMP_EXCLUSION: i32 = 18;

pub const MA_FLAT: i32 = 0;
pub const MA_SPHERE: i32 = 1;
pub const MA_CUBE: i32 = 2;
pub const MA_SHADERBALL: i32 = 3;
pub const MA_HAIR: i32 = 10;
pub const MA_CLOTH: i32 = 12;
pub const MA_FLUID: i32 = 13;
pub const MA_PREVIEW_WORLD: i32 = 1 << 0;
pub const MA_SURFACE_METHOD_DEFERRED: i32 = 0;
pub const MA_SURFACE_METHOD_FORWARD: i32 = 1;
pub const MA_VOLUME_ISECT_FAST: i32 = 0;
pub const MA_VOLUME_ISECT_ACCURATE: i32 = 1;
pub const MA_BM_SOLID: i32 = 0;
pub const MA_BM_CLIP: i32 = 3;
pub const MA_BM_HASHED: i32 = 4;
pub const MA_BM_BLEND: i32 = 5;
pub const MA_BL_HIDE_BACKFACE: i32 = 1 << 0;
pub const MA_BL_SS_REFRACTION: i32 = 1 << 1;
pub const MA_BL_CULL_BACKFACE: i32 = 1 << 2;
pub const MA_BL_TRANSLUCENCY: i32 = 1 << 3;
pub const MA_BL_LIGHTPROBE_VOLUME_DOUBLE_SIDED: i32 = 1 << 4;
pub const MA_BL_CULL_BACKFACE_SHADOW: i32 = 1 << 5;
pub const MA_BL_TRANSPARENT_SHADOW: i32 = 1 << 6;
pub const MA_BL_THICKNESS_FROM_SHADOW: i32 = 1 << 7;
pub const MA_BS_SOLID: i32 = 1;
pub const MA_BS_HASHED: i32 = 3;
pub const MA_DISPLACEMENT_BUMP: i32 = 0;
pub const MA_DISPLACEMENT_DISPLACE: i32 = 1;
pub const MA_DISPLACEMENT_BOTH: i32 = 2;
pub const MA_THICKNESS_SPHERE: i32 = 0;
pub const MA_THICKNESS_SLAB: i32 = 1;

// Metadata types ---------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    BoolArray,
    Int,
    Float,
    FloatArray,
    String,
    Enum,
    Pointer,
    Collection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub separator: bool,
}

const fn ei(value: i32, identifier: &'static str, name: &'static str, desc: &'static str) -> EnumItem {
    EnumItem { value, identifier, icon: "", name, description: desc, separator: false }
}

const SEPARATOR: EnumItem = EnumItem {
    value: 0, identifier: "", icon: "", name: "", description: "", separator: true,
};

/// `rna_enum_ramp_blend_items`, separators preserved.
pub const RAMP_BLEND_ITEMS: &[EnumItem] = &[
    ei(MA_RAMP_BLEND, "MIX", "Mix", ""),
    SEPARATOR,
    ei(MA_RAMP_DARK, "DARKEN", "Darken", ""),
    ei(MA_RAMP_MULT, "MULTIPLY", "Multiply", ""),
    ei(MA_RAMP_BURN, "BURN", "Color Burn", ""),
    SEPARATOR,
    ei(MA_RAMP_LIGHT, "LIGHTEN", "Lighten", ""),
    ei(MA_RAMP_SCREEN, "SCREEN", "Screen", ""),
    ei(MA_RAMP_DODGE, "DODGE", "Color Dodge", ""),
    ei(MA_RAMP_ADD, "ADD", "Add", ""),
    SEPARATOR,
    ei(MA_RAMP_OVERLAY, "OVERLAY", "Overlay", ""),
    ei(MA_RAMP_SOFT, "SOFT_LIGHT", "Soft Light", ""),
    ei(MA_RAMP_LINEAR, "LINEAR_LIGHT", "Linear Light", ""),
    SEPARATOR,
    ei(MA_RAMP_DIFF, "DIFFERENCE", "Difference", ""),
    ei(MA_RAMP_EXCLUSION, "EXCLUSION", "Exclusion", ""),
    ei(MA_RAMP_SUB, "SUBTRACT", "Subtract", ""),
    ei(MA_RAMP_DIV, "DIVIDE", "Divide", ""),
    SEPARATOR,
    ei(MA_RAMP_HUE, "HUE", "Hue", ""),
    ei(MA_RAMP_SAT, "SATURATION", "Saturation", ""),
    ei(MA_RAMP_COLOR, "COLOR", "Color", ""),
    ei(MA_RAMP_VAL, "VALUE", "Value", ""),
];

pub const GP_MODE_ITEMS: &[EnumItem] = &[
    ei(GP_MATERIAL_MODE_LINE, "LINE", "Line", "Draw strokes using a continuous line"),
    ei(GP_MATERIAL_MODE_DOT, "DOTS", "Dots", "Draw strokes using separated dots"),
    ei(GP_MATERIAL_MODE_SQUARE, "BOX", "Squares", "Draw strokes using separated squares"),
];
pub const GP_STROKE_STYLE_ITEMS: &[EnumItem] = &[
    ei(GP_MATERIAL_STROKE_STYLE_SOLID, "SOLID", "Solid", "Draw strokes with solid color"),
    ei(GP_MATERIAL_STROKE_STYLE_TEXTURE, "TEXTURE", "Texture", "Draw strokes using texture"),
];
pub const GP_FILL_STYLE_ITEMS: &[EnumItem] = &[
    ei(GP_MATERIAL_FILL_STYLE_SOLID, "SOLID", "Solid", "Fill area with solid color"),
    ei(GP_MATERIAL_FILL_STYLE_GRADIENT, "GRADIENT", "Gradient", "Fill area with gradient color"),
    ei(GP_MATERIAL_FILL_STYLE_TEXTURE, "TEXTURE", "Texture", "Fill area with image texture"),
];
pub const GP_GRADIENT_ITEMS: &[EnumItem] = &[
    ei(GP_MATERIAL_GRADIENT_LINEAR, "LINEAR", "Linear", "Fill area with gradient color"),
    ei(GP_MATERIAL_GRADIENT_RADIAL, "RADIAL", "Radial", "Fill area with radial gradient"),
];
pub const GP_ALIGNMENT_ITEMS: &[EnumItem] = &[
    ei(GP_MATERIAL_FOLLOW_PATH, "PATH", "Path", "Follow stroke drawing path and object rotation"),
    ei(GP_MATERIAL_FOLLOW_OBJ, "OBJECT", "Object", "Follow object rotation only"),
    ei(GP_MATERIAL_FOLLOW_FIXED, "FIXED", "Fixed",
       "Do not follow drawing path or object rotation and keeps aligned with viewport"),
];
pub const GP_PLACEMENT_ITEMS: &[EnumItem] = &[
    ei(GP_MATERIAL_PLACEMENT_COUNT, "COUNT", "Count",
       "Place dots evenly along each segment of the stroke"),
    ei(GP_MATERIAL_PLACEMENT_RADIUS, "RADIUS", "Radius",
       "Place dots evenly with respect to radius"),
    ei(GP_MATERIAL_PLACEMENT_DENSITY, "DENSITY", "Density",
       "Place dots evenly along the length of the stroke"),
];
pub const PREVIEW_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { icon: "ICON_MATPLANE", ..ei(MA_FLAT, "FLAT", "Flat", "Flat XY plane") },
    EnumItem { icon: "ICON_MATSPHERE", ..ei(MA_SPHERE, "SPHERE", "Sphere", "Sphere") },
    EnumItem { icon: "ICON_MATCUBE", ..ei(MA_CUBE, "CUBE", "Cube", "Cube") },
    EnumItem { icon: "ICON_CURVES", ..ei(MA_HAIR, "HAIR", "Hair", "Hair strands") },
    EnumItem { icon: "ICON_MATSHADERBALL", ..ei(MA_SHADERBALL, "SHADERBALL", "Shader Ball", "Shader ball") },
    EnumItem { icon: "ICON_MATCLOTH", ..ei(MA_CLOTH, "CLOTH", "Cloth", "Cloth") },
    EnumItem { icon: "ICON_MATFLUID", ..ei(MA_FLUID, "FLUID", "Fluid", "Fluid") },
];
pub const VOLUME_ISECT_ITEMS: &[EnumItem] = &[
    ei(MA_VOLUME_ISECT_FAST, "FAST", "Fast",
       "Each face is considered as a medium interface. Gives correct results for manifold geometry that contains no inner parts."),
    ei(MA_VOLUME_ISECT_ACCURATE, "ACCURATE", "Accurate",
       "Faces are considered as medium interface only when they have different consecutive facing. Gives correct results as long as the max ray depth is not exceeded. Have significant memory overhead compared to the fast method."),
];
pub const THICKNESS_ITEMS: &[EnumItem] = &[
    ei(MA_THICKNESS_SPHERE, "SPHERE", "Sphere",
       "Approximate the object as a sphere whose diameter is equal to the thickness defined by the node tree"),
    ei(MA_THICKNESS_SLAB, "SLAB", "Slab",
       "Approximate the object as an infinite slab of thickness defined by the node tree"),
];
pub const BLEND_METHOD_ITEMS: &[EnumItem] = &[
    ei(MA_BM_SOLID, "OPAQUE", "Opaque", "Render surface without transparency"),
    ei(MA_BM_CLIP, "CLIP", "Alpha Clip",
       "Use the alpha threshold to clip the visibility (binary visibility)"),
    ei(MA_BM_HASHED, "HASHED", "Alpha Hashed",
       "Use noise to dither the binary visibility (works well with multi-samples)"),
    ei(MA_BM_BLEND, "BLEND", "Alpha Blend",
       "Render polygon transparent, depending on alpha channel of the texture"),
];
pub const SURFACE_RENDER_METHOD_ITEMS: &[EnumItem] = &[
    ei(MA_SURFACE_METHOD_DEFERRED, "DITHERED", "Dithered",
       "Allows for grayscale hashed transparency, and compatible with render passes and raytracing. Also known as deferred rendering."),
    ei(MA_SURFACE_METHOD_FORWARD, "BLENDED", "Blended",
       "Allows for colored transparency, but incompatible with render passes and raytracing. Also known as forward rendering."),
];
pub const DISPLACEMENT_ITEMS: &[EnumItem] = &[
    ei(MA_DISPLACEMENT_BUMP, "BUMP", "Bump Only",
       "Bump mapping to simulate the appearance of displacement"),
    ei(MA_DISPLACEMENT_DISPLACE, "DISPLACEMENT", "Displacement Only",
       "Use true displacement of surface only, requires fine subdivision"),
    ei(MA_DISPLACEMENT_BOTH, "BOTH", "Displacement and Bump",
       "Combination of true displacement and bump mapping for finer detail"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub kind: PropKind,
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub flag_bit: i32,
    pub sdna_negative: bool,
    pub sdna_bitflag: bool,
    pub array_len: usize,
    pub range: (f64, f64),
    pub soft_range: (f64, f64),
    pub step: f64,
    pub precision: i32,
    pub default_float: f64,
    pub default_int: i64,
    pub default_array: [f64; 4],
    pub maxlength: usize,
    pub struct_type: &'static str,
    pub enum_items: &'static [EnumItem],
    pub getter: &'static str,
    pub setter: &'static str,
    pub update: &'static str,
    pub editable: bool,
    pub never_null: bool,
    pub never_unlink: bool,
    pub animatable: bool,
    pub name_property: bool,
    pub overridable_library: bool,
    pub context_update: bool,
    pub deprecated: &'static str,
    pub deprecated_since: i32,
    pub deprecated_removal: i32,
}

const fn prop(struct_name: &'static str, identifier: &'static str, kind: PropKind) -> PropDef {
    PropDef {
        struct_name, identifier, kind,
        subtype: "", label: "", description: "", sdna: "",
        flag_bit: 0, sdna_negative: false, sdna_bitflag: false, array_len: 0,
        range: (f64::NEG_INFINITY, f64::INFINITY),
        soft_range: (f64::NEG_INFINITY, f64::INFINITY),
        step: 0.0, precision: -1, default_float: 0.0, default_int: 0,
        default_array: [0.0; 4], maxlength: 0, struct_type: "", enum_items: &[],
        getter: "", setter: "", update: "",
        editable: true, never_null: false, never_unlink: false, animatable: true,
        name_property: false, overridable_library: false, context_update: false,
        deprecated: "", deprecated_since: 0, deprecated_removal: 0,
    }
}

impl PropDef {
    const fn subtype(mut self, v: &'static str) -> Self { self.subtype = v; self }
    const fn label(mut self, v: &'static str) -> Self { self.label = v; self }
    const fn desc(mut self, v: &'static str) -> Self { self.description = v; self }
    const fn sdna(mut self, v: &'static str) -> Self { self.sdna = v; self }
    const fn flag(mut self, field: &'static str, bit: i32) -> Self {
        self.sdna = field; self.flag_bit = bit; self
    }
    const fn flag_negative(mut self, field: &'static str, bit: i32) -> Self {
        self.sdna = field; self.flag_bit = bit; self.sdna_negative = true; self
    }
    const fn bitflag(mut self, field: &'static str) -> Self {
        self.sdna = field; self.sdna_bitflag = true; self
    }
    const fn array_len(mut self, v: usize) -> Self { self.array_len = v; self }
    const fn range(mut self, lo: f64, hi: f64) -> Self { self.range = (lo, hi); self }
    const fn soft_range(mut self, lo: f64, hi: f64) -> Self { self.soft_range = (lo, hi); self }
    const fn step(mut self, v: f64) -> Self { self.step = v; self }
    const fn precision(mut self, v: i32) -> Self { self.precision = v; self }
    const fn default_float(mut self, v: f64) -> Self { self.default_float = v; self }
    const fn default_int(mut self, v: i64) -> Self { self.default_int = v; self }
    const fn default_array(mut self, v: [f64; 4]) -> Self { self.default_array = v; self }
    const fn maxlength(mut self, v: usize) -> Self { self.maxlength = v; self }
    const fn struct_type(mut self, v: &'static str) -> Self { self.struct_type = v; self }
    const fn items(mut self, v: &'static [EnumItem]) -> Self { self.enum_items = v; self }
    const fn getter(mut self, v: &'static str) -> Self { self.getter = v; self }
    const fn setter(mut self, v: &'static str) -> Self { self.setter = v; self }
    const fn update(mut self, v: &'static str) -> Self { self.update = v; self }
    const fn readonly(mut self) -> Self { self.editable = false; self }
    const fn never_null(mut self) -> Self { self.never_null = true; self }
    const fn never_unlink(mut self) -> Self { self.never_unlink = true; self }
    const fn not_animatable(mut self) -> Self { self.animatable = false; self }
    const fn name_property(mut self) -> Self { self.name_property = true; self }
    const fn overridable(mut self) -> Self { self.overridable_library = true; self }
    const fn context_update(mut self) -> Self { self.context_update = true; self }
    const fn deprecated(mut self, msg: &'static str, since: i32, removal: i32) -> Self {
        self.deprecated = msg; self.deprecated_since = since;
        self.deprecated_removal = removal; self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub parent: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub path_func: &'static str,
    pub icon: &'static str,
}

pub const STRUCTS: &[StructDef] = &[
    StructDef { identifier: "MaterialGPencilStyle", parent: "", sdna: "MaterialGPencilStyle",
                label: "Grease Pencil Color", description: "",
                path_func: "rna_GpencilColorData_path", icon: "" },
    StructDef { identifier: "MaterialLineArt", parent: "", sdna: "MaterialLineArt",
                label: "Material Line Art", description: "",
                path_func: "rna_MaterialLineArt_path", icon: "" },
    StructDef { identifier: "Material", parent: "ID", sdna: "", label: "Material",
                description: "Material data-block to define the appearance of geometric objects for rendering",
                path_func: "", icon: "ICON_MATERIAL_DATA" },
    StructDef { identifier: "TexPaintSlot", parent: "", sdna: "",
                label: "Texture Paint Slot",
                description: "Slot that contains information about texture painting",
                path_func: "", icon: "" },
    // Parameterised by rna_def_texture_slots / rna_def_mtex_common:
    // struct names come from the caller ("<structname>_slots" etc.).
    StructDef { identifier: "<structname_slots>", parent: "", sdna: "ID",
                label: "Texture Slots", description: "Collection of texture slots",
                path_func: "", icon: "" },
];

const UPD: &str = "rna_Material_update";
const UPD_DRAW: &str = "rna_Material_draw_update";
const UPD_GP: &str = "NC_GPENCIL|ND_SHADING,rna_MaterialGpencil_update";
const UPD_PREVIEW: &str = "rna_Material_update_previews";
const DEG90: f64 = std::f64::consts::FRAC_PI_2;

pub const PROPERTIES: &[PropDef] = &[
    // -- Material display (rna_def_material_display) --
    prop("Material", "diffuse_color", PropKind::FloatArray).array_len(4)
        .subtype("PROP_COLOR").sdna("r").overridable().label("Diffuse Color")
        .desc("Diffuse color of the material")
        .default_array([0.8, 0.8, 0.8, 1.0]).update(UPD_DRAW),
    prop("Material", "specular_color", PropKind::FloatArray).array_len(3)
        .subtype("PROP_COLOR").sdna("specr").overridable().label("Specular Color")
        .desc("Specular color of the material").update(UPD_DRAW),
    prop("Material", "roughness", PropKind::Float).subtype("PROP_FACTOR").sdna("roughness")
        .range(0.0, 1.0).overridable().label("Roughness")
        .desc("Roughness of the material").update(UPD_DRAW),
    prop("Material", "specular_intensity", PropKind::Float).subtype("PROP_FACTOR")
        .sdna("spec").range(0.0, 1.0).overridable().label("Specular")
        .desc("How intense (bright) the specular reflection is").update(UPD_DRAW),
    prop("Material", "metallic", PropKind::Float).subtype("PROP_FACTOR").sdna("metallic")
        .range(0.0, 1.0).overridable().label("Metallic")
        .desc("Amount of mirror reflection for raytrace").update(UPD),
    prop("Material", "line_color", PropKind::FloatArray).array_len(4).subtype("PROP_COLOR")
        .sdna("line_col").label("Line Color")
        .desc("Line color used for Freestyle line rendering").update(UPD),
    prop("Material", "line_priority", PropKind::Int).sdna("line_priority").range(0.0, 32767.0)
        .label("Line Priority")
        .desc("The line color of a higher priority is used at material boundaries").update(UPD),
    // -- MaterialGPencilStyle --
    prop("MaterialGPencilStyle", "color", PropKind::FloatArray).array_len(4)
        .subtype("PROP_COLOR").sdna("stroke_rgba").range(0.0, f32::MAX as f64)
        .soft_range(0.0, 1.0).step(0.1).label("Color").update(UPD_GP),
    prop("MaterialGPencilStyle", "fill_color", PropKind::FloatArray).array_len(4)
        .subtype("PROP_COLOR").sdna("fill_rgba").range(0.0, f32::MAX as f64)
        .soft_range(0.0, 1.0).step(0.1).label("Fill Color")
        .desc("Color for filling region bounded by each stroke").update(UPD_GP),
    prop("MaterialGPencilStyle", "mix_color", PropKind::FloatArray).array_len(4)
        .subtype("PROP_COLOR").sdna("mix_rgba").range(0.0, f32::MAX as f64)
        .soft_range(0.0, 1.0).step(0.1).label("Mix Color")
        .desc("Color for mixing with primary filling color").update(UPD_GP)
        .deprecated("Unused but kept for compatibility with older versions of Blender.", 503, 600),
    prop("MaterialGPencilStyle", "gradient", PropKind::Pointer).never_null().sdna("gradient")
        .getter("rna_grease_pencil_gradient_get").struct_type("ColorRamp")
        .label("Gradient").update(UPD_GP),
    prop("MaterialGPencilStyle", "mix_factor", PropKind::Float).subtype("PROP_FACTOR")
        .sdna("mix_factor").range(0.0, 1.0).label("Mix").desc("Mix Factor").update(UPD_GP),
    prop("MaterialGPencilStyle", "mix_stroke_factor", PropKind::Float).subtype("PROP_FACTOR")
        .sdna("mix_stroke_factor").range(0.0, 1.0).label("Mix").desc("Mix Stroke Factor")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "texture_angle", PropKind::Float).subtype("PROP_ANGLE")
        .sdna("texture_angle").label("Angle").desc("Texture Orientation Angle").update(UPD_GP),
    prop("MaterialGPencilStyle", "texture_scale", PropKind::FloatArray).array_len(2)
        .subtype("PROP_COORDS").sdna("texture_scale").label("Scale")
        .desc("Scale Factor for Texture").update(UPD_GP),
    prop("MaterialGPencilStyle", "texture_offset", PropKind::FloatArray).array_len(2)
        .subtype("PROP_COORDS").sdna("texture_offset").label("Offset")
        .desc("Shift Texture in 2d Space").update(UPD_GP),
    prop("MaterialGPencilStyle", "pixel_size", PropKind::Float).sdna("texture_pixsize")
        .range(1.0, 5000.0).label("UV Factor")
        .desc("Texture Pixel Size factor along the stroke").update(UPD_GP),
    prop("MaterialGPencilStyle", "hide", PropKind::Bool).flag("flag", GP_MATERIAL_HIDE)
        .label("Hide").desc("Set color Visibility").update(UPD_GP),
    prop("MaterialGPencilStyle", "lock", PropKind::Bool).flag("flag", GP_MATERIAL_LOCKED)
        .label("Locked").desc("Protect color from further editing and/or frame changes")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "ghost", PropKind::Bool)
        .flag("flag", GP_MATERIAL_HIDE_ONIONSKIN).label("Show in Ghosts")
        .desc("Display strokes using this color when showing onion skins").update(UPD_GP),
    prop("MaterialGPencilStyle", "texture_clamp", PropKind::Bool)
        .flag("flag", GP_MATERIAL_TEX_CLAMP).label("Clamp")
        .desc("Do not repeat texture and clamp to one instance only").update(UPD_GP),
    prop("MaterialGPencilStyle", "flip", PropKind::Bool).flag("flag", GP_MATERIAL_FLIP_FILL)
        .label("Flip").desc("Flip filling colors").update(UPD_GP)
        .deprecated("Unused but kept for compatibility with older versions of Blender.", 503, 600),
    prop("MaterialGPencilStyle", "use_overlap_strokes", PropKind::Bool)
        .flag("flag", GP_MATERIAL_DISABLE_STENCIL).label("Self Overlap")
        .desc("Disable stencil and overlap self intersections with alpha materials")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "use_stroke_holdout", PropKind::Bool)
        .flag("flag", GP_MATERIAL_IS_STROKE_HOLDOUT).label("Holdout")
        .desc("Remove the color from underneath this stroke by using it as a mask")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "use_fill_holdout", PropKind::Bool)
        .flag("flag", GP_MATERIAL_IS_FILL_HOLDOUT).label("Holdout")
        .desc("Remove the color from underneath this stroke by using it as a mask")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "show_stroke", PropKind::Bool)
        .flag("flag", GP_MATERIAL_STROKE_SHOW).label("Show Stroke")
        .desc("Show stroke lines of this material").update(UPD_GP)
        .deprecated("Unused but kept for compatibility with older versions of Blender.", 501, 600),
    prop("MaterialGPencilStyle", "show_fill", PropKind::Bool)
        .flag("flag", GP_MATERIAL_FILL_SHOW).label("Show Fill")
        .desc("Show stroke fills of this material").update(UPD_GP)
        .deprecated("Unused but kept for compatibility with older versions of Blender.", 501, 600),
    prop("MaterialGPencilStyle", "alignment_mode", PropKind::Enum).bitflag("alignment_mode")
        .items(GP_ALIGNMENT_ITEMS).label("Alignment")
        .desc("Defines how align Dots and Boxes with drawing path and object rotation")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "alignment_rotation", PropKind::Float).subtype("PROP_ANGLE")
        .sdna("alignment_rotation").default_float(0.0).range(-DEG90, DEG90)
        .label("Rotation").desc("Additional rotation applied to dots and square texture of strokes")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "placement_mode", PropKind::Enum).bitflag("placement_mode")
        .items(GP_PLACEMENT_ITEMS).default_int(GP_MATERIAL_PLACEMENT_RADIUS as i64)
        .label("Placement").desc("Defines how Dots or Squares are placed along strokes")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "placement_count", PropKind::Int).sdna("placement_count")
        .range(1.0, i32::MAX as f64).label("Count")
        .desc("Number of dots placed per segment").update(UPD_GP),
    prop("MaterialGPencilStyle", "placement_radius_spacing", PropKind::Float)
        .subtype("PROP_PERCENTAGE").sdna("placement_radius_spacing").default_float(100.0)
        .range(0.0, f32::MAX as f64).soft_range(1.0, 200.0).precision(0).label("Spacing")
        .desc("Spacing between dots as a percentage of the diameter").update(UPD_GP),
    prop("MaterialGPencilStyle", "placement_density", PropKind::Float)
        .sdna("placement_density").default_float(10.0).range(0.0, f32::MAX as f64)
        .label("Density").desc("Density of dots along the stroke").update(UPD_GP),
    prop("MaterialGPencilStyle", "use_randomization", PropKind::Bool)
        .flag("flag", GP_MATERIAL_USE_DOTS_RANDOMIZATION).label("Randomization")
        .desc("Use material randomization").update(UPD_GP),
    prop("MaterialGPencilStyle", "random_size_factor", PropKind::Float)
        .sdna("random_size_factor").range(0.0, 1.0).label("Size")
        .desc("Randomize the size").update(UPD_GP),
    prop("MaterialGPencilStyle", "random_strength_factor", PropKind::Float)
        .sdna("random_strength_factor").range(0.0, 1.0).label("Strength")
        .desc("Randomize strength").update(UPD_GP),
    prop("MaterialGPencilStyle", "random_rotation_factor", PropKind::Float)
        .sdna("random_rotation_factor").range(0.0, 1.0).label("Rotation")
        .desc("Randomize texture rotation").update(UPD_GP),
    prop("MaterialGPencilStyle", "random_hue_factor", PropKind::Float)
        .sdna("random_hue_factor").range(0.0, 1.0).label("Hue")
        .desc("Randomize color hue").update(UPD_GP),
    prop("MaterialGPencilStyle", "random_saturation_factor", PropKind::Float)
        .sdna("random_saturation_factor").range(0.0, 1.0).label("Saturation")
        .desc("Randomize color saturation").update(UPD_GP),
    prop("MaterialGPencilStyle", "random_value_factor", PropKind::Float)
        .sdna("random_value_factor").range(0.0, 1.0).label("Value")
        .desc("Randomize color value").update(UPD_GP),
    prop("MaterialGPencilStyle", "random_noise_scale", PropKind::Float)
        .sdna("random_noise_scale").default_float(1.0).range(0.0, f32::MAX as f64)
        .soft_range(0.0, 2.0).step(0.1).label("Noise Scale")
        .desc("Scale the noise frequency").update(UPD_GP),
    prop("MaterialGPencilStyle", "random_noise_seed", PropKind::Int).subtype("PROP_UNSIGNED")
        .sdna("random_noise_seed").label("Seed").desc("Seed for the random pattern")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "pass_index", PropKind::Int).subtype("PROP_UNSIGNED")
        .sdna("index").label("Pass Index")
        .desc("Identifier that can be used with some modifiers to restrict their influence to only certain materials")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "mode", PropKind::Enum).bitflag("mode")
        .items(GP_MODE_ITEMS).label("Line Type").desc("Select line type for strokes")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "stroke_style", PropKind::Enum).bitflag("stroke_style")
        .items(GP_STROKE_STYLE_ITEMS).setter("rna_grease_pencil_stroke_style_set")
        .label("Stroke Style").desc("Select style used to draw strokes").update(UPD_GP),
    prop("MaterialGPencilStyle", "stroke_image", PropKind::Pointer).sdna("sima")
        .setter("rna_GpencilColorData_stroke_image_set").overridable().label("Image")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "fill_style", PropKind::Enum).bitflag("fill_style")
        .items(GP_FILL_STYLE_ITEMS).setter("rna_grease_pencil_fill_style_set")
        .label("Fill Style").desc("Select style used to fill strokes").update(UPD_GP),
    prop("MaterialGPencilStyle", "gradient_type", PropKind::Enum).bitflag("gradient_type")
        .items(GP_GRADIENT_ITEMS).label("Gradient Type")
        .desc("Select type of gradient used to fill strokes").update(UPD_GP),
    prop("MaterialGPencilStyle", "fill_image", PropKind::Pointer).sdna("ima")
        .setter("rna_GpencilColorData_fill_image_set").overridable().label("Image")
        .update(UPD_GP),
    prop("MaterialGPencilStyle", "stroke_image_user", PropKind::Pointer).never_unlink()
        .sdna("stroke_iuser").label("Stroke Image User")
        .desc("Parameters defining which layer, pass and frame of the stroke image is displayed")
        .update("NC_OBJECT|ND_DRAW"),
    prop("MaterialGPencilStyle", "fill_image_user", PropKind::Pointer).never_unlink()
        .sdna("fill_iuser").label("Fill Image User")
        .desc("Parameters defining which layer, pass and frame of the fill image is displayed")
        .update("NC_OBJECT|ND_DRAW"),
    prop("MaterialGPencilStyle", "is_stroke_visible", PropKind::Bool)
        .getter("rna_GpencilColorData_is_stroke_visible_get").readonly()
        .label("Is Stroke Visible")
        .desc("True when opacity of stroke is set high enough to be visible"),
    prop("MaterialGPencilStyle", "is_fill_visible", PropKind::Bool)
        .getter("rna_GpencilColorData_is_fill_visible_get").readonly()
        .label("Is Fill Visible")
        .desc("True when opacity of fill is set high enough to be visible"),
    // -- MaterialLineArt --
    prop("MaterialLineArt", "use_material_mask", PropKind::Bool)
        .flag("flags", LRT_MATERIAL_MASK_ENABLED).label("Use Material Mask")
        .desc("Use material masks to filter out occluded strokes")
        .update("NC_GPENCIL|ND_SHADING,rna_MaterialLineArt_update"),
    prop("MaterialLineArt", "use_material_mask_bits", PropKind::BoolArray).array_len(8)
        .sdna("material_mask_bits").flag_bit(1).label("Mask")
        .update("NC_GPENCIL|ND_SHADING,rna_MaterialLineArt_update"),
    prop("MaterialLineArt", "mat_occlusion", PropKind::Int).sdna("mat_occlusion")
        .soft_range(0.0, 5.0).label("Effectiveness")
        .desc("Faces with this material will behave as if it has set number of layers in occlusion")
        .update("NC_GPENCIL|ND_SHADING,rna_MaterialLineArt_update"),
    prop("MaterialLineArt", "intersection_priority", PropKind::Int)
        .sdna("intersection_priority").range(0.0, 255.0).label("Intersection Priority")
        .desc("The intersection line will be included into the object with the higher intersection priority value")
        .update("NC_GPENCIL|ND_SHADING,rna_MaterialLineArt_update"),
    prop("MaterialLineArt", "use_intersection_priority_override", PropKind::Bool)
        .flag("flags", LRT_MATERIAL_CUSTOM_INTERSECTION_PRIORITY)
        .label("Use Intersection Priority")
        .desc("Override object and collection intersection priority value")
        .update("NC_GPENCIL|ND_SHADING,rna_MaterialLineArt_update"),
    // -- Material --
    prop("Material", "surface_render_method", PropKind::Enum)
        .items(SURFACE_RENDER_METHOD_ITEMS).label("Surface Render Method")
        .desc("Controls the blending and the compatibility with certain features")
        .setter("rna_Material_render_method_set").update(UPD_DRAW),
    prop("Material", "displacement_method", PropKind::Enum).items(DISPLACEMENT_ITEMS)
        .sdna("displacement_method").label("Displacement Method")
        .desc("Method to use for the displacement").update(UPD_DRAW),
    prop("Material", "blend_method", PropKind::Enum).items(BLEND_METHOD_ITEMS)
        .label("Blend Mode")
        .desc("Blend Mode for Transparent Faces (Deprecated: use 'surface_render_method')")
        .getter("rna_Material_blend_method_get").setter("rna_Material_blend_method_set")
        .update(UPD_DRAW),
    prop("Material", "alpha_threshold", PropKind::Float).subtype("PROP_FACTOR")
        .sdna("alpha_threshold").range(0.0, 1.0).label("Clip Threshold")
        .desc("A pixel is rendered only if its alpha value is above this threshold")
        .update(UPD_DRAW),
    prop("Material", "use_transparency_overlap", PropKind::Bool)
        .flag_negative("blend_flag", MA_BL_HIDE_BACKFACE).label("Use Transparency Overlap")
        .desc("Render multiple transparent layers (may introduce transparency sorting problems)")
        .update(UPD_DRAW),
    prop("Material", "show_transparent_back", PropKind::Bool)
        .flag_negative("blend_flag", MA_BL_HIDE_BACKFACE).label("Show Backface")
        .desc("Render multiple transparent layers (may introduce transparency sorting problems) (Deprecated: use 'use_tranparency_overlap')")
        .update(UPD_DRAW),
    prop("Material", "use_backface_culling", PropKind::Bool)
        .flag("blend_flag", MA_BL_CULL_BACKFACE).label("Backface Culling")
        .desc("Use back face culling to hide the back side of faces").update(UPD_DRAW),
    prop("Material", "use_backface_culling_shadow", PropKind::Bool)
        .flag("blend_flag", MA_BL_CULL_BACKFACE_SHADOW).label("Shadow Backface Culling")
        .desc("Use back face culling when casting shadows").update(UPD_DRAW),
    prop("Material", "use_backface_culling_lightprobe_volume", PropKind::Bool)
        .flag_negative("blend_flag", MA_BL_LIGHTPROBE_VOLUME_DOUBLE_SIDED)
        .label("Light Probe Volume Backface Culling")
        .desc("Consider material single sided for light probe volume capture. Additionally helps rejecting probes inside the object to avoid light leaks.")
        .update(UPD_DRAW),
    prop("Material", "use_transparent_shadow", PropKind::Bool)
        .flag("blend_flag", MA_BL_TRANSPARENT_SHADOW)
        .setter("rna_Material_transparent_shadow_set").label("Transparent Shadows")
        .desc("Use transparent shadows for this material if it contains a Transparent BSDF, disabling will render faster but not give accurate shadows")
        .update(UPD_DRAW),
    prop("Material", "use_raytrace_refraction", PropKind::Bool)
        .flag("blend_flag", MA_BL_SS_REFRACTION).label("Raytrace Transmission")
        .desc("Use raytracing to determine transmitted color instead of using only light probes. This prevents the surface from contributing to the lighting of surfaces not using this setting.")
        .update(UPD_DRAW),
    prop("Material", "use_screen_refraction", PropKind::Bool)
        .flag("blend_flag", MA_BL_SS_REFRACTION).label("Raytrace Transmission")
        .desc("Use raytracing to determine transmitted color instead of using only light probes. This prevents the surface from contributing to the lighting of surfaces not using this setting. Deprecated: use 'use_raytrace_refraction'.")
        .update(UPD_DRAW),
    prop("Material", "use_sss_translucency", PropKind::Bool)
        .flag("blend_flag", MA_BL_TRANSLUCENCY).label("Subsurface Translucency")
        .desc("Add translucency effect to subsurface (Deprecated)").update(UPD_DRAW),
    prop("Material", "refraction_depth", PropKind::Float).subtype("PROP_DISTANCE")
        .sdna("refract_depth").range(0.0, f32::MAX as f64).label("Refraction Depth")
        .desc("Approximate the thickness of the object to compute two refraction events (0 is disabled) (Deprecated)")
        .update(UPD_DRAW),
    prop("Material", "thickness_mode", PropKind::Enum).items(THICKNESS_ITEMS)
        .sdna("thickness_mode").label("Thickness Mode")
        .desc("Approximation used to model the light interactions inside the object")
        .update(UPD_DRAW),
    prop("Material", "use_thickness_from_shadow", PropKind::Bool)
        .flag("blend_flag", MA_BL_THICKNESS_FROM_SHADOW).label("Thickness From Shadow")
        .desc("Use the shadow maps from shadow casting lights to refine the thickness defined by the material node tree")
        .update(UPD_DRAW),
    prop("Material", "volume_intersection_method", PropKind::Enum).items(VOLUME_ISECT_ITEMS)
        .sdna("volume_intersection_method").label("Volume Intersection Method")
        .desc("Determines which inner part of the mesh will produce volumetric effect")
        .update(UPD_DRAW),
    prop("Material", "max_vertex_displacement", PropKind::Float).subtype("PROP_DISTANCE")
        .sdna("inflate_bounds").range(0.0, f32::MAX as f64).label("Max Vertex Displacement")
        .desc("The max distance a vertex can be displaced. Displacements over this threshold may cause visibility issues.")
        .update(UPD_DRAW),
    prop("Material", "preview_render_type", PropKind::Enum).sdna("pr_type")
        .items(PREVIEW_TYPE_ITEMS).label("Preview Render Type")
        .desc("Type of preview render").update(UPD_PREVIEW),
    prop("Material", "use_preview_world", PropKind::Bool).flag("pr_flag", MA_PREVIEW_WORLD)
        .label("Preview World")
        .desc("Use the current world background to light the preview render")
        .update(UPD_PREVIEW),
    prop("Material", "pass_index", PropKind::Int).subtype("PROP_UNSIGNED").sdna("index")
        .label("Pass Index").desc("Index number for the \"Material Index\" render pass")
        .update("NC_OBJECT,rna_Material_update"),
    prop("Material", "node_tree", PropKind::Pointer).sdna("nodetree").overridable()
        .struct_type("ShaderNodeTree").label("Node Tree")
        .desc("Node tree for node based materials"),
    prop("Material", "use_nodes", PropKind::Bool).flag("use_nodes", 1).not_animatable()
        .label("Use Nodes").desc("Use shader nodes to render the material")
        .getter("rna_Material_use_nodes_get").setter("rna_Material_use_nodes_set")
        .deprecated("Unused but kept for compatibility reasons. Setting the property has no effect, and getting it always returns True.", 500, 600),
    prop("Material", "grease_pencil", PropKind::Pointer).sdna("gp_style")
        .struct_type("MaterialGPencilStyle").label("Grease Pencil Settings")
        .desc("Grease Pencil color settings for material"),
    prop("Material", "is_grease_pencil", PropKind::Bool).getter("rna_is_grease_pencil_get")
        .readonly().label("Is Grease Pencil")
        .desc("True if this material has Grease Pencil data"),
    prop("Material", "lineart", PropKind::Pointer).never_null().sdna("lineart")
        .struct_type("MaterialLineArt").label("Line Art Settings")
        .desc("Line Art settings for material"),
    // -- TexPaintSlot --
    prop("TexPaintSlot", "name", PropKind::String).readonly()
        .getter("rna_TexPaintSlot_name_get").label("Name").desc("Name of the slot")
        .name_property(),
    prop("TexPaintSlot", "icon_value", PropKind::Int).readonly()
        .getter("rna_TexPaintSlot_icon_get").label("Icon").desc("Paint slot icon"),
    prop("TexPaintSlot", "uv_layer", PropKind::String)
        .maxlength(MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX).sdna("uvname")
        .getter("rna_TexPaintSlot_uv_layer_get").setter("rna_TexPaintSlot_uv_layer_set")
        .label("UV Map").desc("Name of UV map").update("NC_GEOM|ND_DATA,rna_Material_update"),
    prop("TexPaintSlot", "is_valid", PropKind::Bool).flag("valid", 1).readonly()
        .label("Valid").desc("Slot has a valid image and UV map"),
    // -- Material texpaint collections (rna_def_texpaint_slots) --
    prop("Material", "texture_paint_images", PropKind::Collection).sdna("texpaintslot")
        .getter("rna_Material_texpaint_begin").struct_type("Image")
        .label("Texture Slot Images").desc("Texture images used for texture painting"),
    prop("Material", "texture_paint_slots", PropKind::Collection)
        .getter("rna_Material_texpaint_begin").struct_type("TexPaintSlot")
        .label("Texture Slots").desc("Texture slots defining the mapping and influence of textures"),
    prop("Material", "paint_active_slot", PropKind::Int).subtype("PROP_UNSIGNED")
        .sdna("paint_active_slot").range(0.0, i16::MAX as f64)
        .label("Active Paint Texture Index").desc("Index of active texture paint slot")
        .context_update()
        .update("NC_MATERIAL|ND_SHADING_LINKS,rna_Material_active_paint_texture_index_update"),
    prop("Material", "paint_clone_slot", PropKind::Int).subtype("PROP_UNSIGNED")
        .sdna("paint_clone_slot").range(0.0, i16::MAX as f64)
        .label("Clone Paint Texture Index").desc("Index of clone texture paint slot")
        .update("NC_MATERIAL|ND_SHADING_LINKS"),
    // -- MTex common (rna_def_mtex_common, parameterised struct) --
    prop("<owner>", "texture_slots", PropKind::Collection).struct_type("<structname>")
        .label("Textures").desc("Texture slots defining the mapping and influence of textures"),
    prop("<owner>", "active_texture", PropKind::Pointer).struct_type("Texture")
        .label("Active Texture").desc("Active texture slot being displayed")
        .update("NC_MATERIAL|ND_SHADING_LINKS"),
    prop("<owner>", "active_texture_index", PropKind::Int).subtype("PROP_UNSIGNED")
        .sdna("texact").range(0.0, (MAX_MTEX - 1) as f64)
        .label("Active Texture Index").desc("Index of active texture slot")
        .update("NC_MATERIAL|ND_SHADING_LINKS"),
];

impl PropDef {
    const fn flag_bit(mut self, v: i32) -> Self { self.flag_bit = v; self }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub impl_name: &'static str,
    pub use_reports: bool,
    pub use_context: bool,
    pub use_self_id: bool,
    pub no_self: bool,
    pub params: &'static [PropDef],
}

const PARAMS_MTEX_RETURN: &[PropDef] = &[
    prop("", "mtex", PropKind::Pointer).struct_type("<structname>")
        .desc("The newly initialized mtex").never_null(),
];
const PARAMS_MTEX_CREATE: &[PropDef] = &[
    prop("", "index", PropKind::Int).label("Index").desc("Slot index to initialize")
        .range(0.0, i32::MAX as f64),
    prop("", "mtex", PropKind::Pointer).struct_type("<structname>")
        .desc("The newly initialized mtex").never_null(),
];
const PARAMS_MTEX_CLEAR: &[PropDef] = &[
    prop("", "index", PropKind::Int).label("Index").desc("Slot index to clear")
        .range(0.0, i32::MAX as f64),
];

pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "<structname_slots>", identifier: "add",
                  impl_name: "rna_mtex_texture_slots_add", use_reports: true,
                  use_context: true, use_self_id: true, no_self: true,
                  params: PARAMS_MTEX_RETURN },
    FunctionDef { struct_name: "<structname_slots>", identifier: "create",
                  impl_name: "rna_mtex_texture_slots_create", use_reports: true,
                  use_context: true, use_self_id: true, no_self: true,
                  params: PARAMS_MTEX_CREATE },
    FunctionDef { struct_name: "<structname_slots>", identifier: "clear",
                  impl_name: "rna_mtex_texture_slots_clear", use_reports: true,
                  use_context: true, use_self_id: true, no_self: true,
                  params: PARAMS_MTEX_CLEAR },
];

pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES.iter().find(|p| p.struct_name == struct_name && p.identifier == identifier)
}

// Local models -----------------------------------------------------------
#[derive(Clone, Copy, Debug, Default)]
pub struct ImageUser {
    pub flag: i32,
    pub frames: i32,
    pub sfra: i32,
}

fn new_image_user() -> ImageUser {
    ImageUser { flag: IMA_ANIM_ALWAYS, frames: 100, sfra: 1 }
}

#[derive(Clone, Debug, Default)]
pub struct MaterialGPencilStyle {
    pub sima: Option<String>,
    pub ima: Option<String>,
    pub stroke_iuser: Option<ImageUser>,
    pub fill_iuser: Option<ImageUser>,
    pub stroke_rgba: [f32; 4],
    pub fill_rgba: [f32; 4],
    pub mix_rgba: [f32; 4],
    pub flag: i32,
    pub index: i32,
    pub stroke_style: i32,
    pub fill_style: i32,
    pub mix_factor: f32,
    pub texture_angle: f32,
    pub texture_scale: [f32; 2],
    pub texture_offset: [f32; 2],
    pub texture_pixsize: f32,
    pub mode: i32,
    pub gradient_type: i32,
    pub mix_stroke_factor: f32,
    pub alignment_mode: i32,
    pub alignment_rotation: f32,
    pub placement_mode: i32,
    pub placement_count: i32,
    pub placement_radius_spacing: f32,
    pub placement_density: f32,
    pub random_factors: [f32; 6],
    pub random_noise_scale: f32,
    pub random_noise_seed: i32,
    /// Presence of the ColorBand gradient.
    pub gradient: bool,
    pub image_user_count_delta: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct MaterialLineArt {
    pub flags: i32,
    pub material_mask_bits: u8,
    pub mat_occlusion: u8,
    pub intersection_priority: u8,
}

impl Default for MaterialLineArt {
    fn default() -> Self {
        Self { flags: 0, material_mask_bits: 0, mat_occlusion: 1, intersection_priority: 0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TexPaintSlot {
    /// Full ID name including the two-character type prefix.
    pub ima: Option<String>,
    pub attribute_name: Option<String>,
    pub uvname: Option<String>,
    pub valid: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MTex {
    pub tex: Option<String>,
}

/// Owner of an MTex slot array (`give_active_mtex` stand-in).
#[derive(Clone, Debug)]
pub struct MtexOwner {
    pub slots: Vec<Option<MTex>>,
    pub texact: i32,
    pub active_texture: Option<String>,
    pub has_mtex: bool,
    pub texture_user_count_delta: i32,
    pub notifiers: u32,
    pub id_tag_updates: u32,
}

impl Default for MtexOwner {
    fn default() -> Self {
        Self {
            slots: vec![None; MAX_MTEX],
            texact: 0,
            active_texture: None,
            has_mtex: true,
            texture_user_count_delta: 0,
            notifiers: 0,
            id_tag_updates: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Material {
    pub name: String,
    pub surface_render_method: i32,
    pub blend_method: i32,
    pub blend_shadow: i32,
    pub blend_flag: i32,
    pub displacement_method: i32,
    pub alpha_threshold: f32,
    pub refract_depth: f32,
    pub thickness_mode: i32,
    pub volume_intersection_method: i32,
    pub inflate_bounds: f32,
    pub pr_type: i32,
    pub pr_flag: i32,
    pub index: i32,
    pub nodetree: Option<String>,
    pub gp_style: Option<MaterialGPencilStyle>,
    pub lineart: MaterialLineArt,
    // Display
    pub diffuse_color: [f32; 4],
    pub specular_color: [f32; 3],
    pub roughness: f32,
    pub specular_intensity: f32,
    pub metallic: f32,
    pub line_color: [f32; 4],
    pub line_priority: i32,
    // Texpaint
    pub texpaintslot: Vec<TexPaintSlot>,
    pub paint_active_slot: i32,
    pub paint_clone_slot: i32,
    /// Recorded texpaint synchronisation state.
    pub active_paint_node_synced: bool,
    pub active_paint_image_synced: Option<String>,
    pub active_color_attribute: Option<String>,
    // Recorded live-kernel effects.
    pub shading_tag_updates: u32,
    pub geometry_tag_updates: u32,
    pub notifiers: u32,
    pub preview_notifiers: u32,
    pub draw_notifiers: u32,
    pub gpencil_notifiers: u32,
    pub gpencil_objects_tagged: u32,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            name: "Material".to_string(),
            surface_render_method: MA_SURFACE_METHOD_DEFERRED,
            blend_method: MA_BM_SOLID,
            blend_shadow: MA_BS_SOLID,
            blend_flag: MA_BL_TRANSPARENT_SHADOW,
            displacement_method: MA_DISPLACEMENT_BUMP,
            alpha_threshold: 0.5,
            refract_depth: 0.0,
            thickness_mode: MA_THICKNESS_SPHERE,
            volume_intersection_method: MA_VOLUME_ISECT_FAST,
            inflate_bounds: 0.0,
            pr_type: MA_SPHERE,
            pr_flag: 0,
            index: 0,
            nodetree: None,
            gp_style: None,
            lineart: MaterialLineArt::default(),
            diffuse_color: [0.8, 0.8, 0.8, 1.0],
            specular_color: [1.0, 1.0, 1.0],
            roughness: 0.5,
            specular_intensity: 0.5,
            metallic: 0.0,
            line_color: [0.0, 0.0, 0.0, 1.0],
            line_priority: 0,
            texpaintslot: Vec::new(),
            paint_active_slot: 0,
            paint_clone_slot: 0,
            active_paint_node_synced: false,
            active_paint_image_synced: None,
            active_color_attribute: None,
            shading_tag_updates: 0,
            geometry_tag_updates: 0,
            notifiers: 0,
            preview_notifiers: 0,
            draw_notifiers: 0,
            gpencil_notifiers: 0,
            gpencil_objects_tagged: 0,
        }
    }
}

// Update callbacks -------------------------------------------------------
pub fn rna_material_update(material: &mut Material) {
    material.shading_tag_updates += 1; // ID_RECALC_SHADING
    material.notifiers += 1; // NC_MATERIAL | ND_SHADING
}

pub fn rna_material_update_previews(material: &mut Material) {
    material.preview_notifiers += 1; // NC_MATERIAL | ND_SHADING_PREVIEW
}

/// `grease_pencil_object_count` stands in for the walk over all
/// grease-pencil objects whose caches are tagged dirty.
pub fn rna_material_gpencil_update(material: &mut Material, grease_pencil_object_count: u32) {
    rna_material_update(material);
    material.gpencil_objects_tagged += grease_pencil_object_count;
    material.gpencil_notifiers += 1; // NC_GPENCIL | ND_DATA
}

pub fn rna_material_lineart_update(material: &mut Material) {
    material.geometry_tag_updates += 1; // ID_RECALC_GEOMETRY
    material.draw_notifiers += 1; // NC_MATERIAL | ND_SHADING_DRAW
}

pub fn rna_material_lineart_path() -> &'static str {
    "lineart"
}

pub fn rna_material_draw_update(material: &mut Material) {
    material.shading_tag_updates += 1;
    material.draw_notifiers += 1;
}

/// Indices of the texpaint slots (array iterator begin).
pub fn rna_material_texpaint_begin(material: &Material) -> Vec<usize> {
    (0..material.texpaintslot.len()).collect()
}

/// Active paint slot update: node activation and image/attribute sync
/// are recorded; the shading tag + notifier always happen.
pub fn rna_material_active_paint_texture_index_update(
    material: &mut Material,
    found_active_node: bool,
    active_object_is_mesh: bool,
) {
    if material.nodetree.is_some() && found_active_node {
        material.active_paint_node_synced = true;
    }
    if material.paint_active_slot >= 0
        && (material.paint_active_slot as usize) < material.texpaintslot.len()
    {
        let slot = material.texpaintslot[material.paint_active_slot as usize].clone();
        if let Some(image) = &slot.ima {
            material.active_paint_image_synced = Some(image.clone());
        }
        if let Some(attribute) = &slot.attribute_name {
            if active_object_is_mesh {
                material.active_color_attribute = Some(attribute.clone());
            }
        }
    }
    material.shading_tag_updates += 0; // DEG tag with flag 0 upstream
    material.notifiers += 1;
}

// Legacy synchronisation accessors ---------------------------------------
pub fn rna_material_blend_method_get(material: &Material) -> i32 {
    match material.surface_render_method {
        MA_SURFACE_METHOD_DEFERRED => MA_BM_HASHED,
        MA_SURFACE_METHOD_FORWARD => MA_BM_BLEND,
        _ => MA_BM_HASHED,
    }
}

pub fn rna_material_blend_method_set(material: &mut Material, new_blend_method: i32) {
    match new_blend_method {
        MA_BM_SOLID | MA_BM_CLIP | MA_BM_HASHED => {
            material.surface_render_method = MA_SURFACE_METHOD_DEFERRED;
        }
        MA_BM_BLEND => {
            material.surface_render_method = MA_SURFACE_METHOD_FORWARD;
        }
        _ => {}
    }
}

pub fn rna_material_render_method_set(material: &mut Material, new_render_method: i32) {
    material.surface_render_method = new_render_method;
    match new_render_method {
        MA_SURFACE_METHOD_DEFERRED => material.blend_method = MA_BM_HASHED,
        MA_SURFACE_METHOD_FORWARD => material.blend_method = MA_BM_BLEND,
        _ => {}
    }
}

pub fn rna_material_transparent_shadow_set(material: &mut Material, new_value: bool) {
    if new_value {
        material.blend_flag |= MA_BL_TRANSPARENT_SHADOW;
    } else {
        material.blend_flag &= !MA_BL_TRANSPARENT_SHADOW;
    }
    material.blend_shadow = if new_value { MA_BS_HASHED } else { MA_BS_SOLID };
}

/// Deprecated: always true, setting has no effect.
pub fn rna_material_use_nodes_get(_material: &Material) -> bool {
    true
}

pub fn rna_material_use_nodes_set(_material: &mut Material, _new_value: bool) {}

// MTex texture slots -----------------------------------------------------
/// `texture_slots.add`: first free slot, error at capacity.
pub fn rna_mtex_texture_slots_add(owner: &mut MtexOwner) -> Result<usize, String> {
    let index = owner
        .slots
        .iter()
        .position(|slot| slot.is_none())
        .ok_or_else(|| format!("Maximum number of textures added {MAX_MTEX}"))?;
    owner.slots[index] = Some(MTex::default());
    owner.notifiers += 1; // NC_TEXTURE
    Ok(index)
}

/// `texture_slots.create`: initialise a specific slot.
pub fn rna_mtex_texture_slots_create(
    owner: &mut MtexOwner,
    index: i32,
) -> Result<usize, String> {
    if index < 0 || index as usize >= MAX_MTEX {
        return Err(format!("Index {index} is invalid"));
    }
    let index = index as usize;
    if owner.slots[index].is_none() {
        owner.slots[index] = Some(MTex::default());
    }
    owner.notifiers += 1;
    Ok(index)
}

/// `texture_slots.clear`: free a slot, decrementing its texture user.
pub fn rna_mtex_texture_slots_clear(owner: &mut MtexOwner, index: i32) -> Result<(), String> {
    if !owner.has_mtex {
        return Err("Mtex not found for this type".to_string());
    }
    if index < 0 || index as usize >= MAX_MTEX {
        return Err(format!("Index {index} is invalid"));
    }
    if let Some(slot) = owner.slots[index as usize].take() {
        if slot.tex.is_some() {
            owner.texture_user_count_delta -= 1;
        }
        owner.id_tag_updates += 1;
    }
    owner.notifiers += 1;
    Ok(())
}

// TexPaintSlot accessors -------------------------------------------------
pub fn rna_texpaint_slot_uv_layer_get(slot: &TexPaintSlot) -> &str {
    slot.uvname.as_deref().unwrap_or("")
}

pub fn rna_texpaint_slot_uv_layer_length(slot: &TexPaintSlot) -> usize {
    slot.uvname.as_ref().map(|name| name.len()).unwrap_or(0)
}

/// Only writes when a UV name buffer already exists, truncated to the
/// custom-data layer name limit.
pub fn rna_texpaint_slot_uv_layer_set(slot: &mut TexPaintSlot, value: &str) {
    if slot.uvname.is_some() {
        slot.uvname = Some(
            value
                .chars()
                .take(MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX - 1)
                .collect(),
        );
    }
}

pub fn rna_texpaint_slot_name_get(slot: &TexPaintSlot) -> String {
    if let Some(image) = &slot.ima {
        // ID name without the two-character type prefix.
        return image.chars().skip(2).collect();
    }
    if let Some(attribute) = &slot.attribute_name {
        return attribute.clone();
    }
    String::new()
}

pub fn rna_texpaint_slot_name_length(slot: &TexPaintSlot) -> usize {
    if let Some(image) = &slot.ima {
        return image.len().saturating_sub(2);
    }
    if let Some(attribute) = &slot.attribute_name {
        return attribute.len();
    }
    0
}

/// Icon identifier for the slot (`ICON_IMAGE`/`ICON_COLOR`/`ICON_NONE`).
pub fn rna_texpaint_slot_icon_get(slot: &TexPaintSlot) -> &'static str {
    if slot.ima.is_some() {
        "ICON_IMAGE"
    } else if slot.attribute_name.is_some() {
        "ICON_COLOR"
    } else {
        "ICON_NONE"
    }
}

// Grease pencil accessors ------------------------------------------------
pub fn rna_is_grease_pencil_get(material: &Material) -> bool {
    material.gp_style.is_some()
}

pub fn rna_grease_pencil_stroke_style_set(style: &mut MaterialGPencilStyle, value: i32) {
    style.stroke_style = value;
    if style.stroke_style == GP_MATERIAL_STROKE_STYLE_TEXTURE && style.stroke_iuser.is_none() {
        style.stroke_iuser = Some(new_image_user());
    }
}

pub fn rna_grease_pencil_fill_style_set(style: &mut MaterialGPencilStyle, value: i32) {
    style.fill_style = value;
    if style.fill_style == GP_MATERIAL_FILL_STYLE_GRADIENT && !style.gradient {
        style.gradient = true;
    }
    if style.fill_style == GP_MATERIAL_FILL_STYLE_TEXTURE && style.fill_iuser.is_none() {
        style.fill_iuser = Some(new_image_user());
    }
}

/// Gradient pointer is never null: created on first access.
pub fn rna_grease_pencil_gradient_get(style: &mut MaterialGPencilStyle) -> bool {
    if !style.gradient {
        style.gradient = true;
    }
    style.gradient
}

pub fn rna_gpencil_color_data_path() -> &'static str {
    "grease_pencil"
}

pub fn rna_gpencil_color_data_is_stroke_visible_get(style: &MaterialGPencilStyle) -> bool {
    style.stroke_rgba[3] > GPENCIL_ALPHA_OPACITY_THRESH
}

pub fn rna_gpencil_color_data_is_fill_visible_get(style: &MaterialGPencilStyle) -> bool {
    style.fill_rgba[3] > GPENCIL_ALPHA_OPACITY_THRESH || style.fill_style > 0
}

pub fn rna_gpencil_color_data_stroke_image_set(
    style: &mut MaterialGPencilStyle,
    image: Option<String>,
) {
    if style.sima.is_some() {
        style.image_user_count_delta -= 1;
    }
    if image.is_some() {
        style.image_user_count_delta += 1;
    }
    style.sima = image;
}

pub fn rna_gpencil_color_data_fill_image_set(
    style: &mut MaterialGPencilStyle,
    image: Option<String>,
) {
    if style.ima.is_some() {
        style.image_user_count_delta -= 1;
    }
    if image.is_some() {
        style.image_user_count_delta += 1;
    }
    style.ima = image;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_and_enums() {
        assert_eq!(STRUCTS.len(), 5);
        assert_eq!(FUNCTIONS.len(), 3);
        // 19 ramp items + 5 separators.
        assert_eq!(RAMP_BLEND_ITEMS.len(), 24);
        assert_eq!(RAMP_BLEND_ITEMS.iter().filter(|i| i.separator).count(), 5);
        assert_eq!(BLEND_METHOD_ITEMS[1].value, MA_BM_CLIP);
        let diffuse = property("Material", "diffuse_color").unwrap();
        assert_eq!(diffuse.default_array, [0.8, 0.8, 0.8, 1.0]);
        let use_nodes = property("Material", "use_nodes").unwrap();
        assert_eq!((use_nodes.deprecated_since, use_nodes.deprecated_removal), (500, 600));
        let placement = property("MaterialGPencilStyle", "placement_mode").unwrap();
        assert_eq!(placement.default_int, GP_MATERIAL_PLACEMENT_RADIUS as i64);
    }

    #[test]
    fn legacy_blend_sync() {
        let mut material = Material::default();
        assert_eq!(rna_material_blend_method_get(&material), MA_BM_HASHED);
        rna_material_blend_method_set(&mut material, MA_BM_BLEND);
        assert_eq!(material.surface_render_method, MA_SURFACE_METHOD_FORWARD);
        assert_eq!(rna_material_blend_method_get(&material), MA_BM_BLEND);
        rna_material_render_method_set(&mut material, MA_SURFACE_METHOD_DEFERRED);
        assert_eq!(material.blend_method, MA_BM_HASHED);
        rna_material_transparent_shadow_set(&mut material, false);
        assert_eq!(material.blend_flag & MA_BL_TRANSPARENT_SHADOW, 0);
        assert_eq!(material.blend_shadow, MA_BS_SOLID);
        assert!(rna_material_use_nodes_get(&material));
        rna_material_use_nodes_set(&mut material, false);
        assert!(rna_material_use_nodes_get(&material));
    }

    #[test]
    fn grease_pencil_lazy_creation() {
        let mut style = MaterialGPencilStyle::default();
        rna_grease_pencil_stroke_style_set(&mut style, GP_MATERIAL_STROKE_STYLE_TEXTURE);
        let iuser = style.stroke_iuser.unwrap();
        assert_eq!((iuser.flag, iuser.frames, iuser.sfra), (IMA_ANIM_ALWAYS, 100, 1));
        rna_grease_pencil_fill_style_set(&mut style, GP_MATERIAL_FILL_STYLE_GRADIENT);
        assert!(style.gradient);
        assert!(!rna_gpencil_color_data_is_stroke_visible_get(&style));
        style.stroke_rgba[3] = 0.5;
        assert!(rna_gpencil_color_data_is_stroke_visible_get(&style));
        assert!(rna_gpencil_color_data_is_fill_visible_get(&style)); // fill_style > 0
        rna_gpencil_color_data_stroke_image_set(&mut style, Some("IMtex".to_string()));
        assert_eq!(style.image_user_count_delta, 1);
    }

    #[test]
    fn texpaint_slot_accessors() {
        let mut slot = TexPaintSlot {
            ima: Some("IMPaint".to_string()),
            uvname: Some("UVMap".to_string()),
            valid: true,
            ..TexPaintSlot::default()
        };
        assert_eq!(rna_texpaint_slot_name_get(&slot), "Paint");
        assert_eq!(rna_texpaint_slot_name_length(&slot), 5);
        assert_eq!(rna_texpaint_slot_icon_get(&slot), "ICON_IMAGE");
        rna_texpaint_slot_uv_layer_set(&mut slot, "Other");
        assert_eq!(rna_texpaint_slot_uv_layer_get(&slot), "Other");
        let empty = TexPaintSlot::default();
        assert_eq!(rna_texpaint_slot_icon_get(&empty), "ICON_NONE");
        assert_eq!(rna_texpaint_slot_name_get(&empty), "");
    }

    #[test]
    fn mtex_slots() {
        let mut owner = MtexOwner::default();
        assert_eq!(rna_mtex_texture_slots_add(&mut owner).unwrap(), 0);
        assert_eq!(rna_mtex_texture_slots_create(&mut owner, 5).unwrap(), 5);
        assert!(rna_mtex_texture_slots_create(&mut owner, MAX_MTEX as i32).is_err());
        owner.slots[5].as_mut().unwrap().tex = Some("Tex".to_string());
        rna_mtex_texture_slots_clear(&mut owner, 5).unwrap();
        assert!(owner.slots[5].is_none());
        assert_eq!(owner.texture_user_count_delta, -1);
        assert!(rna_mtex_texture_slots_clear(&mut owner, -1).is_err());
    }
}
