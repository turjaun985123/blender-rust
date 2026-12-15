//! Port of `source/blender/makesrna/intern/rna_sculpt_paint.cc`.
//!
//! Struct/property/function definitions and enum tables are transcribed
//! from the upstream builder calls; runtime accessors are implemented
//! over local stand-in types in the second half of the file.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_sculpt_paint.cc";
pub const ORIGINAL_LINES: usize = 2183;
pub const STATUS: &str = "written-partial: depsgraph tagging, WM notifiers, brush lookup/sync, texpaint slot refresh and curve-mapping allocation recorded as events or flags; automasking bool properties expanded from the shared flag table in rna_brush.cc";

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

/// Enum items from `rna_enum_particle_edit_hair_brush_items_data`.
pub const RNA_ENUM_PARTICLE_EDIT_HAIR_BRUSH_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "COMB", icon: "0", name: "Comb", description: "Comb hairs" },
    EnumItem { value: 5, identifier: "SMOOTH", icon: "0", name: "Smooth", description: "Smooth hairs" },
    EnumItem { value: 4, identifier: "ADD", icon: "0", name: "Add", description: "Add hairs" },
    EnumItem { value: 2, identifier: "LENGTH", icon: "0", name: "Length", description: "Make hairs longer or shorter" },
    EnumItem { value: 3, identifier: "PUFF", icon: "0", name: "Puff", description: "Make hairs stand up" },
    EnumItem { value: 1, identifier: "CUT", icon: "0", name: "Cut", description: "Cut hairs" },
    EnumItem { value: 6, identifier: "WEIGHT", icon: "0", name: "Weight", description: "Weight hair particles" },
];

/// Enum items from `rna_enum_gpencil_lock_axis_items`.
pub const RNA_ENUM_GPENCIL_LOCK_AXIS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "VIEW", icon: "ICON_RESTRICT_VIEW_ON", name: "View", description: "Align strokes to current view plane" },
    EnumItem { value: 2, identifier: "AXIS_Y", icon: "ICON_AXIS_FRONT", name: "Front (X-Z)", description: "Project strokes to plane locked to Y" },
    EnumItem { value: 1, identifier: "AXIS_X", icon: "ICON_AXIS_SIDE", name: "Side (Y-Z)", description: "Project strokes to plane locked to X" },
    EnumItem { value: 3, identifier: "AXIS_Z", icon: "ICON_AXIS_TOP", name: "Top (X-Y)", description: "Project strokes to plane locked to Z" },
    EnumItem { value: 4, identifier: "CURSOR", icon: "ICON_PIVOT_CURSOR", name: "Cursor", description: "Align strokes to current 3D cursor orientation" },
];

/// Enum items from `rna_enum_gpencil_paint_mode`.
pub const RNA_ENUM_GPENCIL_PAINT_MODE: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "MATERIAL", icon: "0", name: "Material", description: "Paint using the active material base color" },
    EnumItem { value: 1, identifier: "VERTEXCOLOR", icon: "0", name: "Color Attribute", description: "Paint the material with a color attribute" },
];

/// Enum items from `rna_enum_canvas_source_items`.
pub const RNA_ENUM_CANVAS_SOURCE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2, identifier: "COLOR_ATTRIBUTE", icon: "0", name: "Color Attribute", description: "" },
    EnumItem { value: 0, identifier: "MATERIAL", icon: "0", name: "Material", description: "" },
    EnumItem { value: 1, identifier: "IMAGE", icon: "0", name: "Image", description: "" },
];

/// Enum items from `rna_enum_symmetrize_direction_items_data`.
pub const RNA_ENUM_SYMMETRIZE_DIRECTION_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "NEGATIVE_X", icon: "0", name: "-X to +X", description: "" },
    EnumItem { value: 3, identifier: "POSITIVE_X", icon: "0", name: "+X to -X", description: "" },
    EnumItem { value: 1, identifier: "NEGATIVE_Y", icon: "0", name: "-Y to +Y", description: "" },
    EnumItem { value: 4, identifier: "POSITIVE_Y", icon: "0", name: "+Y to -Y", description: "" },
    EnumItem { value: 2, identifier: "NEGATIVE_Z", icon: "0", name: "-Z to +Z", description: "" },
    EnumItem { value: 5, identifier: "POSITIVE_Z", icon: "0", name: "+Z to -Z", description: "" },
];

/// Enum items from `rna_enum_particle_edit_disconnected_hair_brush_items_data`.
pub const RNA_ENUM_PARTICLE_EDIT_DISCONNECTED_HAIR_BRUSH_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "COMB", icon: "0", name: "Comb", description: "Comb hairs" },
    EnumItem { value: 5, identifier: "SMOOTH", icon: "0", name: "Smooth", description: "Smooth hairs" },
    EnumItem { value: 2, identifier: "LENGTH", icon: "0", name: "Length", description: "Make hairs longer or shorter" },
    EnumItem { value: 1, identifier: "CUT", icon: "0", name: "Cut", description: "Cut hairs" },
    EnumItem { value: 6, identifier: "WEIGHT", icon: "0", name: "Weight", description: "Weight hair particles" },
];

/// Enum items from `particle_edit_cache_brush_items`.
pub const PARTICLE_EDIT_CACHE_BRUSH_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "COMB", icon: "0", name: "Comb", description: "Comb paths" },
    EnumItem { value: 5, identifier: "SMOOTH", icon: "0", name: "Smooth", description: "Smooth paths" },
    EnumItem { value: 2, identifier: "LENGTH", icon: "0", name: "Length", description: "Make paths longer or shorter" },
];

/// Enum items from `brush_size_unit_items`.
pub const BRUSH_SIZE_UNIT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "VIEW", icon: "0", name: "View", description: "Measure brush size relative to the view" },
    EnumItem { value: 4, identifier: "SCENE", icon: "0", name: "Scene", description: "Measure brush size relative to the scene" },
];

/// Enum items from `detail_refine_items`.
pub const DETAIL_REFINE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 4096, identifier: "SUBDIVIDE", icon: "0", name: "Subdivide Edges", description: "Subdivide long edges to add mesh detail where needed" },
    EnumItem { value: 2048, identifier: "COLLAPSE", icon: "0", name: "Collapse Edges", description: "Collapse short edges to remove mesh detail where possible" },
    EnumItem { value: 6144, identifier: "SUBDIVIDE_COLLAPSE", icon: "0", name: "Subdivide Collapse", description: "Both subdivide long edges and collapse short edges to refine mesh detail" },
];

/// Enum items from `detail_type_items`.
pub const DETAIL_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "RELATIVE", icon: "0", name: "Relative Detail", description: "Mesh detail is relative to the brush size and detail size" },
    EnumItem { value: 8192, identifier: "CONSTANT", icon: "0", name: "Constant Detail", description: "Mesh detail is constant in world space according to detail size" },
    EnumItem { value: 16384, identifier: "BRUSH", icon: "0", name: "Brush Detail", description: "Mesh detail is relative to brush size" },
    EnumItem { value: 65536, identifier: "MANUAL", icon: "0", name: "Manual Detail", description: "Mesh detail does not change on each stroke, only when using Flood Fill" },
];

/// Enum items from `sculpt_transform_mode_items`.
pub const SCULPT_TRANSFORM_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "ALL_VERTICES", icon: "0", name: "All Vertices", description: "Applies the transformation to all vertices in the mesh" },
    EnumItem { value: 1, identifier: "RADIUS_ELASTIC", icon: "0", name: "Elastic", description: "Applies the transformation simulating elasticity using the radius of the cursor" },
];

/// Enum items from `paint_type_items`.
pub const PAINT_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "MATERIAL", icon: "0", name: "Material", description: "Detect image slots from the material" },
    EnumItem { value: 1, identifier: "IMAGE", icon: "0", name: "Single Image", description: "Set image for texture painting directly" },
];

/// Enum items from `paint_interp_items`.
pub const PAINT_INTERP_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "LINEAR", icon: "0", name: "Linear", description: "Linear interpolation" },
    EnumItem { value: 1, identifier: "CLOSEST", icon: "0", name: "Closest", description: "No interpolation (sample closest texel)" },
];

/// Enum items from `select_mode_items`.
pub const SELECT_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, identifier: "PATH", icon: "ICON_PARTICLE_PATH", name: "Path", description: "Path edit mode" },
    EnumItem { value: 2, identifier: "POINT", icon: "ICON_PARTICLE_POINT", name: "Point", description: "Point select mode" },
    EnumItem { value: 4, identifier: "TIP", icon: "ICON_PARTICLE_TIP", name: "Tip", description: "Tip select mode" },
];

