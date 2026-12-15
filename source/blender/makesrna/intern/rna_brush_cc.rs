// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_brush.cc";
pub const ORIGINAL_LINES: u32 = 4363;
pub const STATUS: &str = "written-partial: all struct/property/enum definitions and capability, size, gradient, gpencil pin-mode and dynamic item-function accessors ported; omissions: depsgraph/notifier/overlay invalidation side effects (returned as BrushUpdate effects), color-ramp allocation and legacy color sync, curves-settings allocation, GP material pinning against the active object, RNA runtime registration and Python binding, enum separator entries";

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

/// Enum item table `prop_direction_items` (2 items).
pub const PROP_DIRECTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "ADD", icon: "ICON_ADD", name: "Add", description: "Add effect of brush" },
    EnumItem { value: 512, value_expr: "BRUSH_DIR_IN", identifier: "SUBTRACT", icon: "ICON_REMOVE", name: "Subtract", description: "Subtract effect of brush" },
];

/// Enum item table `sculpt_stroke_method_items` (7 items).
pub const SCULPT_STROKE_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_STROKE_DOTS", identifier: "DOTS", icon: "0", name: "Dots", description: "Apply paint on each mouse move step" },
    EnumItem { value: 4, value_expr: "BRUSH_STROKE_DRAG_DOT", identifier: "DRAG_DOT", icon: "0", name: "Drag Dot", description: "Allows a single dot to be carefully positioned" },
    EnumItem { value: 3, value_expr: "BRUSH_STROKE_SPACE", identifier: "SPACE", icon: "0", name: "Space", description: "Limit brush application to the distance specified by spacing" },
    EnumItem { value: 1, value_expr: "BRUSH_STROKE_AIRBRUSH", identifier: "AIRBRUSH", icon: "0", name: "Airbrush", description: "Keep applying paint effect while holding mouse (spray)" },
    EnumItem { value: 2, value_expr: "BRUSH_STROKE_ANCHORED", identifier: "ANCHORED", icon: "0", name: "Anchored", description: "Keep the brush anchored to the initial location" },
    EnumItem { value: 5, value_expr: "BRUSH_STROKE_LINE", identifier: "LINE", icon: "0", name: "Line", description: "Draw a line with dabs separated according to spacing" },
    EnumItem { value: 6, value_expr: "BRUSH_STROKE_CURVE", identifier: "CURVE", icon: "0", name: "Curve", description: "Define the stroke curve with a Bézier curve (dabs are separated according to spacing)" },
];

/// Enum item table `rna_enum_brush_texture_slot_map_all_mode_items` (6 items).
pub const RNA_ENUM_BRUSH_TEXTURE_SLOT_MAP_ALL_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "MTEX_MAP_MODE_VIEW", identifier: "VIEW_PLANE", icon: "0", name: "View Plane", description: "" },
    EnumItem { value: 3, value_expr: "MTEX_MAP_MODE_AREA", identifier: "AREA_PLANE", icon: "0", name: "Area Plane", description: "" },
    EnumItem { value: 1, value_expr: "MTEX_MAP_MODE_TILED", identifier: "TILED", icon: "0", name: "Tiled", description: "" },
    EnumItem { value: 2, value_expr: "MTEX_MAP_MODE_3D", identifier: "3D", icon: "0", name: "3D", description: "" },
    EnumItem { value: 4, value_expr: "MTEX_MAP_MODE_RANDOM", identifier: "RANDOM", icon: "0", name: "Random", description: "" },
    EnumItem { value: 5, value_expr: "MTEX_MAP_MODE_STENCIL", identifier: "STENCIL", icon: "0", name: "Stencil", description: "" },
];

/// Enum item table `rna_enum_brush_curve_preset_items_data` (10 items).
pub const RNA_ENUM_BRUSH_CURVE_PRESET_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_CURVE_CUSTOM", identifier: "CUSTOM", icon: "ICON_RNDCURVE", name: "Custom", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_CURVE_SMOOTH", identifier: "SMOOTH", icon: "ICON_SMOOTHCURVE", name: "Smooth", description: "" },
    EnumItem { value: 9, value_expr: "BRUSH_CURVE_SMOOTHER", identifier: "SMOOTHER", icon: "ICON_SMOOTHCURVE", name: "Smoother", description: "" },
    EnumItem { value: 2, value_expr: "BRUSH_CURVE_SPHERE", identifier: "SPHERE", icon: "ICON_SPHERECURVE", name: "Sphere", description: "" },
    EnumItem { value: 3, value_expr: "BRUSH_CURVE_ROOT", identifier: "ROOT", icon: "ICON_ROOTCURVE", name: "Root", description: "" },
    EnumItem { value: 4, value_expr: "BRUSH_CURVE_SHARP", identifier: "SHARP", icon: "ICON_SHARPCURVE", name: "Sharp", description: "" },
    EnumItem { value: 5, value_expr: "BRUSH_CURVE_LIN", identifier: "LIN", icon: "ICON_LINCURVE", name: "Linear", description: "" },
    EnumItem { value: 6, value_expr: "BRUSH_CURVE_POW4", identifier: "POW4", icon: "ICON_SHARPCURVE", name: "Sharper", description: "" },
    EnumItem { value: 7, value_expr: "BRUSH_CURVE_INVSQUARE", identifier: "INVSQUARE", icon: "ICON_INVERSESQUARECURVE", name: "Inverse Square", description: "" },
    EnumItem { value: 8, value_expr: "BRUSH_CURVE_CONSTANT", identifier: "CONSTANT", icon: "ICON_NOCURVE", name: "Constant", description: "" },
];

/// Enum item table `rna_enum_shared_automasking_flag_items_data` (10 items).
pub const RNA_ENUM_SHARED_AUTOMASKING_FLAG_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "BRUSH_AUTOMASKING_TOPOLOGY", identifier: "use_automasking_topology", icon: "0", name: "Topology", description: "Affect only vertices connected to the active vertex under the brush" },
    EnumItem { value: 2, value_expr: "BRUSH_AUTOMASKING_FACE_SETS", identifier: "use_automasking_face_sets", icon: "0", name: "Face Sets", description: "Affect only vertices that share face sets with the active vertex" },
    EnumItem { value: 4, value_expr: "BRUSH_AUTOMASKING_BOUNDARY_EDGES", identifier: "use_automasking_boundary_edges", icon: "0", name: "Mesh Boundary Auto-Masking", description: "Do not affect non manifold boundary edges" },
    EnumItem { value: 8, value_expr: "BRUSH_AUTOMASKING_BOUNDARY_FACE_SETS", identifier: "use_automasking_boundary_face_sets", icon: "0", name: "Face Sets Boundary Automasking", description: "Do not affect vertices that belong to a face set boundary" },
    EnumItem { value: 16, value_expr: "BRUSH_AUTOMASKING_CAVITY_NORMAL", identifier: "use_automasking_cavity", icon: "0", name: "Cavity Mask", description: "Do not affect vertices on peaks, based on the surface curvature" },
    EnumItem { value: 32, value_expr: "BRUSH_AUTOMASKING_CAVITY_INVERTED", identifier: "use_automasking_cavity_inverted", icon: "0", name: "Inverted Cavity Mask", description: "Do not affect vertices within crevices, based on the surface curvature" },
    EnumItem { value: 64, value_expr: "BRUSH_AUTOMASKING_CAVITY_USE_CURVE", identifier: "use_automasking_custom_cavity_curve", icon: "0", name: "Custom Cavity Curve", description: "Use custom curve" },
    EnumItem { value: 256, value_expr: "BRUSH_AUTOMASKING_BRUSH_NORMAL", identifier: "use_automasking_start_normal", icon: "0", name: "Area Normal", description: "Affect only vertices with a similar normal to where the stroke starts" },
    EnumItem { value: 512, value_expr: "BRUSH_AUTOMASKING_VIEW_NORMAL", identifier: "use_automasking_view_normal", icon: "0", name: "View Normal", description: "Affect only vertices with a normal that faces the viewer" },
    EnumItem { value: 1024, value_expr: "BRUSH_AUTOMASKING_VIEW_OCCLUSION", identifier: "use_automasking_view_occlusion", icon: "0", name: "Occlusion", description: "Only affect vertices that are not occluded by other faces (slower performance)" },
];

/// Enum item table `rna_enum_brush_sculpt_brush_type_items_data` (32 items).
pub const RNA_ENUM_BRUSH_SCULPT_BRUSH_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "SCULPT_BRUSH_TYPE_DRAW", identifier: "DRAW", icon: "0", name: "Draw", description: "" },
    EnumItem { value: 20, value_expr: "SCULPT_BRUSH_TYPE_DRAW_SHARP", identifier: "DRAW_SHARP", icon: "0", name: "Draw Sharp", description: "" },
    EnumItem { value: 8, value_expr: "SCULPT_BRUSH_TYPE_CLAY", identifier: "CLAY", icon: "0", name: "Clay", description: "" },
    EnumItem { value: 18, value_expr: "SCULPT_BRUSH_TYPE_CLAY_STRIPS", identifier: "CLAY_STRIPS", icon: "0", name: "Clay Strips", description: "" },
    EnumItem { value: 25, value_expr: "SCULPT_BRUSH_TYPE_CLAY_THUMB", identifier: "CLAY_THUMB", icon: "0", name: "Clay Thumb", description: "" },
    EnumItem { value: 6, value_expr: "SCULPT_BRUSH_TYPE_LAYER", identifier: "LAYER", icon: "0", name: "Layer", description: "" },
    EnumItem { value: 4, value_expr: "SCULPT_BRUSH_TYPE_INFLATE", identifier: "INFLATE", icon: "0", name: "Inflate", description: "" },
    EnumItem { value: 17, value_expr: "SCULPT_BRUSH_TYPE_BLOB", identifier: "BLOB", icon: "0", name: "Blob", description: "" },
    EnumItem { value: 16, value_expr: "SCULPT_BRUSH_TYPE_CREASE", identifier: "CREASE", icon: "0", name: "Crease", description: "" },
    EnumItem { value: 2, value_expr: "SCULPT_BRUSH_TYPE_SMOOTH", identifier: "SMOOTH", icon: "0", name: "Smooth", description: "" },
    EnumItem { value: 33, value_expr: "SCULPT_BRUSH_TYPE_PLANE", identifier: "PLANE", icon: "0", name: "Plane", description: "" },
    EnumItem { value: 23, value_expr: "SCULPT_BRUSH_TYPE_MULTIPLANE_SCRAPE", identifier: "MULTIPLANE_SCRAPE", icon: "0", name: "Multi-plane Scrape", description: "" },
    EnumItem { value: 3, value_expr: "SCULPT_BRUSH_TYPE_PINCH", identifier: "PINCH", icon: "0", name: "Pinch", description: "" },
    EnumItem { value: 5, value_expr: "SCULPT_BRUSH_TYPE_GRAB", identifier: "GRAB", icon: "0", name: "Grab", description: "" },
    EnumItem { value: 21, value_expr: "SCULPT_BRUSH_TYPE_ELASTIC_DEFORM", identifier: "ELASTIC_DEFORM", icon: "0", name: "Elastic Deform", description: "" },
    EnumItem { value: 13, value_expr: "SCULPT_BRUSH_TYPE_SNAKE_HOOK", identifier: "SNAKE_HOOK", icon: "0", name: "Snake Hook", description: "" },
    EnumItem { value: 12, value_expr: "SCULPT_BRUSH_TYPE_THUMB", identifier: "THUMB", icon: "0", name: "Thumb", description: "" },
    EnumItem { value: 22, value_expr: "SCULPT_BRUSH_TYPE_POSE", identifier: "POSE", icon: "0", name: "Pose", description: "" },
    EnumItem { value: 11, value_expr: "SCULPT_BRUSH_TYPE_NUDGE", identifier: "NUDGE", icon: "0", name: "Nudge", description: "" },
    EnumItem { value: 14, value_expr: "SCULPT_BRUSH_TYPE_ROTATE", identifier: "ROTATE", icon: "0", name: "Rotate", description: "" },
    EnumItem { value: 24, value_expr: "SCULPT_BRUSH_TYPE_SLIDE_RELAX", identifier: "TOPOLOGY", icon: "0", name: "Slide Relax", description: "" },
    EnumItem { value: 30, value_expr: "SCULPT_BRUSH_TYPE_BOUNDARY", identifier: "BOUNDARY", icon: "0", name: "Boundary", description: "" },
    EnumItem { value: 35, value_expr: "SCULPT_BRUSH_TYPE_SCENE_PROJECT", identifier: "SCENE_PROJECT", icon: "0", name: "Scene Project", description: "" },
    EnumItem { value: 26, value_expr: "SCULPT_BRUSH_TYPE_CLOTH", identifier: "CLOTH", icon: "0", name: "Cloth", description: "" },
    EnumItem { value: 15, value_expr: "SCULPT_BRUSH_TYPE_SIMPLIFY", identifier: "SIMPLIFY", icon: "0", name: "Simplify", description: "" },
    EnumItem { value: 19, value_expr: "SCULPT_BRUSH_TYPE_MASK", identifier: "MASK", icon: "0", name: "Mask", description: "" },
    EnumItem { value: 27, value_expr: "SCULPT_BRUSH_TYPE_DRAW_FACE_SETS", identifier: "DRAW_FACE_SETS", icon: "0", name: "Draw Face Sets", description: "" },
    EnumItem { value: 31, value_expr: "SCULPT_BRUSH_TYPE_DISPLACEMENT_ERASER", identifier: "DISPLACEMENT_ERASER", icon: "0", name: "Multires Displacement Eraser", description: "" },
    EnumItem { value: 32, value_expr: "SCULPT_BRUSH_TYPE_DISPLACEMENT_SMEAR", identifier: "DISPLACEMENT_SMEAR", icon: "0", name: "Multires Displacement Smear", description: "" },
    EnumItem { value: 28, value_expr: "SCULPT_BRUSH_TYPE_PAINT", identifier: "PAINT", icon: "0", name: "Paint", description: "" },
    EnumItem { value: 29, value_expr: "SCULPT_BRUSH_TYPE_SMEAR", identifier: "SMEAR", icon: "0", name: "Smear", description: "" },
    EnumItem { value: 34, value_expr: "SCULPT_BRUSH_TYPE_BLUR", identifier: "BLUR", icon: "0", name: "Blur", description: "" },
];

/// Enum item table `rna_enum_brush_vertex_brush_type_items_data` (4 items).
pub const RNA_ENUM_BRUSH_VERTEX_BRUSH_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "VPAINT_BRUSH_TYPE_DRAW", identifier: "DRAW", icon: "0", name: "Draw", description: "" },
    EnumItem { value: 1, value_expr: "VPAINT_BRUSH_TYPE_BLUR", identifier: "BLUR", icon: "0", name: "Blur", description: "" },
    EnumItem { value: 2, value_expr: "VPAINT_BRUSH_TYPE_AVERAGE", identifier: "AVERAGE", icon: "0", name: "Average", description: "" },
    EnumItem { value: 3, value_expr: "VPAINT_BRUSH_TYPE_SMEAR", identifier: "SMEAR", icon: "0", name: "Smear", description: "" },
];

/// Enum item table `rna_enum_brush_weight_brush_type_items_data` (4 items).
pub const RNA_ENUM_BRUSH_WEIGHT_BRUSH_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "WPAINT_BRUSH_TYPE_DRAW", identifier: "DRAW", icon: "0", name: "Draw", description: "" },
    EnumItem { value: 1, value_expr: "WPAINT_BRUSH_TYPE_BLUR", identifier: "BLUR", icon: "0", name: "Blur", description: "" },
    EnumItem { value: 2, value_expr: "WPAINT_BRUSH_TYPE_AVERAGE", identifier: "AVERAGE", icon: "0", name: "Average", description: "" },
    EnumItem { value: 3, value_expr: "WPAINT_BRUSH_TYPE_SMEAR", identifier: "SMEAR", icon: "0", name: "Smear", description: "" },
];

/// Enum item table `rna_enum_brush_image_brush_type_items_data` (6 items).
pub const RNA_ENUM_BRUSH_IMAGE_BRUSH_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "IMAGE_PAINT_BRUSH_TYPE_DRAW", identifier: "DRAW", icon: "0", name: "Draw", description: "" },
    EnumItem { value: 1, value_expr: "IMAGE_PAINT_BRUSH_TYPE_SOFTEN", identifier: "SOFTEN", icon: "0", name: "Soften", description: "" },
    EnumItem { value: 2, value_expr: "IMAGE_PAINT_BRUSH_TYPE_SMEAR", identifier: "SMEAR", icon: "0", name: "Smear", description: "" },
    EnumItem { value: 3, value_expr: "IMAGE_PAINT_BRUSH_TYPE_CLONE", identifier: "CLONE", icon: "0", name: "Clone", description: "" },
    EnumItem { value: 4, value_expr: "IMAGE_PAINT_BRUSH_TYPE_FILL", identifier: "FILL", icon: "0", name: "Fill", description: "" },
    EnumItem { value: 5, value_expr: "IMAGE_PAINT_BRUSH_TYPE_MASK", identifier: "MASK", icon: "0", name: "Mask", description: "" },
];

/// Enum item table `rna_enum_brush_gpencil_types_items_data` (4 items).
pub const RNA_ENUM_BRUSH_GPENCIL_TYPES_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GPAINT_BRUSH_TYPE_DRAW", identifier: "DRAW", icon: "ICON_STROKE", name: "Draw", description: "The brush is of type used for drawing strokes" },
    EnumItem { value: 1, value_expr: "GPAINT_BRUSH_TYPE_FILL", identifier: "FILL", icon: "ICON_COLOR", name: "Fill", description: "The brush is of type used for filling areas" },
    EnumItem { value: 2, value_expr: "GPAINT_BRUSH_TYPE_ERASE", identifier: "ERASE", icon: "ICON_PANEL_CLOSE", name: "Erase", description: "The brush is used for erasing strokes" },
    EnumItem { value: 3, value_expr: "GPAINT_BRUSH_TYPE_TINT", identifier: "TINT", icon: "0", name: "Tint", description: "The brush is of type used for tinting strokes" },
];

/// Enum item table `rna_enum_brush_gpencil_vertex_types_items_data` (5 items).
pub const RNA_ENUM_BRUSH_GPENCIL_VERTEX_TYPES_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GPVERTEX_BRUSH_TYPE_DRAW", identifier: "DRAW", icon: "0", name: "Draw", description: "Paint a color on stroke points" },
    EnumItem { value: 1, value_expr: "GPVERTEX_BRUSH_TYPE_BLUR", identifier: "BLUR", icon: "0", name: "Blur", description: "Smooth out the colors of adjacent stroke points" },
    EnumItem { value: 2, value_expr: "GPVERTEX_BRUSH_TYPE_AVERAGE", identifier: "AVERAGE", icon: "0", name: "Average", description: "Smooth out colors with the average color under the brush" },
    EnumItem { value: 4, value_expr: "GPVERTEX_BRUSH_TYPE_SMEAR", identifier: "SMEAR", icon: "0", name: "Smear", description: "Smudge colors by grabbing and dragging them" },
    EnumItem { value: 5, value_expr: "GPVERTEX_BRUSH_TYPE_REPLACE", identifier: "REPLACE", icon: "0", name: "Replace", description: "Replace the color of stroke points that already have a color applied" },
];

/// Enum item table `rna_enum_brush_gpencil_sculpt_types_items_data` (9 items).
pub const RNA_ENUM_BRUSH_GPENCIL_SCULPT_TYPES_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GPSCULPT_BRUSH_TYPE_SMOOTH", identifier: "SMOOTH", icon: "0", name: "Smooth", description: "Smooth stroke points" },
    EnumItem { value: 1, value_expr: "GPSCULPT_BRUSH_TYPE_THICKNESS", identifier: "THICKNESS", icon: "0", name: "Thickness", description: "Adjust thickness of strokes" },
    EnumItem { value: 2, value_expr: "GPSCULPT_BRUSH_TYPE_STRENGTH", identifier: "STRENGTH", icon: "0", name: "Strength", description: "Adjust color strength of strokes" },
    EnumItem { value: 7, value_expr: "GPSCULPT_BRUSH_TYPE_RANDOMIZE", identifier: "RANDOMIZE", icon: "0", name: "Randomize", description: "Introduce jitter/randomness into strokes" },
    EnumItem { value: 3, value_expr: "GPSCULPT_BRUSH_TYPE_GRAB", identifier: "GRAB", icon: "0", name: "Grab", description: "Translate the set of points initially within the brush circle" },
    EnumItem { value: 4, value_expr: "GPSCULPT_BRUSH_TYPE_PUSH", identifier: "PUSH", icon: "0", name: "Push", description: "Move points out of the way, as if combing them" },
    EnumItem { value: 5, value_expr: "GPSCULPT_BRUSH_TYPE_TWIST", identifier: "TWIST", icon: "0", name: "Twist", description: "Rotate points around the midpoint of the brush" },
    EnumItem { value: 6, value_expr: "GPSCULPT_BRUSH_TYPE_PINCH", identifier: "PINCH", icon: "0", name: "Pinch", description: "Pull points towards the midpoint of the brush" },
    EnumItem { value: 8, value_expr: "GPSCULPT_BRUSH_TYPE_CLONE", identifier: "CLONE", icon: "0", name: "Clone", description: "Paste copies of the strokes stored on the internal clipboard" },
];

/// Enum item table `rna_enum_brush_gpencil_weight_types_items_data` (4 items).
pub const RNA_ENUM_BRUSH_GPENCIL_WEIGHT_TYPES_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GPWEIGHT_BRUSH_TYPE_DRAW", identifier: "WEIGHT", icon: "0", name: "Weight", description: "Paint weight in active vertex group" },
    EnumItem { value: 1, value_expr: "GPWEIGHT_BRUSH_TYPE_BLUR", identifier: "BLUR", icon: "0", name: "Blur", description: "Blur weight in active vertex group" },
    EnumItem { value: 2, value_expr: "GPWEIGHT_BRUSH_TYPE_AVERAGE", identifier: "AVERAGE", icon: "0", name: "Average", description: "Average weight in active vertex group" },
    EnumItem { value: 3, value_expr: "GPWEIGHT_BRUSH_TYPE_SMEAR", identifier: "SMEAR", icon: "0", name: "Smear", description: "Smear weight in active vertex group" },
];

/// Enum item table `rna_enum_brush_curves_sculpt_brush_type_items_data` (12 items).
pub const RNA_ENUM_BRUSH_CURVES_SCULPT_BRUSH_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 5, value_expr: "CURVES_SCULPT_BRUSH_TYPE_SELECTION_PAINT", identifier: "SELECTION_PAINT", icon: "0", name: "Paint Selection", description: "" },
    EnumItem { value: 3, value_expr: "CURVES_SCULPT_BRUSH_TYPE_ADD", identifier: "ADD", icon: "0", name: "Add", description: "" },
    EnumItem { value: 1, value_expr: "CURVES_SCULPT_BRUSH_TYPE_DELETE", identifier: "DELETE", icon: "0", name: "Delete", description: "" },
    EnumItem { value: 9, value_expr: "CURVES_SCULPT_BRUSH_TYPE_DENSITY", identifier: "DENSITY", icon: "0", name: "Density", description: "" },
    EnumItem { value: 0, value_expr: "CURVES_SCULPT_BRUSH_TYPE_COMB", identifier: "COMB", icon: "0", name: "Comb", description: "" },
    EnumItem { value: 2, value_expr: "CURVES_SCULPT_BRUSH_TYPE_SNAKE_HOOK", identifier: "SNAKE_HOOK", icon: "0", name: "Snake Hook", description: "" },
    EnumItem { value: 4, value_expr: "CURVES_SCULPT_BRUSH_TYPE_GROW_SHRINK", identifier: "GROW_SHRINK", icon: "0", name: "Grow / Shrink", description: "" },
    EnumItem { value: 11, value_expr: "CURVES_SCULPT_BRUSH_TYPE_CUT", identifier: "CUT", icon: "0", name: "Cut", description: "" },
    EnumItem { value: 6, value_expr: "CURVES_SCULPT_BRUSH_TYPE_PINCH", identifier: "PINCH", icon: "0", name: "Pinch", description: "" },
    EnumItem { value: 8, value_expr: "CURVES_SCULPT_BRUSH_TYPE_PUFF", identifier: "PUFF", icon: "0", name: "Puff", description: "" },
    EnumItem { value: 7, value_expr: "CURVES_SCULPT_BRUSH_TYPE_SMOOTH", identifier: "SMOOTH", icon: "0", name: "Smooth", description: "" },
    EnumItem { value: 10, value_expr: "CURVES_SCULPT_BRUSH_TYPE_SLIDE", identifier: "SLIDE", icon: "0", name: "Slide", description: "" },
];

/// Enum item table `rna_enum_gpencil_brush_eraser_modes_items` (3 items).
pub const RNA_ENUM_GPENCIL_BRUSH_ERASER_MODES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GP_BRUSH_ERASER_SOFT", identifier: "SOFT", icon: "0", name: "Dissolve", description: "Erase strokes, fading their points strength and thickness" },
    EnumItem { value: 1, value_expr: "GP_BRUSH_ERASER_HARD", identifier: "HARD", icon: "0", name: "Point", description: "Erase stroke points" },
    EnumItem { value: 2, value_expr: "GP_BRUSH_ERASER_STROKE", identifier: "STROKE", icon: "0", name: "Stroke", description: "Erase entire strokes" },
];

/// Enum item table `rna_enum_gpencil_fill_draw_modes_items` (3 items).
pub const RNA_ENUM_GPENCIL_FILL_DRAW_MODES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GP_FILL_DMODE_BOTH", identifier: "BOTH", icon: "0", name: "All", description: "Use both visible strokes and edit lines as fill boundary limits" },
    EnumItem { value: 1, value_expr: "GP_FILL_DMODE_STROKE", identifier: "STROKE", icon: "0", name: "Strokes", description: "Use visible strokes as fill boundary limits" },
    EnumItem { value: 2, value_expr: "GP_FILL_DMODE_CONTROL", identifier: "CONTROL", icon: "0", name: "Edit Lines", description: "Use edit lines as fill boundary limits" },
];

/// Enum item table `rna_enum_gpencil_fill_extend_modes_items` (2 items).
pub const RNA_ENUM_GPENCIL_FILL_EXTEND_MODES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GP_FILL_EMODE_EXTEND", identifier: "EXTEND", icon: "0", name: "Extend", description: "Extend strokes in straight lines" },
    EnumItem { value: 1, value_expr: "GP_FILL_EMODE_RADIUS", identifier: "RADIUS", icon: "0", name: "Radius", description: "Connect endpoints that are close together" },
];

/// Enum item table `rna_enum_gpencil_fill_layers_modes_items` (6 items).
pub const RNA_ENUM_GPENCIL_FILL_LAYERS_MODES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GP_FILL_GPLMODE_VISIBLE", identifier: "VISIBLE", icon: "0", name: "Visible", description: "Visible layers" },
    EnumItem { value: 1, value_expr: "GP_FILL_GPLMODE_ACTIVE", identifier: "ACTIVE", icon: "0", name: "Active", description: "Only active layer" },
    EnumItem { value: 4, value_expr: "GP_FILL_GPLMODE_ABOVE", identifier: "ABOVE", icon: "0", name: "Layer Above", description: "Layer above active" },
    EnumItem { value: 5, value_expr: "GP_FILL_GPLMODE_BELOW", identifier: "BELOW", icon: "0", name: "Layer Below", description: "Layer below active" },
    EnumItem { value: 2, value_expr: "GP_FILL_GPLMODE_ALL_ABOVE", identifier: "ALL_ABOVE", icon: "0", name: "All Above", description: "All layers above active" },
    EnumItem { value: 3, value_expr: "GP_FILL_GPLMODE_ALL_BELOW", identifier: "ALL_BELOW", icon: "0", name: "All Below", description: "All layers below active" },
];

/// Enum item table `rna_enum_gpencil_fill_direction_items` (2 items).
pub const RNA_ENUM_GPENCIL_FILL_DIRECTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NORMAL", icon: "ICON_ADD", name: "Normal", description: "Fill internal area" },
    EnumItem { value: 512, value_expr: "BRUSH_DIR_IN", identifier: "INVERT", icon: "ICON_REMOVE", name: "Inverted", description: "Fill inverted area" },
];

/// Enum item table `rna_enum_gpencil_fill_solver_items` (2 items).
pub const RNA_ENUM_GPENCIL_FILL_SOLVER_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GP_FILL_SOLVER_DELAUNAY", identifier: "DELAUNAY", icon: "0", name: "Delaunay", description: "Use the exact geometry to create fills" },
    EnumItem { value: 1, value_expr: "GP_FILL_SOLVER_PIXEL", identifier: "PIXEL", icon: "0", name: "Pixel", description: "Use pixel based flooding to create fills" },
];

/// Enum item table `rna_enum_gpencil_brush_modes_items` (3 items).
pub const RNA_ENUM_GPENCIL_BRUSH_MODES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GP_BRUSH_MODE_ACTIVE", identifier: "ACTIVE", icon: "0", name: "Active", description: "Use current mode" },
    EnumItem { value: 1, value_expr: "GP_BRUSH_MODE_MATERIAL", identifier: "MATERIAL", icon: "0", name: "Material", description: "Use always material mode" },
    EnumItem { value: 2, value_expr: "GP_BRUSH_MODE_VERTEXCOLOR", identifier: "VERTEXCOLOR", icon: "0", name: "Vertex Color", description: "Use always Vertex Color mode" },
];

/// Enum item table `prop_smooth_direction_items` (2 items).
pub const PROP_SMOOTH_DIRECTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "SMOOTH", icon: "ICON_ADD", name: "Smooth", description: "Smooth the surface" },
    EnumItem { value: 512, value_expr: "BRUSH_DIR_IN", identifier: "ENHANCE_DETAILS", icon: "ICON_REMOVE", name: "Enhance Details", description: "Enhance the surface detail" },
];

/// Enum item table `prop_pinch_magnify_items` (2 items).
pub const PROP_PINCH_MAGNIFY_ITEMS: &[EnumItem] = &[
    EnumItem { value: 512, value_expr: "BRUSH_DIR_IN", identifier: "MAGNIFY", icon: "ICON_ADD", name: "Magnify", description: "Subtract effect of brush" },
    EnumItem { value: 0, value_expr: "0", identifier: "PINCH", icon: "ICON_REMOVE", name: "Pinch", description: "Add effect of brush" },
];

/// Enum item table `prop_inflate_deflate_items` (2 items).
pub const PROP_INFLATE_DEFLATE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "INFLATE", icon: "ICON_ADD", name: "Inflate", description: "Add effect of brush" },
    EnumItem { value: 512, value_expr: "BRUSH_DIR_IN", identifier: "DEFLATE", icon: "ICON_REMOVE", name: "Deflate", description: "Subtract effect of brush" },
];

/// Enum item table `prop_soften_sharpen_items` (2 items).
pub const PROP_SOFTEN_SHARPEN_ITEMS: &[EnumItem] = &[
    EnumItem { value: 512, value_expr: "BRUSH_DIR_IN", identifier: "SHARPEN", icon: "ICON_ADD", name: "Sharpen", description: "Sharpen effect of brush" },
    EnumItem { value: 0, value_expr: "0", identifier: "SOFTEN", icon: "ICON_REMOVE", name: "Soften", description: "Blur effect of brush" },
];

/// Enum item table `prop_pinch_items` (2 items).
pub const PROP_PINCH_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "ADD", icon: "ICON_ADD", name: "Pinch", description: "Add effect of brush" },
    EnumItem { value: 512, value_expr: "BRUSH_DIR_IN", identifier: "SUBTRACT", icon: "ICON_REMOVE", name: "Inflate", description: "Subtract effect of brush" },
];

/// Enum item table `prop_twist_items` (2 items).
pub const PROP_TWIST_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "ADD", icon: "ICON_ADD", name: "Counter-Clockwise", description: "Add effect of brush" },
    EnumItem { value: 512, value_expr: "BRUSH_DIR_IN", identifier: "SUBTRACT", icon: "ICON_REMOVE", name: "Clockwise", description: "Subtract effect of brush" },
];

/// Enum item table `brush_stroke_method_items` (5 items).
pub const BRUSH_STROKE_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_STROKE_DOTS", identifier: "DOTS", icon: "0", name: "Dots", description: "Apply paint on each mouse move step" },
    EnumItem { value: 3, value_expr: "BRUSH_STROKE_SPACE", identifier: "SPACE", icon: "0", name: "Space", description: "Limit brush application to the distance specified by spacing" },
    EnumItem { value: 1, value_expr: "BRUSH_STROKE_AIRBRUSH", identifier: "AIRBRUSH", icon: "0", name: "Airbrush", description: "Keep applying paint effect while holding mouse (spray)" },
    EnumItem { value: 5, value_expr: "BRUSH_STROKE_LINE", identifier: "LINE", icon: "0", name: "Line", description: "Draw a line with dabs separated according to spacing" },
    EnumItem { value: 6, value_expr: "BRUSH_STROKE_CURVE", identifier: "CURVE", icon: "0", name: "Curve", description: "Define the stroke curve with a Bézier curve. Dabs are separated according to spacing." },
];

/// Enum item table `rna_enum_brush_texture_slot_map_texture_mode_items` (5 items).
pub const RNA_ENUM_BRUSH_TEXTURE_SLOT_MAP_TEXTURE_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "MTEX_MAP_MODE_VIEW", identifier: "VIEW_PLANE", icon: "0", name: "View Plane", description: "" },
    EnumItem { value: 1, value_expr: "MTEX_MAP_MODE_TILED", identifier: "TILED", icon: "0", name: "Tiled", description: "" },
    EnumItem { value: 2, value_expr: "MTEX_MAP_MODE_3D", identifier: "3D", icon: "0", name: "3D", description: "" },
    EnumItem { value: 4, value_expr: "MTEX_MAP_MODE_RANDOM", identifier: "RANDOM", icon: "0", name: "Random", description: "" },
    EnumItem { value: 5, value_expr: "MTEX_MAP_MODE_STENCIL", identifier: "STENCIL", icon: "0", name: "Stencil", description: "" },
];

/// Enum item table `prop_mask_paint_map_mode_items` (4 items).
pub const PROP_MASK_PAINT_MAP_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "MTEX_MAP_MODE_VIEW", identifier: "VIEW_PLANE", icon: "0", name: "View Plane", description: "" },
    EnumItem { value: 1, value_expr: "MTEX_MAP_MODE_TILED", identifier: "TILED", icon: "0", name: "Tiled", description: "" },
    EnumItem { value: 4, value_expr: "MTEX_MAP_MODE_RANDOM", identifier: "RANDOM", icon: "0", name: "Random", description: "" },
    EnumItem { value: 5, value_expr: "MTEX_MAP_MODE_STENCIL", identifier: "STENCIL", icon: "0", name: "Stencil", description: "" },
];

/// Enum item table `gppaint_mode_types_items` (3 items).
pub const GPPAINT_MODE_TYPES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GPPAINT_MODE_STROKE", identifier: "STROKE", icon: "ICON_GP_DRAW_STROKE", name: "Stroke", description: "Painting affects only strokes, not fills" },
    EnumItem { value: 1, value_expr: "GPPAINT_MODE_FILL", identifier: "FILL", icon: "ICON_GP_DRAW_FILL", name: "Fill", description: "Painting affects only fills, not strokes" },
    EnumItem { value: 2, value_expr: "GPPAINT_MODE_BOTH", identifier: "BOTH", icon: "ICON_GP_DRAW_BOTH", name: "Both", description: "Painting affects both strokes and fills" },
];

/// Enum item table `rna_enum_gpencil_brush_caps_types_items` (2 items).
pub const RNA_ENUM_GPENCIL_BRUSH_CAPS_TYPES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GP_STROKE_CAP_ROUND", identifier: "ROUND", icon: "ICON_GP_CAPS_ROUND", name: "Round", description: "" },
    EnumItem { value: 1, value_expr: "GP_STROKE_CAP_FLAT", identifier: "FLAT", icon: "ICON_GP_CAPS_FLAT", name: "Flat", description: "" },
];

/// Enum item table `rna_enum_gpencil_brush_stroke_type_items` (3 items).
pub const RNA_ENUM_GPENCIL_BRUSH_STROKE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 4096, value_expr: "GP_BRUSH_USE_STROKE", identifier: "STROKE", icon: "ICON_GP_DRAW_STROKE", name: "Stroke", description: "" },
    EnumItem { value: 8192, value_expr: "GP_BRUSH_USE_FILL", identifier: "FILL", icon: "ICON_GP_DRAW_FILL", name: "Fill", description: "" },
    EnumItem { value: 12288, value_expr: "GP_BRUSH_USE_FILL | GP_BRUSH_USE_STROKE", identifier: "BOTH", icon: "ICON_GP_DRAW_BOTH", name: "Both", description: "" },
];

/// Enum item table `density_mode_items` (3 items).
pub const DENSITY_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_CURVES_SCULPT_DENSITY_MODE_AUTO", identifier: "AUTO", icon: "ICON_AUTO", name: "Auto", description: "Either add or remove curves depending on the minimum distance of the curves under the cursor" },
    EnumItem { value: 1, value_expr: "BRUSH_CURVES_SCULPT_DENSITY_MODE_ADD", identifier: "ADD", icon: "ICON_ADD", name: "Add", description: "Add new curves between existing curves, taking the minimum distance into account" },
    EnumItem { value: 2, value_expr: "BRUSH_CURVES_SCULPT_DENSITY_MODE_REMOVE", identifier: "REMOVE", icon: "ICON_REMOVE", name: "Remove", description: "Remove curves whose root points are too close" },
];

/// Enum item table `prop_blend_items` (24 items).
pub const PROP_BLEND_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "IMB_BLEND_MIX", identifier: "MIX", icon: "0", name: "Mix", description: "Use Mix blending mode while painting" },
    EnumItem { value: 5, value_expr: "IMB_BLEND_DARKEN", identifier: "DARKEN", icon: "0", name: "Darken", description: "Use Darken blending mode while painting" },
    EnumItem { value: 3, value_expr: "IMB_BLEND_MUL", identifier: "MUL", icon: "0", name: "Multiply", description: "Use Multiply blending mode while painting" },
    EnumItem { value: 10, value_expr: "IMB_BLEND_COLORBURN", identifier: "COLORBURN", icon: "0", name: "Color Burn", description: "Use Color Burn blending mode while painting" },
    EnumItem { value: 11, value_expr: "IMB_BLEND_LINEARBURN", identifier: "LINEARBURN", icon: "0", name: "Linear Burn", description: "Use Linear Burn blending mode while painting" },
    EnumItem { value: 4, value_expr: "IMB_BLEND_LIGHTEN", identifier: "LIGHTEN", icon: "0", name: "Lighten", description: "Use Lighten blending mode while painting" },
    EnumItem { value: 13, value_expr: "IMB_BLEND_SCREEN", identifier: "SCREEN", icon: "0", name: "Screen", description: "Use Screen blending mode while painting" },
    EnumItem { value: 12, value_expr: "IMB_BLEND_COLORDODGE", identifier: "COLORDODGE", icon: "0", name: "Color Dodge", description: "Use Color Dodge blending mode while painting" },
    EnumItem { value: 1, value_expr: "IMB_BLEND_ADD", identifier: "ADD", icon: "0", name: "Add", description: "Use Add blending mode while painting" },
    EnumItem { value: 8, value_expr: "IMB_BLEND_OVERLAY", identifier: "OVERLAY", icon: "0", name: "Overlay", description: "Use Overlay blending mode while painting" },
    EnumItem { value: 14, value_expr: "IMB_BLEND_SOFTLIGHT", identifier: "SOFTLIGHT", icon: "0", name: "Soft Light", description: "Use Soft Light blending mode while painting" },
    EnumItem { value: 9, value_expr: "IMB_BLEND_HARDLIGHT", identifier: "HARDLIGHT", icon: "0", name: "Hard Light", description: "Use Hard Light blending mode while painting" },
    EnumItem { value: 16, value_expr: "IMB_BLEND_VIVIDLIGHT", identifier: "VIVIDLIGHT", icon: "0", name: "Vivid Light", description: "Use Vivid Light blending mode while painting" },
    EnumItem { value: 17, value_expr: "IMB_BLEND_LINEARLIGHT", identifier: "LINEARLIGHT", icon: "0", name: "Linear Light", description: "Use Linear Light blending mode while painting" },
    EnumItem { value: 15, value_expr: "IMB_BLEND_PINLIGHT", identifier: "PINLIGHT", icon: "0", name: "Pin Light", description: "Use Pin Light blending mode while painting" },
    EnumItem { value: 18, value_expr: "IMB_BLEND_DIFFERENCE", identifier: "DIFFERENCE", icon: "0", name: "Difference", description: "Use Difference blending mode while painting" },
    EnumItem { value: 19, value_expr: "IMB_BLEND_EXCLUSION", identifier: "EXCLUSION", icon: "0", name: "Exclusion", description: "Use Exclusion blending mode while painting" },
    EnumItem { value: 2, value_expr: "IMB_BLEND_SUB", identifier: "SUB", icon: "0", name: "Subtract", description: "Use Subtract blending mode while painting" },
    EnumItem { value: 20, value_expr: "IMB_BLEND_HUE", identifier: "HUE", icon: "0", name: "Hue", description: "Use Hue blending mode while painting" },
    EnumItem { value: 21, value_expr: "IMB_BLEND_SATURATION", identifier: "SATURATION", icon: "0", name: "Saturation", description: "Use Saturation blending mode while painting" },
    EnumItem { value: 23, value_expr: "IMB_BLEND_COLOR", identifier: "COLOR", icon: "0", name: "Color", description: "Use Color blending mode while painting" },
    EnumItem { value: 22, value_expr: "IMB_BLEND_LUMINOSITY", identifier: "LUMINOSITY", icon: "0", name: "Value", description: "Use Value blending mode while painting" },
    EnumItem { value: 6, value_expr: "IMB_BLEND_ERASE_ALPHA", identifier: "ERASE_ALPHA", icon: "0", name: "Erase Alpha", description: "Erase alpha while painting" },
    EnumItem { value: 7, value_expr: "IMB_BLEND_ADD_ALPHA", identifier: "ADD_ALPHA", icon: "0", name: "Add Alpha", description: "Add alpha while painting" },
];

/// Enum item table `brush_sculpt_plane_items` (5 items).
pub const BRUSH_SCULPT_PLANE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCULPT_DISP_DIR_AREA", identifier: "AREA", icon: "0", name: "Area Plane", description: "" },
    EnumItem { value: 1, value_expr: "SCULPT_DISP_DIR_VIEW", identifier: "VIEW", icon: "0", name: "View Plane", description: "" },
    EnumItem { value: 2, value_expr: "SCULPT_DISP_DIR_X", identifier: "X", icon: "0", name: "X Plane", description: "" },
    EnumItem { value: 3, value_expr: "SCULPT_DISP_DIR_Y", identifier: "Y", icon: "0", name: "Y Plane", description: "" },
    EnumItem { value: 4, value_expr: "SCULPT_DISP_DIR_Z", identifier: "Z", icon: "0", name: "Z Plane", description: "" },
];

/// Enum item table `brush_mask_tool_items` (2 items).
pub const BRUSH_MASK_TOOL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_MASK_DRAW", identifier: "DRAW", icon: "0", name: "Draw", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_MASK_SMOOTH", identifier: "SMOOTH", icon: "0", name: "Smooth", description: "" },
];

/// Enum item table `brush_blur_mode_items` (2 items).
pub const BRUSH_BLUR_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "KERNEL_BOX", identifier: "BOX", icon: "0", name: "Box", description: "" },
    EnumItem { value: 0, value_expr: "KERNEL_GAUSSIAN", identifier: "GAUSSIAN", icon: "0", name: "Gaussian", description: "" },
];

/// Enum item table `brush_gradient_items` (3 items).
pub const BRUSH_GRADIENT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_GRADIENT_PRESSURE", identifier: "PRESSURE", icon: "0", name: "Pressure", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_GRADIENT_SPACING_REPEAT", identifier: "SPACING_REPEAT", icon: "0", name: "Repeat", description: "" },
    EnumItem { value: 2, value_expr: "BRUSH_GRADIENT_SPACING_CLAMP", identifier: "SPACING_CLAMP", icon: "0", name: "Clamp", description: "" },
];

/// Enum item table `brush_gradient_fill_items` (2 items).
pub const BRUSH_GRADIENT_FILL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_GRADIENT_LINEAR", identifier: "LINEAR", icon: "0", name: "Linear", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_GRADIENT_RADIAL", identifier: "RADIAL", icon: "0", name: "Radial", description: "" },
];

/// Enum item table `brush_mask_pressure_items` (3 items).
pub const BRUSH_MASK_PRESSURE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "Off", description: "" },
    EnumItem { value: 2, value_expr: "BRUSH_MASK_PRESSURE_RAMP", identifier: "RAMP", icon: "ICON_STYLUS_PRESSURE", name: "Ramp", description: "" },
    EnumItem { value: 4, value_expr: "BRUSH_MASK_PRESSURE_CUTOFF", identifier: "CUTOFF", icon: "ICON_STYLUS_PRESSURE", name: "Cutoff", description: "" },
];

/// Enum item table `brush_size_unit_items` (2 items).
pub const BRUSH_SIZE_UNIT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "VIEW", icon: "0", name: "View", description: "Measure brush size relative to the view" },
    EnumItem { value: 1048576, value_expr: "BRUSH_LOCK_SIZE", identifier: "SCENE", icon: "0", name: "Scene", description: "Measure brush size relative to the scene" },
];

/// Enum item table `color_gradient_items` (2 items).
pub const COLOR_GRADIENT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "COLOR", icon: "0", name: "Color", description: "Paint with a single color" },
    EnumItem { value: 2097152, value_expr: "BRUSH_USE_GRADIENT", identifier: "GRADIENT", icon: "0", name: "Gradient", description: "Paint with a gradient" },
];

/// Enum item table `brush_spacing_unit_items` (2 items).
pub const BRUSH_SPACING_UNIT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "VIEW", icon: "0", name: "View", description: "Calculate brush spacing relative to the view" },
    EnumItem { value: 131072, value_expr: "BRUSH_SCENE_SPACING", identifier: "SCENE", icon: "0", name: "Scene", description: "Calculate brush spacing relative to the scene using the stroke location" },
];

/// Enum item table `brush_jitter_unit_items` (2 items).
pub const BRUSH_JITTER_UNIT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1073741824, value_expr: "BRUSH_ABSOLUTE_JITTER", identifier: "VIEW", icon: "0", name: "View", description: "Jittering happens in screen space, in pixels" },
    EnumItem { value: 0, value_expr: "0", identifier: "BRUSH", icon: "0", name: "Brush", description: "Jittering happens relative to the brush size" },
];

/// Enum item table `falloff_shape_unit_items` (2 items).
pub const FALLOFF_SHAPE_UNIT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "SPHERE", icon: "0", name: "Sphere", description: "Apply brush influence in a Sphere, outwards from the center" },
    EnumItem { value: 1, value_expr: "PAINT_FALLOFF_SHAPE_TUBE", identifier: "PROJECTED", icon: "0", name: "Projected", description: "Apply brush influence in a 2D circle, projected from the view" },
];

/// Enum item table `brush_deformation_target_items` (2 items).
pub const BRUSH_DEFORMATION_TARGET_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_DEFORM_TARGET_GEOMETRY", identifier: "GEOMETRY", icon: "0", name: "Geometry", description: "Brush deformation displaces the vertices of the mesh" },
    EnumItem { value: 1, value_expr: "BRUSH_DEFORM_TARGET_CLOTH_SIM", identifier: "CLOTH_SIM", icon: "0", name: "Cloth Simulation", description: "Brush deforms the mesh by deforming the constraints of a cloth simulation" },
];

/// Enum item table `brush_elastic_deform_type_items` (5 items).
pub const BRUSH_ELASTIC_DEFORM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_ELASTIC_DEFORM_GRAB", identifier: "GRAB", icon: "0", name: "Grab", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_ELASTIC_DEFORM_GRAB_BISCALE", identifier: "GRAB_BISCALE", icon: "0", name: "Bi-Scale Grab", description: "" },
    EnumItem { value: 2, value_expr: "BRUSH_ELASTIC_DEFORM_GRAB_TRISCALE", identifier: "GRAB_TRISCALE", icon: "0", name: "Tri-Scale Grab", description: "" },
    EnumItem { value: 3, value_expr: "BRUSH_ELASTIC_DEFORM_SCALE", identifier: "SCALE", icon: "0", name: "Scale", description: "" },
    EnumItem { value: 4, value_expr: "BRUSH_ELASTIC_DEFORM_TWIST", identifier: "TWIST", icon: "0", name: "Twist", description: "" },
];

/// Enum item table `brush_snake_hook_deform_type_items` (2 items).
pub const BRUSH_SNAKE_HOOK_DEFORM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_SNAKE_HOOK_DEFORM_FALLOFF", identifier: "FALLOFF", icon: "0", name: "Radius Falloff", description: "Applies the brush falloff in the tip of the brush" },
    EnumItem { value: 1, value_expr: "BRUSH_SNAKE_HOOK_DEFORM_ELASTIC", identifier: "ELASTIC", icon: "0", name: "Elastic", description: "Modifies the entire mesh using elastic deform" },
];

/// Enum item table `brush_plane_inversion_mode_items` (2 items).
pub const BRUSH_PLANE_INVERSION_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_PLANE_INVERT_DISPLACEMENT", identifier: "INVERT_DISPLACEMENT", icon: "0", name: "Invert Displacement", description: "Displace the vertices away from the plane." },
    EnumItem { value: 1, value_expr: "BRUSH_PLANE_SWAP_HEIGHT_AND_DEPTH", identifier: "SWAP_DEPTH_AND_HEIGHT", icon: "0", name: "Swap Height and Depth", description: "Swap the roles of Height and Depth." },
];

/// Enum item table `brush_project_ray_direction_type_items` (2 items).
pub const BRUSH_PROJECT_RAY_DIRECTION_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_PROJECT_RAY_DIRECTION_VIEW_NORMAL", identifier: "VIEW_NORMAL", icon: "0", name: "View Normal", description: "Project the vertices along the view normal." },
    EnumItem { value: 1, value_expr: "BRUSH_PROJECT_RAY_DIRECTION_PLANE_NORMAL", identifier: "PLANE_NORMAL", icon: "0", name: "Plane Normal", description: "Project the vertices along the plane normal." },
];

/// Enum item table `brush_cloth_deform_type_items` (8 items).
pub const BRUSH_CLOTH_DEFORM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_CLOTH_DEFORM_DRAG", identifier: "DRAG", icon: "0", name: "Drag", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_CLOTH_DEFORM_PUSH", identifier: "PUSH", icon: "0", name: "Push", description: "" },
    EnumItem { value: 3, value_expr: "BRUSH_CLOTH_DEFORM_PINCH_POINT", identifier: "PINCH_POINT", icon: "0", name: "Pinch Point", description: "" },
    EnumItem { value: 4, value_expr: "BRUSH_CLOTH_DEFORM_PINCH_PERPENDICULAR", identifier: "PINCH_PERPENDICULAR", icon: "0", name: "Pinch Perpendicular", description: "" },
    EnumItem { value: 5, value_expr: "BRUSH_CLOTH_DEFORM_INFLATE", identifier: "INFLATE", icon: "0", name: "Inflate", description: "" },
    EnumItem { value: 2, value_expr: "BRUSH_CLOTH_DEFORM_GRAB", identifier: "GRAB", icon: "0", name: "Grab", description: "" },
    EnumItem { value: 6, value_expr: "BRUSH_CLOTH_DEFORM_EXPAND", identifier: "EXPAND", icon: "0", name: "Expand", description: "" },
    EnumItem { value: 7, value_expr: "BRUSH_CLOTH_DEFORM_SNAKE_HOOK", identifier: "SNAKE_HOOK", icon: "0", name: "Snake Hook", description: "" },
];

/// Enum item table `brush_cloth_force_falloff_type_items` (2 items).
pub const BRUSH_CLOTH_FORCE_FALLOFF_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_CLOTH_FORCE_FALLOFF_RADIAL", identifier: "RADIAL", icon: "0", name: "Radial", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_CLOTH_FORCE_FALLOFF_PLANE", identifier: "PLANE", icon: "0", name: "Plane", description: "" },
];

/// Enum item table `brush_boundary_falloff_type_items` (4 items).
pub const BRUSH_BOUNDARY_FALLOFF_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_BOUNDARY_FALLOFF_CONSTANT", identifier: "CONSTANT", icon: "0", name: "Constant", description: "Applies the same deformation in the entire boundary" },
    EnumItem { value: 1, value_expr: "BRUSH_BOUNDARY_FALLOFF_RADIUS", identifier: "RADIUS", icon: "0", name: "Brush Radius", description: "Applies the deformation in a localized area limited by the brush radius" },
    EnumItem { value: 2, value_expr: "BRUSH_BOUNDARY_FALLOFF_LOOP", identifier: "LOOP", icon: "0", name: "Loop", description: "Applies the brush falloff in a loop pattern" },
    EnumItem { value: 3, value_expr: "BRUSH_BOUNDARY_FALLOFF_LOOP_INVERT", identifier: "LOOP_INVERT", icon: "0", name: "Loop and Invert", description: "Applies the falloff radius in a loop pattern, inverting the displacement direction in each pattern repetition" },
];

/// Enum item table `brush_cloth_simulation_area_type_items` (3 items).
pub const BRUSH_CLOTH_SIMULATION_AREA_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_CLOTH_SIMULATION_AREA_LOCAL", identifier: "LOCAL", icon: "0", name: "Local", description: "Simulates only a specific area around the brush limited by a fixed radius" },
    EnumItem { value: 1, value_expr: "BRUSH_CLOTH_SIMULATION_AREA_GLOBAL", identifier: "GLOBAL", icon: "0", name: "Global", description: "Simulates the entire mesh" },
    EnumItem { value: 2, value_expr: "BRUSH_CLOTH_SIMULATION_AREA_DYNAMIC", identifier: "DYNAMIC", icon: "0", name: "Dynamic", description: "The active simulation area moves with the brush" },
];

/// Enum item table `brush_smooth_deform_type_items` (2 items).
pub const BRUSH_SMOOTH_DEFORM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_SMOOTH_DEFORM_LAPLACIAN", identifier: "LAPLACIAN", icon: "0", name: "Laplacian", description: "Smooths the surface and the volume" },
    EnumItem { value: 1, value_expr: "BRUSH_SMOOTH_DEFORM_SURFACE", identifier: "SURFACE", icon: "0", name: "Surface", description: "Smooths the surface of the mesh, preserving the volume" },
];

/// Enum item table `brush_pose_deform_type_items` (3 items).
pub const BRUSH_POSE_DEFORM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_POSE_DEFORM_ROTATE_TWIST", identifier: "ROTATE_TWIST", icon: "0", name: "Rotate/Twist", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_POSE_DEFORM_SCALE_TRANSLATE", identifier: "SCALE_TRANSLATE", icon: "0", name: "Scale/Translate", description: "" },
    EnumItem { value: 2, value_expr: "BRUSH_POSE_DEFORM_SQUASH_STRETCH", identifier: "SQUASH_STRETCH", icon: "0", name: "Squash & Stretch", description: "" },
];

/// Enum item table `brush_pose_origin_type_items` (3 items).
pub const BRUSH_POSE_ORIGIN_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_POSE_ORIGIN_TOPOLOGY", identifier: "TOPOLOGY", icon: "0", name: "Topology", description: "Sets the rotation origin automatically using the topology and shape of the mesh as a guide" },
    EnumItem { value: 1, value_expr: "BRUSH_POSE_ORIGIN_FACE_SETS", identifier: "FACE_SETS", icon: "0", name: "Face Sets", description: "Creates a pose segment per face set, starting from the active face set" },
    EnumItem { value: 2, value_expr: "BRUSH_POSE_ORIGIN_FACE_SETS_FK", identifier: "FACE_SETS_FK", icon: "0", name: "Face Sets FK", description: "Simulates an FK deformation using the face set under the cursor as control" },
];

/// Enum item table `brush_smear_deform_type_items` (3 items).
pub const BRUSH_SMEAR_DEFORM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_SMEAR_DEFORM_DRAG", identifier: "DRAG", icon: "0", name: "Drag", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_SMEAR_DEFORM_PINCH", identifier: "PINCH", icon: "0", name: "Pinch", description: "" },
    EnumItem { value: 2, value_expr: "BRUSH_SMEAR_DEFORM_EXPAND", identifier: "EXPAND", icon: "0", name: "Expand", description: "" },
];

/// Enum item table `brush_slide_deform_type_items` (3 items).
pub const BRUSH_SLIDE_DEFORM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_SLIDE_DEFORM_DRAG", identifier: "DRAG", icon: "0", name: "Drag", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_SLIDE_DEFORM_PINCH", identifier: "PINCH", icon: "0", name: "Pinch", description: "" },
    EnumItem { value: 2, value_expr: "BRUSH_SLIDE_DEFORM_EXPAND", identifier: "EXPAND", icon: "0", name: "Expand", description: "" },
];