/// Enum items from `puff_mode`.
pub const PUFF_MODE: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "ADD", icon: "0", name: "Add", description: "Make hairs more puffy" },
    EnumItem { value: 1, identifier: "SUB", icon: "0", name: "Sub", description: "Make hairs less puffy" },
];

/// Enum items from `length_mode`.
pub const LENGTH_MODE: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "GROW", icon: "0", name: "Grow", description: "Make hairs longer" },
    EnumItem { value: 1, identifier: "SHRINK", icon: "0", name: "Shrink", description: "Make hairs shorter" },
];

/// Enum items from `edit_type_items`.
pub const EDIT_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "PARTICLES", icon: "0", name: "Particles", description: "" },
    EnumItem { value: 1, identifier: "SOFT_BODY", icon: "0", name: "Soft Body", description: "" },
    EnumItem { value: 2, identifier: "CLOTH", icon: "0", name: "Cloth", description: "" },
];

/// Enum items from `prop_gpencil_guidetypes`.
pub const PROP_GPENCIL_GUIDETYPES: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "CIRCULAR", icon: "0", name: "Circular", description: "Use single point to create rings" },
    EnumItem { value: 1, identifier: "RADIAL", icon: "0", name: "Radial", description: "Use single point as direction" },
    EnumItem { value: 2, identifier: "PARALLEL", icon: "0", name: "Parallel", description: "Parallel lines" },
    EnumItem { value: 3, identifier: "GRID", icon: "0", name: "Grid", description: "Grid allows horizontal and vertical lines" },
    EnumItem { value: 4, identifier: "ISO", icon: "0", name: "Isometric", description: "Grid allows isometric and vertical lines" },
];

/// Enum items from `prop_gpencil_guide_references`.
pub const PROP_GPENCIL_GUIDE_REFERENCES: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "CURSOR", icon: "0", name: "Cursor", description: "Use cursor as reference point" },
    EnumItem { value: 1, identifier: "CUSTOM", icon: "0", name: "Custom", description: "Use custom reference point" },
    EnumItem { value: 2, identifier: "OBJECT", icon: "0", name: "Object", description: "Use object as reference point" },
];

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "PaintCurve", base: "ID", label: "Paint Curve", description: "", sdna: "", options: "icon(ICON_CURVE_BEZCURVE)" },
    StructDef { name: "Paint", base: "", label: "Paint", description: "", sdna: "", options: "" },
    StructDef { name: "UnifiedPaintSettings", base: "", label: "Unified Paint Settings", description: "Overrides for some of the active brush's settings", sdna: "", options: "path_func(\"rna_UnifiedPaintSettings_path\"); undo(false)" },
    StructDef { name: "MeshAutomaskingSettings", base: "", label: "Automasking Settings", description: "Automasking settings for mesh painting & sculpting.", sdna: "", options: "path_func(\"rna_MeshAutomaskingSettings_path\"); undo(false)" },
    StructDef { name: "Sculpt", base: "Paint", label: "Sculpt", description: "", sdna: "", options: "path_func(\"rna_Sculpt_path\"); undo(false)" },
    StructDef { name: "UvSculpt", base: "", label: "UV Sculpting", description: "", sdna: "", options: "path_func(\"rna_UvSculpt_path\"); undo(false)" },
    StructDef { name: "GpPaint", base: "Paint", label: "Grease Pencil Paint", description: "", sdna: "", options: "path_func(\"rna_GpPaint_path\"); undo(false)" },
    StructDef { name: "GpVertexPaint", base: "Paint", label: "Grease Pencil Vertex Paint", description: "", sdna: "", options: "path_func(\"rna_GpVertexPaint_path\"); undo(false)" },
    StructDef { name: "GpSculptPaint", base: "Paint", label: "Grease Pencil Sculpt Paint", description: "", sdna: "", options: "path_func(\"rna_GpSculptPaint_path\"); undo(false)" },
    StructDef { name: "GpWeightPaint", base: "Paint", label: "Grease Pencil Weight Paint", description: "", sdna: "", options: "path_func(\"rna_GpWeightPaint_path\"); undo(false)" },
    StructDef { name: "VertexPaint", base: "Paint", label: "Vertex Paint", description: "Properties of vertex and weight paint mode", sdna: "\"VPaint\"", options: "path_func(\"rna_VertexPaint_path\"); undo(false)" },
    StructDef { name: "PaintModeSettings", base: "", label: "Paint Mode", description: "Properties of paint mode", sdna: "\"PaintModeSettings\"", options: "path_func(\"rna_PaintModeSettings_path\"); undo(false)" },
    StructDef { name: "ImagePaint", base: "Paint", label: "Image Paint", description: "Properties of image and texture painting mode", sdna: "\"ImagePaintSettings\"", options: "path_func(\"rna_ImagePaintSettings_path\"); undo(false)" },
    StructDef { name: "ParticleEdit", base: "", label: "Particle Edit", description: "Properties of particle editing mode", sdna: "\"ParticleEditSettings\"", options: "path_func(\"rna_ParticleEdit_path\"); undo(false)" },
    StructDef { name: "ParticleBrush", base: "", label: "Particle Brush", description: "Particle editing brush", sdna: "\"ParticleBrushData\"", options: "path_func(\"rna_ParticleBrush_path\")" },
    StructDef { name: "GPencilSculptGuide", base: "", label: "Grease Pencil Sculpt Guide", description: "Guides for drawing", sdna: "\"GP_Sculpt_Guide\"", options: "path_func(\"rna_GPencilSculptGuide_path\")" },
    StructDef { name: "GPencilSculptSettings", base: "", label: "GPencil Sculpt Settings", description: "General properties for Grease Pencil stroke sculpting tools", sdna: "\"GP_Sculpt_Settings\"", options: "path_func(\"rna_GPencilSculptSettings_path\"); undo(false)" },
    StructDef { name: "CurvesSculpt", base: "Paint", label: "Curves Sculpt Paint", description: "", sdna: "", options: "path_func(\"rna_CurvesSculpt_path\"); undo(false)" },
];

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { owner: "Paint", identifier: "brush", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Brush", description: "Active brush", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_BRUSH | NA_SELECTED", funcs: "\"rna_Paint_brush_get\", nullptr, nullptr, \"rna_Paint_brush_poll\"", items: "", struct_type: "Brush", options: "editable(false)" },
    PropertyDef { owner: "Paint", identifier: "brush_asset_reference", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Brush Asset Reference", description: "A weak reference to the matching brush asset, used e.g. to restore the last used brush on file load", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "Paint", identifier: "palette", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Palette", description: "Active Palette", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable()" },
    PropertyDef { owner: "Paint", identifier: "show_brush", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show Brush", description: "", sdna: "\"flags\", PAINT_SHOW_BRUSH", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "show_brush_on_surface", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show Brush On Surface", description: "", sdna: "\"flags\", PAINT_SHOW_BRUSH_ON_SURFACE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "show_low_resolution", kind: PropKind::Bool, subtype: "", array_len: "", label: "Fast Navigate", description: "For multires, show low resolution while navigating the view", sdna: "\"flags\", PAINT_FAST_NAVIGATE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "use_sculpt_delay_updates", kind: PropKind::Bool, subtype: "", array_len: "", label: "Delay Viewport Updates", description: "Update the geometry when it enters the view, providing faster view navigation", sdna: "\"flags\", PAINT_SCULPT_DELAY_UPDATES", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "show_bvh_nodes", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show BVH Nodes", description: "Show the underlying BVH nodes as differently colored faces", sdna: "\"debug_flags\", PAINT_DEBUG_SHOW_BVH_NODES", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_DRAW, \"rna_Paint_update\"", funcs: "", items: "", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "Paint", identifier: "use_symmetry_x", kind: PropKind::Bool, subtype: "", array_len: "", label: "Symmetry X", description: "Mirror brush across the X axis", sdna: "\"symmetry_flags\", PAINT_SYMM_X", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "use_symmetry_y", kind: PropKind::Bool, subtype: "", array_len: "", label: "Symmetry Y", description: "Mirror brush across the Y axis", sdna: "\"symmetry_flags\", PAINT_SYMM_Y", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "use_symmetry_z", kind: PropKind::Bool, subtype: "", array_len: "", label: "Symmetry Z", description: "Mirror brush across the Z axis", sdna: "\"symmetry_flags\", PAINT_SYMM_Z", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "use_symmetry_feather", kind: PropKind::Bool, subtype: "", array_len: "", label: "Symmetry Feathering", description: "Reduce the strength of the brush where it overlaps symmetrical daubs", sdna: "\"symmetry_flags\", PAINT_SYMMETRY_FEATHER", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "cavity_curve", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Curve", description: "Editable cavity curve", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "never_null(); no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "use_cavity", kind: PropKind::Bool, subtype: "", array_len: "", label: "Cavity Mask", description: "Mask painting according to mesh geometry cavity", sdna: "\"flags\", PAINT_USE_CAVITY_MASK", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "tile_offset", kind: PropKind::FloatArray, subtype: "PROP_XYZ_LENGTH", array_len: "3", label: "Tiling offset for the X Axis", description: "Stride at which tiled strokes are copied", sdna: "\"tile_offset\"", range: Some((0.01, 3.0)), soft_range: Some((0.01, 100.0)), step: "1 * 100", precision: "2", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "tile_x", kind: PropKind::Bool, subtype: "", array_len: "", label: "Tile X", description: "Tile along X axis", sdna: "\"symmetry_flags\", PAINT_TILE_X", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "tile_y", kind: PropKind::Bool, subtype: "", array_len: "", label: "Tile Y", description: "Tile along Y axis", sdna: "\"symmetry_flags\", PAINT_TILE_Y", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "tile_z", kind: PropKind::Bool, subtype: "", array_len: "", label: "Tile Z", description: "Tile along Z axis", sdna: "\"symmetry_flags\", PAINT_TILE_Z", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "show_wet_persistence_curve", kind: PropKind::Bool, subtype: "", array_len: "", label: "Show Wet Persistence Curve", description: "", sdna: "\"curve_visibility_flags\", PAINT_CURVE_SHOW_WET_PERSISTENCE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Paint", identifier: "unified_paint_settings", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Unified Paint Settings", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "UnifiedPaintSettings", options: "never_null(); description(nullptr)" },
    PropertyDef { owner: "Paint", identifier: "mesh_automasking_settings", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Mesh Automasking Settings", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "MeshAutomaskingSettings", options: "never_null(); description(nullptr)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_unified_size", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Unified Size", description: "Instead of per-brush size, the size is shared across brushes", sdna: "\"flag\", UNIFIED_PAINT_SIZE_DEPRECATED", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "deprecated(\"Replaced by per-brush unified settings\", 503, 600)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_unified_strength", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Unified Strength", description: "Instead of per-brush strength, the strength is shared across brushes", sdna: "\"flag\", UNIFIED_PAINT_ALPHA_DEPRECATED", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "deprecated(\"Replaced by per-brush unified settings\", 503, 600)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_unified_weight", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Unified Weight", description: "Instead of per-brush weight, the weight is shared across brushes", sdna: "\"flag\", UNIFIED_PAINT_WEIGHT_DEPRECATED", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "deprecated(\"Replaced by per-brush unified settings\", 503, 600)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_unified_color", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Unified Color", description: "Instead of per-brush color, the color is shared across brushes", sdna: "\"flag\", UNIFIED_PAINT_COLOR_DEPRECATED", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "deprecated(\"Replaced by per-brush unified settings\", 503, 600)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_unified_input_samples", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Unified Input Samples", description: "Instead of per-brush input samples, the value is shared across brushes", sdna: "\"flag\", UNIFIED_PAINT_INPUT_SAMPLES_DEPRECATED", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "deprecated(\"Replaced by per-brush unified settings\", 503, 600)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "size", kind: PropKind::Int, subtype: "PROP_PIXEL_DIAMETER", array_len: "", label: "Size", description: "Diameter of the brush", sdna: "", range: Some((1.0, 10000.0)), soft_range: Some((1.0, 1000.0)), step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_size_update\"", funcs: "nullptr, \"rna_UnifiedPaintSettings_size_set\"", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "unprojected_size", kind: PropKind::Float, subtype: "PROP_DISTANCE_DIAMETER", array_len: "", label: "Unprojected Size", description: "Diameter of brush in Blender units", sdna: "", range: Some((0.001, 3.0)), soft_range: Some((0.001, 1.0)), step: "1", precision: "-1", default: "", update: "\"rna_UnifiedPaintSettings_size_update\"", funcs: "nullptr, \"rna_UnifiedPaintSettings_unprojected_size_set\"", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "strength", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Strength", description: "How powerful the effect of the brush is when applied", sdna: "\"alpha\"", range: Some((0.0, 10.0)), soft_range: Some((0.0, 1.0)), step: "0.001", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "weight", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Weight", description: "Weight to assign in vertex groups", sdna: "\"weight\"", range: Some((0.0, 1.0)), soft_range: None, step: "0.001", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "color", kind: PropKind::FloatArray, subtype: "PROP_COLOR", array_len: "3", label: "Color", description: "", sdna: "\"color\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_color_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "secondary_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR", array_len: "3", label: "Secondary Color", description: "", sdna: "\"secondary_color\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_color_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_color_jitter", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Color Jitter", description: "Jitter brush color", sdna: "\"flag\", UNIFIED_PAINT_COLOR_JITTER", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "hue_jitter", kind: PropKind::Float, subtype: "", array_len: "", label: "Hue Jitter", description: "Color jitter effect on hue", sdna: "\"hsv_jitter[0]\"", range: Some((0.0, 1.0)), soft_range: None, step: "0.05", precision: "2", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "saturation_jitter", kind: PropKind::Float, subtype: "", array_len: "", label: "Saturation Jitter", description: "Color jitter effect on saturation", sdna: "\"hsv_jitter[1]\"", range: Some((0.0, 1.0)), soft_range: None, step: "0.05", precision: "2", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "value_jitter", kind: PropKind::Float, subtype: "", array_len: "", label: "Value Jitter", description: "Color jitter effect on value", sdna: "\"hsv_jitter[2]\"", range: Some((0.0, 1.0)), soft_range: None, step: "0.05", precision: "2", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_stroke_random_hue", kind: PropKind::Bool, subtype: "", array_len: "", label: "Stroke Random", description: "Use randomness at stroke level", sdna: "\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update(); icon(ICON_GP_SELECT_STROKES)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_stroke_random_sat", kind: PropKind::Bool, subtype: "", array_len: "", label: "Stroke Random", description: "Use randomness at stroke level", sdna: "\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update(); icon(ICON_GP_SELECT_STROKES)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_stroke_random_val", kind: PropKind::Bool, subtype: "", array_len: "", label: "Stroke Random", description: "Use randomness at stroke level", sdna: "\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update(); icon(ICON_GP_SELECT_STROKES)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_random_press_hue", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Pressure", description: "Use pressure to modulate randomness", sdna: "\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update(); icon(ICON_STYLUS_PRESSURE)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_random_press_sat", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Pressure", description: "Use pressure to modulate randomness", sdna: "\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update(); icon(ICON_STYLUS_PRESSURE)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_random_press_val", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Pressure", description: "Use pressure to modulate randomness", sdna: "\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update(); icon(ICON_STYLUS_PRESSURE)" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "input_samples", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Input Samples", description: "Number of input samples to average together to smooth the brush stroke", sdna: "\"input_samples\"", range: Some((1.0, 64.0)), soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "UnifiedPaintSettings", identifier: "use_locked_size", kind: PropKind::Enum, subtype: "", array_len: "", label: "Size Unit", description: "Measure brush size relative to the view or the scene", sdna: "\"flag\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_UnifiedPaintSettings_update\"", funcs: "", items: "brush_size_unit_items", struct_type: "", options: "context_update(); no_deg_update(); sdna_bitflag(\"flag\")" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "boundary_edges_propagation_steps", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Propagation Steps", description: "Distance where boundary edge automasking is going to protect vertices from the fully masked edge", sdna: "\"boundary_edges_propagation_steps\"", range: Some((1.0, 20.0)), soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "cavity_factor", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Cavity Factor", description: "The contrast of the cavity mask", sdna: "\"cavity_factor\"", range: Some((0.0, 5.0)), soft_range: Some((0.0, 1.0)), step: "0.1", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "cavity_blur_steps", kind: PropKind::Int, subtype: "", array_len: "", label: "Blur Steps", description: "The number of times the cavity mask is blurred", sdna: "\"cavity_blur_steps\"", range: Some((0.0, 25.0)), soft_range: Some((0.0, 10.0)), step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "cavity_curve", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Cavity Curve", description: "Curve used for the sensitivity", sdna: "\"cavity_curve\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "CurveMapping", options: "context_update(); no_deg_update(); animatable(false)" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "cavity_curve_op", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Cavity Curve", description: "Curve used for the sensitivity", sdna: "\"cavity_curve_op\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "CurveMapping", options: "context_update(); no_deg_update(); animatable(false)" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "start_normal_limit", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Area Normal Limit", description: "The range of angles that will be affected", sdna: "\"start_normal_limit\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update(); range(0.0001f, M_PI)" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "start_normal_falloff", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Area Normal Falloff", description: "Extend the angular range with a falloff gradient", sdna: "\"start_normal_falloff\"", range: Some((0.0001, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "view_normal_limit", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "View Normal Limit", description: "The range of angles that will be affected", sdna: "\"view_normal_limit\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update(); range(0.0001f, M_PI)" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "view_normal_falloff", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "View Normal Falloff", description: "Extend the angular range with a falloff gradient", sdna: "\"view_normal_falloff\"", range: Some((0.0001, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "lock_x", kind: PropKind::Bool, subtype: "", array_len: "", label: "Lock X", description: "Disallow changes to the X axis of vertices", sdna: "\"flags\", SCULPT_LOCK_X", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "lock_y", kind: PropKind::Bool, subtype: "", array_len: "", label: "Lock Y", description: "Disallow changes to the Y axis of vertices", sdna: "\"flags\", SCULPT_LOCK_Y", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "lock_z", kind: PropKind::Bool, subtype: "", array_len: "", label: "Lock Z", description: "Disallow changes to the Z axis of vertices", sdna: "\"flags\", SCULPT_LOCK_Z", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "use_deform_only", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Deform Only", description: "Use only deformation modifiers (temporary disable all constructive modifiers except multi-resolution)", sdna: "\"flags\", SCULPT_ONLY_DEFORM", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_DRAW, \"rna_Sculpt_update\"", funcs: "", items: "", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "Sculpt", identifier: "detail_size", kind: PropKind::Float, subtype: "PROP_PIXEL", array_len: "", label: "Detail Size", description: "Maximum edge length for dynamic topology sculpting (in pixels)", sdna: "", range: Some((0.5, 40.0)), soft_range: None, step: "0.1", precision: "2", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); scale_type(PROP_SCALE_CUBIC)" },
    PropertyDef { owner: "Sculpt", identifier: "detail_percent", kind: PropKind::Float, subtype: "PROP_PERCENTAGE", array_len: "", label: "Detail Percentage", description: "Maximum edge length for dynamic topology sculpting (in brush percentage)", sdna: "", range: Some((0.5, 100.0)), soft_range: None, step: "", precision: "2", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "constant_detail_resolution", kind: PropKind::Float, subtype: "", array_len: "", label: "Resolution", description: "Maximum edge length for dynamic topology sculpting (as divisor of Blender unit - higher value means smaller edge length)", sdna: "\"constant_detail\"", range: Some((0.0001, 3.0)), soft_range: Some((0.001, 1000.0)), step: "", precision: "2", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "symmetrize_direction", kind: PropKind::Enum, subtype: "", array_len: "", label: "Direction", description: "Source and destination for symmetrize operator", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "rna_enum_symmetrize_direction_items", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "detail_refine_method", kind: PropKind::Enum, subtype: "", array_len: "", label: "Detail Refine Method", description: "In dynamic-topology mode, how to add or remove mesh detail", sdna: "\"flags\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "detail_refine_items", struct_type: "", options: "sdna_bitflag(\"flags\"); no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "detail_type_method", kind: PropKind::Enum, subtype: "", array_len: "", label: "Detail Type Method", description: "In dynamic-topology mode, how mesh detail size is calculated", sdna: "\"flags\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "detail_type_items", struct_type: "", options: "sdna_bitflag(\"flags\"); no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "gravity", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Gravity", description: "Amount of gravity after each dab", sdna: "\"gravity_factor\"", range: Some((0.0, 1.0)), soft_range: None, step: "0.1", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "transform_mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Transform Mode", description: "How the transformation is going to be applied to the target", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "sculpt_transform_mode_items", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "Sculpt", identifier: "gravity_object", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Orientation", description: "Object whose Z axis defines orientation of gravity", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "editable()" },
    PropertyDef { owner: "UvSculpt", identifier: "size", kind: PropKind::Int, subtype: "PROP_PIXEL_DIAMETER", array_len: "", label: "Size", description: "", sdna: "", range: Some((1.0, 10000.0)), soft_range: Some((1.0, 1000.0)), step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "UvSculpt", identifier: "strength", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Strength", description: "", sdna: "", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); translation_context(BLT_I18NCONTEXT_AMOUNT)" },
    PropertyDef { owner: "UvSculpt", identifier: "curve_distance_falloff", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Falloff Curve", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "CurveMapping", options: "no_deg_update()" },
    PropertyDef { owner: "UvSculpt", identifier: "curve_distance_falloff_preset", kind: PropKind::Enum, subtype: "", array_len: "", label: "Falloff Curve Preset", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "nullptr, \"rna_UvSculpt_curve_preset_set\"", items: "rna_enum_brush_curve_preset_items", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_ID_CURVE_LEGACY); no_deg_update()" },
    PropertyDef { owner: "GpPaint", identifier: "color_mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Mode", description: "Paint Mode", sdna: "\"mode\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "rna_enum_gpencil_paint_mode", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "VertexPaint", identifier: "use_group_restrict", kind: PropKind::Bool, subtype: "", array_len: "", label: "Restrict", description: "Restrict painting to vertices in the group", sdna: "\"flag\", VP_FLAG_VGROUP_RESTRICT", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "PaintModeSettings", identifier: "canvas_source", kind: PropKind::Enum, subtype: "", array_len: "", label: "Source", description: "Source to select canvas from", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_PaintModeSettings_canvas_source_update\"", funcs: "", items: "rna_enum_canvas_source_items", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "PaintModeSettings", identifier: "canvas_image", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Texture", description: "Image used as painting target", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"", items: "", struct_type: "", options: "editable(); context_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "use_occlude", kind: PropKind::Bool, subtype: "", array_len: "", label: "Occlude", description: "Only paint onto the faces directly under the brush (slower)", sdna: "\"flag\", IMAGEPAINT_PROJECT_XRAY", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"flag\", IMAGEPAINT_PROJECT_XRAY); no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "use_backface_culling", kind: PropKind::Bool, subtype: "", array_len: "", label: "Cull", description: "Ignore faces pointing away from the view (faster)", sdna: "\"flag\", IMAGEPAINT_PROJECT_BACKFACE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"flag\", IMAGEPAINT_PROJECT_BACKFACE); no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "use_normal_falloff", kind: PropKind::Bool, subtype: "", array_len: "", label: "Normal", description: "Paint most on faces pointing towards the view", sdna: "\"flag\", IMAGEPAINT_PROJECT_FLAT", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "sdna_negative(\"flag\", IMAGEPAINT_PROJECT_FLAT); no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "use_stencil_layer", kind: PropKind::Bool, subtype: "", array_len: "", label: "Stencil Layer", description: "Set the mask layer from the UV map buttons", sdna: "\"flag\", IMAGEPAINT_PROJECT_LAYER_STENCIL", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_viewport_update\"", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "invert_stencil", kind: PropKind::Bool, subtype: "", array_len: "", label: "Invert", description: "Invert the stencil layer", sdna: "\"flag\", IMAGEPAINT_PROJECT_LAYER_STENCIL_INV", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_viewport_update\"", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "stencil_image", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Stencil Image", description: "Image used as stencil", sdna: "\"stencil\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_stencil_update\"", funcs: "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"", items: "", struct_type: "", options: "editable(); context_update(); no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "canvas", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Canvas", description: "Image used as canvas", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_canvas_update\"", funcs: "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"", items: "", struct_type: "", options: "editable(); context_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "clone_image", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Clone Image", description: "Image used as clone source", sdna: "\"clone\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"", items: "", struct_type: "", options: "editable(); no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "stencil_color", kind: PropKind::FloatArray, subtype: "PROP_COLOR_GAMMA", array_len: "3", label: "Stencil Color", description: "Stencil color in the viewport", sdna: "\"stencil_col\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_viewport_update\"", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "dither", kind: PropKind::Float, subtype: "", array_len: "", label: "Dither", description: "Amount of dithering when painting on byte images", sdna: "", range: Some((0.0, 2.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "use_clone_layer", kind: PropKind::Bool, subtype: "", array_len: "", label: "Clone Map", description: "Use another UV map as clone source, otherwise use the 3D cursor as the source", sdna: "\"flag\", IMAGEPAINT_PROJECT_LAYER_CLONE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_viewport_update\"", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "seam_bleed", kind: PropKind::Int, subtype: "PROP_PIXEL", array_len: "", label: "Bleed", description: "Extend paint beyond the faces' UVs to reduce seams (in pixels, slower)", sdna: "", range: None, soft_range: Some((0.0, 8.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "normal_angle", kind: PropKind::Int, subtype: "PROP_UNSIGNED", array_len: "", label: "Angle", description: "Paint most on faces pointing towards the view according to this angle", sdna: "", range: Some((0.0, 90.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "screen_grab_size", kind: PropKind::IntArray, subtype: "PROP_PIXEL", array_len: "2", label: "Screen Grab Size", description: "Size to capture the image for re-projecting", sdna: "", range: Some((512.0, 16384.0)), soft_range: Some((0.0, 0.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Mode", description: "Mode of operation for projection painting", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_mode_update\"", funcs: "", items: "paint_type_items", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "interpolation", kind: PropKind::Enum, subtype: "", array_len: "", label: "Interpolation", description: "Texture filtering type", sdna: "\"interp\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_mode_update\"", funcs: "", items: "paint_interp_items", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "missing_uvs", kind: PropKind::Bool, subtype: "", array_len: "", label: "Missing UVs", description: "A UV layer is missing on the mesh", sdna: "\"missing_data\", IMAGEPAINT_MISSING_UVS", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "ImagePaint", identifier: "missing_materials", kind: PropKind::Bool, subtype: "", array_len: "", label: "Missing Materials", description: "The mesh is missing materials", sdna: "\"missing_data\", IMAGEPAINT_MISSING_MATERIAL", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "ImagePaint", identifier: "missing_stencil", kind: PropKind::Bool, subtype: "", array_len: "", label: "Missing Stencil", description: "Image Painting does not have a stencil", sdna: "\"missing_data\", IMAGEPAINT_MISSING_STENCIL", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "ImagePaint", identifier: "missing_texture", kind: PropKind::Bool, subtype: "", array_len: "", label: "Missing Texture", description: "Image Painting does not have a texture to paint on", sdna: "\"missing_data\", IMAGEPAINT_MISSING_TEX", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "ImagePaint", identifier: "clone_alpha", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Clone Alpha", description: "Opacity of clone image display", sdna: "\"clone_alpha\"", range: Some((0.0, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ImagePaint", identifier: "clone_offset", kind: PropKind::FloatArray, subtype: "PROP_XYZ", array_len: "2", label: "Clone Offset", description: "", sdna: "\"clone_offset\"", range: None, soft_range: Some((-1.0, 1.0)), step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "tool", kind: PropKind::Enum, subtype: "", array_len: "", label: "Tool", description: "", sdna: "\"brushtype\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "nullptr, \"rna_ParticleEdit_tool_set\", \"rna_ParticleEdit_tool_itemf\"", items: "rna_enum_particle_edit_hair_brush_items", struct_type: "", options: "translation_context(BLT_I18NCONTEXT_OPERATOR_DEFAULT)" },
    PropertyDef { owner: "ParticleEdit", identifier: "select_mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Selection Mode", description: "Particle select and display mode", sdna: "\"selectmode\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_DRAW, \"rna_ParticleEdit_update\"", funcs: "", items: "select_mode_items", struct_type: "", options: "sdna_bitflag(\"selectmode\"); context_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "use_preserve_length", kind: PropKind::Bool, subtype: "", array_len: "", label: "Keep Lengths", description: "Keep path lengths constant", sdna: "\"flag\", PE_KEEP_LENGTHS", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "use_preserve_root", kind: PropKind::Bool, subtype: "", array_len: "", label: "Keep Root", description: "Keep root keys unmodified", sdna: "\"flag\", PE_LOCK_FIRST", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "use_emitter_deflect", kind: PropKind::Bool, subtype: "", array_len: "", label: "Deflect Emitter", description: "Keep paths from intersecting the emitter", sdna: "\"flag\", PE_DEFLECT_EMITTER", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "emitter_distance", kind: PropKind::Float, subtype: "PROP_DISTANCE", array_len: "", label: "Emitter Distance", description: "Distance to keep particles away from the emitter", sdna: "\"emitterdist\"", range: None, soft_range: Some((0.0, 10.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "use_fade_time", kind: PropKind::Bool, subtype: "", array_len: "", label: "Fade Time", description: "Fade paths and keys further away from current frame", sdna: "\"flag\", PE_FADE_TIME", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_DRAW, \"rna_ParticleEdit_update\"", funcs: "", items: "", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "use_auto_velocity", kind: PropKind::Bool, subtype: "", array_len: "", label: "Auto Velocity", description: "Calculate point velocities automatically", sdna: "\"flag\", PE_AUTO_VELOCITY", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "show_particles", kind: PropKind::Bool, subtype: "", array_len: "", label: "Display Particles", description: "Display actual particles", sdna: "\"flag\", PE_DRAW_PART", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_DRAW, \"rna_ParticleEdit_redo\"", funcs: "", items: "", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "use_default_interpolate", kind: PropKind::Bool, subtype: "", array_len: "", label: "Interpolate", description: "Interpolate new particles from the existing ones", sdna: "\"flag\", PE_INTERPOLATE_ADDED", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "default_key_count", kind: PropKind::Int, subtype: "", array_len: "", label: "Keys", description: "How many keys to make new particles with", sdna: "\"totaddkey\"", range: Some((2.0, 3.0)), soft_range: Some((2.0, 20.0)), step: "10", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "brush", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Brush", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_ParticleEdit_brush_get\"", items: "", struct_type: "ParticleBrush", options: "never_null()" },
    PropertyDef { owner: "ParticleEdit", identifier: "display_step", kind: PropKind::Int, subtype: "", array_len: "", label: "Steps", description: "How many steps to display the path with", sdna: "\"draw_step\"", range: Some((1.0, 10.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_DRAW, \"rna_ParticleEdit_redo\"", funcs: "", items: "", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "fade_frames", kind: PropKind::Int, subtype: "", array_len: "", label: "Frames", description: "How many frames to fade", sdna: "", range: Some((1.0, 100.0)), soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_DRAW, \"rna_ParticleEdit_update\"", funcs: "", items: "", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Type", description: "", sdna: "\"edittype\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_DRAW, \"rna_ParticleEdit_redo\"", funcs: "", items: "edit_type_items", struct_type: "", options: "context_update()" },
    PropertyDef { owner: "ParticleEdit", identifier: "is_editable", kind: PropKind::Bool, subtype: "", array_len: "", label: "Editable", description: "A valid edit mode exists", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_ParticleEdit_editable_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "ParticleEdit", identifier: "is_hair", kind: PropKind::Bool, subtype: "", array_len: "", label: "Hair", description: "Editing hair", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_ParticleEdit_hair_get\"", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "ParticleEdit", identifier: "object", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Object", description: "The edited object", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "editable(false)" },
    PropertyDef { owner: "ParticleEdit", identifier: "shape_object", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Shape Object", description: "Outer shape to use for tools", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_OBJECT | ND_DRAW, \"rna_ParticleEdit_redo\"", funcs: "nullptr, nullptr, nullptr, \"rna_Mesh_object_poll\"", items: "", struct_type: "", options: "editable(); context_update()" },
    PropertyDef { owner: "ParticleBrush", identifier: "size", kind: PropKind::Int, subtype: "PROP_PIXEL", array_len: "", label: "Radius", description: "Radius of the brush in pixels", sdna: "", range: Some((1.0, 3.0)), soft_range: Some((1.0, 500.0)), step: "10", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleBrush", identifier: "strength", kind: PropKind::Float, subtype: "PROP_FACTOR", array_len: "", label: "Strength", description: "Brush strength", sdna: "", range: Some((0.001, 1.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update(); translation_context(BLT_I18NCONTEXT_AMOUNT)" },
    PropertyDef { owner: "ParticleBrush", identifier: "count", kind: PropKind::Int, subtype: "", array_len: "", label: "Count", description: "Particle count", sdna: "", range: Some((1.0, 1000.0)), soft_range: Some((1.0, 100.0)), step: "10", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleBrush", identifier: "steps", kind: PropKind::Int, subtype: "", array_len: "", label: "Steps", description: "Brush steps", sdna: "\"step\"", range: Some((1.0, 3.0)), soft_range: Some((1.0, 50.0)), step: "10", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleBrush", identifier: "puff_mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Puff Mode", description: "", sdna: "\"invert\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "puff_mode", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleBrush", identifier: "use_puff_volume", kind: PropKind::Bool, subtype: "", array_len: "", label: "Puff Volume", description: "Apply puff to unselected end-points (helps maintain hair volume when puffing root)", sdna: "\"flag\", PE_BRUSH_DATA_PUFF_VOLUME", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleBrush", identifier: "length_mode", kind: PropKind::Enum, subtype: "", array_len: "", label: "Length Mode", description: "", sdna: "\"invert\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "length_mode", struct_type: "", options: "no_deg_update()" },
    PropertyDef { owner: "ParticleBrush", identifier: "curve", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Curve", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "\"rna_ParticleBrush_curve_get\"", items: "", struct_type: "CurveMapping", options: "" },
    PropertyDef { owner: "GPencilSculptGuide", identifier: "use_guide", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Guides", description: "Enable speed guides", sdna: "\"use_guide\"", range: None, soft_range: None, step: "", precision: "", default: "false", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptGuide", identifier: "use_snapping", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Snapping", description: "Enable snapping to guides angle or spacing options", sdna: "\"use_snapping\"", range: None, soft_range: None, step: "", precision: "", default: "false", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptGuide", identifier: "reference_object", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Object", description: "Object used for reference point", sdna: "\"reference_object\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_viewport_update\"", funcs: "", items: "", struct_type: "", options: "editable(); id_self_check()" },
    PropertyDef { owner: "GPencilSculptGuide", identifier: "reference_point", kind: PropKind::Enum, subtype: "", array_len: "", label: "Type", description: "Type of speed guide", sdna: "\"reference_point\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_viewport_update\"", funcs: "", items: "prop_gpencil_guide_references", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptGuide", identifier: "type", kind: PropKind::Enum, subtype: "", array_len: "", label: "Type", description: "Type of speed guide", sdna: "\"type\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "prop_gpencil_guidetypes", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptGuide", identifier: "angle", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Angle", description: "Direction of lines", sdna: "\"angle\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); range(-(M_PI * 2.0f), (M_PI * 2.0f)); animatable(false)" },
    PropertyDef { owner: "GPencilSculptGuide", identifier: "angle_snap", kind: PropKind::Float, subtype: "PROP_ANGLE", array_len: "", label: "Angle Snap", description: "Angle snapping", sdna: "\"angle_snap\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); range(-(M_PI * 2.0f), (M_PI * 2.0f)); animatable(false)" },
    PropertyDef { owner: "GPencilSculptGuide", identifier: "spacing", kind: PropKind::Float, subtype: "PROP_DISTANCE", array_len: "", label: "Spacing", description: "Guide spacing", sdna: "\"spacing\"", range: Some((0.0, 3.0)), soft_range: None, step: "1", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptGuide", identifier: "location", kind: PropKind::FloatArray, subtype: "PROP_DISTANCE", array_len: "3", label: "Location", description: "Custom reference point for guides", sdna: "\"location\"", range: Some((-3.0, 3.0)), soft_range: None, step: "1", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS, \"rna_ImaPaint_viewport_update\"", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "guide", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Guide", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "GPencilSculptGuide", options: "never_null(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "use_multiframe_falloff", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Falloff", description: "Use falloff effect when edit in multiframe mode to compute brush effect by frame", sdna: "\"flag\", GP_SCULPT_SETT_FLAG_FRAME_FALLOFF", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "use_thickness_curve", kind: PropKind::Bool, subtype: "", array_len: "", label: "Use Curve", description: "Use curve to define primitive stroke thickness", sdna: "\"flag\", GP_SCULPT_SETT_FLAG_PRIMITIVE_CURVE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "use_scale_thickness", kind: PropKind::Bool, subtype: "", array_len: "", label: "Scale Stroke Thickness", description: "Scale the stroke thickness when transforming strokes", sdna: "\"flag\", GP_SCULPT_SETT_FLAG_SCALE_THICKNESS", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "use_automasking_stroke", kind: PropKind::Bool, subtype: "", array_len: "", label: "Auto-Masking Strokes", description: "Affect only strokes below the cursor", sdna: "\"flag\", GP_SCULPT_SETT_FLAG_AUTOMASK_STROKE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "use_automasking_layer_stroke", kind: PropKind::Bool, subtype: "", array_len: "", label: "Auto-Masking Layer", description: "Affect only strokes below the cursor", sdna: "\"flag\", GP_SCULPT_SETT_FLAG_AUTOMASK_LAYER_STROKE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "use_automasking_material_stroke", kind: PropKind::Bool, subtype: "", array_len: "", label: "Auto-Masking Material", description: "Affect only strokes below the cursor", sdna: "\"flag\", GP_SCULPT_SETT_FLAG_AUTOMASK_MATERIAL_STROKE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "use_automasking_layer_active", kind: PropKind::Bool, subtype: "", array_len: "", label: "Auto-Masking Layer", description: "Affect only the Active Layer", sdna: "\"flag\", GP_SCULPT_SETT_FLAG_AUTOMASK_LAYER_ACTIVE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "use_automasking_material_active", kind: PropKind::Bool, subtype: "", array_len: "", label: "Auto-Masking Material", description: "Affect only the Active Material", sdna: "\"flag\", GP_SCULPT_SETT_FLAG_AUTOMASK_MATERIAL_ACTIVE", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "multiframe_falloff_curve", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Curve", description: "Custom curve to control falloff of brush effect by Grease Pencil frames", sdna: "\"cur_falloff\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "CurveMapping", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "thickness_primitive_curve", kind: PropKind::Pointer, subtype: "", array_len: "", label: "Curve", description: "Custom curve to control primitive thickness", sdna: "\"cur_primitive\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_SCENE | ND_TOOLSETTINGS", funcs: "", items: "", struct_type: "CurveMapping", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "lock_axis", kind: PropKind::Enum, subtype: "", array_len: "", label: "Lock Axis", description: "", sdna: "\"lock_axis\"", range: None, soft_range: None, step: "", precision: "", default: "", update: "NC_GPENCIL | ND_DATA", funcs: "", items: "rna_enum_gpencil_lock_axis_items", struct_type: "", options: "animatable(false)" },
    PropertyDef { owner: "GPencilSculptSettings", identifier: "intersection_threshold", kind: PropKind::Float, subtype: "", array_len: "", label: "Threshold", description: "Threshold for stroke intersections", sdna: "\"isect_threshold\"", range: Some((0.0, 10.0)), soft_range: None, step: "", precision: "", default: "0.1f", update: "", funcs: "", items: "", struct_type: "", options: "no_deg_update(); animatable(false)" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_topology", kind: PropKind::Bool, subtype: "", array_len: "", label: "Topology", description: "Affect only vertices connected to the active vertex under the brush", sdna: "\"flags\", BRUSH_AUTOMASKING_TOPOLOGY (=1)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_face_sets", kind: PropKind::Bool, subtype: "", array_len: "", label: "Face Sets", description: "Affect only vertices that share face sets with the active vertex", sdna: "\"flags\", BRUSH_AUTOMASKING_FACE_SETS (=2)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_boundary_edges", kind: PropKind::Bool, subtype: "", array_len: "", label: "Mesh Boundary Auto-Masking", description: "Do not affect non manifold boundary edges", sdna: "\"flags\", BRUSH_AUTOMASKING_BOUNDARY_EDGES (=4)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_boundary_face_sets", kind: PropKind::Bool, subtype: "", array_len: "", label: "Face Sets Boundary Automasking", description: "Do not affect vertices that belong to a face set boundary", sdna: "\"flags\", BRUSH_AUTOMASKING_BOUNDARY_FACE_SETS (=8)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_cavity", kind: PropKind::Bool, subtype: "", array_len: "", label: "Cavity Mask", description: "Do not affect vertices on peaks, based on the surface curvature", sdna: "\"flags\", BRUSH_AUTOMASKING_CAVITY_NORMAL (=16)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "nullptr, \"rna_MeshAutomaskingSettings_cavity_set\"", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_cavity_inverted", kind: PropKind::Bool, subtype: "", array_len: "", label: "Inverted Cavity Mask", description: "Do not affect vertices within crevices, based on the surface curvature", sdna: "\"flags\", BRUSH_AUTOMASKING_CAVITY_INVERTED (=32)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "nullptr, \"rna_MeshAutomaskingSettings_invert_cavity_set\"", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_custom_cavity_curve", kind: PropKind::Bool, subtype: "", array_len: "", label: "Custom Cavity Curve", description: "Use custom curve", sdna: "\"flags\", BRUSH_AUTOMASKING_CAVITY_USE_CURVE (=64)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_start_normal", kind: PropKind::Bool, subtype: "", array_len: "", label: "Area Normal", description: "Affect only vertices with a similar normal to where the stroke starts", sdna: "\"flags\", BRUSH_AUTOMASKING_BRUSH_NORMAL (=256)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_view_normal", kind: PropKind::Bool, subtype: "", array_len: "", label: "View Normal", description: "Affect only vertices with a normal that faces the viewer", sdna: "\"flags\", BRUSH_AUTOMASKING_VIEW_NORMAL (=512)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
    PropertyDef { owner: "MeshAutomaskingSettings", identifier: "use_automasking_view_occlusion", kind: PropKind::Bool, subtype: "", array_len: "", label: "Occlusion", description: "Only affect vertices that are not occluded by other faces (slower performance)", sdna: "\"flags\", BRUSH_AUTOMASKING_VIEW_OCCLUSION (=1024)", range: None, soft_range: None, step: "", precision: "", default: "", update: "\"rna_MeshAutomaskingSettings_update\"", funcs: "", items: "", struct_type: "", options: "context_update(); no_deg_update()" },
];

const PARAMS_0: &[PropertyDef] = &[
    PropertyDef { owner: "ImagePaint::detect_data", identifier: "ok", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "true", update: "", funcs: "", items: "", struct_type: "", options: "function_return()" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { owner: "ImagePaint", identifier: "detect_data", callback: "rna_ImaPaint_detect_data", description: "Check if required texpaint data exist", options: "", params: PARAMS_0 },
];

// ---------------------------------------------------------------------------
// Local stand-in model + accessor logic ported from the runtime half.
// Depsgraph/notifier/brush-sync side effects are recorded as events.
// ---------------------------------------------------------------------------

pub const PE_BRUSH_COMB: i32 = 0;
pub const PE_BRUSH_WEIGHT: i32 = 6;
pub const PSYS_GLOBAL_HAIR: i32 = 1 << 1;
pub const BRUSH_CURVE_CUSTOM: i32 = 0;
pub const BRUSH_AUTOMASKING_CAVITY_NORMAL: i32 = 1 << 4;
pub const BRUSH_AUTOMASKING_CAVITY_INVERTED: i32 = 1 << 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaintEvent {
    ObjectGeometryTag,
    ObjectShadingTag,
    SceneSyncToEvalTag,
    ParticleBatchDirtyAll,
    ParticlePathCacheFree,
    ParticleEditedNotifier,
    ModifierNotifier,
    ObjectShadingNotifier,
    DrawNotifier,
    TexPaintSlotsRefresh,
    ProjMeshDataCheck,
    ImageSpaceSync,
    BrushEditedNotifier,
    ToolSettingsNotifier,
    OverlayInvalidate,
    BrushColorSyncLegacy,
    GeomDataNotifier,
}

#[derive(Debug, Clone, Default)]
pub struct ParticleBrushData {
    pub size: i32,
    pub strength: f32,
}

#[derive(Debug, Clone)]
pub struct ParticleEditSettings {
    pub brushtype: i32,
    pub brush: [ParticleBrushData; 7],
    pub has_object: bool,
    pub has_scene: bool,
    pub has_current_edit: bool,
    pub has_particle_system: bool,
    pub events: Vec<PaintEvent>,
}

impl Default for ParticleEditSettings {
    fn default() -> Self {
        Self { brushtype: PE_BRUSH_COMB, brush: Default::default(), has_object: false,
               has_scene: false, has_current_edit: false, has_particle_system: false, events: Vec::new() }
    }
}

impl ParticleEditSettings {
    /// `rna_ParticleEdit_brush_get`: brush slot of the active tool.
    pub fn brush(&self) -> Option<&ParticleBrushData> {
        self.brush.get(self.brushtype as usize)
    }
    /// `rna_ParticleEdit_tool_set`: weight brush forces a full hair redraw.
    pub fn set_tool(&mut self, value: i32) {
        if (self.brushtype == PE_BRUSH_WEIGHT || value == PE_BRUSH_WEIGHT) && self.has_object {
            self.events.push(PaintEvent::ObjectGeometryTag);
            self.events.push(PaintEvent::ParticleEditedNotifier);
        }
        self.brushtype = value;
    }
    /// `rna_ParticleEdit_editable_get` / `rna_ParticleEdit_hair_get`.
    pub fn is_editable(&self) -> bool {
        self.has_object && self.has_scene && self.has_current_edit
    }
    pub fn is_hair(&self) -> bool {
        self.has_scene && self.has_current_edit && self.has_particle_system
    }
    /// `rna_ParticleEdit_redo`.
    pub fn redo(&mut self) {
        if !self.has_current_edit {
            return;
        }
        if self.has_object {
            self.events.push(PaintEvent::ObjectGeometryTag);
        }
        if self.has_particle_system {
            self.events.push(PaintEvent::ParticleBatchDirtyAll);
            self.events.push(PaintEvent::ParticlePathCacheFree);
        }
        self.events.push(PaintEvent::SceneSyncToEvalTag);
    }
    /// `rna_ParticleEdit_update`.
    pub fn update(&mut self) {
        if self.has_object {
            self.events.push(PaintEvent::ObjectGeometryTag);
        }
        self.events.push(PaintEvent::SceneSyncToEvalTag);
    }
}

/// Which brush enum `rna_ParticleEdit_tool_itemf` returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleToolItems {
    Hair,
    DisconnectedHair,
    Cache,
}

pub fn particle_edit_tool_items(has_context: bool, psys_flag: Option<i32>) -> ParticleToolItems {
    if has_context {
        if let Some(flag) = psys_flag {
            return if flag & PSYS_GLOBAL_HAIR != 0 {
                ParticleToolItems::DisconnectedHair
            } else {
                ParticleToolItems::Hair
            };
        }
    }
    ParticleToolItems::Cache
}

/// `rna_ParticleBrush_curve_get` always yields a null pointer.
pub fn particle_brush_curve() -> Option<()> {
    None
}

#[derive(Debug, Clone, Default)]
pub struct Paint {
    pub brush_ob_mode: Option<i32>,
    pub runtime_ob_mode: i32,
    pub events: Vec<PaintEvent>,
}

impl Paint {
    /// `rna_Paint_brush_poll`: null always passes; otherwise modes must overlap.
    pub fn brush_poll(&self, brush_ob_mode: Option<i32>) -> bool {
        match brush_ob_mode {
            None => true,
            Some(mode) => self.runtime_ob_mode & mode != 0,
        }
    }
}

/// Fixed RNA paths returned by the various `*_path` callbacks.
pub fn rna_path(struct_name: &str) -> Option<&'static str> {
    Some(match struct_name {
        "ParticleEdit" => "tool_settings.particle_edit",
        "Sculpt" => "tool_settings.sculpt",
        "ImagePaint" => "tool_settings.image_paint",
        "PaintModeSettings" => "tool_settings.paint_mode",
        "UvSculpt" => "tool_settings.uv_sculpt",
        "CurvesSculpt" => "tool_settings.curves_sculpt",
        "GpPaint" => "tool_settings.gpencil_paint",
        "GpVertexPaint" => "tool_settings.gpencil_vertex_paint",
        "GpSculptPaint" => "tool_settings.gpencil_sculpt_paint",
        "GpWeightPaint" => "tool_settings.gpencil_weight_paint",
        "ParticleBrush" => "tool_settings.particle_edit.brush",
        "GPencilSculptSettings" => "tool_settings.gpencil_sculpt",
        "GPencilSculptGuide" => "tool_settings.gpencil_sculpt.guide",
        _ => return None,
    })
}

/// `rna_VertexPaint_path`: same struct backs vertex- and weight-paint.
pub fn vertex_paint_path(is_vertex_paint: bool) -> &'static str {
    if is_vertex_paint { "tool_settings.vertex_paint" } else { "tool_settings.weight_paint" }
}

/// Update callbacks that only tag/notify, modelled as event producers.
pub fn sculpt_update(has_object: bool) -> Vec<PaintEvent> {
    if has_object { vec![PaintEvent::ObjectGeometryTag, PaintEvent::ModifierNotifier] } else { Vec::new() }
}
pub fn paint_update(has_object: bool) -> Vec<PaintEvent> {
    if has_object { vec![PaintEvent::ObjectShadingTag, PaintEvent::ObjectShadingNotifier] } else { Vec::new() }
}
pub fn imapaint_viewport_update() -> Vec<PaintEvent> {
    vec![PaintEvent::DrawNotifier]
}
pub fn imapaint_mode_or_stencil_update(active_is_mesh: bool) -> Vec<PaintEvent> {
    if active_is_mesh {
        vec![PaintEvent::TexPaintSlotsRefresh, PaintEvent::ProjMeshDataCheck, PaintEvent::DrawNotifier]
    } else {
        Vec::new()
    }
}
pub fn imapaint_canvas_update(active_is_mesh: bool) -> Vec<PaintEvent> {
    let mut events = vec![PaintEvent::ImageSpaceSync];
    if active_is_mesh {
        events.push(PaintEvent::ProjMeshDataCheck);
        events.push(PaintEvent::DrawNotifier);
    }
    events
}
pub fn paint_mode_canvas_source_update(active_is_mesh: bool) -> Vec<PaintEvent> {
    if active_is_mesh {
        vec![PaintEvent::TexPaintSlotsRefresh, PaintEvent::GeomDataNotifier]
    } else {
        Vec::new()
    }
}

/// `rna_ImaPaint_detect_data`.
pub fn imapaint_detect_data(missing_data: i32) -> bool {
    missing_data == 0
}

#[derive(Debug, Clone, Default)]
pub struct UvSculpt {
    pub curve_distance_falloff_preset: i8,
    pub has_curve_distance_falloff: bool,
}

impl UvSculpt {
    /// `rna_UvSculpt_curve_preset_set`: custom preset allocates the curve.
    pub fn set_curve_preset(&mut self, value: i32) {
        if value == BRUSH_CURVE_CUSTOM && !self.has_curve_distance_falloff {
            self.has_curve_distance_falloff = true;
        }
        self.curve_distance_falloff_preset = value as i8;
    }
}

/// Owner kinds distinguished by the automasking/unified-settings path logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsOwner {
    SceneSculpt,
    SceneVertexPaint,
    SceneWeightPaint,
    SceneImagePaint,
    SceneGpPaint,
    SceneGpVertexPaint,
    SceneGpSculptPaint,
    SceneGpWeightPaint,
    SceneCurvesSculpt,
    Brush,
    Unknown,
}

pub fn mesh_automasking_path(owner: SettingsOwner) -> Option<&'static str> {
    Some(match owner {
        SettingsOwner::SceneSculpt => "tool_settings.sculpt.mesh_automasking_settings",
        SettingsOwner::SceneVertexPaint => "tool_settings.vertex_paint.mesh_automasking_settings",
        SettingsOwner::SceneWeightPaint => "tool_settings.weight_paint.mesh_automasking_settings",
        SettingsOwner::SceneImagePaint => "tool_settings.image_paint.mesh_automasking_settings",
        SettingsOwner::Brush => "mesh_automasking_settings",
        _ => return None,
    })
}

pub fn unified_paint_settings_path(owner: SettingsOwner) -> Option<&'static str> {
    Some(match owner {
        SettingsOwner::SceneVertexPaint => "tool_settings.vertex_paint.unified_paint_settings",
        SettingsOwner::SceneWeightPaint => "tool_settings.weight_paint.unified_paint_settings",
        SettingsOwner::SceneSculpt => "tool_settings.sculpt.unified_paint_settings",
        SettingsOwner::SceneGpPaint => "tool_settings.gpencil_paint.unified_paint_settings",
        SettingsOwner::SceneGpVertexPaint => "tool_settings.gpencil_vertex_paint.unified_paint_settings",
        SettingsOwner::SceneGpSculptPaint => "tool_settings.gpencil_sculpt_paint.unified_paint_settings",
        SettingsOwner::SceneGpWeightPaint => "tool_settings.gpencil_weight_paint.unified_paint_settings",
        SettingsOwner::SceneCurvesSculpt => "tool_settings.curves_sculpt.unified_paint_settings",
        SettingsOwner::SceneImagePaint => "tool_settings.image_paint.unified_paint_settings",
        _ => return None,
    })
}

#[derive(Debug, Clone, Default)]
pub struct MeshAutomaskingSettings {
    pub flags: i32,
}

impl MeshAutomaskingSettings {
    /// Cavity and inverted-cavity are mutually exclusive.
    pub fn set_cavity(&mut self, value: bool) {
        if value {
            self.flags &= !BRUSH_AUTOMASKING_CAVITY_INVERTED;
            self.flags |= BRUSH_AUTOMASKING_CAVITY_NORMAL;
        } else {
            self.flags &= !BRUSH_AUTOMASKING_CAVITY_NORMAL;
        }
    }
    pub fn set_cavity_inverted(&mut self, value: bool) {
        if value {
            self.flags &= !BRUSH_AUTOMASKING_CAVITY_NORMAL;
            self.flags |= BRUSH_AUTOMASKING_CAVITY_INVERTED;
        } else {
            self.flags &= !BRUSH_AUTOMASKING_CAVITY_INVERTED;
        }
    }
    pub fn update_events(owner_is_brush: bool) -> Vec<PaintEvent> {
        if owner_is_brush { vec![PaintEvent::BrushEditedNotifier] } else { vec![PaintEvent::ToolSettingsNotifier] }
    }
}

#[derive(Debug, Clone)]
pub struct UnifiedPaintSettings {
    pub size: i32,
    pub unprojected_size: f32,
    pub events: Vec<PaintEvent>,
}

impl Default for UnifiedPaintSettings {
    fn default() -> Self {
        Self { size: 0, unprojected_size: 0.0, events: Vec::new() }
    }
}

impl UnifiedPaintSettings {
    /// Scale unprojected size proportionally when the pixel size changes
    /// (mirrors the brush scale helpers the setters delegate to).
    pub fn set_size(&mut self, value: i32) {
        if self.size != 0 {
            self.unprojected_size *= value as f32 / self.size as f32;
        }
        self.size = value;
    }
    pub fn set_unprojected_size(&mut self, value: f32) {
        if self.unprojected_size != 0.0 {
            self.size = (self.size as f32 * value / self.unprojected_size).round() as i32;
        }
        self.unprojected_size = value;
    }
    pub fn update(&mut self) {
        self.events.push(PaintEvent::BrushEditedNotifier);
        self.events.push(PaintEvent::ToolSettingsNotifier);
    }
    pub fn color_update(&mut self) {
        self.update();
        self.events.push(PaintEvent::BrushColorSyncLegacy);
    }
    pub fn size_update(&mut self) {
        self.events.push(PaintEvent::OverlayInvalidate);
        self.update();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particle_tool_weight_redraw() {
        let mut pset = ParticleEditSettings { has_object: true, ..Default::default() };
        pset.set_tool(PE_BRUSH_WEIGHT);
        assert_eq!(pset.brushtype, PE_BRUSH_WEIGHT);
        assert!(pset.events.contains(&PaintEvent::ObjectGeometryTag));
        assert_eq!(particle_edit_tool_items(true, Some(PSYS_GLOBAL_HAIR)), ParticleToolItems::DisconnectedHair);
        assert_eq!(particle_edit_tool_items(false, None), ParticleToolItems::Cache);
    }

    #[test]
    fn cavity_exclusive() {
        let mut settings = MeshAutomaskingSettings::default();
        settings.set_cavity(true);
        settings.set_cavity_inverted(true);
        assert_eq!(settings.flags & BRUSH_AUTOMASKING_CAVITY_NORMAL, 0);
        assert_ne!(settings.flags & BRUSH_AUTOMASKING_CAVITY_INVERTED, 0);
    }

    #[test]
    fn unified_size_scaling() {
        let mut ups = UnifiedPaintSettings { size: 50, unprojected_size: 0.5, events: Vec::new() };
        ups.set_size(100);
        assert!((ups.unprojected_size - 1.0).abs() < 1e-6);
        ups.set_unprojected_size(0.5);
        assert_eq!(ups.size, 50);
    }

    #[test]
    fn metadata_present() {
        assert!(find_struct("Sculpt").is_some());
        assert!(find_property("MeshAutomaskingSettings", "use_automasking_cavity").is_some());
        assert_eq!(enum_by_identifier(RNA_ENUM_PARTICLE_EDIT_HAIR_BRUSH_ITEMS_DATA, "WEIGHT").unwrap().value, 6);
        assert_eq!(rna_path("Sculpt"), Some("tool_settings.sculpt"));
    }
}