/// Enum item table `brush_boundary_deform_type_items` (6 items).
pub const BRUSH_BOUNDARY_DEFORM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "BRUSH_BOUNDARY_DEFORM_BEND", identifier: "BEND", icon: "0", name: "Bend", description: "" },
    EnumItem { value: 1, value_expr: "BRUSH_BOUNDARY_DEFORM_EXPAND", identifier: "EXPAND", icon: "0", name: "Expand", description: "" },
    EnumItem { value: 2, value_expr: "BRUSH_BOUNDARY_DEFORM_INFLATE", identifier: "INFLATE", icon: "0", name: "Inflate", description: "" },
    EnumItem { value: 3, value_expr: "BRUSH_BOUNDARY_DEFORM_GRAB", identifier: "GRAB", icon: "0", name: "Grab", description: "" },
    EnumItem { value: 4, value_expr: "BRUSH_BOUNDARY_DEFORM_TWIST", identifier: "TWIST", icon: "0", name: "Twist", description: "" },
    EnumItem { value: 5, value_expr: "BRUSH_BOUNDARY_DEFORM_SMOOTH", identifier: "SMOOTH", icon: "0", name: "Smooth", description: "" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "BrushTextureSlot", parent: Some("TextureSlot"), sdna: Some("MTex"), label: Some("Brush Texture Slot"), description: Some("Texture slot for textures in a Brush data-block"), icon: None,
        extra: &["sdna(\"MTex\")", "label(\"Brush Texture Slot\")", "description(\"Texture slot for textures in a Brush data-block\")"],
        properties: &[
            PropDef { identifier: "angle", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Angle"), description: Some("Brush texture rotation"), sdna: Some("rot_legacy"), sdna_flag: None, range: Some((0.0, 6.283185307179586)), range_raw: Some("0, M_PI * 2"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_TextureSlot_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"rot_legacy\")", "range(0, M_PI * 2)", "label(\"Angle\")", "description(\"Brush texture rotation\")", "context_update()", "update(\"rna_TextureSlot_update\")", "deprecated(\"Deprecated, use brush.tip_settings.angle\", 504, 600)"] },
            PropDef { identifier: "stencil_angle", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Stencil Rotation"), description: Some("Rotation of the stencil texture"), sdna: Some("stencil_angle"), sdna_flag: None, range: Some((0.0, 6.283185307179586)), range_raw: Some("0, M_PI * 2"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_TextureSlot_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"stencil_angle\")", "range(0, M_PI * 2)", "label(\"Stencil Rotation\")", "description(\"Rotation of the stencil texture\")", "context_update()", "update(\"rna_TextureSlot_update\")"] },
            PropDef { identifier: "map_mode", kind: "enum", subtype: None, label: Some("Mode"), description: None, sdna: Some("brush_map_mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_TextureSlot_update"), funcs: Some("nullptr, nullptr, \"rna_BrushTextureSlot_map_mode_itemf\""), items: Some("rna_enum_brush_texture_slot_map_all_mode_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"brush_map_mode\")", "items(rna_enum_brush_texture_slot_map_all_mode_items)", "funcs(nullptr, nullptr, \"rna_BrushTextureSlot_map_mode_itemf\")", "label(\"Mode\")", "context_update()", "update(\"rna_TextureSlot_update\")"] },
            PropDef { identifier: "mask_map_mode", kind: "enum", subtype: None, label: Some("Mode"), description: None, sdna: Some("brush_map_mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_TextureSlot_update"), funcs: None, items: Some("prop_mask_paint_map_mode_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"brush_map_mode\")", "items(prop_mask_paint_map_mode_items)", "label(\"Mode\")", "context_update()", "update(\"rna_TextureSlot_update\")"] },
            PropDef { identifier: "use_rake", kind: "bool", subtype: None, label: Some("Rake"), description: None, sdna: Some("brush_angle_mode_legacy"), sdna_flag: Some("MTEX_ANGLE_RAKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_TextureSlot_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"brush_angle_mode_legacy\", MTEX_ANGLE_RAKE)", "label(\"Rake\")", "context_update()", "update(\"rna_TextureSlot_update\")", "deprecated(\"Deprecated, use brush.tip_settings.use_rake\", 504, 600)"] },
            PropDef { identifier: "use_random", kind: "bool", subtype: None, label: Some("Random"), description: None, sdna: Some("brush_angle_mode_legacy"), sdna_flag: Some("MTEX_ANGLE_RANDOM"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_TextureSlot_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"brush_angle_mode_legacy\", MTEX_ANGLE_RANDOM)", "label(\"Random\")", "context_update()", "update(\"rna_TextureSlot_update\")", "deprecated(\"Deprecated, use brush.tip_settings.use_random\", 504, 600)"] },
            PropDef { identifier: "random_angle", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Random Angle"), description: Some("Brush texture random angle"), sdna: Some("random_angle_legacy"), sdna_flag: None, range: Some((0.0, 6.283185307179586)), range_raw: Some("0, M_PI * 2"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_TextureSlot_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"random_angle_legacy\")", "range(0, M_PI * 2)", "label(\"Random Angle\")", "description(\"Brush texture random angle\")", "context_update()", "update(\"rna_TextureSlot_update\")", "deprecated(\"Deprecated, use brush.tip_settings.random_angle\", 504, 600)"] },
            PropDef { identifier: "has_texture_angle_source", kind: "bool", subtype: None, label: Some("Has Texture Angle Source"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_TextureCapabilities_has_texture_angle_source_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_TextureCapabilities_has_texture_angle_source_get\", nullptr)", "deprecated(\"Deprecated, use brush.tip_settings.use_rake instead. For Sculpt mode, check brush.sculpt_capabilities.has_rake\", 504, 600)"] },
            PropDef { identifier: "has_random_texture_angle", kind: "bool", subtype: None, label: Some("Has Random Texture Angle"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_TextureCapabilities_has_random_texture_angle_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_TextureCapabilities_has_random_texture_angle_get\", nullptr)", "deprecated(\"Deprecated, use brush.tip_settings.use_random instead. For Sculpt mode, check brush.sculpt_capabilities.has_rake\", 504, 600)"] },
            PropDef { identifier: "has_texture_angle", kind: "bool", subtype: None, label: Some("Has Texture Angle Source"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_TextureCapabilities_has_texture_angle_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_TextureCapabilities_has_texture_angle_get\", nullptr)", "deprecated(\"Deprecated, use brush.tip_settings.angle instead.\", 504, 600)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BrushTipSettings", parent: None, sdna: Some("BrushTipSettings"), label: Some("Brush Tip Settings"), description: Some("Settings for the brush tip orientation"), icon: None,
        extra: &["sdna(\"BrushTipSettings\")", "label(\"Brush Tip Settings\")", "description(\"Settings for the brush tip orientation\")"],
        properties: &[
            PropDef { identifier: "angle", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Angle"), description: Some("Base rotation of the brush tip around its center"), sdna: Some("angle"), sdna_flag: None, range: Some((0.0, 6.283185307179586)), range_raw: Some("0, M_PI * 2"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushTipSettings_angle_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"angle\")", "range(0, M_PI * 2)", "label(\"Angle\")", "description(\"Base rotation of the brush tip around its center\")", "update(\"rna_BrushTipSettings_angle_update\")"] },
            PropDef { identifier: "use_rake", kind: "bool", subtype: None, label: Some("Rake"), description: Some("Rotate the brush tip to follow the direction of the stroke"), sdna: Some("flags"), sdna_flag: Some("BRUSH_TIP_RAKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushTipSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flags\", BRUSH_TIP_RAKE)", "label(\"Rake\")", "description(\"Rotate the brush tip to follow the direction of the stroke\")", "update(\"rna_BrushTipSettings_update\")"] },
            PropDef { identifier: "use_random", kind: "bool", subtype: None, label: Some("Random"), description: Some("Randomly rotate the brush tip while painting"), sdna: Some("flags"), sdna_flag: Some("BRUSH_TIP_RANDOM_ANGLE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushTipSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flags\", BRUSH_TIP_RANDOM_ANGLE)", "label(\"Random\")", "description(\"Randomly rotate the brush tip while painting\")", "update(\"rna_BrushTipSettings_update\")"] },
            PropDef { identifier: "random_angle", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Random Angle"), description: Some("Range of the random rotation applied to the brush tip"), sdna: Some("random_angle"), sdna_flag: None, range: Some((0.0, 6.283185307179586)), range_raw: Some("0, M_PI * 2"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushTipSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"random_angle\")", "range(0, M_PI * 2)", "label(\"Random Angle\")", "description(\"Range of the random rotation applied to the brush tip\")", "update(\"rna_BrushTipSettings_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BrushCapabilitiesSculpt", parent: None, sdna: Some("Brush"), label: Some("Sculpt Capabilities"), description: Some("Read-only indications of which brush operations are supported by the current sculpt tool"), icon: None,
        extra: &["sdna(\"Brush\")", "nested(brna, \"Brush\")", "label(\"Sculpt Capabilities\")", "description(\"Read-only indications of which brush operations \" \"are supported by the current sculpt tool\")"],
        properties: &[
            PropDef { identifier: "has_accumulate", kind: "bool", subtype: None, label: Some("Has Accumulate"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_accumulate_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_accumulate_get\", nullptr)"] },
            PropDef { identifier: "has_auto_smooth", kind: "bool", subtype: None, label: Some("Has Auto Smooth"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_auto_smooth_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_auto_smooth_get\", nullptr)"] },
            PropDef { identifier: "has_normal_radius", kind: "bool", subtype: None, label: Some("Has Normal Radius"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_normal_radius_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_normal_radius_get\", nullptr)"] },
            PropDef { identifier: "has_hardness", kind: "bool", subtype: None, label: Some("Has Hardness"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_hardness_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_hardness_get\", nullptr)"] },
            PropDef { identifier: "has_tip_roundness", kind: "bool", subtype: None, label: Some("Has Tip Roundness"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_tip_roundness_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_tip_roundness_get\", nullptr)"] },
            PropDef { identifier: "has_topology_rake", kind: "bool", subtype: None, label: Some("Has Topology Rake"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_topology_rake_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_topology_rake_get\", nullptr)"] },
            PropDef { identifier: "has_height", kind: "bool", subtype: None, label: Some("Has Height"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_height_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_height_get\", nullptr)"] },
            PropDef { identifier: "has_plane_depth", kind: "bool", subtype: None, label: Some("Has Plane Depth"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_plane_depth_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_plane_depth_get\", nullptr)"] },
            PropDef { identifier: "has_plane_height", kind: "bool", subtype: None, label: Some("Has Plane Height"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_plane_height_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_plane_height_get\", nullptr)"] },
            PropDef { identifier: "has_jitter", kind: "bool", subtype: None, label: Some("Has Jitter"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_jitter_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_jitter_get\", nullptr)"] },
            PropDef { identifier: "has_normal_weight", kind: "bool", subtype: None, label: Some("Has Crease/Pinch Factor"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_normal_weight_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_normal_weight_get\", nullptr)"] },
            PropDef { identifier: "has_rake", kind: "bool", subtype: None, label: Some("Has Rake"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_rake_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_rake_get\", nullptr)"] },
            PropDef { identifier: "has_rake_factor", kind: "bool", subtype: None, label: Some("Has Rake Factor"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_rake_factor_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_rake_factor_get\", nullptr)"] },
            PropDef { identifier: "has_persistence", kind: "bool", subtype: None, label: Some("Has Persistence"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_persistence_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_persistence_get\", nullptr)"] },
            PropDef { identifier: "has_pinch_factor", kind: "bool", subtype: None, label: Some("Has Pinch Factor"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_pinch_factor_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_pinch_factor_get\", nullptr)"] },
            PropDef { identifier: "has_plane_offset", kind: "bool", subtype: None, label: Some("Has Plane Offset"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_plane_offset_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_plane_offset_get\", nullptr)"] },
            PropDef { identifier: "has_random_texture_angle", kind: "bool", subtype: None, label: Some("Has Random Texture Angle"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_random_texture_angle_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_random_texture_angle_get\", nullptr)"] },
            PropDef { identifier: "has_sculpt_plane", kind: "bool", subtype: None, label: Some("Has Sculpt Plane"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_sculpt_plane_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_sculpt_plane_get\", nullptr)"] },
            PropDef { identifier: "has_color", kind: "bool", subtype: None, label: Some("Has Color"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_color_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_color_get\", nullptr)"] },
            PropDef { identifier: "has_secondary_color", kind: "bool", subtype: None, label: Some("Has Secondary Color"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_secondary_color_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_secondary_color_get\", nullptr)"] },
            PropDef { identifier: "has_smooth_stroke", kind: "bool", subtype: None, label: Some("Has Smooth Stroke"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_smooth_stroke_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_smooth_stroke_get\", nullptr)"] },
            PropDef { identifier: "has_space_attenuation", kind: "bool", subtype: None, label: Some("Has Space Attenuation"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_space_attenuation_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_space_attenuation_get\", nullptr)"] },
            PropDef { identifier: "has_strength_pressure", kind: "bool", subtype: None, label: Some("Has Strength Pressure"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_strength_pressure_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_strength_pressure_get\", nullptr)"] },
            PropDef { identifier: "has_size_pressure", kind: "bool", subtype: None, label: Some("Has Size Pressure"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_size_pressure_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_size_pressure_get\", nullptr)"] },
            PropDef { identifier: "has_auto_smooth_pressure", kind: "bool", subtype: None, label: Some("Has Auto-Smooth Pressure"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_auto_smooth_pressure_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_auto_smooth_pressure_get\", nullptr)"] },
            PropDef { identifier: "has_hardness_pressure", kind: "bool", subtype: None, label: Some("Has Hardness Pressure"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_hardness_pressure_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_hardness_pressure_get\", nullptr)"] },
            PropDef { identifier: "has_direction", kind: "bool", subtype: None, label: Some("Has Direction"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_direction_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_direction_get\", nullptr)"] },
            PropDef { identifier: "has_gravity", kind: "bool", subtype: None, label: Some("Has Gravity"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_gravity_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_gravity_get\", nullptr)"] },
            PropDef { identifier: "has_tilt", kind: "bool", subtype: None, label: Some("Has Tilt"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_tilt_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_tilt_get\", nullptr)"] },
            PropDef { identifier: "has_dyntopo", kind: "bool", subtype: None, label: Some("Has Dyntopo"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesSculpt_has_dyntopo_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesSculpt_has_dyntopo_get\", nullptr)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BrushCapabilities", parent: None, sdna: Some("Brush"), label: Some("Brush Capabilities"), description: Some("Read-only indications of supported operations"), icon: None,
        extra: &["sdna(\"Brush\")", "nested(brna, \"Brush\")", "label(\"Brush Capabilities\")", "description(\"Read-only indications of supported operations\")"],
        properties: &[
            PropDef { identifier: "has_overlay", kind: "bool", subtype: None, label: Some("Has Overlay"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilities_has_overlay_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilities_has_overlay_get\", nullptr)"] },
            PropDef { identifier: "has_random_texture_angle", kind: "bool", subtype: None, label: Some("Has Random Texture Angle"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilities_has_random_texture_angle_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilities_has_random_texture_angle_get\", nullptr)"] },
            PropDef { identifier: "has_spacing", kind: "bool", subtype: None, label: Some("Has Spacing"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilities_has_spacing_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilities_has_spacing_get\", nullptr)"] },
            PropDef { identifier: "has_smooth_stroke", kind: "bool", subtype: None, label: Some("Has Smooth Stroke"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilities_has_smooth_stroke_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilities_has_smooth_stroke_get\", nullptr)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BrushCapabilitiesImagePaint", parent: None, sdna: Some("Brush"), label: Some("Image Paint Capabilities"), description: Some("Read-only indications of supported operations"), icon: None,
        extra: &["sdna(\"Brush\")", "nested(brna, \"Brush\")", "label(\"Image Paint Capabilities\")", "description(\"Read-only indications of supported operations\")"],
        properties: &[
            PropDef { identifier: "has_accumulate", kind: "bool", subtype: None, label: Some("Has Accumulate"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesImagePaint_has_accumulate_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesImagePaint_has_accumulate_get\", nullptr)"] },
            PropDef { identifier: "has_space_attenuation", kind: "bool", subtype: None, label: Some("Has Space Attenuation"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesImagePaint_has_space_attenuation_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesImagePaint_has_space_attenuation_get\", nullptr)"] },
            PropDef { identifier: "has_radius", kind: "bool", subtype: None, label: Some("Has Radius"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesImagePaint_has_radius_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesImagePaint_has_radius_get\", nullptr)"] },
            PropDef { identifier: "has_color", kind: "bool", subtype: None, label: Some("Has Color"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesImagePaint_has_color_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesImagePaint_has_color_get\", nullptr)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BrushCapabilitiesVertexPaint", parent: None, sdna: Some("Brush"), label: Some("Vertex Paint Capabilities"), description: Some("Read-only indications of supported operations"), icon: None,
        extra: &["sdna(\"Brush\")", "nested(brna, \"Brush\")", "label(\"Vertex Paint Capabilities\")", "description(\"Read-only indications of supported operations\")"],
        properties: &[
            PropDef { identifier: "has_color", kind: "bool", subtype: None, label: Some("Has Color"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesVertexPaint_has_color_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesVertexPaint_has_color_get\", nullptr)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BrushCapabilitiesWeightPaint", parent: None, sdna: Some("Brush"), label: Some("Weight Paint Capabilities"), description: Some("Read-only indications of supported operations"), icon: None,
        extra: &["sdna(\"Brush\")", "nested(brna, \"Brush\")", "label(\"Weight Paint Capabilities\")", "description(\"Read-only indications of supported operations\")"],
        properties: &[
            PropDef { identifier: "has_weight", kind: "bool", subtype: None, label: Some("Has Weight"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_BrushCapabilitiesWeightPaint_has_weight_get\", nullptr"), items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "funcs(\"rna_BrushCapabilitiesWeightPaint_has_weight_get\", nullptr)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BrushGpencilSettings", parent: None, sdna: Some("BrushGpencilSettings"), label: Some("Grease Pencil Brush Settings"), description: Some("Settings for Grease Pencil brush"), icon: None,
        extra: &["sdna(\"BrushGpencilSettings\")", "path_func(\"rna_BrushGpencilSettings_path\")", "label(\"Grease Pencil Brush Settings\")", "description(\"Settings for Grease Pencil brush\")"],
        properties: &[
            PropDef { identifier: "pen_strength", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Strength"), description: Some("Color strength for new strokes (affect alpha factor of color)"), sdna: Some("draw_strength"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"draw_strength\")", "range(0.0f, 1.0f)", "step(0.001)", "label(\"Strength\")", "description(\"Color strength for new strokes (affect alpha factor of color)\")", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "pen_jitter", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Jitter"), description: Some("Jitter factor of brush radius for new strokes"), sdna: Some("draw_jitter"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.001), precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"draw_jitter\")", "range(0.0f, 100.0f)", "soft_range(0.0f, 1.0f)", "step(0.001)", "label(\"Jitter\")", "description(\"Jitter factor of brush radius for new strokes\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "random_pressure", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Pressure Randomness"), description: Some("Randomness factor for pressure in new strokes"), sdna: Some("draw_random_press"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"draw_random_press\")", "range(0.0f, 1.0f)", "label(\"Pressure Randomness\")", "description(\"Randomness factor for pressure in new strokes\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "random_strength", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Strength Randomness"), description: Some("Randomness factor strength in new strokes"), sdna: Some("draw_random_strength"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"draw_random_strength\")", "range(0.0f, 1.0f)", "label(\"Strength Randomness\")", "description(\"Randomness factor strength in new strokes\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "angle", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Angle"), description: None, sdna: Some("draw_angle"), sdna_flag: None, range: Some((-1.5707963267948966, 1.5707963267948966)), range_raw: Some("-M_PI_2, M_PI_2"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"draw_angle\")", "range(-M_PI_2, M_PI_2)", "label(\"Angle\")", "description(\"Direction of the stroke at which brush gives maximal thickness \" \"(0\" BLI_STR_UTF8_DEGREE_SIGN \" for horizontal)\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "angle_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Angle Factor"), description: Some("Reduce brush thickness by this factor when stroke is perpendicular to 'Angle' direction"), sdna: Some("draw_angle_factor"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"draw_angle_factor\")", "range(0.0f, 1.0f)", "label(\"Angle Factor\")", "description(\"Reduce brush thickness by this factor when stroke is perpendicular to 'Angle' \" \"direction\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "pen_smooth_factor", kind: "float", subtype: None, label: Some("Smooth"), description: Some("Amount of smoothing to apply after finish newly created strokes, to reduce jitter/noise"), sdna: Some("draw_smoothfac"), sdna_flag: None, range: Some((0.0, 2.0)), range_raw: Some("0.0, 2.0"), soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"draw_smoothfac\")", "range(0.0, 2.0)", "soft_range(0.0, 1.0)", "label(\"Smooth\")", "description(\"Amount of smoothing to apply after finish newly created strokes, to reduce \" \"jitter/noise\")", "translation_context(BLT_I18NCONTEXT_AMOUNT)", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "pen_smooth_steps", kind: "int", subtype: None, label: Some("Iterations"), description: Some("Number of times to smooth newly created strokes"), sdna: Some("draw_smoothlvl"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"draw_smoothlvl\")", "range(0, 100)", "label(\"Iterations\")", "description(\"Number of times to smooth newly created strokes\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "pen_subdivision_steps", kind: "int", subtype: None, label: Some("Subdivision Steps"), description: Some("Number of times to subdivide newly created strokes, for less jagged strokes"), sdna: Some("draw_subdivide"), sdna_flag: None, range: Some((0.0, 3.0)), range_raw: Some("0, 3"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"draw_subdivide\")", "range(0, 3)", "label(\"Subdivision Steps\")", "description(\"Number of times to subdivide newly created strokes, for less jagged strokes\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "simplify_factor", kind: "float", subtype: None, label: Some("Simplify"), description: Some("Factor of Simplify using adaptive algorithm"), sdna: Some("simplify_f"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0, 100.0"), soft_range: None, step: Some(1.0), precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"simplify_f\")", "range(0, 100.0)", "step(1.0f)", "label(\"Simplify\")", "description(\"Factor of Simplify using adaptive algorithm\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "simplify_pixel_threshold", kind: "float", subtype: Some("PROP_PIXEL"), label: Some("Simplify"), description: Some("Threshold in screen space used for the simplify algorithm. Points within this threshold are treated as if they were in a straight line."), sdna: Some("simplify_px"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0, 10.0"), soft_range: None, step: Some(1.0), precision: Some(1), default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"simplify_px\")", "range(0, 10.0)", "step(1.0f)", "precision(1)", "label(\"Simplify\")", "description(\"Threshold in screen space used for the simplify algorithm. Points within this \" \"threshold \" \"are treated as if they were in a straight line.\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_sensitivity", kind: "pointer", subtype: None, label: Some("Curve Sensitivity"), description: Some("Curve used for the sensitivity"), sdna: Some("curve_sensitivity"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_sensitivity\")", "struct_type(\"CurveMapping\")", "label(\"Curve Sensitivity\")", "description(\"Curve used for the sensitivity\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_strength", kind: "pointer", subtype: None, label: Some("Curve Strength"), description: Some("Curve used for the strength"), sdna: Some("curve_strength"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_strength\")", "struct_type(\"CurveMapping\")", "label(\"Curve Strength\")", "description(\"Curve used for the strength\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_jitter", kind: "pointer", subtype: None, label: Some("Curve Jitter"), description: Some("Curve used for the jitter effect"), sdna: Some("curve_jitter"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_jitter\")", "struct_type(\"CurveMapping\")", "label(\"Curve Jitter\")", "description(\"Curve used for the jitter effect\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_random_pressure", kind: "pointer", subtype: None, label: Some("Random Curve"), description: Some("Curve used for modulating effect"), sdna: Some("curve_rand_pressure"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_rand_pressure\")", "struct_type(\"CurveMapping\")", "label(\"Random Curve\")", "description(\"Curve used for modulating effect\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_random_strength", kind: "pointer", subtype: None, label: Some("Random Curve"), description: Some("Curve used for modulating effect"), sdna: Some("curve_rand_strength"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_rand_strength\")", "struct_type(\"CurveMapping\")", "label(\"Random Curve\")", "description(\"Curve used for modulating effect\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_random_uv", kind: "pointer", subtype: None, label: Some("Random Curve"), description: Some("Curve used for modulating effect"), sdna: Some("curve_rand_uv"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_rand_uv\")", "struct_type(\"CurveMapping\")", "label(\"Random Curve\")", "description(\"Curve used for modulating effect\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_random_hue", kind: "pointer", subtype: None, label: Some("Random Curve"), description: Some("Curve used for modulating effect"), sdna: Some("curve_rand_hue"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_rand_hue\")", "struct_type(\"CurveMapping\")", "label(\"Random Curve\")", "description(\"Curve used for modulating effect\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_random_saturation", kind: "pointer", subtype: None, label: Some("Random Curve"), description: Some("Curve used for modulating effect"), sdna: Some("curve_rand_saturation"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_rand_saturation\")", "struct_type(\"CurveMapping\")", "label(\"Random Curve\")", "description(\"Curve used for modulating effect\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_random_value", kind: "pointer", subtype: None, label: Some("Random Curve"), description: Some("Curve used for modulating effect"), sdna: Some("curve_rand_value"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_rand_value\")", "struct_type(\"CurveMapping\")", "label(\"Random Curve\")", "description(\"Curve used for modulating effect\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_threshold", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Threshold"), description: Some("Threshold to consider color transparent for filling"), sdna: Some("fill_threshold"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"fill_threshold\")", "range(0.0f, 1.0f)", "label(\"Threshold\")", "description(\"Threshold to consider color transparent for filling\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_factor", kind: "float", subtype: None, label: Some("Precision"), description: Some("Factor for fill boundary accuracy, higher values are more accurate but slower"), sdna: Some("fill_factor"), sdna_flag: None, range: Some((0.05, 8.0)), range_raw: Some("GPENCIL_MIN_FILL_FAC, GPENCIL_MAX_FILL_FAC"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"fill_factor\")", "range(GPENCIL_MIN_FILL_FAC, GPENCIL_MAX_FILL_FAC)", "label(\"Precision\")", "description(\"Factor for fill boundary accuracy, higher values are more accurate but slower\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_simplify_level", kind: "int", subtype: None, label: Some("Simplify"), description: Some("Number of simplify steps (large values reduce fill accuracy)"), sdna: Some("fill_simplylvl"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0, 10"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"fill_simplylvl\")", "range(0, 10)", "label(\"Simplify\")", "description(\"Number of simplify steps (large values reduce fill accuracy)\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "uv_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("UV Random"), description: Some("Random factor for auto-generated UV rotation"), sdna: Some("uv_random"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0, 1.0"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"uv_random\")", "range(0.0, 1.0)", "label(\"UV Random\")", "description(\"Random factor for auto-generated UV rotation\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "hardness", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Hardness"), description: Some("Gradient from the center of Dot and Box strokes (set to 1 for a solid stroke)"), sdna: Some("hardness"), sdna_flag: None, range: Some((0.001, 1.0)), range_raw: Some("0.001f, 1.0f"), soft_range: None, step: None, precision: None, default_value: Some("1.0f"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"hardness\")", "range(0.001f, 1.0f)", "default_value(1.0f)", "label(\"Hardness\")", "description(\"Gradient from the center of Dot and Box strokes (set to 1 for a solid stroke)\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "aspect", kind: "float_array", subtype: Some("2"), label: Some("Aspect"), description: None, sdna: Some("aspect_ratio"), sdna_flag: None, range: Some((0.01, 1.0)), range_raw: Some("0.01f, 1.0f"), soft_range: None, step: None, precision: None, default_value: Some("1.0f"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "sdna(\"aspect_ratio\")", "range(0.01f, 1.0f)", "default_value(1.0f)", "label(\"Aspect\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "input_samples", kind: "int", subtype: None, label: Some("Input Samples"), description: Some("Generated intermediate points for very fast mouse movements (Set to 0 to disable)"), sdna: Some("input_samples"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0, GP_MAX_INPUT_SAMPLES"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"input_samples\")", "range(0, GP_MAX_INPUT_SAMPLES)", "label(\"Input Samples\")", "description(\"Generated intermediate points for very fast mouse movements (Set to 0 to disable)\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "active_smooth_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Active Smooth"), description: Some("Amount of smoothing while drawing"), sdna: Some("active_smooth"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"active_smooth\")", "range(0.0f, 1.0f)", "label(\"Active Smooth\")", "description(\"Amount of smoothing while drawing\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "eraser_strength_factor", kind: "float", subtype: Some("PROP_PERCENTAGE"), label: Some("Affect Stroke Strength"), description: Some("Amount of erasing for strength"), sdna: Some("era_strength_f"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0, 100.0"), soft_range: None, step: None, precision: Some(1), default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"era_strength_f\")", "range(0.0, 100.0)", "precision(1)", "label(\"Affect Stroke Strength\")", "description(\"Amount of erasing for strength\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "eraser_thickness_factor", kind: "float", subtype: Some("PROP_PERCENTAGE"), label: Some("Affect Stroke Thickness"), description: Some("Amount of erasing for thickness"), sdna: Some("era_thickness_f"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0, 100.0"), soft_range: None, step: None, precision: Some(1), default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"era_thickness_f\")", "range(0.0, 100.0)", "precision(1)", "label(\"Affect Stroke Thickness\")", "description(\"Amount of erasing for thickness\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "vertex_mode", kind: "enum", subtype: None, label: Some("Mode Type"), description: Some("Defines how vertex color affect to the strokes"), sdna: Some("vertex_mode"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("gppaint_mode_types_items"), struct_type: None, lib_overridable: None, extra: &["sdna_bitflag(\"vertex_mode\")", "items(gppaint_mode_types_items)", "label(\"Mode Type\")", "description(\"Defines how vertex color affect to the strokes\")", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "vertex_color_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Vertex Color Factor"), description: Some("Factor used to mix vertex color to get final color"), sdna: Some("vertex_factor"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"vertex_factor\")", "range(0.0f, 1.0f)", "animatable(false)", "label(\"Vertex Color Factor\")", "description(\"Factor used to mix vertex color to get final color\")", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "random_hue_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Hue"), description: Some("Random factor to modify original hue"), sdna: Some("random_hue"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: Some("0.0f"), update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"random_hue\")", "range(0.0f, 1.0f)", "default_value(0.0f)", "label(\"Hue\")", "description(\"Random factor to modify original hue\")", "animatable(false)"] },
            PropDef { identifier: "random_saturation_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Saturation"), description: Some("Random factor to modify original saturation"), sdna: Some("random_saturation"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: Some("0.0f"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"random_saturation\")", "range(0.0f, 1.0f)", "default_value(0.0f)", "label(\"Saturation\")", "description(\"Random factor to modify original saturation\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "random_value_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Value"), description: Some("Random factor to modify original value"), sdna: Some("random_value"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: Some("0.0f"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"random_value\")", "range(0.0f, 1.0f)", "default_value(0.0f)", "label(\"Value\")", "description(\"Random factor to modify original value\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "extend_stroke_factor", kind: "float", subtype: None, label: Some("Closure Size"), description: Some("Strokes end extension for closing gaps, use zero to disable"), sdna: Some("fill_extend_fac"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: Some(2), default_value: Some("0.0f"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"fill_extend_fac\")", "range(0.0f, FLT_MAX)", "soft_range(0.0, 10.0f)", "step(0.1)", "precision(2)", "default_value(0.0f)", "label(\"Closure Size\")", "description(\"Strokes end extension for closing gaps, use zero to disable\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_extend_mode", kind: "enum", subtype: None, label: Some("Closure Mode"), description: Some("Types of stroke extensions used for closing gaps"), sdna: Some("fill_extend_mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_gpencil_fill_extend_modes_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"fill_extend_mode\")", "items(rna_enum_gpencil_fill_extend_modes_items)", "label(\"Closure Mode\")", "description(\"Types of stroke extensions used for closing gaps\")", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "dilate", kind: "int", subtype: Some("PROP_PIXEL"), label: Some("Dilate/Contract"), description: Some("Number of pixels to expand or contract fill area"), sdna: Some("dilate_pixels"), sdna_flag: None, range: Some((-40.0, 40.0)), range_raw: Some("-40, 40"), soft_range: None, step: None, precision: None, default_value: Some("1"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"dilate_pixels\")", "range(-40, 40)", "default_value(1)", "label(\"Dilate/Contract\")", "description(\"Number of pixels to expand or contract fill area\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "outline_thickness_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Thickness"), description: Some("Thickness of the outline stroke relative to current brush thickness"), sdna: Some("outline_fac"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: Some("0.0f"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"outline_fac\")", "range(0.0f, 1.0f)", "default_value(0.0f)", "label(\"Thickness\")", "description(\"Thickness of the outline stroke relative to current brush thickness\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "conversion_threshold", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Threshold"), description: Some("Threshold distance between points for conversion"), sdna: Some("conversion_threshold"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: None, step: None, precision: None, default_value: Some("0.001f"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"conversion_threshold\")", "range(0.0f, FLT_MAX)", "default_value(0.001f)", "label(\"Threshold\")", "description(\"Threshold distance between points for conversion\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_pressure", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use tablet pressure"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_USE_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_USE_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use tablet pressure\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_strength_pressure", kind: "bool", subtype: None, label: Some("Use Pressure Strength"), description: Some("Use tablet pressure for color strength"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_USE_STRENGTH_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_USE_STRENGTH_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure Strength\")", "description(\"Use tablet pressure for color strength\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_jitter_pressure", kind: "bool", subtype: None, label: Some("Use Pressure Jitter"), description: Some("Use tablet pressure for jitter"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_USE_JITTER_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_USE_JITTER_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure Jitter\")", "description(\"Use tablet pressure for jitter\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_stroke_random_hue", kind: "bool", subtype: None, label: Some("Stroke Random"), description: Some("Use randomness at stroke level"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_UNUSED_2"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["deprecated(\"Deprecated, use brush.use_stroke_random_hue\", 503, 600)", "sdna(\"flag2\", GP_BRUSH_UNUSED_2)", "icon(ICON_GP_SELECT_STROKES)", "label(\"Stroke Random\")", "description(\"Use randomness at stroke level\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_stroke_random_sat", kind: "bool", subtype: None, label: Some("Stroke Random"), description: Some("Use randomness at stroke level"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_UNUSED_3"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["deprecated(\"Deprecated, use brush.use_stroke_random_sat\", 503, 600)", "sdna(\"flag2\", GP_BRUSH_UNUSED_3)", "icon(ICON_GP_SELECT_STROKES)", "label(\"Stroke Random\")", "description(\"Use randomness at stroke level\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_stroke_random_val", kind: "bool", subtype: None, label: Some("Stroke Random"), description: Some("Use randomness at stroke level"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_UNUSED_4"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["deprecated(\"Deprecated, use brush.use_stroke_random_val\", 503, 600)", "sdna(\"flag2\", GP_BRUSH_UNUSED_4)", "icon(ICON_GP_SELECT_STROKES)", "label(\"Stroke Random\")", "description(\"Use randomness at stroke level\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_stroke_random_radius", kind: "bool", subtype: None, label: Some("Stroke Random"), description: Some("Use randomness at stroke level"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_USE_PRESS_AT_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", GP_BRUSH_USE_PRESS_AT_STROKE)", "icon(ICON_GP_SELECT_STROKES)", "label(\"Stroke Random\")", "description(\"Use randomness at stroke level\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_stroke_random_strength", kind: "bool", subtype: None, label: Some("Stroke Random"), description: Some("Use randomness at stroke level"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_USE_STRENGTH_AT_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", GP_BRUSH_USE_STRENGTH_AT_STROKE)", "icon(ICON_GP_SELECT_STROKES)", "label(\"Stroke Random\")", "description(\"Use randomness at stroke level\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_stroke_random_uv", kind: "bool", subtype: None, label: Some("Stroke Random"), description: Some("Use randomness at stroke level"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_USE_UV_AT_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", GP_BRUSH_USE_UV_AT_STROKE)", "icon(ICON_GP_SELECT_STROKES)", "label(\"Stroke Random\")", "description(\"Use randomness at stroke level\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_random_press_hue", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use pressure to modulate randomness"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_UNUSED_5"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["deprecated(\"Deprecated, use brush.use_random_press_hue\", 503, 600)", "sdna(\"flag2\", GP_BRUSH_UNUSED_5)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use pressure to modulate randomness\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_random_press_sat", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use pressure to modulate randomness"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_UNUSED_6"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["deprecated(\"Deprecated, use brush.use_random_press_sat\", 503, 600)", "sdna(\"flag2\", GP_BRUSH_UNUSED_6)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use pressure to modulate randomness\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_random_press_val", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use pressure to modulate randomness"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_UNUSED_7"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", GP_BRUSH_UNUSED_7)", "deprecated(\"Deprecated, use brush.use_random_press_val\", 503, 600)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use pressure to modulate randomness\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_random_press_radius", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use pressure to modulate randomness"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_USE_PRESSURE_RAND_PRESS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", GP_BRUSH_USE_PRESSURE_RAND_PRESS)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use pressure to modulate randomness\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_random_press_strength", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use pressure to modulate randomness"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_USE_STRENGTH_RAND_PRESS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", GP_BRUSH_USE_STRENGTH_RAND_PRESS)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use pressure to modulate randomness\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_random_press_uv", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use pressure to modulate randomness"), sdna: Some("flag2"), sdna_flag: Some("GP_BRUSH_USE_UV_RAND_PRESS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", GP_BRUSH_USE_UV_RAND_PRESS)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use pressure to modulate randomness\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "stroke_type", kind: "enum", subtype: None, label: Some("Stroke Mode"), description: Some("Mode to use when creating strokes"), sdna: Some("flag2"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_gpencil_brush_stroke_type_items"), struct_type: None, lib_overridable: None, extra: &["sdna_bitflag(\"flag2\")", "items(rna_enum_gpencil_brush_stroke_type_items)", "label(\"Stroke Mode\")", "description(\"Mode to use when creating strokes\")", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_settings_stabilizer", kind: "bool", subtype: None, label: Some("Use Stabilizer"), description: Some("Draw lines with a delay to allow smooth strokes (press Shift key to override while drawing)"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_STABILIZE_MOUSE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("true"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_STABILIZE_MOUSE)", "default_value(true)", "label(\"Use Stabilizer\")", "description(\"Draw lines with a delay to allow smooth strokes (press Shift key to \" \"override while drawing)\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_cyclic_stroke", kind: "bool", subtype: None, label: Some("Cyclic"), description: Some("Create a cyclic stroke"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_USE_CYCLIC_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("false"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_USE_CYCLIC_STROKE)", "default_value(false)", "icon(ICON_GP_CYCLIC_STROKE)", "label(\"Cyclic\")", "description(\"Create a cyclic stroke\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "eraser_mode", kind: "enum", subtype: None, label: Some("Mode"), description: Some("Eraser Mode"), sdna: Some("eraser_mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_gpencil_brush_eraser_modes_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"eraser_mode\")", "items(rna_enum_gpencil_brush_eraser_modes_items)", "label(\"Mode\")", "description(\"Eraser Mode\")", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "caps_type", kind: "enum", subtype: None, label: Some("Caps Type"), description: Some("The shape of the start and end of the stroke"), sdna: Some("caps_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_gpencil_brush_caps_types_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"caps_type\")", "items(rna_enum_gpencil_brush_caps_types_items)", "label(\"Caps Type\")", "description(\"The shape of the start and end of the stroke\")", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_draw_mode", kind: "enum", subtype: None, label: Some("Mode"), description: Some("Mode to draw boundary limits"), sdna: Some("fill_draw_mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_gpencil_fill_draw_modes_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"fill_draw_mode\")", "items(rna_enum_gpencil_fill_draw_modes_items)", "label(\"Mode\")", "description(\"Mode to draw boundary limits\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_layer_mode", kind: "enum", subtype: None, label: Some("Layer Mode"), description: Some("Layers used as boundaries"), sdna: Some("fill_layer_mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_gpencil_fill_layers_modes_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"fill_layer_mode\")", "items(rna_enum_gpencil_fill_layers_modes_items)", "label(\"Layer Mode\")", "description(\"Layers used as boundaries\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_direction", kind: "enum", subtype: None, label: Some("Direction"), description: Some("Direction of the fill"), sdna: Some("fill_direction"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_gpencil_fill_direction_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"fill_direction\")", "items(rna_enum_gpencil_fill_direction_items)", "label(\"Direction\")", "description(\"Direction of the fill\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_solver", kind: "enum", subtype: None, label: Some("Fill Solver"), description: Some("Method used for when filling"), sdna: Some("fill_solver"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_gpencil_fill_solver_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"fill_solver\")", "items(rna_enum_gpencil_fill_solver_items)", "label(\"Fill Solver\")", "description(\"Method used for when filling\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_gap_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Gap Detection Factor"), description: Some("The sensitivity of the gap detection. Higher values results in more gaps detected and as such can create smaller fills"), sdna: None, sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0f, 1.0f)", "label(\"Gap Detection Factor\")", "description(\"The sensitivity of the gap detection. Higher values results in more \" \"gaps detected and as such can create smaller fills\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "pin_draw_mode", kind: "bool", subtype: None, label: Some("Pin Mode"), description: Some("Pin the mode to the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_GPencilBrush_pin_mode_update"), funcs: Some("\"rna_GPencilBrush_pin_mode_get\", \"rna_GPencilBrush_pin_mode_set\""), items: None, struct_type: None, lib_overridable: None, extra: &["funcs(\"rna_GPencilBrush_pin_mode_get\", \"rna_GPencilBrush_pin_mode_set\")", "icon(ICON_UNPINNED, 1)", "context_update()", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_GPencilBrush_pin_mode_update\")", "label(\"Pin Mode\")", "description(\"Pin the mode to the brush\")"] },
            PropDef { identifier: "brush_draw_mode", kind: "enum", subtype: None, label: Some("Mode"), description: Some("Preselected mode when using this brush"), sdna: Some("brush_draw_mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_gpencil_brush_modes_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"brush_draw_mode\")", "items(rna_enum_gpencil_brush_modes_items)", "label(\"Mode\")", "description(\"Preselected mode when using this brush\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_trim", kind: "bool", subtype: None, label: Some("Trim Stroke Ends"), description: Some("Trim intersecting stroke ends"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_TRIM_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("false"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_TRIM_STROKE)", "default_value(false)", "label(\"Trim Stroke Ends\")", "description(\"Trim intersecting stroke ends\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_settings_outline", kind: "bool", subtype: None, label: Some("Outline"), description: Some("Convert stroke to outline"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_OUTLINE_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("false"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_OUTLINE_STROKE)", "default_value(false)", "label(\"Outline\")", "description(\"Convert stroke to outline\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_edit_position", kind: "bool", subtype: None, label: Some("Affect Position"), description: Some("The brush affects the position of the point"), sdna: Some("sculpt_mode_flag"), sdna_flag: Some("GP_SCULPT_FLAGMODE_APPLY_POSITION"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"sculpt_mode_flag\", GP_SCULPT_FLAGMODE_APPLY_POSITION)", "label(\"Affect Position\")", "description(\"The brush affects the position of the point\")", "animatable(false)", "update(NC_SCENE | ND_TOOLSETTINGS, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_edit_strength", kind: "bool", subtype: None, label: Some("Affect Strength"), description: Some("The brush affects the color strength of the point"), sdna: Some("sculpt_mode_flag"), sdna_flag: Some("GP_SCULPT_FLAGMODE_APPLY_STRENGTH"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"sculpt_mode_flag\", GP_SCULPT_FLAGMODE_APPLY_STRENGTH)", "label(\"Affect Strength\")", "description(\"The brush affects the color strength of the point\")", "animatable(false)", "update(NC_SCENE | ND_TOOLSETTINGS, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_edit_thickness", kind: "bool", subtype: None, label: Some("Affect Thickness"), description: Some("The brush affects the thickness of the point"), sdna: Some("sculpt_mode_flag"), sdna_flag: Some("GP_SCULPT_FLAGMODE_APPLY_THICKNESS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"sculpt_mode_flag\", GP_SCULPT_FLAGMODE_APPLY_THICKNESS)", "label(\"Affect Thickness\")", "description(\"The brush affects the thickness of the point\")", "animatable(false)", "update(NC_SCENE | ND_TOOLSETTINGS, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_edit_uv", kind: "bool", subtype: None, label: Some("Affect UV"), description: Some("The brush affects the UV rotation of the point"), sdna: Some("sculpt_mode_flag"), sdna_flag: Some("GP_SCULPT_FLAGMODE_APPLY_UV"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"sculpt_mode_flag\", GP_SCULPT_FLAGMODE_APPLY_UV)", "label(\"Affect UV\")", "description(\"The brush affects the UV rotation of the point\")", "animatable(false)", "update(NC_SCENE | ND_TOOLSETTINGS, \"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "material", kind: "pointer", subtype: None, label: Some("Material"), description: Some("Material used for strokes drawn using this brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_material_update"), funcs: Some("nullptr, nullptr, nullptr, \"rna_BrushGpencilSettings_material_poll\""), items: None, struct_type: Some("Material"), lib_overridable: None, extra: &["struct_type(\"Material\")", "funcs(nullptr, nullptr, nullptr, \"rna_BrushGpencilSettings_material_poll\")", "editable()", "id_self_check()", "context_update()", "label(\"Material\")", "description(\"Material used for strokes drawn using this brush\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_Brush_material_update\")"] },
            PropDef { identifier: "material_alt", kind: "pointer", subtype: None, label: Some("Material"), description: Some("Material used for secondary uses for this brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_material_update"), funcs: Some("nullptr, nullptr, nullptr, \"rna_BrushGpencilSettings_material_poll\""), items: None, struct_type: Some("Material"), lib_overridable: None, extra: &["struct_type(\"Material\")", "funcs(nullptr, nullptr, nullptr, \"rna_BrushGpencilSettings_material_poll\")", "editable()", "id_self_check()", "context_update()", "label(\"Material\")", "description(\"Material used for secondary uses for this brush\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_Brush_material_update\")"] },
            PropDef { identifier: "show_fill_boundary", kind: "bool", subtype: None, label: Some("Show Lines"), description: Some("Show help lines for filling to see boundaries"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_FILL_SHOW_HELPLINES"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("true"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_FILL_SHOW_HELPLINES)", "default_value(true)", "label(\"Show Lines\")", "description(\"Show help lines for filling to see boundaries\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "show_fill_extend", kind: "bool", subtype: None, label: Some("Visual Aids"), description: Some("Show help lines for stroke extension"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_FILL_SHOW_EXTENDLINES"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("true"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_FILL_SHOW_EXTENDLINES)", "default_value(true)", "label(\"Visual Aids\")", "description(\"Show help lines for stroke extension\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_collide_strokes", kind: "bool", subtype: None, label: Some("Strokes Collision"), description: Some("Check if extend lines collide with strokes"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_FILL_STROKE_COLLIDE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("false"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_FILL_STROKE_COLLIDE)", "default_value(false)", "label(\"Strokes Collision\")", "description(\"Check if extend lines collide with strokes\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "show_fill", kind: "bool", subtype: None, label: Some("Show Fill"), description: Some("Show transparent lines to use as boundary for filling"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_FILL_HIDE [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna_negative(\"flag\", GP_BRUSH_FILL_HIDE)", "label(\"Show Fill\")", "description(\"Show transparent lines to use as boundary for filling\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_auto_remove_fill_guides", kind: "bool", subtype: None, label: Some("Auto-Remove Fill Guides"), description: Some("Automatically remove fill guide strokes after fill operation"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_FILL_AUTO_REMOVE_FILL_GUIDES"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("true"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_FILL_AUTO_REMOVE_FILL_GUIDES)", "default_value(true)", "label(\"Auto-Remove Fill Guides\")", "description(\"Automatically remove fill guide strokes after fill operation\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "fill_internal_gaps", kind: "bool", subtype: None, label: Some("Internal Gaps"), description: Some("Stop at internal gaps"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_FILL_INTERNAL_GAPS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("false"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_FILL_INTERNAL_GAPS)", "default_value(false)", "label(\"Internal Gaps\")", "description(\"Stop at internal gaps\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "curve_type", kind: "enum", subtype: None, label: Some("Curve Type"), description: Some("Type of curves"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: Some("rna_enum_curves_type_items"), struct_type: None, lib_overridable: None, extra: &["items(rna_enum_curves_type_items)", "label(\"Curve Type\")", "description(\"Type of curves\")", "animatable(false)", "translation_context(BLT_I18NCONTEXT_OPERATOR_DEFAULT)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_fill_limit", kind: "bool", subtype: None, label: Some("Limit to Viewport"), description: Some("Fill only visible areas in viewport"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_FILL_FIT_DISABLE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("true"), update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_FILL_FIT_DISABLE)", "default_value(true)", "label(\"Limit to Viewport\")", "description(\"Fill only visible areas in viewport\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_settings_postprocess", kind: "bool", subtype: None, label: Some("Use Post-Process Settings"), description: Some("Additional post processing options for new strokes"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_GROUP_SETTINGS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_GROUP_SETTINGS)", "label(\"Use Post-Process Settings\")", "description(\"Additional post processing options for new strokes\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_settings_random", kind: "bool", subtype: None, label: Some("Random Settings"), description: Some("Random brush settings"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_GROUP_RANDOM"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_GROUP_RANDOM)", "label(\"Random Settings\")", "description(\"Random brush settings\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_material_pin", kind: "bool", subtype: None, label: Some("Pin Material"), description: Some("Keep material assigned to brush"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_MATERIAL_PINNED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_use_material_pin_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_MATERIAL_PINNED)", "context_update()", "icon(ICON_UNPINNED, 1)", "label(\"Pin Material\")", "description(\"Keep material assigned to brush\")", "animatable(false)", "update(NC_GPENCIL | ND_DATA, \"rna_BrushGpencilSettings_use_material_pin_update\")"] },
            PropDef { identifier: "show_lasso", kind: "bool", subtype: None, label: Some("Show Lasso"), description: Some("Display fill color while drawing the stroke"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_DISSABLE_LASSO [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna_negative(\"flag\", GP_BRUSH_DISSABLE_LASSO)", "label(\"Show Lasso\")", "description(\"Display fill color while drawing the stroke\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_occlude_eraser", kind: "bool", subtype: None, label: Some("Occlude Eraser"), description: Some("Erase only strokes visible and not occluded"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_OCCLUDE_ERASER"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_OCCLUDE_ERASER)", "label(\"Occlude Eraser\")", "description(\"Erase only strokes visible and not occluded\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_keep_caps_eraser", kind: "bool", subtype: None, label: Some("Keep Caps"), description: Some("Keep the caps as they are and don't flatten them when erasing"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_ERASER_KEEP_CAPS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_ERASER_KEEP_CAPS)", "label(\"Keep Caps\")", "description(\"Keep the caps as they are and don't flatten them when erasing\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
            PropDef { identifier: "use_active_layer_only", kind: "bool", subtype: None, label: Some("Active Layer"), description: Some("Only edit the active layer of the object"), sdna: Some("flag"), sdna_flag: Some("GP_BRUSH_ACTIVE_LAYER_ONLY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushGpencilSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", GP_BRUSH_ACTIVE_LAYER_ONLY)", "label(\"Active Layer\")", "description(\"Only edit the active layer of the object\")", "animatable(false)", "update(\"rna_BrushGpencilSettings_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BrushCurvesSculptSettings", parent: None, sdna: Some("BrushCurvesSculptSettings"), label: Some("Curves Sculpt Brush Settings"), description: None, icon: None,
        extra: &["path_func(\"rna_BrushCurvesSculptSettings_path\")", "sdna(\"BrushCurvesSculptSettings\")", "label(\"Curves Sculpt Brush Settings\")"],
        properties: &[
            PropDef { identifier: "add_amount", kind: "int", subtype: None, label: Some("Count"), description: Some("Number of curves added by the Add brush"), sdna: None, sdna_flag: None, range: Some((1.0, 2147483647.0)), range_raw: Some("1, INT32_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(1, INT32_MAX)", "label(\"Count\")", "description(\"Number of curves added by the Add brush\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "points_per_curve", kind: "int", subtype: None, label: Some("Points per Curve"), description: Some("Number of control points in a newly added curve"), sdna: None, sdna_flag: None, range: Some((2.0, 2147483647.0)), range_raw: Some("2, INT32_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(2, INT32_MAX)", "label(\"Points per Curve\")", "description(\"Number of control points in a newly added curve\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "use_uniform_scale", kind: "bool", subtype: None, label: Some("Scale Uniform"), description: Some("Grow or shrink curves by changing their size uniformly instead of using trimming or extrapolation"), sdna: Some("flag"), sdna_flag: Some("BRUSH_CURVES_SCULPT_FLAG_SCALE_UNIFORM"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_CURVES_SCULPT_FLAG_SCALE_UNIFORM)", "label(\"Scale Uniform\")", "description(\"Grow or shrink curves by changing their size uniformly instead of \" \"using trimming or extrapolation\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "minimum_length", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Minimum Length"), description: Some("Avoid shrinking curves shorter than this length"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0f, FLT_MAX)", "label(\"Minimum Length\")", "description(\"Avoid shrinking curves shorter than this length\")"] },
            PropDef { identifier: "use_length_interpolate", kind: "bool", subtype: None, label: Some("Interpolate Length"), description: Some("Use length of the curves in close proximity"), sdna: Some("flag"), sdna_flag: Some("BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_LENGTH"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_LENGTH)", "label(\"Interpolate Length\")", "description(\"Use length of the curves in close proximity\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "use_radius_interpolate", kind: "bool", subtype: None, label: Some("Interpolate Radius"), description: Some("Use radius of the curves in close proximity"), sdna: Some("flag"), sdna_flag: Some("BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_RADIUS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: Some("true"), update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_RADIUS)", "default_value(true)", "label(\"Interpolate Radius\")", "description(\"Use radius of the curves in close proximity\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "use_point_count_interpolate", kind: "bool", subtype: None, label: Some("Interpolate Point Count"), description: Some("Use the number of points from the curves in close proximity"), sdna: Some("flag"), sdna_flag: Some("BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_POINT_COUNT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_POINT_COUNT)", "label(\"Interpolate Point Count\")", "description(\"Use the number of points from the curves in close proximity\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "use_shape_interpolate", kind: "bool", subtype: None, label: Some("Interpolate Shape"), description: Some("Use shape of the curves in close proximity"), sdna: Some("flag"), sdna_flag: Some("BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_SHAPE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_SHAPE)", "label(\"Interpolate Shape\")", "description(\"Use shape of the curves in close proximity\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "curve_length", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Curve Length"), description: Some("Length of newly added curves when it is not interpolated from other curves"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0, FLT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0, FLT_MAX)", "label(\"Curve Length\")", "description(\"Length of newly added curves when it is not interpolated from other curves\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "minimum_distance", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Minimum Distance"), description: Some("Goal distance between curve roots for the Density brush"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 1000.0)), step: Some(0.001), precision: Some(2), default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0f, FLT_MAX)", "soft_range(0.0, 1000.0f)", "step(0.001)", "precision(2)", "label(\"Minimum Distance\")", "description(\"Goal distance between curve roots for the Density brush\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "curve_radius", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Curve Radius"), description: Some("Radius of newly added curves when it is not interpolated from other curves"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0, FLT_MAX"), soft_range: Some((0.0, 1000.0)), step: Some(0.001), precision: Some(2), default_value: Some("0.01f"), update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0, FLT_MAX)", "default_value(0.01f)", "soft_range(0.0, 1000.0f)", "step(0.001)", "precision(2)", "label(\"Curve Radius\")", "description(\"Radius of newly added curves when it is not interpolated from other curves\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "density_add_attempts", kind: "int", subtype: None, label: Some("Density Add Attempts"), description: Some("How many times the Density brush tries to add a new curve"), sdna: None, sdna_flag: None, range: Some((0.0, 2147483647.0)), range_raw: Some("0, INT32_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0, INT32_MAX)", "label(\"Density Add Attempts\")", "description(\"How many times the Density brush tries to add a new curve\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "density_mode", kind: "enum", subtype: None, label: Some("Density Mode"), description: Some("Determines whether the brush adds or removes curves"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: Some("density_mode_items"), struct_type: None, lib_overridable: None, extra: &["items(density_mode_items)", "label(\"Density Mode\")", "description(\"Determines whether the brush adds or removes curves\")", "translation_context(BLT_I18NCONTEXT_OPERATOR_DEFAULT)", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
            PropDef { identifier: "curve_parameter_falloff", kind: "pointer", subtype: None, label: Some("Curve Parameter Falloff"), description: Some("Falloff that is applied from the tip to the root of each curve"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_BrushCurvesSculptSettings_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["struct_type(\"CurveMapping\")", "label(\"Curve Parameter Falloff\")", "description(\"Falloff that is applied from the tip to the root of each curve\")", "update(\"rna_BrushCurvesSculptSettings_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Brush", parent: Some("ID"), sdna: None, label: Some("Brush"), description: Some("Brush data-block for storing brush settings for painting and sculpting"), icon: Some("ICON_BRUSH_DATA"),
        extra: &["label(\"Brush\")", "description(\"Brush data-block for storing brush settings for painting and sculpting\")", "icon(ICON_BRUSH_DATA)"],
        properties: &[
            PropDef { identifier: "has_unsaved_changes", kind: "bool", subtype: None, label: Some("Has unsaved changes"), description: Some("Indicates that there are any user visible changes since the brush has been imported or read from the file"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "label(\"Has unsaved changes\")", "description(\"Indicates that there are any user visible changes since the brush has \" \"been imported or read from the file\")"] },
            PropDef { identifier: "blend", kind: "enum", subtype: None, label: Some("Blending Mode"), description: Some("Brush blending mode"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("prop_blend_items"), struct_type: None, lib_overridable: None, extra: &["items(prop_blend_items)", "label(\"Blending Mode\")", "description(\"Brush blending mode\")", "translation_context(BLT_I18NCONTEXT_COLOR)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "sculpt_brush_type", kind: "enum", subtype: None, label: Some("Brush Type"), description: None, sdna: Some("sculpt_brush_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("rna_enum_brush_sculpt_brush_type_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"sculpt_brush_type\")", "items(rna_enum_brush_sculpt_brush_type_items)", "label(\"Brush Type\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "vertex_brush_type", kind: "enum", subtype: None, label: Some("Brush Type"), description: None, sdna: Some("vertex_brush_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("rna_enum_brush_vertex_brush_type_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"vertex_brush_type\")", "items(rna_enum_brush_vertex_brush_type_items)", "label(\"Brush Type\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "weight_brush_type", kind: "enum", subtype: None, label: Some("Brush Type"), description: None, sdna: Some("weight_brush_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("rna_enum_brush_weight_brush_type_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"weight_brush_type\")", "items(rna_enum_brush_weight_brush_type_items)", "label(\"Brush Type\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "image_brush_type", kind: "enum", subtype: None, label: Some("Brush Type"), description: None, sdna: Some("image_brush_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("rna_enum_brush_image_brush_type_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"image_brush_type\")", "items(rna_enum_brush_image_brush_type_items)", "label(\"Brush Type\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(NC_SPACE | ND_SPACE_IMAGE, \"rna_Brush_update\")"] },
            PropDef { identifier: "gpencil_brush_type", kind: "enum", subtype: None, label: Some("Brush Type"), description: None, sdna: Some("gpencil_brush_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("rna_enum_brush_gpencil_types_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"gpencil_brush_type\")", "items(rna_enum_brush_gpencil_types_items)", "label(\"Brush Type\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "gpencil_vertex_brush_type", kind: "enum", subtype: None, label: Some("Brush Type"), description: None, sdna: Some("gpencil_vertex_brush_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("rna_enum_brush_gpencil_vertex_types_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"gpencil_vertex_brush_type\")", "items(rna_enum_brush_gpencil_vertex_types_items)", "label(\"Brush Type\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "gpencil_sculpt_brush_type", kind: "enum", subtype: None, label: Some("Brush Type"), description: None, sdna: Some("gpencil_sculpt_brush_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("rna_enum_brush_gpencil_sculpt_types_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"gpencil_sculpt_brush_type\")", "items(rna_enum_brush_gpencil_sculpt_types_items)", "label(\"Brush Type\")", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "gpencil_weight_brush_type", kind: "enum", subtype: None, label: Some("Brush Type"), description: None, sdna: Some("gpencil_weight_brush_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("rna_enum_brush_gpencil_weight_types_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"gpencil_weight_brush_type\")", "items(rna_enum_brush_gpencil_weight_types_items)", "label(\"Brush Type\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curves_sculpt_brush_type", kind: "enum", subtype: None, label: Some("Brush Type"), description: None, sdna: Some("curves_sculpt_brush_type"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("rna_enum_brush_curves_sculpt_brush_type_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"curves_sculpt_brush_type\")", "items(rna_enum_brush_curves_sculpt_brush_type_items)", "label(\"Brush Type\")", "translation_context(BLT_I18NCONTEXT_ID_CURVES)", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "direction", kind: "enum", subtype: None, label: Some("Direction"), description: None, sdna: Some("flag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: Some("nullptr, nullptr, \"rna_Brush_direction_itemf\""), items: Some("prop_direction_items"), struct_type: None, lib_overridable: None, extra: &["sdna_bitflag(\"flag\")", "items(prop_direction_items)", "funcs(nullptr, nullptr, \"rna_Brush_direction_itemf\")", "label(\"Direction\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "stroke_method", kind: "enum", subtype: None, label: Some("Stroke Method"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_stroke_update"), funcs: Some("nullptr, nullptr, \"rna_Brush_stroke_itemf\""), items: Some("sculpt_stroke_method_items"), struct_type: None, lib_overridable: None, extra: &["items(sculpt_stroke_method_items)", "funcs(nullptr, nullptr, \"rna_Brush_stroke_itemf\")", "label(\"Stroke Method\")", "translation_context(BLT_I18NCONTEXT_ID_GPENCIL)", "update(\"rna_Brush_stroke_update\")"] },
            PropDef { identifier: "sculpt_plane", kind: "enum", subtype: None, label: Some("Sculpt Plane"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_sculpt_plane_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_sculpt_plane_items)", "label(\"Sculpt Plane\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "mask_tool", kind: "enum", subtype: None, label: Some("Mask Tool"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_mask_tool_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_mask_tool_items)", "label(\"Mask Tool\")", "translation_context(BLT_I18NCONTEXT_ID_MASK)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_distance_falloff_preset", kind: "enum", subtype: None, label: Some("Falloff Curve Preset"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: Some("rna_enum_brush_curve_preset_items"), struct_type: None, lib_overridable: None, extra: &["items(rna_enum_brush_curve_preset_items)", "label(\"Falloff Curve Preset\")", "translation_context(BLT_I18NCONTEXT_ID_CURVE_LEGACY)", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "deform_target", kind: "enum", subtype: None, label: Some("Deformation Target"), description: Some("How the deformation of the brush will affect the object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_deformation_target_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_deformation_target_items)", "label(\"Deformation Target\")", "description(\"How the deformation of the brush will affect the object\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "elastic_deform_type", kind: "enum", subtype: None, label: Some("Deformation"), description: Some("Deformation type that is used in the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_elastic_deform_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_elastic_deform_type_items)", "label(\"Deformation\")", "description(\"Deformation type that is used in the brush\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "snake_hook_deform_type", kind: "enum", subtype: None, label: Some("Deformation"), description: Some("Deformation type that is used in the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_snake_hook_deform_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_snake_hook_deform_type_items)", "label(\"Deformation\")", "description(\"Deformation type that is used in the brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "plane_inversion_mode", kind: "enum", subtype: None, label: Some("Inversion Mode"), description: Some("Inversion Mode"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_plane_inversion_mode_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_plane_inversion_mode_items)", "label(\"Inversion Mode\")", "description(\"Inversion Mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "project_ray_direction_type", kind: "enum", subtype: None, label: Some("Ray Direction"), description: Some("Ray Direction"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_project_ray_direction_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_project_ray_direction_type_items)", "label(\"Ray Direction\")", "description(\"Ray Direction\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "minimum_distance", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Minimum Distance"), description: Some("Minimum distance to other scene objects after projecting onto them"), sdna: Some("minimum_distance"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.1), precision: None, default_value: Some("0"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"minimum_distance\")", "default_value(0)", "range(0.0f, 10.0f)", "soft_range(0.0f, 1.0f)", "step(0.1)", "label(\"Minimum Distance\")", "description(\"Minimum distance to other scene objects after projecting onto them\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cloth_deform_type", kind: "enum", subtype: None, label: Some("Deformation"), description: Some("Deformation type that is used in the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_cloth_deform_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_cloth_deform_type_items)", "label(\"Deformation\")", "description(\"Deformation type that is used in the brush\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cloth_force_falloff_type", kind: "enum", subtype: None, label: Some("Force Falloff"), description: Some("Shape used in the brush to apply force to the cloth"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_cloth_force_falloff_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_cloth_force_falloff_type_items)", "label(\"Force Falloff\")", "description(\"Shape used in the brush to apply force to the cloth\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cloth_simulation_area_type", kind: "enum", subtype: None, label: Some("Simulation Area"), description: Some("Part of the mesh that is going to be simulated when the stroke is active"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_cloth_simulation_area_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_cloth_simulation_area_type_items)", "label(\"Simulation Area\")", "description(\"Part of the mesh that is going to be simulated when the stroke is active\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "boundary_falloff_type", kind: "enum", subtype: None, label: Some("Boundary Falloff"), description: Some("How the brush falloff is applied across the boundary"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_boundary_falloff_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_boundary_falloff_type_items)", "label(\"Boundary Falloff\")", "description(\"How the brush falloff is applied across the boundary\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "smooth_deform_type", kind: "enum", subtype: None, label: Some("Deformation"), description: Some("Deformation type that is used in the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_smooth_deform_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_smooth_deform_type_items)", "label(\"Deformation\")", "description(\"Deformation type that is used in the brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "smear_deform_type", kind: "enum", subtype: None, label: Some("Deformation"), description: Some("Deformation type that is used in the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_smear_deform_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_smear_deform_type_items)", "label(\"Deformation\")", "description(\"Deformation type that is used in the brush\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "slide_deform_type", kind: "enum", subtype: None, label: Some("Deformation"), description: Some("Deformation type that is used in the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_slide_deform_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_slide_deform_type_items)", "label(\"Deformation\")", "description(\"Deformation type that is used in the brush\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "boundary_deform_type", kind: "enum", subtype: None, label: Some("Deformation"), description: Some("Deformation type that is used in the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_boundary_deform_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_boundary_deform_type_items)", "label(\"Deformation\")", "description(\"Deformation type that is used in the brush\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "pose_deform_type", kind: "enum", subtype: None, label: Some("Deformation"), description: Some("Deformation type that is used in the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_pose_deform_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_pose_deform_type_items)", "label(\"Deformation\")", "description(\"Deformation type that is used in the brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "pose_origin_type", kind: "enum", subtype: None, label: Some("Rotation Origins"), description: Some("Method to set the rotation origins for the segments of the brush"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_pose_origin_type_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_pose_origin_type_items)", "label(\"Rotation Origins\")", "description(\"Method to set the rotation origins for the segments of the brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "jitter_unit", kind: "enum", subtype: None, label: Some("Jitter Unit"), description: Some("Jitter in screen space or relative to brush size"), sdna: Some("flag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_jitter_unit_items"), struct_type: None, lib_overridable: None, extra: &["sdna_bitflag(\"flag\")", "items(brush_jitter_unit_items)", "label(\"Jitter Unit\")", "description(\"Jitter in screen space or relative to brush size\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "falloff_shape", kind: "enum", subtype: None, label: Some("Falloff Shape"), description: Some("Use projected or spherical falloff"), sdna: Some("falloff_shape"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("falloff_shape_unit_items"), struct_type: None, lib_overridable: None, extra: &["sdna_bitflag(\"falloff_shape\")", "items(falloff_shape_unit_items)", "label(\"Falloff Shape\")", "description(\"Use projected or spherical falloff\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "size", kind: "int", subtype: Some("PROP_PIXEL_DIAMETER"), label: Some("Size"), description: Some("Diameter of the brush in pixels"), sdna: None, sdna_flag: None, range: Some((1.0, 10000.0)), range_raw: Some("1, MAX_BRUSH_PIXEL_DIAMETER * 10"), soft_range: Some((1.0, 1000.0)), step: None, precision: None, default_value: None, update: Some("rna_Brush_size_update"), funcs: Some("nullptr, \"rna_Brush_set_size\""), items: None, struct_type: None, lib_overridable: None, extra: &["funcs(nullptr, \"rna_Brush_set_size\")", "range(1, MAX_BRUSH_PIXEL_DIAMETER * 10)", "soft_range(1, MAX_BRUSH_PIXEL_DIAMETER)", "label(\"Size\")", "description(\"Diameter of the brush in pixels\")", "update(\"rna_Brush_size_update\")"] },
            PropDef { identifier: "unprojected_size", kind: "float", subtype: Some("PROP_DISTANCE_DIAMETER"), label: Some("Unprojected Size"), description: Some("Diameter of brush in Blender units"), sdna: None, sdna_flag: None, range: Some((0.001, 3.4028235e+38)), range_raw: Some("0.001, FLT_MAX"), soft_range: Some((0.001, 1.0)), step: Some(1.0), precision: Some(-1), default_value: None, update: Some("rna_Brush_size_update"), funcs: Some("nullptr, \"rna_Brush_set_unprojected_size\""), items: None, struct_type: None, lib_overridable: None, extra: &["funcs(nullptr, \"rna_Brush_set_unprojected_size\")", "range(0.001, FLT_MAX)", "soft_range(0.001, 1)", "step(1)", "precision(-1)", "label(\"Unprojected Size\")", "description(\"Diameter of brush in Blender units\")", "update(\"rna_Brush_size_update\")"] },
            PropDef { identifier: "input_samples", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Input Samples"), description: Some("Number of input samples to average together to smooth the brush stroke"), sdna: Some("input_samples"), sdna_flag: None, range: Some((1.0, 64.0)), range_raw: Some("1, PAINT_MAX_INPUT_SAMPLES"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"input_samples\")", "range(1, PAINT_MAX_INPUT_SAMPLES)", "label(\"Input Samples\")", "description(\"Number of input samples to average together to smooth the brush stroke\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "jitter", kind: "float", subtype: None, label: Some("Jitter"), description: Some("Jitter the position of the brush while painting"), sdna: Some("jitter"), sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0.0f, 1000.0f"), soft_range: Some((0.0, 2.0)), step: Some(0.1), precision: Some(4), default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"jitter\")", "range(0.0f, 1000.0f)", "soft_range(0.0f, 2.0f)", "step(0.1)", "precision(4)", "label(\"Jitter\")", "description(\"Jitter the position of the brush while painting\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "jitter_absolute", kind: "int", subtype: Some("PROP_PIXEL"), label: Some("Jitter"), description: Some("Jitter the position of the brush in pixels while painting"), sdna: Some("jitter_absolute"), sdna_flag: None, range: Some((0.0, 1000000.0)), range_raw: Some("0, 1000000"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"jitter_absolute\")", "range(0, 1000000)", "label(\"Jitter\")", "description(\"Jitter the position of the brush in pixels while painting\")", "translation_context(BLT_I18NCONTEXT_ID_BRUSH)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "spacing", kind: "int", subtype: Some("PROP_PERCENTAGE"), label: Some("Spacing"), description: Some("Spacing between brush daubs as a percentage of brush diameter"), sdna: Some("spacing"), sdna_flag: None, range: Some((1.0, 1000.0)), range_raw: Some("1, 1000"), soft_range: Some((1.0, 500.0)), step: Some(5.0), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"spacing\")", "range(1, 1000)", "soft_range(1, 500)", "step(5)", "label(\"Spacing\")", "description(\"Spacing between brush daubs as a percentage of brush diameter\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "grad_spacing", kind: "int", subtype: Some("PROP_PIXEL"), label: Some("Gradient Spacing"), description: Some("Spacing before brush gradient goes full circle"), sdna: Some("gradient_spacing"), sdna_flag: None, range: Some((1.0, 10000.0)), range_raw: Some("1, 10000"), soft_range: None, step: Some(5.0), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"gradient_spacing\")", "range(1, 10000)", "step(5)", "label(\"Gradient Spacing\")", "description(\"Spacing before brush gradient goes full circle\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_color_jitter", kind: "bool", subtype: None, label: Some("Use Color Jitter"), description: Some("Jitter brush color"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_JITTER_COLOR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_JITTER_COLOR)", "label(\"Use Color Jitter\")", "description(\"Jitter brush color\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "hue_jitter", kind: "float", subtype: None, label: Some("Hue Jitter"), description: Some("Color jitter effect on hue"), sdna: Some("hsv_jitter[0]"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0, 1.0f"), soft_range: None, step: Some(0.05), precision: Some(2), default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"hsv_jitter[0]\")", "range(0, 1.0f)", "step(0.05)", "precision(2)", "label(\"Hue Jitter\")", "description(\"Color jitter effect on hue\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "saturation_jitter", kind: "float", subtype: None, label: Some("Saturation Jitter"), description: Some("Color jitter effect on saturation"), sdna: Some("hsv_jitter[1]"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0, 1.0f"), soft_range: None, step: Some(0.05), precision: Some(2), default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"hsv_jitter[1]\")", "range(0, 1.0f)", "step(0.05)", "precision(2)", "label(\"Saturation Jitter\")", "description(\"Color jitter effect on saturation\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "value_jitter", kind: "float", subtype: None, label: Some("Value Jitter"), description: Some("Color jitter effect on value"), sdna: Some("hsv_jitter[2]"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0, 1.0f"), soft_range: None, step: Some(0.05), precision: Some(2), default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"hsv_jitter[2]\")", "range(0, 1.0f)", "step(0.05)", "precision(2)", "label(\"Value Jitter\")", "description(\"Color jitter effect on value\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_stroke_random_hue", kind: "bool", subtype: None, label: Some("Stroke Random"), description: Some("Use randomness at stroke level"), sdna: Some("color_jitter_flag"), sdna_flag: Some("BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE)", "icon(ICON_GP_SELECT_STROKES)", "label(\"Stroke Random\")", "description(\"Use randomness at stroke level\")", "animatable(false)"] },
            PropDef { identifier: "use_stroke_random_sat", kind: "bool", subtype: None, label: Some("Stroke Random"), description: Some("Use randomness at stroke level"), sdna: Some("color_jitter_flag"), sdna_flag: Some("BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE)", "icon(ICON_GP_SELECT_STROKES)", "label(\"Stroke Random\")", "description(\"Use randomness at stroke level\")", "animatable(false)"] },
            PropDef { identifier: "use_stroke_random_val", kind: "bool", subtype: None, label: Some("Stroke Random"), description: Some("Use randomness at stroke level"), sdna: Some("color_jitter_flag"), sdna_flag: Some("BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE)", "icon(ICON_GP_SELECT_STROKES)", "label(\"Stroke Random\")", "description(\"Use randomness at stroke level\")", "animatable(false)"] },
            PropDef { identifier: "use_random_press_hue", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use pressure to modulate randomness"), sdna: Some("color_jitter_flag"), sdna_flag: Some("BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use pressure to modulate randomness\")", "animatable(false)", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "use_random_press_sat", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use pressure to modulate randomness"), sdna: Some("color_jitter_flag"), sdna_flag: Some("BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use pressure to modulate randomness\")", "animatable(false)", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "use_random_press_val", kind: "bool", subtype: None, label: Some("Use Pressure"), description: Some("Use pressure to modulate randomness"), sdna: Some("color_jitter_flag"), sdna_flag: Some("BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"color_jitter_flag\", BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Use pressure to modulate randomness\")", "animatable(false)", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "curve_random_hue", kind: "pointer", subtype: None, label: Some("Random Curve"), description: Some("Curve used for modulating effect"), sdna: Some("curve_rand_hue"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_rand_hue\")", "struct_type(\"CurveMapping\")", "label(\"Random Curve\")", "description(\"Curve used for modulating effect\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_random_saturation", kind: "pointer", subtype: None, label: Some("Random Curve"), description: Some("Curve used for modulating effect"), sdna: Some("curve_rand_saturation"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_rand_saturation\")", "struct_type(\"CurveMapping\")", "label(\"Random Curve\")", "description(\"Curve used for modulating effect\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_random_value", kind: "pointer", subtype: None, label: Some("Random Curve"), description: Some("Curve used for modulating effect"), sdna: Some("curve_rand_value"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_rand_value\")", "struct_type(\"CurveMapping\")", "label(\"Random Curve\")", "description(\"Curve used for modulating effect\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_size", kind: "pointer", subtype: None, label: Some("Pressure Size Mapping"), description: Some("Curve used to map pressure to brush size"), sdna: Some("curve_size"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_size\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Size Mapping\")", "description(\"Curve used to map pressure to brush size\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_strength", kind: "pointer", subtype: None, label: Some("Pressure Strength Mapping"), description: Some("Curve used to map pressure to brush strength"), sdna: Some("curve_strength"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_strength\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Strength Mapping\")", "description(\"Curve used to map pressure to brush strength\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_jitter", kind: "pointer", subtype: None, label: Some("Pressure Jitter Mapping"), description: Some("Curve used to map pressure to brush jitter"), sdna: Some("curve_jitter"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_jitter\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Jitter Mapping\")", "description(\"Curve used to map pressure to brush jitter\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_hardness", kind: "pointer", subtype: None, label: Some("Pressure Hardness Mapping"), description: Some("Curve used to map pressure to brush hardness"), sdna: Some("curve_hardness"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_hardness\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Hardness Mapping\")", "description(\"Curve used to map pressure to brush hardness\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_auto_smooth", kind: "pointer", subtype: None, label: Some("Pressure Auto-Smooth Mapping"), description: Some("Curve used to map pressure to brush auto-smooth"), sdna: Some("curve_auto_smooth"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_auto_smooth\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Auto-Smooth Mapping\")", "description(\"Curve used to map pressure to brush auto-smooth\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_spacing", kind: "pointer", subtype: None, label: Some("Pressure Spacing Mapping"), description: Some("Curve used to map pressure to brush spacing"), sdna: Some("curve_spacing"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_spacing\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Spacing Mapping\")", "description(\"Curve used to map pressure to brush spacing\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_plane_offset", kind: "pointer", subtype: None, label: Some("Pressure Plane Offset Mapping"), description: Some("Curve used to map pressure to plane offset"), sdna: Some("curve_plane_offset"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_plane_offset\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Plane Offset Mapping\")", "description(\"Curve used to map pressure to plane offset\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_area_radius", kind: "pointer", subtype: None, label: Some("Pressure Area Radius Mapping"), description: Some("Curve used to map pressure to area radius"), sdna: Some("curve_area_radius"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_area_radius\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Area Radius Mapping\")", "description(\"Curve used to map pressure to area radius\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_flow", kind: "pointer", subtype: None, label: Some("Pressure Flow Mapping"), description: Some("Curve used to map pressure to brush flow"), sdna: Some("curve_flow"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_flow\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Flow Mapping\")", "description(\"Curve used to map pressure to brush flow\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_wet_mix", kind: "pointer", subtype: None, label: Some("Pressure Wet Mix Mapping"), description: Some("Curve used to map pressure to wet mix"), sdna: Some("curve_wet_mix"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_wet_mix\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Wet Mix Mapping\")", "description(\"Curve used to map pressure to wet mix\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_wet_persistence", kind: "pointer", subtype: None, label: Some("Pressure Wet Persistence Mapping"), description: Some("Curve used to map pressure to wet persistence"), sdna: Some("curve_wet_persistence"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_wet_persistence\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Wet Persistence Mapping\")", "description(\"Curve used to map pressure to wet persistence\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_density", kind: "pointer", subtype: None, label: Some("Pressure Density Mapping"), description: Some("Curve used to map pressure to brush density"), sdna: Some("curve_density"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: None, extra: &["sdna(\"curve_density\")", "struct_type(\"CurveMapping\")", "label(\"Pressure Density Mapping\")", "description(\"Curve used to map pressure to brush density\")", "animatable(false)", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "smooth_stroke_radius", kind: "int", subtype: Some("PROP_PIXEL"), label: Some("Smooth Stroke Radius"), description: Some("Minimum distance from last point before stroke continues"), sdna: None, sdna_flag: None, range: Some((10.0, 200.0)), range_raw: Some("10, 200"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(10, 200)", "label(\"Smooth Stroke Radius\")", "description(\"Minimum distance from last point before stroke continues\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "smooth_stroke_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Smooth Stroke Factor"), description: Some("Higher values give a smoother stroke"), sdna: None, sdna_flag: None, range: Some((0.5, 0.99)), range_raw: Some("0.5, 0.99"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.5, 0.99)", "label(\"Smooth Stroke Factor\")", "description(\"Higher values give a smoother stroke\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "rate", kind: "float", subtype: None, label: Some("Rate"), description: Some("Interval between paints for Airbrush"), sdna: Some("rate"), sdna_flag: None, range: Some((0.0001, 10000.0)), range_raw: Some("0.0001f, 10000.0f"), soft_range: Some((0.01, 1.0)), step: Some(1.0), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"rate\")", "range(0.0001f, 10000.0f)", "soft_range(0.01f, 1.0f)", "step(1)", "label(\"Rate\")", "description(\"Interval between paints for Airbrush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "color", kind: "float_array", subtype: Some("3"), label: Some("Color"), description: None, sdna: Some("color"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_color_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_COLOR)", "soft_range(0.0f, 1.0f)", "step(0.001)", "sdna(\"color\")", "label(\"Color\")", "update(\"rna_Brush_color_update\")"] },
            PropDef { identifier: "secondary_color", kind: "float_array", subtype: Some("3"), label: Some("Secondary Color"), description: None, sdna: Some("secondary_color"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_color_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_COLOR)", "soft_range(0.0f, 1.0f)", "step(0.001)", "sdna(\"secondary_color\")", "label(\"Secondary Color\")", "update(\"rna_Brush_color_update\")"] },
            PropDef { identifier: "weight", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Weight"), description: Some("Vertex weight when brush is applied"), sdna: None, sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0f, 1.0f)", "step(0.001)", "label(\"Weight\")", "description(\"Vertex weight when brush is applied\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "strength", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Strength"), description: Some("How powerful the effect of the brush is when applied"), sdna: Some("alpha"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"alpha\")", "range(0.0f, 10.0f)", "soft_range(0.0f, 1.0f)", "step(0.001)", "label(\"Strength\")", "description(\"How powerful the effect of the brush is when applied\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "flow", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Flow"), description: Some("Amount of paint that is applied per stroke sample"), sdna: Some("flow"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flow\")", "range(0.0f, 1.0f)", "step(0.001)", "label(\"Flow\")", "description(\"Amount of paint that is applied per stroke sample\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "wet_mix", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Wet Mix"), description: Some("Amount of paint that is picked from the surface into the brush color"), sdna: Some("wet_mix"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"wet_mix\")", "range(0.0f, 1.0f)", "step(0.001)", "label(\"Wet Mix\")", "description(\"Amount of paint that is picked from the surface into the brush color\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "wet_persistence", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Wet Persistence"), description: Some("Amount of wet paint that stays in the brush after applying paint to the surface"), sdna: Some("wet_persistence"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"wet_persistence\")", "range(0.0f, 1.0f)", "step(0.001)", "label(\"Wet Persistence\")", "description(\"Amount of wet paint that stays in the brush after applying paint to the surface\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "density", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Density"), description: Some("Amount of random elements that are going to be affected by the brush"), sdna: Some("density"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"density\")", "range(0.0f, 1.0f)", "step(0.001)", "label(\"Density\")", "description(\"Amount of random elements that are going to be affected by the brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "tip_scale_x", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Tip Scale X"), description: Some("Scale of the brush tip in the X axis"), sdna: Some("tip_scale_x"), sdna_flag: None, range: Some((0.0001, 1.0)), range_raw: Some("0.0001f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"tip_scale_x\")", "range(0.0001f, 1.0f)", "step(0.001)", "label(\"Tip Scale X\")", "description(\"Scale of the brush tip in the X axis\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_hardness_pressure", kind: "bool", subtype: None, label: Some("Use Pressure for Hardness"), description: Some("Use pressure to modulate hardness"), sdna: Some("flag"), sdna_flag: Some("BRUSH_HARDNESS_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_HARDNESS_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure for Hardness\")", "description(\"Use pressure to modulate hardness\")", "animatable(false)", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "invert_hardness_pressure", kind: "bool", subtype: None, label: Some("Invert Pressure for Hardness"), description: Some("Invert the modulation of pressure in hardness"), sdna: Some("paint_flags"), sdna_flag: Some("BRUSH_PAINT_UNUSED_2"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"paint_flags\", BRUSH_PAINT_UNUSED_2)", "icon(ICON_ARROW_LEFTRIGHT)", "label(\"Invert Pressure for Hardness\")", "description(\"Invert the modulation of pressure in hardness\")", "animatable(false)", "update(\"rna_Brush_update\")", "deprecated(\"Replaced by pressure curves.\", 503, 600)"] },
            PropDef { identifier: "use_flow_pressure", kind: "bool", subtype: None, label: Some("Use Pressure for Flow"), description: Some("Use pressure to modulate flow"), sdna: Some("paint_flags"), sdna_flag: Some("BRUSH_PAINT_FLOW_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"paint_flags\", BRUSH_PAINT_FLOW_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure for Flow\")", "description(\"Use pressure to modulate flow\")", "animatable(false)", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "invert_flow_pressure", kind: "bool", subtype: None, label: Some("Invert Pressure for Flow"), description: Some("Invert the modulation of pressure in flow"), sdna: Some("paint_flags"), sdna_flag: Some("BRUSH_PAINT_UNUSED_3"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"paint_flags\", BRUSH_PAINT_UNUSED_3)", "icon(ICON_ARROW_LEFTRIGHT)", "label(\"Invert Pressure for Flow\")", "description(\"Invert the modulation of pressure in flow\")", "animatable(false)", "update(\"rna_Brush_update\")", "deprecated(\"Replaced by pressure curves.\", 504, 600)"] },
            PropDef { identifier: "use_wet_mix_pressure", kind: "bool", subtype: None, label: Some("Use Pressure for Wet Mix"), description: Some("Use pressure to modulate wet mix"), sdna: Some("paint_flags"), sdna_flag: Some("BRUSH_PAINT_WET_MIX_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"paint_flags\", BRUSH_PAINT_WET_MIX_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure for Wet Mix\")", "description(\"Use pressure to modulate wet mix\")", "animatable(false)", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "invert_wet_mix_pressure", kind: "bool", subtype: None, label: Some("Invert Pressure for Wet Mix"), description: Some("Invert the modulation of pressure in wet mix"), sdna: Some("paint_flags"), sdna_flag: Some("BRUSH_PAINT_UNUSED_4"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"paint_flags\", BRUSH_PAINT_UNUSED_4)", "icon(ICON_ARROW_LEFTRIGHT)", "label(\"Invert Pressure for Wet Mix\")", "description(\"Invert the modulation of pressure in wet mix\")", "animatable(false)", "update(\"rna_Brush_update\")", "deprecated(\"Replaced by pressure curves.\", 504, 600)"] },
            PropDef { identifier: "use_wet_persistence_pressure", kind: "bool", subtype: None, label: Some("Use Pressure for Wet Persistence"), description: Some("Use pressure to modulate wet persistence"), sdna: Some("paint_flags"), sdna_flag: Some("BRUSH_PAINT_WET_PERSISTENCE_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"paint_flags\", BRUSH_PAINT_WET_PERSISTENCE_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure for Wet Persistence\")", "description(\"Use pressure to modulate wet persistence\")", "animatable(false)", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "invert_wet_persistence_pressure", kind: "bool", subtype: None, label: Some("Invert Pressure for Wet Persistence"), description: Some("Invert the modulation of pressure in wet persistence"), sdna: Some("paint_flags"), sdna_flag: Some("BRUSH_PAINT_UNUSED_5"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"paint_flags\", BRUSH_PAINT_UNUSED_5)", "icon(ICON_ARROW_LEFTRIGHT)", "label(\"Invert Pressure for Wet Persistence\")", "description(\"Invert the modulation of pressure in wet persistence\")", "animatable(false)", "update(\"rna_Brush_update\")", "deprecated(\"Replaced by pressure curves.\", 504, 600)"] },
            PropDef { identifier: "use_density_pressure", kind: "bool", subtype: None, label: Some("Use Pressure for Density"), description: Some("Use pressure to modulate density"), sdna: Some("paint_flags"), sdna_flag: Some("BRUSH_PAINT_DENSITY_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"paint_flags\", BRUSH_PAINT_DENSITY_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure for Density\")", "description(\"Use pressure to modulate density\")", "animatable(false)", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "invert_density_pressure", kind: "bool", subtype: None, label: Some("Invert Pressure for Density"), description: Some("Invert the modulation of pressure in density"), sdna: Some("paint_flags"), sdna_flag: Some("BRUSH_PAINT_UNUSED_6"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"paint_flags\", BRUSH_PAINT_UNUSED_6)", "icon(ICON_ARROW_LEFTRIGHT)", "label(\"Invert Pressure for Density\")", "description(\"Invert the modulation of pressure in density\")", "animatable(false)", "update(\"rna_Brush_update\")", "deprecated(\"Replaced by pressure curves.\", 504, 600)"] },
            PropDef { identifier: "dash_ratio", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Dash Ratio"), description: Some("Ratio of samples in a cycle that the brush is enabled"), sdna: Some("dash_ratio"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"dash_ratio\")", "range(0.0f, 1.0f)", "step(0.001)", "label(\"Dash Ratio\")", "description(\"Ratio of samples in a cycle that the brush is enabled\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "dash_samples", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Dash Length"), description: Some("Length of a dash cycle measured in stroke samples"), sdna: Some("dash_samples"), sdna_flag: None, range: Some((1.0, 10000.0)), range_raw: Some("1, 10000"), soft_range: None, step: Some(5.0), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"dash_samples\")", "range(1, 10000)", "step(5)", "label(\"Dash Length\")", "description(\"Length of a dash cycle measured in stroke samples\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "plane_offset", kind: "float", subtype: None, label: Some("Plane Offset"), description: Some("Adjust plane on which the brush acts towards or away from the object surface"), sdna: Some("plane_offset"), sdna_flag: None, range: Some((-2.0, 2.0)), range_raw: Some("-2.0f, 2.0f"), soft_range: Some((-0.5, 0.5)), step: Some(0.001), precision: None, default_value: Some("0"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"plane_offset\")", "default_value(0)", "range(-2.0f, 2.0f)", "soft_range(-0.5f, 0.5f)", "step(0.001)", "label(\"Plane Offset\")", "description(\"Adjust plane on which the brush acts towards or away from the object surface\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "plane_trim", kind: "float", subtype: None, label: Some("Plane Trim"), description: Some("If a vertex is further away from offset plane than this, then it is not affected"), sdna: Some("plane_trim"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"plane_trim\")", "range(0, 1.0f)", "label(\"Plane Trim\")", "description(\"If a vertex is further away from offset plane than this, then it is not affected\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "height", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Brush Height"), description: Some("Affectable height of brush (i.e. the layer height for the layer tool)"), sdna: Some("height"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0, 1.0f"), soft_range: Some((0.0, 0.2)), step: Some(1.0), precision: None, default_value: Some("0.5f"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"height\")", "default_value(0.5f)", "range(0, 1.0f)", "soft_range(0, 0.2f)", "step(1)", "label(\"Brush Height\")", "description(\"Affectable height of brush (i.e. the layer height for the layer tool)\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "plane_depth", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Depth"), description: Some("The maximum distance below the plane for affected vertices. Increasing the depth affects vertices farther below the plane."), sdna: Some("plane_depth"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0, 1.0f"), soft_range: None, step: Some(1.0), precision: None, default_value: Some("0.0f"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"plane_depth\")", "default_value(0.0f)", "range(0, 1.0f)", "step(1)", "label(\"Depth\")", "description(\"The maximum distance below the plane for affected vertices. \" \"Increasing the depth affects vertices farther below the plane.\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "plane_height", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Height"), description: Some("The maximum distance above the plane for affected vertices. Increasing the height affects vertices farther above the plane."), sdna: Some("plane_height"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0, 1.0f"), soft_range: None, step: Some(1.0), precision: None, default_value: Some("1.0f"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"plane_height\")", "default_value(1.0f)", "range(0, 1.0f)", "step(1)", "label(\"Height\")", "description(\"The maximum distance above the plane for affected vertices. \" \"Increasing the height affects vertices farther above the plane.\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "stabilize_normal", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Stabilize Normal"), description: Some("How stable the plane normal is over the course of the stroke. A value of 0 corresponds to using the current normal, and a value of 1 corresponds to using the initial normal."), sdna: Some("stabilize_normal"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0, 1.0f"), soft_range: None, step: Some(1.0), precision: None, default_value: Some("0.0f"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"stabilize_normal\")", "default_value(0.0f)", "range(0, 1.0f)", "step(1)", "label(\"Stabilize Normal\")", "description(\"How stable the plane normal is over the course of the stroke. \" \"A value of 0 corresponds to using the current normal, \" \"and a value of 1 corresponds to using the initial normal.\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "stabilize_plane", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Stabilize Center"), description: Some("How stable the plane center is over the course of the stroke. A value of 0 corresponds to using the current center, and a value of 1 corresponds to using the initial center."), sdna: Some("stabilize_plane"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0, 1.0f"), soft_range: None, step: Some(1.0), precision: None, default_value: Some("0.0f"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"stabilize_plane\")", "default_value(0.0f)", "range(0, 1.0f)", "step(1)", "label(\"Stabilize Center\")", "description(\"How stable the plane center is over the course of the stroke. \" \"A value of 0 corresponds to using the current center, \" \"and a value of 1 corresponds to using the initial center.\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "texture_sample_bias", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Texture Sample Bias"), description: Some("Value added to texture samples"), sdna: Some("texture_sample_bias"), sdna_flag: None, range: Some((-1.0, 1.0)), range_raw: Some("-1, 1"), soft_range: None, step: None, precision: None, default_value: Some("0"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"texture_sample_bias\")", "default_value(0)", "range(-1, 1)", "label(\"Texture Sample Bias\")", "description(\"Value added to texture samples\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_color_as_displacement", kind: "bool", subtype: None, label: Some("Vector Displacement"), description: Some("Handle each pixel color as individual vector for displacement (area plane mapping only)"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_USE_COLOR_AS_DISPLACEMENT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_USE_COLOR_AS_DISPLACEMENT)", "label(\"Vector Displacement\")", "description(\"Handle each pixel color as individual vector for displacement (area plane mapping \" \"only)\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "normal_weight", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Normal Weight"), description: Some("How much grab will pull vertices out of surface during a grab"), sdna: Some("normal_weight"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: Some("0"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"normal_weight\")", "default_value(0)", "range(0.0f, 1.0f)", "label(\"Normal Weight\")", "description(\"How much grab will pull vertices out of surface during a grab\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "elastic_deform_volume_preservation", kind: "float", subtype: None, label: Some("Volume Preservation"), description: Some("Poisson ratio for elastic deformation. Higher values preserve volume more, but also lead to more bulging."), sdna: Some("elastic_deform_volume_preservation"), sdna_flag: None, range: Some((0.0, 0.9)), range_raw: Some("0.0f, 0.9f"), soft_range: None, step: Some(0.01), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"elastic_deform_volume_preservation\")", "range(0.0f, 0.9f)", "step(0.01f)", "label(\"Volume Preservation\")", "description(\"Poisson ratio for elastic deformation. Higher values preserve volume \" \"more, but also lead to more bulging.\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "rake_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Rake"), description: Some("How much grab will follow cursor rotation"), sdna: Some("rake_factor"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: Some((0.0, 1.0)), step: Some(0.001), precision: None, default_value: Some("0"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"rake_factor\")", "default_value(0)", "range(0.0f, 10.0f)", "soft_range(0.0f, 1.0f)", "step(0.001)", "label(\"Rake\")", "description(\"How much grab will follow cursor rotation\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "crease_pinch_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Crease Brush Pinch Factor"), description: Some("How much the crease brush pinches"), sdna: Some("crease_pinch_factor"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"crease_pinch_factor\")", "range(0.0f, 1.0f)", "label(\"Crease Brush Pinch Factor\")", "description(\"How much the crease brush pinches\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "pose_offset", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Pose Origin Offset"), description: Some("Offset of the pose origin in relation to the brush radius"), sdna: Some("pose_offset"), sdna_flag: None, range: Some((0.0, 2.0)), range_raw: Some("0.0f, 2.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"pose_offset\")", "range(0.0f, 2.0f)", "label(\"Pose Origin Offset\")", "description(\"Offset of the pose origin in relation to the brush radius\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "disconnected_distance_max", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Max Element Distance"), description: Some("Maximum distance to search for disconnected loose parts in the mesh"), sdna: Some("disconnected_distance_max"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"disconnected_distance_max\")", "range(0.0f, 10.0f)", "label(\"Max Element Distance\")", "description(\"Maximum distance to search for disconnected loose parts in the mesh\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "boundary_offset", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Boundary Origin Offset"), description: Some("Offset of the boundary origin in relation to the brush radius"), sdna: Some("boundary_offset"), sdna_flag: None, range: Some((0.0, 30.0)), range_raw: Some("0.0f, 30.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"boundary_offset\")", "range(0.0f, 30.0f)", "label(\"Boundary Origin Offset\")", "description(\"Offset of the boundary origin in relation to the brush radius\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "surface_smooth_shape_preservation", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Shape Preservation"), description: Some("How much of the original shape is preserved when smoothing"), sdna: Some("surface_smooth_shape_preservation"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"surface_smooth_shape_preservation\")", "range(0.0f, 1.0f)", "label(\"Shape Preservation\")", "description(\"How much of the original shape is preserved when smoothing\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "surface_smooth_current_vertex", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Per Vertex Displacement"), description: Some("How much the position of each individual vertex influences the final result"), sdna: Some("surface_smooth_current_vertex"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"surface_smooth_current_vertex\")", "range(0.0f, 1.0f)", "label(\"Per Vertex Displacement\")", "description(\"How much the position of each individual vertex influences the final result\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "surface_smooth_iterations", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Iterations"), description: Some("Number of smoothing iterations per brush step"), sdna: Some("surface_smooth_iterations"), sdna_flag: None, range: Some((1.0, 10.0)), range_raw: Some("1, 10"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"surface_smooth_iterations\")", "range(1, 10)", "label(\"Iterations\")", "description(\"Number of smoothing iterations per brush step\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "multiplane_scrape_angle", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Plane Angle"), description: Some("Angle between the planes of the crease"), sdna: Some("multiplane_scrape_angle"), sdna_flag: None, range: Some((0.0, 160.0)), range_raw: Some("0.0f, 160.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"multiplane_scrape_angle\")", "range(0.0f, 160.0f)", "label(\"Plane Angle\")", "description(\"Angle between the planes of the crease\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "pose_smooth_iterations", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Smooth Iterations"), description: Some("Smooth iterations applied after calculating the pose factor of each vertex"), sdna: Some("pose_smooth_iterations"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"pose_smooth_iterations\")", "range(0, 100)", "label(\"Smooth Iterations\")", "description(\"Smooth iterations applied after calculating the pose factor of each vertex\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "pose_ik_segments", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Pose IK Segments"), description: Some("Number of segments of the inverse kinematics chain that will deform the mesh"), sdna: Some("pose_ik_segments"), sdna_flag: None, range: Some((1.0, 20.0)), range_raw: Some("1, 20"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"pose_ik_segments\")", "range(1, 20)", "label(\"Pose IK Segments\")", "description(\"Number of segments of the inverse kinematics chain that will deform the mesh\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "tip_roundness", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Tip Roundness"), description: Some("Roundness of the brush tip"), sdna: Some("tip_roundness"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"tip_roundness\")", "range(0.0f, 1.0f)", "label(\"Tip Roundness\")", "description(\"Roundness of the brush tip\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cloth_mass", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Cloth Mass"), description: Some("Mass of each simulation particle"), sdna: Some("cloth_mass"), sdna_flag: None, range: Some((0.01, 2.0)), range_raw: Some("0.01f, 2.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"cloth_mass\")", "range(0.01f, 2.0f)", "label(\"Cloth Mass\")", "description(\"Mass of each simulation particle\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cloth_damping", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Cloth Damping"), description: Some("How much the applied forces are propagated through the cloth"), sdna: Some("cloth_damping"), sdna_flag: None, range: Some((0.01, 1.0)), range_raw: Some("0.01f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"cloth_damping\")", "range(0.01f, 1.0f)", "label(\"Cloth Damping\")", "description(\"How much the applied forces are propagated through the cloth\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cloth_sim_limit", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Simulation Limit"), description: Some("Factor added relative to the size of the radius to limit the cloth simulation effects"), sdna: Some("cloth_sim_limit"), sdna_flag: None, range: Some((0.1, 10.0)), range_raw: Some("0.1f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"cloth_sim_limit\")", "range(0.1f, 10.0f)", "label(\"Simulation Limit\")", "description(\"Factor added relative to the size of the radius to limit the cloth simulation effects\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cloth_sim_falloff", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Simulation Falloff"), description: Some("Area to apply deformation falloff to the effects of the simulation"), sdna: Some("cloth_sim_falloff"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"cloth_sim_falloff\")", "range(0.0f, 1.0f)", "label(\"Simulation Falloff\")", "description(\"Area to apply deformation falloff to the effects of the simulation\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cloth_constraint_softbody_strength", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Soft Body Plasticity"), description: Some("How much the cloth preserves the original shape, acting as a soft body"), sdna: Some("cloth_constraint_softbody_strength"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"cloth_constraint_softbody_strength\")", "range(0.0f, 1.0f)", "label(\"Soft Body Plasticity\")", "description(\"How much the cloth preserves the original shape, acting as a soft body\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "hardness", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Hardness"), description: Some("How close the brush falloff starts from the edge of the brush"), sdna: Some("hardness"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"hardness\")", "range(0.0f, 1.0f)", "label(\"Hardness\")", "description(\"How close the brush falloff starts from the edge of the brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "auto_smooth_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Auto-Smooth"), description: Some("Amount of smoothing to automatically apply to each stroke"), sdna: Some("autosmooth_factor"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: Some("0"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"autosmooth_factor\")", "default_value(0)", "range(0.0f, 1.0f)", "step(0.001)", "label(\"Auto-Smooth\")", "description(\"Amount of smoothing to automatically apply to each stroke\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "topology_rake_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Topology Rake"), description: Some("Automatically align edges to the brush direction to generate cleaner topology and define sharp features. Best used on low-poly meshes as it has a performance impact."), sdna: Some("topology_rake_factor"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: Some("0"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"topology_rake_factor\")", "default_value(0)", "range(0.0f, 1.0f)", "step(0.001)", "label(\"Topology Rake\")", "description(\"Automatically align edges to the brush direction to \" \"generate cleaner topology and define sharp features. \" \"Best used on low-poly meshes as it has a performance impact.\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "tilt_strength_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Tilt Strength"), description: Some("How much the tilt of the pen will affect the brush. Negative values indicate inverting the tilt directions."), sdna: Some("tilt_strength_factor"), sdna_flag: None, range: Some((-1.0, 1.0)), range_raw: Some("-1.0f, 1.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: Some("0"), update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"tilt_strength_factor\")", "default_value(0)", "range(-1.0f, 1.0f)", "step(0.001)", "label(\"Tilt Strength\")", "description(\"How much the tilt of the pen will affect the brush. Negative values \" \"indicate inverting the tilt directions.\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "normal_radius_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Normal Radius"), description: Some("Ratio between the brush radius and the radius that is going to be used to sample the normal"), sdna: Some("normal_radius_factor"), sdna_flag: None, range: Some((0.0, 2.0)), range_raw: Some("0.0f, 2.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"normal_radius_factor\")", "range(0.0f, 2.0f)", "step(0.001)", "label(\"Normal Radius\")", "description(\"Ratio between the brush radius and the radius that is going to be \" \"used to sample the normal\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "area_radius_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Area Radius"), description: Some("Ratio between the brush radius and the radius that is going to be used to sample the area center"), sdna: Some("area_radius_factor"), sdna_flag: None, range: Some((0.0, 2.0)), range_raw: Some("0.0f, 2.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"area_radius_factor\")", "range(0.0f, 2.0f)", "step(0.001)", "label(\"Area Radius\")", "description(\"Ratio between the brush radius and the radius that is going to be \" \"used to sample the area center\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "wet_paint_radius_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Wet Paint Radius"), description: Some("Ratio between the brush radius and the radius that is going to be used to sample the color to blend in wet paint"), sdna: Some("wet_paint_radius_factor"), sdna_flag: None, range: Some((0.0, 2.0)), range_raw: Some("0.0f, 2.0f"), soft_range: None, step: Some(0.001), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"wet_paint_radius_factor\")", "range(0.0f, 2.0f)", "step(0.001)", "label(\"Wet Paint Radius\")", "description(\"Ratio between the brush radius and the radius that is going to be \" \"used to sample the color to blend in wet paint\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "stencil_pos", kind: "float_array", subtype: Some("2"), label: Some("Stencil Position"), description: Some("Position of stencil in viewport"), sdna: Some("stencil_pos"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "sdna(\"stencil_pos\")", "label(\"Stencil Position\")", "description(\"Position of stencil in viewport\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "stencil_dimension", kind: "float_array", subtype: Some("2"), label: Some("Stencil Dimensions"), description: Some("Dimensions of stencil in viewport"), sdna: Some("stencil_dimension"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "sdna(\"stencil_dimension\")", "label(\"Stencil Dimensions\")", "description(\"Dimensions of stencil in viewport\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "mask_stencil_pos", kind: "float_array", subtype: Some("2"), label: Some("Mask Stencil Position"), description: Some("Position of mask stencil in viewport"), sdna: Some("mask_stencil_pos"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "sdna(\"mask_stencil_pos\")", "label(\"Mask Stencil Position\")", "description(\"Position of mask stencil in viewport\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "mask_stencil_dimension", kind: "float_array", subtype: Some("2"), label: Some("Mask Stencil Dimensions"), description: Some("Dimensions of mask stencil in viewport"), sdna: Some("mask_stencil_dimension"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "sdna(\"mask_stencil_dimension\")", "label(\"Mask Stencil Dimensions\")", "description(\"Dimensions of mask stencil in viewport\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "sharp_threshold", kind: "float", subtype: None, label: Some("Sharp Threshold"), description: Some("Threshold below which, no sharpening is done"), sdna: Some("sharp_threshold"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0, 100.0"), soft_range: Some((0.0, 1.0)), step: Some(1.0), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0, 100.0)", "soft_range(0.0, 1.0)", "step(1)", "sdna(\"sharp_threshold\")", "label(\"Sharp Threshold\")", "description(\"Threshold below which, no sharpening is done\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "fill_threshold", kind: "float", subtype: None, label: Some("Fill Threshold"), description: Some("Threshold above which filling is not propagated"), sdna: Some("fill_threshold"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0, 100.0"), soft_range: Some((0.0, 1.0)), step: Some(1.0), precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0, 100.0)", "soft_range(0.0, 1.0)", "step(1)", "sdna(\"fill_threshold\")", "label(\"Fill Threshold\")", "description(\"Threshold above which filling is not propagated\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "blur_kernel_radius", kind: "int", subtype: None, label: Some("Kernel Radius"), description: Some("Radius of kernel used for soften and sharpen in pixels"), sdna: Some("blur_kernel_radius"), sdna_flag: None, range: Some((1.0, 10000.0)), range_raw: Some("1, 10000"), soft_range: Some((1.0, 50.0)), step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"blur_kernel_radius\")", "range(1, 10000)", "soft_range(1, 50)", "label(\"Kernel Radius\")", "description(\"Radius of kernel used for soften and sharpen in pixels\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "blur_mode", kind: "enum", subtype: None, label: Some("Blur Mode"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_blur_mode_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_blur_mode_items)", "label(\"Blur Mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "falloff_angle", kind: "float", subtype: Some("PROP_ANGLE"), label: Some("Falloff Angle"), description: Some("Paint most on faces pointing towards the view according to this angle"), sdna: Some("falloff_angle_legacy"), sdna_flag: None, range: Some((0.0, 1.5707963267948966)), range_raw: Some("0, M_PI_2"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["deprecated(\"Automasking 'View Normal' should be used instead\", 503, 600)", "sdna(\"falloff_angle_legacy\")", "range(0, M_PI_2)", "label(\"Falloff Angle\")", "description(\"Paint most on faces pointing towards the view according to this angle\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_original_normal", kind: "bool", subtype: None, label: Some("Original Normal"), description: Some("When locked keep using normal of surface where stroke was initiated"), sdna: Some("flag"), sdna_flag: Some("BRUSH_ORIGINAL_NORMAL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_ORIGINAL_NORMAL)", "label(\"Original Normal\")", "description(\"When locked keep using normal of surface where stroke was initiated\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_original_plane", kind: "bool", subtype: None, label: Some("Original Plane"), description: Some("When locked keep using the plane origin of surface where stroke was initiated"), sdna: Some("flag"), sdna_flag: Some("BRUSH_ORIGINAL_PLANE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_ORIGINAL_PLANE)", "label(\"Original Plane\")", "description(\"When locked keep using the plane origin of surface where stroke was initiated\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_scene_spacing", kind: "enum", subtype: None, label: Some("Spacing Distance"), description: Some("Calculate the brush spacing using view or scene distance"), sdna: Some("flag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_spacing_unit_items"), struct_type: None, lib_overridable: None, extra: &["sdna_bitflag(\"flag\")", "items(brush_spacing_unit_items)", "label(\"Spacing Distance\")", "description(\"Calculate the brush spacing using view or scene distance\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_grab_active_vertex", kind: "bool", subtype: None, label: Some("Grab Active Vertex"), description: Some("Apply the maximum grab strength to the active vertex instead of the cursor location"), sdna: Some("flag"), sdna_flag: Some("BRUSH_GRAB_ACTIVE_VERTEX"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_GRAB_ACTIVE_VERTEX)", "label(\"Grab Active Vertex\")", "description(\"Apply the maximum grab strength to the active vertex instead of the cursor location\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_grab_silhouette", kind: "bool", subtype: None, label: Some("Grab Silhouette"), description: Some("Grabs trying to automask the silhouette of the object"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_GRAB_SILHOUETTE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_GRAB_SILHOUETTE)", "label(\"Grab Silhouette\")", "description(\"Grabs trying to automask the silhouette of the object\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_paint_antialiasing", kind: "bool", subtype: None, label: Some("Anti-Aliasing"), description: Some("Smooths the edges of the strokes"), sdna: Some("sampling_flag"), sdna_flag: Some("BRUSH_PAINT_ANTIALIASING"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"sampling_flag\", BRUSH_PAINT_ANTIALIASING)", "label(\"Anti-Aliasing\")", "description(\"Smooths the edges of the strokes\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_multiplane_scrape_dynamic", kind: "bool", subtype: None, label: Some("Dynamic Mode"), description: Some("The angle between the planes changes during the stroke to fit the surface under the cursor"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_MULTIPLANE_SCRAPE_DYNAMIC"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_MULTIPLANE_SCRAPE_DYNAMIC)", "label(\"Dynamic Mode\")", "description(\"The angle between the planes changes during the stroke to fit the \" \"surface under the cursor\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "show_multiplane_scrape_planes_preview", kind: "bool", subtype: None, label: Some("Show Cursor Preview"), description: Some("Preview the scrape planes in the cursor during the stroke"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_MULTIPLANE_SCRAPE_PLANES_PREVIEW"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_MULTIPLANE_SCRAPE_PLANES_PREVIEW)", "label(\"Show Cursor Preview\")", "description(\"Preview the scrape planes in the cursor during the stroke\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_pose_ik_anchored", kind: "bool", subtype: None, label: Some("Keep Anchor Point"), description: Some("Keep the position of the last segment in the IK chain fixed"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_POSE_IK_ANCHORED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_POSE_IK_ANCHORED)", "label(\"Keep Anchor Point\")", "description(\"Keep the position of the last segment in the IK chain fixed\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_pose_lock_rotation", kind: "bool", subtype: None, label: Some("Lock Rotation When Scaling"), description: Some("Do not rotate the segment when using the scale deform mode"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_POSE_USE_LOCK_ROTATION"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_POSE_USE_LOCK_ROTATION)", "label(\"Lock Rotation When Scaling\")", "description(\"Do not rotate the segment when using the scale deform mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_connected_only", kind: "bool", subtype: None, label: Some("Connected Only"), description: Some("Affect only topologically connected elements"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_USE_CONNECTED_ONLY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_USE_CONNECTED_ONLY)", "label(\"Connected Only\")", "description(\"Affect only topologically connected elements\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_cloth_pin_simulation_boundary", kind: "bool", subtype: None, label: Some("Pin Simulation Boundary"), description: Some("Lock the position of the vertices in the simulation falloff area to avoid artifacts and create a softer transition with unaffected areas"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_CLOTH_PIN_SIMULATION_BOUNDARY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_CLOTH_PIN_SIMULATION_BOUNDARY)", "label(\"Pin Simulation Boundary\")", "description(\"Lock the position of the vertices in the simulation falloff area to avoid artifacts \" \"and \" \"create a softer transition with unaffected areas\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_cloth_collision", kind: "bool", subtype: None, label: Some("Enable Collision"), description: Some("Collide with objects during the simulation"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_CLOTH_USE_COLLISION"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_CLOTH_USE_COLLISION)", "label(\"Enable Collision\")", "description(\"Collide with objects during the simulation\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "invert_to_scrape_fill", kind: "bool", subtype: None, label: Some("Invert to Scrape or Fill"), description: Some("Use Scrape or Fill brush when inverting this brush instead of inverting its displacement direction"), sdna: Some("flag"), sdna_flag: Some("BRUSH_INVERT_TO_SCRAPE_FILL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_INVERT_TO_SCRAPE_FILL)", "label(\"Invert to Scrape or Fill\")", "description(\"Use Scrape or Fill brush when inverting this brush instead of \" \"inverting its displacement direction\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_pressure_strength", kind: "bool", subtype: None, label: Some("Strength Pressure"), description: Some("Enable tablet pressure sensitivity for strength"), sdna: Some("flag"), sdna_flag: Some("BRUSH_ALPHA_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_ALPHA_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Strength Pressure\")", "description(\"Enable tablet pressure sensitivity for strength\")", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "use_offset_pressure", kind: "bool", subtype: None, label: Some("Plane Offset Pressure"), description: Some("Enable tablet pressure sensitivity for offset"), sdna: Some("flag"), sdna_flag: Some("BRUSH_OFFSET_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_OFFSET_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Plane Offset Pressure\")", "description(\"Enable tablet pressure sensitivity for offset\")", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "use_pressure_area_radius", kind: "bool", subtype: None, label: Some("Area Radius Pressure"), description: Some("Enable tablet pressure sensitivity for area radius"), sdna: Some("flag2"), sdna_flag: Some("BRUSH_AREA_RADIUS_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_AREA_RADIUS_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Area Radius Pressure\")", "description(\"Enable tablet pressure sensitivity for area radius\")", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "use_pressure_size", kind: "bool", subtype: None, label: Some("Size Pressure"), description: Some("Enable tablet pressure sensitivity for size"), sdna: Some("flag"), sdna_flag: Some("BRUSH_SIZE_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_SIZE_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Size Pressure\")", "description(\"Enable tablet pressure sensitivity for size\")", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "use_pressure_jitter", kind: "bool", subtype: None, label: Some("Jitter Pressure"), description: Some("Enable tablet pressure sensitivity for jitter"), sdna: Some("flag"), sdna_flag: Some("BRUSH_JITTER_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_JITTER_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Jitter Pressure\")", "description(\"Enable tablet pressure sensitivity for jitter\")", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "use_pressure_spacing", kind: "bool", subtype: None, label: Some("Spacing Pressure"), description: Some("Enable tablet pressure sensitivity for spacing"), sdna: Some("flag"), sdna_flag: Some("BRUSH_SPACING_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_SPACING_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Spacing Pressure\")", "description(\"Enable tablet pressure sensitivity for spacing\")", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "use_pressure_masking", kind: "enum", subtype: None, label: Some("Mask Pressure Mode"), description: Some("Pen pressure makes texture influence smaller"), sdna: Some("mask_pressure"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_mask_pressure_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"mask_pressure\")", "items(brush_mask_pressure_items)", "label(\"Mask Pressure Mode\")", "description(\"Pen pressure makes texture influence smaller\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_smooth_pressure", kind: "bool", subtype: None, label: Some("Smooth Pressure"), description: Some("Use pressure to modulate auto-smoothing."), sdna: Some("flag"), sdna_flag: Some("BRUSH_SMOOTH_PRESSURE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_curves_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_SMOOTH_PRESSURE)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Smooth Pressure\")", "description(\"Use pressure to modulate auto-smoothing.\")", "update(\"rna_Brush_curves_update\")"] },
            PropDef { identifier: "use_plane_trim", kind: "bool", subtype: None, label: Some("Use Plane Trim"), description: Some("Limit the distance from the offset plane that a vertex can be affected"), sdna: Some("flag"), sdna_flag: Some("BRUSH_PLANE_TRIM"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_PLANE_TRIM)", "label(\"Use Plane Trim\")", "description(\"Limit the distance from the offset plane that a vertex can be affected\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_frontface", kind: "bool", subtype: None, label: Some("Use Front-Face"), description: Some("Brush only affects vertices that face the viewer"), sdna: Some("flag"), sdna_flag: Some("BRUSH_FRONTFACE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_FRONTFACE)", "label(\"Use Front-Face\")", "description(\"Brush only affects vertices that face the viewer\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_frontface_falloff", kind: "bool", subtype: None, label: Some("Use Front-Face Falloff"), description: Some("Blend brush influence by how much they face the front"), sdna: Some("flag"), sdna_flag: Some("BRUSH_UNUSED_7"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["deprecated(\"Automasking 'View Normal' should be used instead\", 503, 600)", "sdna(\"flag\", BRUSH_UNUSED_7)", "label(\"Use Front-Face Falloff\")", "description(\"Blend brush influence by how much they face the front\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_smooth_stroke", kind: "bool", subtype: None, label: Some("Smooth Stroke"), description: Some("Brush lags behind mouse and follows a smoother path"), sdna: Some("flag"), sdna_flag: Some("BRUSH_SMOOTH_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_SMOOTH_STROKE)", "label(\"Smooth Stroke\")", "description(\"Brush lags behind mouse and follows a smoother path\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_persistent", kind: "bool", subtype: None, label: Some("Persistent"), description: Some("Sculpt on a persistent layer of the mesh"), sdna: Some("flag"), sdna_flag: Some("BRUSH_PERSISTENT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_PERSISTENT)", "label(\"Persistent\")", "description(\"Sculpt on a persistent layer of the mesh\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_bidirectional", kind: "bool", subtype: None, label: Some("Bidirectional"), description: Some("Project vertices both along the projection direction and its inverse, choosing the closest intersection."), sdna: Some("flag2"), sdna_flag: Some("BRUSH_PROJECT_USE_BIDIRECTIONAL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag2\", BRUSH_PROJECT_USE_BIDIRECTIONAL)", "label(\"Bidirectional\")", "description(\"Project vertices both along the projection direction and its \" \"inverse, choosing the closest intersection.\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_accumulate", kind: "bool", subtype: None, label: Some("Accumulate"), description: Some("Accumulate stroke daubs on top of each other"), sdna: Some("flag"), sdna_flag: Some("BRUSH_ACCUMULATE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_ACCUMULATE)", "label(\"Accumulate\")", "description(\"Accumulate stroke daubs on top of each other\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_space_attenuation", kind: "bool", subtype: None, label: Some("Adjust Strength for Spacing"), description: Some("Automatically adjust strength to give consistent results for different spacings"), sdna: Some("flag"), sdna_flag: Some("BRUSH_SPACE_ATTEN"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_SPACE_ATTEN)", "label(\"Adjust Strength for Spacing\")", "description(\"Automatically adjust strength to give consistent results for different spacings\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_adaptive_space", kind: "bool", subtype: None, label: Some("Adaptive Spacing"), description: Some("Space daubs according to surface orientation instead of screen space"), sdna: Some("flag"), sdna_flag: Some("BRUSH_ADAPTIVE_SPACE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_ADAPTIVE_SPACE)", "label(\"Adaptive Spacing\")", "description(\"Space daubs according to surface orientation instead of screen space\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_locked_size", kind: "enum", subtype: None, label: Some("Size Unit"), description: Some("Measure brush size relative to the view or the scene"), sdna: Some("flag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_size_unit_items"), struct_type: None, lib_overridable: None, extra: &["sdna_bitflag(\"flag\")", "items(brush_size_unit_items)", "label(\"Size Unit\")", "description(\"Measure brush size relative to the view or the scene\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "color_type", kind: "enum", subtype: None, label: Some("Color Type"), description: Some("Use single color or gradient when painting"), sdna: Some("flag"), sdna_flag: Some(" [sdna_bitflag]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: Some("nullptr, \"rna_Brush_use_gradient_set\""), items: Some("color_gradient_items"), struct_type: None, lib_overridable: None, extra: &["sdna_bitflag(\"flag\")", "items(color_gradient_items)", "funcs(nullptr, \"rna_Brush_use_gradient_set\")", "label(\"Color Type\")", "description(\"Use single color or gradient when painting\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_edge_to_edge", kind: "bool", subtype: None, label: Some("Edge-to-Edge"), description: Some("Drag anchor brush from edge-to-edge"), sdna: Some("flag"), sdna_flag: Some("BRUSH_EDGE_TO_EDGE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", BRUSH_EDGE_TO_EDGE)", "label(\"Edge-to-Edge\")", "description(\"Drag anchor brush from edge-to-edge\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_alpha", kind: "bool", subtype: None, label: Some("Affect Alpha"), description: Some("When this is disabled, lock alpha while painting"), sdna: Some("flag"), sdna_flag: Some("BRUSH_LOCK_ALPHA [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna_negative(\"flag\", BRUSH_LOCK_ALPHA)", "label(\"Affect Alpha\")", "description(\"When this is disabled, lock alpha while painting\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "curve_distance_falloff", kind: "pointer", subtype: None, label: Some("Falloff Curve"), description: Some("Editable falloff curve"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["never_null()", "label(\"Falloff Curve\")", "description(\"Editable falloff curve\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "paint_curve", kind: "pointer", subtype: None, label: Some("Paint Curve"), description: Some("Active paint curve"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["editable()", "label(\"Paint Curve\")", "description(\"Active paint curve\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "gradient", kind: "pointer", subtype: None, label: Some("Gradient"), description: None, sdna: Some("gradient"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: Some("ColorRamp"), lib_overridable: None, extra: &["sdna(\"gradient\")", "struct_type(\"ColorRamp\")", "label(\"Gradient\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "gradient_stroke_mode", kind: "enum", subtype: None, label: Some("Gradient Stroke Mode"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_gradient_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_gradient_items)", "label(\"Gradient Stroke Mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "gradient_fill_mode", kind: "enum", subtype: None, label: Some("Gradient Fill Mode"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: Some("brush_gradient_fill_items"), struct_type: None, lib_overridable: None, extra: &["items(brush_gradient_fill_items)", "label(\"Gradient Fill Mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_primary_overlay", kind: "bool", subtype: None, label: Some("Use Texture Overlay"), description: Some("Show texture in viewport"), sdna: Some("overlay_flags"), sdna_flag: Some("BRUSH_OVERLAY_PRIMARY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"overlay_flags\", BRUSH_OVERLAY_PRIMARY)", "label(\"Use Texture Overlay\")", "description(\"Show texture in viewport\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_secondary_overlay", kind: "bool", subtype: None, label: Some("Use Texture Overlay"), description: Some("Show texture in viewport"), sdna: Some("overlay_flags"), sdna_flag: Some("BRUSH_OVERLAY_SECONDARY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"overlay_flags\", BRUSH_OVERLAY_SECONDARY)", "label(\"Use Texture Overlay\")", "description(\"Show texture in viewport\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_cursor_overlay", kind: "bool", subtype: None, label: Some("Use Cursor Overlay"), description: Some("Show cursor in viewport"), sdna: Some("overlay_flags"), sdna_flag: Some("BRUSH_OVERLAY_CURSOR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"overlay_flags\", BRUSH_OVERLAY_CURSOR)", "label(\"Use Cursor Overlay\")", "description(\"Show cursor in viewport\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_cursor_overlay_override", kind: "bool", subtype: None, label: Some("Override Overlay"), description: Some("Don't show overlay during a stroke"), sdna: Some("overlay_flags"), sdna_flag: Some("BRUSH_OVERLAY_CURSOR_OVERRIDE_ON_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"overlay_flags\", BRUSH_OVERLAY_CURSOR_OVERRIDE_ON_STROKE)", "label(\"Override Overlay\")", "description(\"Don't show overlay during a stroke\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_primary_overlay_override", kind: "bool", subtype: None, label: Some("Override Overlay"), description: Some("Don't show overlay during a stroke"), sdna: Some("overlay_flags"), sdna_flag: Some("BRUSH_OVERLAY_PRIMARY_OVERRIDE_ON_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"overlay_flags\", BRUSH_OVERLAY_PRIMARY_OVERRIDE_ON_STROKE)", "label(\"Override Overlay\")", "description(\"Don't show overlay during a stroke\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_secondary_overlay_override", kind: "bool", subtype: None, label: Some("Override Overlay"), description: Some("Don't show overlay during a stroke"), sdna: Some("overlay_flags"), sdna_flag: Some("BRUSH_OVERLAY_SECONDARY_OVERRIDE_ON_STROKE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"overlay_flags\", BRUSH_OVERLAY_SECONDARY_OVERRIDE_ON_STROKE)", "label(\"Override Overlay\")", "description(\"Don't show overlay during a stroke\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_paint_sculpt", kind: "bool", subtype: None, label: Some("Use Sculpt"), description: Some("Use this brush in sculpt mode"), sdna: Some("ob_mode"), sdna_flag: Some("OB_MODE_SCULPT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"ob_mode\", OB_MODE_SCULPT)", "label(\"Use Sculpt\")", "description(\"Use this brush in sculpt mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_paint_uv_sculpt", kind: "bool", subtype: None, label: Some("Use UV Sculpt"), description: Some("Use this brush in UV sculpt mode"), sdna: Some("ob_mode"), sdna_flag: Some("OB_MODE_EDIT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"ob_mode\", OB_MODE_EDIT)", "label(\"Use UV Sculpt\")", "description(\"Use this brush in UV sculpt mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_paint_vertex", kind: "bool", subtype: None, label: Some("Use Vertex"), description: Some("Use this brush in vertex paint mode"), sdna: Some("ob_mode"), sdna_flag: Some("OB_MODE_VERTEX_PAINT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"ob_mode\", OB_MODE_VERTEX_PAINT)", "label(\"Use Vertex\")", "description(\"Use this brush in vertex paint mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_paint_weight", kind: "bool", subtype: None, label: Some("Use Weight"), description: Some("Use this brush in weight paint mode"), sdna: Some("ob_mode"), sdna_flag: Some("OB_MODE_WEIGHT_PAINT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"ob_mode\", OB_MODE_WEIGHT_PAINT)", "label(\"Use Weight\")", "description(\"Use this brush in weight paint mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_paint_image", kind: "bool", subtype: None, label: Some("Use Texture"), description: Some("Use this brush in texture paint mode"), sdna: Some("ob_mode"), sdna_flag: Some("OB_MODE_TEXTURE_PAINT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"ob_mode\", OB_MODE_TEXTURE_PAINT)", "label(\"Use Texture\")", "description(\"Use this brush in texture paint mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_paint_grease_pencil", kind: "bool", subtype: None, label: Some("Use Paint"), description: Some("Use this brush in Grease Pencil drawing mode"), sdna: Some("ob_mode"), sdna_flag: Some("OB_MODE_PAINT_GREASE_PENCIL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"ob_mode\", OB_MODE_PAINT_GREASE_PENCIL)", "label(\"Use Paint\")", "description(\"Use this brush in Grease Pencil drawing mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_vertex_grease_pencil", kind: "bool", subtype: None, label: Some("Use Vertex"), description: Some("Use this brush in Grease Pencil vertex color mode"), sdna: Some("ob_mode"), sdna_flag: Some("OB_MODE_VERTEX_GREASE_PENCIL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"ob_mode\", OB_MODE_VERTEX_GREASE_PENCIL)", "label(\"Use Vertex\")", "description(\"Use this brush in Grease Pencil vertex color mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_paint_sculpt_curves", kind: "bool", subtype: None, label: Some("Use Sculpt"), description: Some("Use this brush in sculpt curves mode"), sdna: Some("ob_mode"), sdna_flag: Some("OB_MODE_SCULPT_CURVES"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"ob_mode\", OB_MODE_SCULPT_CURVES)", "label(\"Use Sculpt\")", "description(\"Use this brush in sculpt curves mode\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "texture_slot", kind: "pointer", subtype: None, label: Some("Texture Slot"), description: None, sdna: Some("mtex"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("BrushTextureSlot"), lib_overridable: None, extra: &["never_null()", "struct_type(\"BrushTextureSlot\")", "sdna(\"mtex\")", "editable(false)", "label(\"Texture Slot\")"] },
            PropDef { identifier: "texture", kind: "pointer", subtype: None, label: Some("Texture"), description: None, sdna: Some("mtex.tex"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_main_tex_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"mtex.tex\")", "editable()", "context_update()", "label(\"Texture\")", "update(NC_TEXTURE, \"rna_Brush_main_tex_update\")"] },
            PropDef { identifier: "mask_texture_slot", kind: "pointer", subtype: None, label: Some("Mask Texture Slot"), description: None, sdna: Some("mask_mtex"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("BrushTextureSlot"), lib_overridable: None, extra: &["never_null()", "struct_type(\"BrushTextureSlot\")", "sdna(\"mask_mtex\")", "editable(false)", "label(\"Mask Texture Slot\")"] },
            PropDef { identifier: "mask_texture", kind: "pointer", subtype: None, label: Some("Mask Texture"), description: None, sdna: Some("mask_mtex.tex"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_secondary_tex_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"mask_mtex.tex\")", "editable()", "context_update()", "label(\"Mask Texture\")", "update(NC_TEXTURE, \"rna_Brush_secondary_tex_update\")"] },
            PropDef { identifier: "texture_overlay_alpha", kind: "int", subtype: Some("PROP_PERCENTAGE"), label: Some("Texture Overlay Alpha"), description: None, sdna: Some("texture_overlay_alpha"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"texture_overlay_alpha\")", "range(0, 100)", "label(\"Texture Overlay Alpha\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "mask_overlay_alpha", kind: "int", subtype: Some("PROP_PERCENTAGE"), label: Some("Mask Texture Overlay Alpha"), description: None, sdna: Some("mask_overlay_alpha"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"mask_overlay_alpha\")", "range(0, 100)", "label(\"Mask Texture Overlay Alpha\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "tip_settings", kind: "pointer", subtype: None, label: Some("Tip Settings"), description: Some("Brush tip orientation settings"), sdna: Some("tip_settings"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("BrushTipSettings"), lib_overridable: None, extra: &["struct_type(\"BrushTipSettings\")", "sdna(\"tip_settings\")", "editable(false)", "label(\"Tip Settings\")", "description(\"Brush tip orientation settings\")"] },
            PropDef { identifier: "cursor_overlay_alpha", kind: "int", subtype: Some("PROP_PERCENTAGE"), label: Some("Mask Texture Overlay Alpha"), description: None, sdna: Some("cursor_overlay_alpha"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"cursor_overlay_alpha\")", "range(0, 100)", "label(\"Mask Texture Overlay Alpha\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cursor_color_add", kind: "float_array", subtype: Some("4"), label: Some("Add Color"), description: Some("Color of cursor when adding"), sdna: Some("add_col"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_COLOR_GAMMA)", "sdna(\"add_col\")", "label(\"Add Color\")", "description(\"Color of cursor when adding\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "cursor_color_subtract", kind: "float_array", subtype: Some("4"), label: Some("Subtract Color"), description: Some("Color of cursor when subtracting"), sdna: Some("sub_col"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_COLOR_GAMMA)", "sdna(\"sub_col\")", "label(\"Subtract Color\")", "description(\"Color of cursor when subtracting\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "brush_capabilities", kind: "pointer", subtype: None, label: Some("Brush Capabilities"), description: Some("Brush's capabilities"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Brush_capabilities_get\""), items: None, struct_type: Some("BrushCapabilities"), lib_overridable: None, extra: &["never_null()", "struct_type(\"BrushCapabilities\")", "funcs(\"rna_Brush_capabilities_get\")", "label(\"Brush Capabilities\")", "description(\"Brush's capabilities\")"] },
            PropDef { identifier: "sculpt_capabilities", kind: "pointer", subtype: None, label: Some("Sculpt Capabilities"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Sculpt_brush_capabilities_get\""), items: None, struct_type: Some("BrushCapabilitiesSculpt"), lib_overridable: None, extra: &["never_null()", "struct_type(\"BrushCapabilitiesSculpt\")", "funcs(\"rna_Sculpt_brush_capabilities_get\")", "label(\"Sculpt Capabilities\")"] },
            PropDef { identifier: "image_paint_capabilities", kind: "pointer", subtype: None, label: Some("Image Paint Capabilities"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Imapaint_brush_capabilities_get\""), items: None, struct_type: Some("BrushCapabilitiesImagePaint"), lib_overridable: None, extra: &["never_null()", "struct_type(\"BrushCapabilitiesImagePaint\")", "funcs(\"rna_Imapaint_brush_capabilities_get\")", "label(\"Image Paint Capabilities\")"] },
            PropDef { identifier: "vertex_paint_capabilities", kind: "pointer", subtype: None, label: Some("Vertex Paint Capabilities"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Vertexpaint_brush_capabilities_get\""), items: None, struct_type: Some("BrushCapabilitiesVertexPaint"), lib_overridable: None, extra: &["never_null()", "struct_type(\"BrushCapabilitiesVertexPaint\")", "funcs(\"rna_Vertexpaint_brush_capabilities_get\")", "label(\"Vertex Paint Capabilities\")"] },
            PropDef { identifier: "weight_paint_capabilities", kind: "pointer", subtype: None, label: Some("Weight Paint Capabilities"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Weightpaint_brush_capabilities_get\""), items: None, struct_type: Some("BrushCapabilitiesWeightPaint"), lib_overridable: None, extra: &["never_null()", "struct_type(\"BrushCapabilitiesWeightPaint\")", "funcs(\"rna_Weightpaint_brush_capabilities_get\")", "label(\"Weight Paint Capabilities\")"] },
            PropDef { identifier: "gpencil_settings", kind: "pointer", subtype: None, label: Some("Gpencil Settings"), description: None, sdna: Some("gpencil_settings"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("BrushGpencilSettings"), lib_overridable: None, extra: &["struct_type(\"BrushGpencilSettings\")", "sdna(\"gpencil_settings\")", "editable(false)", "label(\"Gpencil Settings\")"] },
            PropDef { identifier: "curves_sculpt_settings", kind: "pointer", subtype: None, label: Some("Curves Sculpt Settings"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("BrushCurvesSculptSettings"), lib_overridable: None, extra: &["struct_type(\"BrushCurvesSculptSettings\")", "editable(false)", "label(\"Curves Sculpt Settings\")"] },
            PropDef { identifier: "mesh_automasking_settings", kind: "pointer", subtype: None, label: Some("Mesh Automasking Settings"), description: Some(""), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("MeshAutomaskingSettings"), lib_overridable: None, extra: &["struct_type(\"MeshAutomaskingSettings\")", "editable(false)", "label(\"Mesh Automasking Settings\")", "description(nullptr)"] },
            PropDef { identifier: "use_unified_size", kind: "bool", subtype: None, label: Some("Use Unified Size"), description: Some("Use shared size for this brush"), sdna: Some("unified_paint_flags"), sdna_flag: Some("BRUSH_USE_UNIFIED_PAINT_SIZE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"unified_paint_flags\", BRUSH_USE_UNIFIED_PAINT_SIZE)", "label(\"Use Unified Size\")", "description(\"Use shared size for this brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_unified_strength", kind: "bool", subtype: None, label: Some("Use Unified Strength"), description: Some("Use shared strength for this brush"), sdna: Some("unified_paint_flags"), sdna_flag: Some("BRUSH_USE_UNIFIED_PAINT_ALPHA"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"unified_paint_flags\", BRUSH_USE_UNIFIED_PAINT_ALPHA)", "label(\"Use Unified Strength\")", "description(\"Use shared strength for this brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_unified_weight", kind: "bool", subtype: None, label: Some("Use Unified Weight"), description: Some("Use shared weight for this brush"), sdna: Some("unified_paint_flags"), sdna_flag: Some("BRUSH_USE_UNIFIED_PAINT_WEIGHT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"unified_paint_flags\", BRUSH_USE_UNIFIED_PAINT_WEIGHT)", "label(\"Use Unified Weight\")", "description(\"Use shared weight for this brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_unified_color", kind: "bool", subtype: None, label: Some("Use Unified Color"), description: Some("Use shared color for this brush"), sdna: Some("unified_paint_flags"), sdna_flag: Some("BRUSH_USE_UNIFIED_PAINT_COLOR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"unified_paint_flags\", BRUSH_USE_UNIFIED_PAINT_COLOR)", "label(\"Use Unified Color\")", "description(\"Use shared color for this brush\")", "update(\"rna_Brush_update\")"] },
            PropDef { identifier: "use_unified_input_samples", kind: "bool", subtype: None, label: Some("Use Unified Input Samples"), description: Some("Use shared input samples for this brush"), sdna: Some("unified_paint_flags"), sdna_flag: Some("BRUSH_USE_UNIFIED_PAINT_INPUT_SAMPLES"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("rna_Brush_update"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"unified_paint_flags\", BRUSH_USE_UNIFIED_PAINT_INPUT_SAMPLES)", "label(\"Use Unified Input Samples\")", "description(\"Use shared input samples for this brush\")", "update(\"rna_Brush_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "OperatorStrokeElement", parent: Some("PropertyGroup"), sdna: None, label: Some("Operator Stroke Element"), description: None, icon: None,
        extra: &["label(\"Operator Stroke Element\")"],
        properties: &[
            PropDef { identifier: "location", kind: "float_array", subtype: Some("3"), label: Some("Location"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "idproperty()", "label(\"Location\")"] },
            PropDef { identifier: "mouse", kind: "float_array", subtype: Some("2"), label: Some("Mouse"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "idproperty()", "label(\"Mouse\")"] },
            PropDef { identifier: "mouse_event", kind: "float_array", subtype: Some("2"), label: Some("Mouse Event"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "idproperty()", "label(\"Mouse Event\")"] },
            PropDef { identifier: "pressure", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Pressure"), description: Some("Tablet pressure"), sdna: None, sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["idproperty()", "range(0.0f, 1.0f)", "label(\"Pressure\")", "description(\"Tablet pressure\")"] },
            PropDef { identifier: "size", kind: "float", subtype: None, label: Some("Brush Size"), description: Some("Brush size in screen space"), sdna: None, sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["idproperty()", "range(0.0f, FLT_MAX)", "label(\"Brush Size\")", "description(\"Brush size in screen space\")"] },
            PropDef { identifier: "x_tilt", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Tilt X"), description: Some("Pen tilt from left (-1.0) to right (+1.0)"), sdna: None, sdna_flag: None, range: Some((-1.0, 1.0)), range_raw: Some("-1.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["idproperty()", "range(-1.0f, 1.0f)", "label(\"Tilt X\")", "description(\"Pen tilt from left (-1.0) to right (+1.0)\")"] },
            PropDef { identifier: "y_tilt", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Tilt Y"), description: Some("Pen tilt from backward (-1.0) to forward (+1.0)"), sdna: None, sdna_flag: None, range: Some((-1.0, 1.0)), range_raw: Some("-1.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["idproperty()", "range(-1.0f, 1.0f)", "label(\"Tilt Y\")", "description(\"Pen tilt from backward (-1.0) to forward (+1.0)\")"] },
            PropDef { identifier: "time", kind: "float", subtype: Some("PROP_UNSIGNED"), label: Some("Time"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["idproperty()", "label(\"Time\")"] },
            PropDef { identifier: "is_start", kind: "bool", subtype: None, label: Some("Is Stroke Start"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["idproperty()", "label(\"Is Stroke Start\")"] },
        ],
        functions: &[
        ],
    },
];

// ---------------------------------------------------------------------------
// Hand-written accessor logic over a local stand-in for the Brush DNA.
// Capability predicates reproduce the `bke::brush::supports_*` helpers
// the RNA getters delegate to; update callbacks that tag unsaved
// changes / post notifiers / invalidate paint overlays are returned
// as effects for the host (see STATUS). Enum separator entries in the
// upstream tables carry no identifier and are not represented.
// ---------------------------------------------------------------------------

pub const BRUSH_DIR_IN: i32 = 512;
pub const BRUSH_USE_GRADIENT: i32 = 1 << 21;
pub const BRUSH_JITTER_COLOR: i32 = 1 << 10;
pub const GP_BRUSH_GROUP_RANDOM: i32 = 1 << 12;
pub const GP_BRUSH_MATERIAL_PINNED: i32 = 1 << 13;
pub const GP_BRUSH_MODE_ACTIVE: i32 = 0;
pub const GP_BRUSH_MODE_MATERIAL: i32 = 1;
pub const GP_BRUSH_MODE_VERTEXCOLOR: i32 = 2;
pub const BRUSH_CLOTH_DEFORM_GRAB: i32 = 2;
pub const BRUSH_MASK_DRAW: i32 = 0;
pub const BRUSH_MASK_SMOOTH: i32 = 1;

/// Fallback item table returned when a direction enum has no
/// meaningful choices in the current paint mode.
pub const DUMMY_DEFAULT_ITEMS: &[EnumItem] = &[EnumItem {
    value: 0,
    value_expr: "0",
    identifier: "DEFAULT",
    icon: "0",
    name: "Default",
    description: "",
}];

/// Paint modes the item functions branch on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaintMode {
    Invalid,
    Sculpt,
    Texture2D,
    Texture3D,
    SculptCurves,
    SculptGPencil,
    WeightGPencil,
    Other,
}

/// What an update callback asks the host to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrushUpdate {
    /// Tag unsaved changes + brush-edited notifier.
    Edited,
    /// Ensure curves-sculpt settings exist, then `Edited`.
    CurvesEdited,
    /// Sync legacy color fields, then `Edited`.
    ColorEdited,
    /// Tag unsaved + properties-space notifier (material users).
    MaterialEdited,
    /// Invalidate the main texture overlay, then `Edited`.
    MainTextureEdited,
    /// Invalidate the mask texture overlay, then `Edited`.
    SecondaryTextureEdited,
    /// Invalidate all paint overlays, then `Edited` (size changes).
    SizeEdited,
    /// Tool-settings notifier, then `Edited` (stroke method).
    StrokeEdited,
    /// Tip-settings edit: tag unsaved + brush-edited notifier.
    TipEdited,
    /// Invalidate non-stencil texture overlays, then `TipEdited`.
    TipAngleEdited,
    /// Grease-pencil settings edit (also syncs the jitter flag).
    GpencilEdited,
    /// Pin/unpin the GP material, then `GpencilEdited`.
    GpencilMaterialPinEdited,
    /// Curves-sculpt settings edit: tag unsaved only.
    CurvesSculptEdited,
}

fn table_value(items: &[EnumItem], value_expr: &str) -> i32 {
    items
        .iter()
        .find(|i| i.value_expr == value_expr)
        .map(|i| i.value)
        .unwrap_or(i32::MIN)
}

fn sculpt_type(value_expr: &str) -> i32 {
    table_value(RNA_ENUM_BRUSH_SCULPT_BRUSH_TYPE_ITEMS_DATA, value_expr)
}
fn stroke_method(value_expr: &str) -> i32 {
    table_value(SCULPT_STROKE_METHOD_ITEMS, value_expr)
}
fn map_mode(value_expr: &str) -> i32 {
    table_value(RNA_ENUM_BRUSH_TEXTURE_SLOT_MAP_ALL_MODE_ITEMS, value_expr)
}

/// Stand-in for the `Brush` ID data-block (fields the accessors read).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Brush {
    pub sculpt_brush_type: i32,
    pub image_brush_type: i32,
    pub vertex_brush_type: i32,
    pub weight_brush_type: i32,
    pub gpencil_sculpt_brush_type: i32,
    pub gpencil_weight_brush_type: i32,
    pub curves_sculpt_brush_type: i32,
    pub cloth_deform_type: i32,
    pub mask_tool: i32,
    pub stroke_method: i32,
    /// Main texture slot mapping mode / texture presence.
    pub mtex_map_mode: i32,
    pub mtex_has_texture: bool,
    pub mask_mtex_map_mode: i32,
    pub mask_mtex_has_texture: bool,
    pub size: i32,
    pub unprojected_size: f32,
    pub flag: i32,
    pub flag2: i32,
    pub has_gradient: bool,
    pub gpencil_flag: i32,
    pub gpencil_draw_mode: i32,
    pub gpencil_has_settings: bool,
}

impl Brush {
    fn is_sculpt(&self, types: &[&str]) -> bool {
        types.iter().any(|t| self.sculpt_brush_type == sculpt_type(t))
    }
    fn is_paint_tool(&self) -> bool {
        self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_PAINT",
            "SCULPT_BRUSH_TYPE_SMEAR",
            "SCULPT_BRUSH_TYPE_BLUR",
        ])
    }
    /// Grab-like tools with an anchored start point.
    fn is_grab_tool(&self) -> bool {
        (self.is_sculpt(&["SCULPT_BRUSH_TYPE_CLOTH"])
            && self.cloth_deform_type == BRUSH_CLOTH_DEFORM_GRAB)
            || self.is_sculpt(&[
                "SCULPT_BRUSH_TYPE_GRAB",
                "SCULPT_BRUSH_TYPE_SNAKE_HOOK",
                "SCULPT_BRUSH_TYPE_ELASTIC_DEFORM",
                "SCULPT_BRUSH_TYPE_POSE",
                "SCULPT_BRUSH_TYPE_BOUNDARY",
                "SCULPT_BRUSH_TYPE_THUMB",
                "SCULPT_BRUSH_TYPE_ROTATE",
            ])
    }
    fn stroke_is(&self, methods: &[&str]) -> bool {
        methods.iter().any(|m| self.stroke_method == stroke_method(m))
    }

    // -- BrushCapabilities (mode-agnostic) --
    pub fn has_overlay(&self) -> bool {
        [
            "MTEX_MAP_MODE_VIEW",
            "MTEX_MAP_MODE_TILED",
            "MTEX_MAP_MODE_STENCIL",
        ]
        .iter()
        .any(|m| self.mtex_map_mode == map_mode(m))
    }
    pub fn has_random_texture_angle(&self) -> bool {
        !self.stroke_is(&["BRUSH_STROKE_ANCHORED"])
    }
    pub fn has_smooth_stroke(&self) -> bool {
        !self.stroke_is(&[
            "BRUSH_STROKE_ANCHORED",
            "BRUSH_STROKE_DRAG_DOT",
            "BRUSH_STROKE_LINE",
            "BRUSH_STROKE_CURVE",
        ])
    }
    pub fn has_spacing(&self) -> bool {
        !self.stroke_is(&["BRUSH_STROKE_ANCHORED"])
    }

    // -- BrushCapabilitiesSculpt --
    pub fn sculpt_has_accumulate(&self) -> bool {
        self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_DRAW", "SCULPT_BRUSH_TYPE_DRAW_SHARP",
            "SCULPT_BRUSH_TYPE_SLIDE_RELAX", "SCULPT_BRUSH_TYPE_CREASE",
            "SCULPT_BRUSH_TYPE_BLOB", "SCULPT_BRUSH_TYPE_INFLATE",
            "SCULPT_BRUSH_TYPE_CLAY", "SCULPT_BRUSH_TYPE_CLAY_STRIPS",
            "SCULPT_BRUSH_TYPE_CLAY_THUMB", "SCULPT_BRUSH_TYPE_ROTATE",
            "SCULPT_BRUSH_TYPE_PLANE", "SCULPT_BRUSH_TYPE_SCENE_PROJECT",
        ])
    }
    pub fn sculpt_has_topology_rake(&self) -> bool {
        !self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_GRAB", "SCULPT_BRUSH_TYPE_ROTATE",
            "SCULPT_BRUSH_TYPE_THUMB", "SCULPT_BRUSH_TYPE_DRAW_SHARP",
            "SCULPT_BRUSH_TYPE_DISPLACEMENT_ERASER",
            "SCULPT_BRUSH_TYPE_SLIDE_RELAX", "SCULPT_BRUSH_TYPE_MASK",
        ])
    }
    pub fn sculpt_has_auto_smooth(&self) -> bool {
        !self.is_sculpt(&["SCULPT_BRUSH_TYPE_MASK", "SCULPT_BRUSH_TYPE_SMOOTH"])
            && !self.is_paint_tool()
    }
    pub fn sculpt_has_normal_radius(&self) -> bool {
        !self.is_sculpt(&["SCULPT_BRUSH_TYPE_POSE"])
    }
    pub fn sculpt_has_tip_roundness(&self) -> bool {
        self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_BLOB", "SCULPT_BRUSH_TYPE_BLUR",
            "SCULPT_BRUSH_TYPE_CLAY", "SCULPT_BRUSH_TYPE_CLAY_STRIPS",
            "SCULPT_BRUSH_TYPE_CREASE", "SCULPT_BRUSH_TYPE_DRAW",
            "SCULPT_BRUSH_TYPE_DRAW_SHARP", "SCULPT_BRUSH_TYPE_GRAB",
            "SCULPT_BRUSH_TYPE_INFLATE", "SCULPT_BRUSH_TYPE_LAYER",
            "SCULPT_BRUSH_TYPE_NUDGE", "SCULPT_BRUSH_TYPE_PAINT",
            "SCULPT_BRUSH_TYPE_PINCH", "SCULPT_BRUSH_TYPE_PLANE",
            "SCULPT_BRUSH_TYPE_SCENE_PROJECT", "SCULPT_BRUSH_TYPE_SLIDE_RELAX",
            "SCULPT_BRUSH_TYPE_SMEAR", "SCULPT_BRUSH_TYPE_SMOOTH",
            "SCULPT_BRUSH_TYPE_THUMB",
        ])
    }
    pub fn sculpt_has_hardness(&self) -> bool {
        !self.is_sculpt(&["SCULPT_BRUSH_TYPE_POSE"])
    }
    pub fn sculpt_has_height(&self) -> bool {
        self.is_sculpt(&["SCULPT_BRUSH_TYPE_LAYER"])
    }
    pub fn sculpt_has_plane_height(&self) -> bool {
        self.is_sculpt(&["SCULPT_BRUSH_TYPE_PLANE"])
    }
    pub fn sculpt_has_plane_depth(&self) -> bool {
        self.is_sculpt(&["SCULPT_BRUSH_TYPE_PLANE"])
    }
    pub fn sculpt_has_jitter(&self) -> bool {
        !self.stroke_is(&["BRUSH_STROKE_ANCHORED", "BRUSH_STROKE_DRAG_DOT"])
            && !self.is_grab_tool()
    }
    pub fn sculpt_has_normal_weight(&self) -> bool {
        self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_GRAB",
            "SCULPT_BRUSH_TYPE_SNAKE_HOOK",
            "SCULPT_BRUSH_TYPE_ELASTIC_DEFORM",
        ])
    }
    pub fn sculpt_has_rake(&self) -> bool {
        !self.is_grab_tool()
    }
    pub fn sculpt_has_rake_factor(&self) -> bool {
        self.is_sculpt(&["SCULPT_BRUSH_TYPE_SNAKE_HOOK"])
    }
    pub fn sculpt_has_persistence(&self) -> bool {
        self.is_sculpt(&["SCULPT_BRUSH_TYPE_LAYER", "SCULPT_BRUSH_TYPE_CLOTH"])
    }
    pub fn sculpt_has_pinch_factor(&self) -> bool {
        self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_BLOB",
            "SCULPT_BRUSH_TYPE_CREASE",
            "SCULPT_BRUSH_TYPE_SNAKE_HOOK",
        ])
    }
    pub fn sculpt_has_plane_offset(&self) -> bool {
        self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_CLAY", "SCULPT_BRUSH_TYPE_CLAY_STRIPS",
            "SCULPT_BRUSH_TYPE_CLAY_THUMB", "SCULPT_BRUSH_TYPE_PLANE",
        ])
    }
    pub fn sculpt_has_random_texture_angle(&self) -> bool {
        !self.is_grab_tool()
    }
    pub fn sculpt_has_sculpt_plane(&self) -> bool {
        !self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_MASK", "SCULPT_BRUSH_TYPE_SMOOTH",
            "SCULPT_BRUSH_TYPE_INFLATE", "SCULPT_BRUSH_TYPE_PINCH",
            "SCULPT_BRUSH_TYPE_POSE",
        ])
    }
    pub fn sculpt_has_color(&self) -> bool {
        self.is_sculpt(&["SCULPT_BRUSH_TYPE_PAINT"])
    }
    pub fn sculpt_has_secondary_color(&self) -> bool {
        self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_BLOB", "SCULPT_BRUSH_TYPE_DRAW",
            "SCULPT_BRUSH_TYPE_DRAW_SHARP", "SCULPT_BRUSH_TYPE_INFLATE",
            "SCULPT_BRUSH_TYPE_CLAY", "SCULPT_BRUSH_TYPE_CLAY_STRIPS",
            "SCULPT_BRUSH_TYPE_CLAY_THUMB", "SCULPT_BRUSH_TYPE_PINCH",
            "SCULPT_BRUSH_TYPE_CREASE", "SCULPT_BRUSH_TYPE_LAYER",
            "SCULPT_BRUSH_TYPE_MASK",
        ])
    }
    pub fn sculpt_has_smooth_stroke(&self) -> bool {
        self.has_smooth_stroke() && !self.is_grab_tool()
    }
    pub fn sculpt_has_space_attenuation(&self) -> bool {
        self.stroke_is(&["BRUSH_STROKE_SPACE", "BRUSH_STROKE_LINE", "BRUSH_STROKE_CURVE"])
            && !self.is_grab_tool()
    }
    pub fn sculpt_has_strength_pressure(&self) -> bool {
        !self.is_grab_tool()
    }
    pub fn sculpt_has_size_pressure(&self) -> bool {
        !self.is_grab_tool()
    }
    pub fn sculpt_has_auto_smooth_pressure(&self) -> bool {
        !self.is_grab_tool()
    }
    pub fn sculpt_has_hardness_pressure(&self) -> bool {
        !self.is_grab_tool()
    }
    pub fn sculpt_has_direction(&self) -> bool {
        self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_DRAW", "SCULPT_BRUSH_TYPE_DRAW_SHARP",
            "SCULPT_BRUSH_TYPE_CLAY", "SCULPT_BRUSH_TYPE_CLAY_STRIPS",
            "SCULPT_BRUSH_TYPE_CLAY_THUMB", "SCULPT_BRUSH_TYPE_SMOOTH",
            "SCULPT_BRUSH_TYPE_LAYER", "SCULPT_BRUSH_TYPE_INFLATE",
            "SCULPT_BRUSH_TYPE_BLOB", "SCULPT_BRUSH_TYPE_CREASE",
            "SCULPT_BRUSH_TYPE_PLANE", "SCULPT_BRUSH_TYPE_PINCH",
            "SCULPT_BRUSH_TYPE_MASK", "SCULPT_BRUSH_TYPE_SCENE_PROJECT",
        ])
    }
    pub fn sculpt_has_gravity(&self) -> bool {
        !self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_MASK", "SCULPT_BRUSH_TYPE_DRAW_FACE_SETS",
            "SCULPT_BRUSH_TYPE_BOUNDARY", "SCULPT_BRUSH_TYPE_SMOOTH",
            "SCULPT_BRUSH_TYPE_SIMPLIFY", "SCULPT_BRUSH_TYPE_DISPLACEMENT_SMEAR",
            "SCULPT_BRUSH_TYPE_DISPLACEMENT_ERASER",
        ]) && !self.is_paint_tool()
    }
    pub fn sculpt_has_tilt(&self) -> bool {
        self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_DRAW", "SCULPT_BRUSH_TYPE_DRAW_SHARP",
            "SCULPT_BRUSH_TYPE_PLANE", "SCULPT_BRUSH_TYPE_CLAY_STRIPS",
        ])
    }
    pub fn sculpt_has_dyntopo(&self) -> bool {
        !self.is_sculpt(&[
            "SCULPT_BRUSH_TYPE_GRAB", "SCULPT_BRUSH_TYPE_ROTATE",
            "SCULPT_BRUSH_TYPE_CLOTH", "SCULPT_BRUSH_TYPE_THUMB",
            "SCULPT_BRUSH_TYPE_LAYER", "SCULPT_BRUSH_TYPE_DISPLACEMENT_ERASER",
            "SCULPT_BRUSH_TYPE_DRAW_SHARP", "SCULPT_BRUSH_TYPE_SLIDE_RELAX",
            "SCULPT_BRUSH_TYPE_ELASTIC_DEFORM", "SCULPT_BRUSH_TYPE_BOUNDARY",
            "SCULPT_BRUSH_TYPE_POSE", "SCULPT_BRUSH_TYPE_DRAW_FACE_SETS",
            "SCULPT_BRUSH_TYPE_SMOOTH", "SCULPT_BRUSH_TYPE_MASK",
        ]) && !self.is_paint_tool()
    }

    // -- Image / vertex / weight paint capabilities --
    fn image_type(&self, value_expr: &str) -> bool {
        self.image_brush_type
            == table_value(RNA_ENUM_BRUSH_IMAGE_BRUSH_TYPE_ITEMS_DATA, value_expr)
    }
    pub fn image_paint_has_accumulate(&self) -> bool {
        !(self.stroke_is(&[
            "BRUSH_STROKE_AIRBRUSH",
            "BRUSH_STROKE_DRAG_DOT",
            "BRUSH_STROKE_ANCHORED",
        ]) || self.image_type("IMAGE_PAINT_BRUSH_TYPE_SOFTEN")
            || self.image_type("IMAGE_PAINT_BRUSH_TYPE_SMEAR")
            || self.image_type("IMAGE_PAINT_BRUSH_TYPE_FILL")
            || (self.mtex_has_texture
                && ![
                    "MTEX_MAP_MODE_TILED",
                    "MTEX_MAP_MODE_STENCIL",
                    "MTEX_MAP_MODE_3D",
                ]
                .iter()
                .any(|m| self.mtex_map_mode == map_mode(m))))
    }
    pub fn image_paint_has_radius(&self) -> bool {
        !self.image_type("IMAGE_PAINT_BRUSH_TYPE_FILL")
    }
    pub fn image_paint_has_space_attenuation(&self) -> bool {
        self.stroke_is(&["BRUSH_STROKE_SPACE", "BRUSH_STROKE_LINE", "BRUSH_STROKE_CURVE"])
            && !self.image_type("IMAGE_PAINT_BRUSH_TYPE_FILL")
    }
    pub fn image_paint_has_color(&self) -> bool {
        self.image_type("IMAGE_PAINT_BRUSH_TYPE_DRAW")
            || self.image_type("IMAGE_PAINT_BRUSH_TYPE_FILL")
    }
    pub fn vertex_paint_has_color(&self) -> bool {
        self.vertex_brush_type
            == table_value(RNA_ENUM_BRUSH_VERTEX_BRUSH_TYPE_ITEMS_DATA, "VPAINT_BRUSH_TYPE_DRAW")
    }
    pub fn weight_paint_has_weight(&self) -> bool {
        self.weight_brush_type
            == table_value(RNA_ENUM_BRUSH_WEIGHT_BRUSH_TYPE_ITEMS_DATA, "WPAINT_BRUSH_TYPE_DRAW")
    }

    // -- Size setters keep projected/unprojected sizes in sync --
    pub fn set_size(&mut self, value: i32) {
        let mut scale = value as f32;
        if self.size != 0 {
            scale /= self.size as f32;
        }
        self.unprojected_size *= scale;
        self.size = value;
    }
    pub fn set_unprojected_size(&mut self, value: f32) {
        // Reproduces the upstream arithmetic exactly: the scale
        // factor divides the new size by itself when the old
        // unprojected size is non-zero, leaving `size` unchanged.
        let mut scale = value;
        if self.unprojected_size != 0.0 {
            scale /= value;
        }
        self.size = (self.size as f32 * scale) as i32;
        self.unprojected_size = value;
    }

    /// `use_gradient` setter: enabling it allocates a color ramp.
    pub fn set_use_gradient(&mut self, value: i32) {
        if value & BRUSH_USE_GRADIENT != 0 {
            self.flag |= BRUSH_USE_GRADIENT;
        } else {
            self.flag &= !BRUSH_USE_GRADIENT;
        }
        if self.flag & BRUSH_USE_GRADIENT != 0 && !self.has_gradient {
            self.has_gradient = true;
        }
    }

    /// Grease-pencil settings update syncs the group-random flag
    /// into the brush-wide color jitter flag.
    pub fn gpencil_settings_update(&mut self) -> BrushUpdate {
        if self.gpencil_flag & GP_BRUSH_GROUP_RANDOM != 0 {
            self.flag2 |= BRUSH_JITTER_COLOR;
        } else {
            self.flag2 &= !BRUSH_JITTER_COLOR;
        }
        BrushUpdate::GpencilEdited
    }

    /// Material pin poll: only grease-pencil materials qualify.
    pub fn gpencil_material_poll(material_has_gp_style: bool) -> bool {
        material_has_gp_style
    }

    /// Pin-mode getter/setter/update trio: the setter is a no-op,
    /// the update toggles between active-material mode and the
    /// pinned vertex-color/material mode.
    pub fn gpencil_pin_mode(&self) -> bool {
        self.gpencil_has_settings && self.gpencil_draw_mode != GP_BRUSH_MODE_ACTIVE
    }
    pub fn gpencil_pin_mode_update(&mut self, use_vertex_color: bool) -> BrushUpdate {
        if self.gpencil_has_settings {
            if self.gpencil_draw_mode != GP_BRUSH_MODE_ACTIVE {
                self.gpencil_draw_mode = GP_BRUSH_MODE_ACTIVE;
            } else if use_vertex_color {
                self.gpencil_draw_mode = GP_BRUSH_MODE_VERTEXCOLOR;
            } else {
                self.gpencil_draw_mode = GP_BRUSH_MODE_MATERIAL;
            }
        }
        self.gpencil_settings_update()
    }

    /// Dynamic `direction` enum items for the current paint mode.
    pub fn direction_items(&self, mode: PaintMode) -> &'static [EnumItem] {
        match mode {
            PaintMode::Sculpt => {
                if self.is_sculpt(&[
                    "SCULPT_BRUSH_TYPE_DRAW", "SCULPT_BRUSH_TYPE_DRAW_SHARP",
                    "SCULPT_BRUSH_TYPE_CREASE", "SCULPT_BRUSH_TYPE_BLOB",
                    "SCULPT_BRUSH_TYPE_LAYER", "SCULPT_BRUSH_TYPE_CLAY",
                    "SCULPT_BRUSH_TYPE_CLAY_STRIPS", "SCULPT_BRUSH_TYPE_CLAY_THUMB",
                    "SCULPT_BRUSH_TYPE_PLANE", "SCULPT_BRUSH_TYPE_SCENE_PROJECT",
                ]) {
                    PROP_DIRECTION_ITEMS
                } else if self.is_sculpt(&["SCULPT_BRUSH_TYPE_SMOOTH"]) {
                    PROP_SMOOTH_DIRECTION_ITEMS
                } else if self.is_sculpt(&["SCULPT_BRUSH_TYPE_MASK"]) {
                    if self.mask_tool == BRUSH_MASK_DRAW {
                        PROP_DIRECTION_ITEMS
                    } else {
                        DUMMY_DEFAULT_ITEMS
                    }
                } else if self.is_sculpt(&["SCULPT_BRUSH_TYPE_PINCH"]) {
                    PROP_PINCH_MAGNIFY_ITEMS
                } else if self.is_sculpt(&["SCULPT_BRUSH_TYPE_INFLATE"]) {
                    PROP_INFLATE_DEFLATE_ITEMS
                } else {
                    DUMMY_DEFAULT_ITEMS
                }
            }
            PaintMode::Texture2D | PaintMode::Texture3D => {
                if self.image_type("IMAGE_PAINT_BRUSH_TYPE_SOFTEN") {
                    PROP_SOFTEN_SHARPEN_ITEMS
                } else {
                    DUMMY_DEFAULT_ITEMS
                }
            }
            PaintMode::SculptCurves => {
                let t = self.curves_sculpt_brush_type;
                let grow = table_value(
                    RNA_ENUM_BRUSH_CURVES_SCULPT_BRUSH_TYPE_ITEMS_DATA,
                    "CURVES_SCULPT_BRUSH_TYPE_GROW_SHRINK",
                );
                let selection = table_value(
                    RNA_ENUM_BRUSH_CURVES_SCULPT_BRUSH_TYPE_ITEMS_DATA,
                    "CURVES_SCULPT_BRUSH_TYPE_SELECTION_PAINT",
                );
                let pinch = table_value(
                    RNA_ENUM_BRUSH_CURVES_SCULPT_BRUSH_TYPE_ITEMS_DATA,
                    "CURVES_SCULPT_BRUSH_TYPE_PINCH",
                );
                if t == grow || t == selection || t == pinch {
                    PROP_DIRECTION_ITEMS
                } else {
                    DUMMY_DEFAULT_ITEMS
                }
            }
            PaintMode::SculptGPencil => {
                let t = self.gpencil_sculpt_brush_type;
                let thickness = table_value(
                    RNA_ENUM_BRUSH_GPENCIL_SCULPT_TYPES_ITEMS_DATA,
                    "GPSCULPT_BRUSH_TYPE_THICKNESS",
                );
                let strength = table_value(
                    RNA_ENUM_BRUSH_GPENCIL_SCULPT_TYPES_ITEMS_DATA,
                    "GPSCULPT_BRUSH_TYPE_STRENGTH",
                );
                let twist = table_value(
                    RNA_ENUM_BRUSH_GPENCIL_SCULPT_TYPES_ITEMS_DATA,
                    "GPSCULPT_BRUSH_TYPE_TWIST",
                );
                let pinch = table_value(
                    RNA_ENUM_BRUSH_GPENCIL_SCULPT_TYPES_ITEMS_DATA,
                    "GPSCULPT_BRUSH_TYPE_PINCH",
                );
                if t == thickness || t == strength {
                    PROP_DIRECTION_ITEMS
                } else if t == twist {
                    PROP_TWIST_ITEMS
                } else if t == pinch {
                    PROP_PINCH_ITEMS
                } else {
                    DUMMY_DEFAULT_ITEMS
                }
            }
            PaintMode::WeightGPencil => {
                let draw = table_value(
                    RNA_ENUM_BRUSH_GPENCIL_WEIGHT_TYPES_ITEMS_DATA,
                    "GPWEIGHT_BRUSH_TYPE_DRAW",
                );
                if self.gpencil_weight_brush_type == draw {
                    PROP_DIRECTION_ITEMS
                } else {
                    DUMMY_DEFAULT_ITEMS
                }
            }
            _ => DUMMY_DEFAULT_ITEMS,
        }
    }

    /// Dynamic `stroke_method` items: sculpt/texture modes get the
    /// full set including anchored and drag-dot.
    pub fn stroke_method_items(mode: PaintMode) -> &'static [EnumItem] {
        match mode {
            PaintMode::Sculpt | PaintMode::Texture2D | PaintMode::Texture3D => {
                SCULPT_STROKE_METHOD_ITEMS
            }
            _ => BRUSH_STROKE_METHOD_ITEMS,
        }
    }

    /// Texture-slot map-mode items: sculpt mode (and no context)
    /// sees every mode including area-plane; other modes omit it.
    pub fn texture_slot_map_mode_items(mode: Option<PaintMode>) -> &'static [EnumItem] {
        match mode {
            None | Some(PaintMode::Sculpt) => RNA_ENUM_BRUSH_TEXTURE_SLOT_MAP_ALL_MODE_ITEMS,
            Some(_) => RNA_ENUM_BRUSH_TEXTURE_SLOT_MAP_TEXTURE_MODE_ITEMS,
        }
    }
}

/// Deprecated texture-slot capability getters (map-mode based).
pub fn texture_has_random_angle(brush_map_mode: i32) -> bool {
    ["MTEX_MAP_MODE_VIEW", "MTEX_MAP_MODE_AREA", "MTEX_MAP_MODE_RANDOM"]
        .iter()
        .any(|m| brush_map_mode == map_mode(m))
}
pub fn texture_has_angle(brush_map_mode: i32) -> bool {
    brush_map_mode != map_mode("MTEX_MAP_MODE_3D")
}
pub fn texture_has_angle_source(brush_map_mode: i32) -> bool {
    texture_has_random_angle(brush_map_mode)
}

/// RNA paths of the nested settings structs.
pub fn gpencil_settings_path() -> &'static str {
    "gpencil_settings"
}
pub fn curves_sculpt_settings_path() -> &'static str {
    "curves_sculpt_settings"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brush(sculpt_expr: &str) -> Brush {
        Brush {
            sculpt_brush_type: sculpt_type(sculpt_expr),
            stroke_method: stroke_method("BRUSH_STROKE_SPACE"),
            ..Default::default()
        }
    }

    #[test]
    fn sculpt_capabilities_follow_brush_type() {
        let draw = brush("SCULPT_BRUSH_TYPE_DRAW");
        assert!(draw.sculpt_has_accumulate());
        assert!(draw.sculpt_has_direction());
        assert!(draw.sculpt_has_tilt());
        assert!(draw.sculpt_has_dyntopo());
        assert!(!draw.sculpt_has_height());
        let grab = brush("SCULPT_BRUSH_TYPE_GRAB");
        assert!(!grab.sculpt_has_dyntopo());
        assert!(!grab.sculpt_has_rake());
        assert!(grab.sculpt_has_normal_weight());
        assert!(!grab.sculpt_has_jitter());
        let paint = brush("SCULPT_BRUSH_TYPE_PAINT");
        assert!(paint.sculpt_has_color());
        assert!(!paint.sculpt_has_auto_smooth());
        assert!(!paint.sculpt_has_gravity());
        let layer = brush("SCULPT_BRUSH_TYPE_LAYER");
        assert!(layer.sculpt_has_height() && layer.sculpt_has_persistence());
        assert!(!layer.sculpt_has_dyntopo());
    }

    #[test]
    fn stroke_method_capabilities() {
        let mut b = brush("SCULPT_BRUSH_TYPE_DRAW");
        b.stroke_method = stroke_method("BRUSH_STROKE_ANCHORED");
        assert!(!b.has_spacing());
        assert!(!b.has_smooth_stroke());
        assert!(!b.has_random_texture_angle());
        assert!(!b.sculpt_has_space_attenuation());
        b.stroke_method = stroke_method("BRUSH_STROKE_SPACE");
        assert!(b.sculpt_has_space_attenuation());
    }

    #[test]
    fn image_paint_capabilities() {
        let mut b = Brush::default();
        assert!(b.image_paint_has_accumulate());
        assert!(b.image_paint_has_color());
        b.image_brush_type =
            table_value(RNA_ENUM_BRUSH_IMAGE_BRUSH_TYPE_ITEMS_DATA, "IMAGE_PAINT_BRUSH_TYPE_FILL");
        assert!(!b.image_paint_has_radius());
        assert!(!b.image_paint_has_accumulate());
        assert!(b.image_paint_has_color());
    }

    #[test]
    fn size_setters_sync_unprojected() {
        let mut b = Brush {
            size: 50,
            unprojected_size: 0.5,
            ..Default::default()
        };
        b.set_size(100);
        assert_eq!(b.size, 100);
        assert!((b.unprojected_size - 1.0).abs() < 1e-6);
        b.set_unprojected_size(2.0);
        assert_eq!(b.unprojected_size, 2.0);
        // Upstream scale arithmetic leaves size unchanged here.
        assert_eq!(b.size, 100);
    }

    #[test]
    fn gradient_and_gpencil_flag_sync() {
        let mut b = Brush::default();
        b.set_use_gradient(BRUSH_USE_GRADIENT);
        assert!(b.has_gradient);
        b.set_use_gradient(0);
        assert_eq!(b.flag & BRUSH_USE_GRADIENT, 0);
        assert!(b.has_gradient);
        b.gpencil_flag = GP_BRUSH_GROUP_RANDOM;
        b.gpencil_settings_update();
        assert_ne!(b.flag2 & BRUSH_JITTER_COLOR, 0);
        b.gpencil_flag = 0;
        b.gpencil_settings_update();
        assert_eq!(b.flag2 & BRUSH_JITTER_COLOR, 0);
    }

    #[test]
    fn gpencil_pin_mode_toggle() {
        let mut b = Brush {
            gpencil_has_settings: true,
            ..Default::default()
        };
        assert!(!b.gpencil_pin_mode());
        b.gpencil_pin_mode_update(false);
        assert_eq!(b.gpencil_draw_mode, GP_BRUSH_MODE_MATERIAL);
        assert!(b.gpencil_pin_mode());
        b.gpencil_pin_mode_update(true);
        assert_eq!(b.gpencil_draw_mode, GP_BRUSH_MODE_ACTIVE);
        b.gpencil_pin_mode_update(true);
        assert_eq!(b.gpencil_draw_mode, GP_BRUSH_MODE_VERTEXCOLOR);
    }

    #[test]
    fn direction_and_stroke_item_functions() {
        let smooth = brush("SCULPT_BRUSH_TYPE_SMOOTH");
        let items = smooth.direction_items(PaintMode::Sculpt);
        assert_eq!(items[0].identifier, "SMOOTH");
        assert_eq!(items[1].value, BRUSH_DIR_IN);
        let grab = brush("SCULPT_BRUSH_TYPE_GRAB");
        assert_eq!(grab.direction_items(PaintMode::Sculpt)[0].identifier, "DEFAULT");
        assert!(Brush::stroke_method_items(PaintMode::Sculpt).len()
            > Brush::stroke_method_items(PaintMode::Other).len());
        assert!(Brush::texture_slot_map_mode_items(None).len()
            > Brush::texture_slot_map_mode_items(Some(PaintMode::Other)).len());
        assert!(texture_has_angle(map_mode("MTEX_MAP_MODE_VIEW")));
        assert!(!texture_has_angle(map_mode("MTEX_MAP_MODE_3D")));
    }

    #[test]
    fn definitions_cover_structs_and_capability_props() {
        for name in [
            "Brush", "BrushTextureSlot", "BrushTipSettings",
            "BrushCapabilitiesSculpt", "BrushCapabilities",
            "BrushCapabilitiesImagePaint", "BrushGpencilSettings",
            "BrushCurvesSculptSettings", "OperatorStrokeElement",
        ] {
            assert!(find_struct(name).is_some(), "missing {name}");
        }
        let caps = find_struct("BrushCapabilitiesSculpt").unwrap();
        assert_eq!(caps.properties.len(), 30);
        assert!(caps.property("has_dyntopo").is_some());
        let brush_def = find_struct("Brush").unwrap();
        assert_eq!(brush_def.parent, Some("ID"));
        assert!(brush_def.properties.len() > 100);
    }
}
