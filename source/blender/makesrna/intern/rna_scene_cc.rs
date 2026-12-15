// Rust port of Blender's scene RNA definitions (`rna_scene.cc`).
//
// Two layers, mirroring the original file:
// * the definition surface: every struct, property, function and enum
//   table the file registers, with identifiers, labels, descriptions,
//   SDNA bindings, ranges, defaults, callbacks and update hooks; and
// * the runtime accessors: get/set/update behaviour implemented over
//   local stand-in DNA structs (`SceneModel` and friends). Depsgraph
//   tags and window notifiers, which have no meaning without the real
//   RNA runtime, are recorded in an event log on the model so callers
//   (and tests) can observe exactly what the original would have tagged.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_scene.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 10011;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: all 44 struct definitions (669 properties, 22 functions) and 103 enum tables ported with values resolved against DNA headers; runtime get/set/update logic ported over local models with depsgraph/notifier effects recorded as events. Omissions: real RNA runtime registration and Python binding; external BKE/ED/WM/RE/MOV services (image-format valid channels/depths and extension lookup, codec alpha/CRF/hardware-encoder queries, unit-system tables, render-engine registry contents, view-layer/lightgroup rename uniquification, freestyle and compositor-effect internals, sequencer cache invalidation, audio listener); compile-time feature variants (WITH_FFMPEG/WITH_IMAGE_*/WITH_FREESTYLE tables included in full-feature form); ViewLayerCommon scene-conditional branches flattened into modifier lists; enum tables owned by other files (e.g. rotation modes, dummy items) referenced by name only; icon values kept symbolic";

/// One entry of an RNA enum property item table. A separator entry has an
/// empty identifier and name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i64,
    /// Symbolic expression the value came from, e.g. `SCE_SNAP_TO_VERTEX`.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    /// Symbolic icon name, empty when the original used `0`.
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

impl EnumItem {
    pub fn is_separator(&self) -> bool {
        self.identifier.is_empty() && self.name.is_empty()
    }
}

/// Metadata for one RNA property (or one function parameter).
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, enum, enum_flag, string, pointer,
    /// collection, float_array, bool_array.
    pub kind: &'static str,
    /// `PROP_*` subtype, empty when none was given.
    pub subtype: &'static str,
    /// Array dimensions as written, e.g. `3` or `{3, 3}`.
    pub array_dims: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// SDNA member path the property is bound to, when directly bound.
    pub sdna: &'static str,
    /// Flag bit expression for bool bindings, or a `bitflag`/`negative:`/
    /// `bitset:` prefixed marker for the other binding flavours.
    pub sdna_flag: &'static str,
    /// Target struct for pointer/collection properties.
    pub struct_type: &'static str,
    /// Enum item table name for enum properties (may name a table owned
    /// by another file, or an alias in `ENUM_ALIASES`).
    pub items: &'static str,
    pub range: (Option<f64>, Option<f64>),
    pub soft_range: (Option<f64>, Option<f64>),
    /// Default value expression as written, empty when unspecified.
    pub default_value: &'static str,
    pub step: Option<f64>,
    pub precision: Option<i32>,
    /// Getter/setter/itemf/poll callback names in declaration order;
    /// `nullptr` entries are kept so positions stay meaningful.
    pub funcs: &'static [&'static str],
    /// Update hook expressions (notifier flags and/or callback names).
    pub updates: &'static [&'static str],
    /// Every builder modifier call, in order, as `method(args)` text.
    /// This is the complete record; the fields above are conveniences
    /// extracted from it.
    pub modifiers: &'static [&'static str],
}

impl PropertyDef {
    pub fn is_animatable(&self) -> bool {
        !self.modifiers.contains(&"animatable(false)")
    }
    pub fn is_editable(&self) -> bool {
        !self.modifiers.contains(&"editable(false)")
    }
    /// Clamp a numeric value to the hard range, as RNA does on set.
    pub fn clamp(&self, value: f64) -> f64 {
        let mut v = value;
        if let Some(lo) = self.range.0 {
            v = v.max(lo);
        }
        if let Some(hi) = self.range.1 {
            v = v.min(hi);
        }
        v
    }
}

/// One RNA function definition on a struct (collection `new`/`remove`
/// style operations and scene-level functions).
#[derive(Clone, Copy, Debug)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub modifiers: &'static [&'static str],
    pub params: &'static [PropertyDef],
}

/// One RNA struct definition.
#[derive(Clone, Copy, Debug)]
pub struct StructDef {
    pub name: &'static str,
    /// Base struct name (`ID`, `PropertyGroup`), empty when none.
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub path_func: &'static str,
    pub modifiers: &'static [&'static str],
    pub properties: &'static [PropertyDef],
    pub functions: &'static [FunctionDef],
}

impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&'static FunctionDef> {
        self.functions.iter().find(|f| f.identifier == identifier)
    }
}


// ---- Enum item tables (values resolved against DNA/RNA headers) ----

pub const RNA_ENUM_EXR_CODEC_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_IMF_EXR_CODEC_NONE", identifier: "NONE", icon: "", name: "None", description: "No compression" },
    EnumItem { value: 2, value_expr: "R_IMF_EXR_CODEC_ZIP", identifier: "ZIP", icon: "", name: "ZIP", description: "Lossless zip compression of 16 row image blocks" },
    EnumItem { value: 3, value_expr: "R_IMF_EXR_CODEC_PIZ", identifier: "PIZ", icon: "", name: "PIZ", description: "Lossless wavelet compression, effective for noisy/grainy images" },
    EnumItem { value: 8, value_expr: "R_IMF_EXR_CODEC_DWAA", identifier: "DWAA", icon: "", name: "DWAA (lossy)", description: "JPEG-like lossy compression on 32 row image blocks" },
    EnumItem { value: 9, value_expr: "R_IMF_EXR_CODEC_DWAB", identifier: "DWAB", icon: "", name: "DWAB (lossy)", description: "JPEG-like lossy compression on 256 row image blocks" },
    EnumItem { value: 10, value_expr: "R_IMF_EXR_CODEC_HTJ2K", identifier: "HTJ2K", icon: "", name: "HTJ2K", description: "Lossless compression based on high throughput JPEG 2000 encoding. It produces smaller files, but it is new and not widely supported by other software yet." },
    EnumItem { value: 5, value_expr: "R_IMF_EXR_CODEC_ZIPS", identifier: "ZIPS", icon: "", name: "ZIPS", description: "Lossless zip compression, each image row compressed separately" },
    EnumItem { value: 4, value_expr: "R_IMF_EXR_CODEC_RLE", identifier: "RLE", icon: "", name: "RLE", description: "Lossless run length encoding compression" },
    EnumItem { value: 1, value_expr: "R_IMF_EXR_CODEC_PXR24", identifier: "PXR24", icon: "", name: "Pxr24 (lossy)", description: "Lossy compression for 32 bit float images (stores 24 bits of each float)" },
    EnumItem { value: 6, value_expr: "R_IMF_EXR_CODEC_B44", identifier: "B44", icon: "", name: "B44 (lossy)", description: "Lossy compression for 16 bit float images, at fixed 2.3:1 ratio" },
    EnumItem { value: 7, value_expr: "R_IMF_EXR_CODEC_B44A", identifier: "B44A", icon: "", name: "B44A (lossy)", description: "Lossy compression for 16 bit float images, at fixed 2.3:1 ratio" },
];
pub const RNA_ENUM_SNAP_SOURCE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_SNAP_SOURCE_CLOSEST", identifier: "CLOSEST", icon: "", name: "Closest", description: "Snap closest point onto target" },
    EnumItem { value: 1, value_expr: "SCE_SNAP_SOURCE_CENTER", identifier: "CENTER", icon: "", name: "Center", description: "Snap transformation center onto target" },
    EnumItem { value: 2, value_expr: "SCE_SNAP_SOURCE_MEDIAN", identifier: "MEDIAN", icon: "", name: "Median", description: "Snap median onto target" },
    EnumItem { value: 3, value_expr: "SCE_SNAP_SOURCE_ACTIVE", identifier: "ACTIVE", icon: "", name: "Active", description: "Snap active onto target" },
];
pub const RNA_ENUM_PROPORTIONAL_FALLOFF_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PROP_SMOOTH", identifier: "SMOOTH", icon: "ICON_SMOOTHCURVE", name: "Smooth", description: "Smooth falloff" },
    EnumItem { value: 1, value_expr: "PROP_SPHERE", identifier: "SPHERE", icon: "ICON_SPHERECURVE", name: "Sphere", description: "Spherical falloff" },
    EnumItem { value: 2, value_expr: "PROP_ROOT", identifier: "ROOT", icon: "ICON_ROOTCURVE", name: "Root", description: "Root falloff" },
    EnumItem { value: 7, value_expr: "PROP_INVSQUARE", identifier: "INVERSE_SQUARE", icon: "ICON_INVERSESQUARECURVE", name: "Inverse Square", description: "Inverse Square falloff" },
    EnumItem { value: 3, value_expr: "PROP_SHARP", identifier: "SHARP", icon: "ICON_SHARPCURVE", name: "Sharp", description: "Sharp falloff" },
    EnumItem { value: 4, value_expr: "PROP_LIN", identifier: "LINEAR", icon: "ICON_LINCURVE", name: "Linear", description: "Linear falloff" },
    EnumItem { value: 5, value_expr: "PROP_CONST", identifier: "CONSTANT", icon: "ICON_NOCURVE", name: "Constant", description: "Constant falloff" },
    EnumItem { value: 6, value_expr: "PROP_RANDOM", identifier: "RANDOM", icon: "ICON_RNDCURVE", name: "Random", description: "Random falloff" },
];
pub const RNA_ENUM_PROPORTIONAL_FALLOFF_CURVE_ONLY_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PROP_SMOOTH", identifier: "SMOOTH", icon: "ICON_SMOOTHCURVE", name: "Smooth", description: "Smooth falloff" },
    EnumItem { value: 1, value_expr: "PROP_SPHERE", identifier: "SPHERE", icon: "ICON_SPHERECURVE", name: "Sphere", description: "Spherical falloff" },
    EnumItem { value: 2, value_expr: "PROP_ROOT", identifier: "ROOT", icon: "ICON_ROOTCURVE", name: "Root", description: "Root falloff" },
    EnumItem { value: 7, value_expr: "PROP_INVSQUARE", identifier: "INVERSE_SQUARE", icon: "ICON_INVERSESQUARECURVE", name: "Inverse Square", description: "Inverse Square falloff" },
    EnumItem { value: 3, value_expr: "PROP_SHARP", identifier: "SHARP", icon: "ICON_SHARPCURVE", name: "Sharp", description: "Sharp falloff" },
    EnumItem { value: 4, value_expr: "PROP_LIN", identifier: "LINEAR", icon: "ICON_LINCURVE", name: "Linear", description: "Linear falloff" },
];
pub const RNA_ENUM_MESH_SELECT_MODE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "SCE_SELECT_VERTEX", identifier: "VERT", icon: "ICON_VERTEXSEL", name: "Vertex", description: "Vertex selection mode" },
    EnumItem { value: 2, value_expr: "SCE_SELECT_EDGE", identifier: "EDGE", icon: "ICON_EDGESEL", name: "Edge", description: "Edge selection mode" },
    EnumItem { value: 4, value_expr: "SCE_SELECT_FACE", identifier: "FACE", icon: "ICON_FACESEL", name: "Face", description: "Face selection mode" },
];
pub const RNA_ENUM_MESH_SELECT_MODE_UV_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "UV_SELECT_VERT", identifier: "VERTEX", icon: "ICON_UV_VERTEXSEL", name: "Vertex", description: "Vertex selection mode" },
    EnumItem { value: 2, value_expr: "UV_SELECT_EDGE", identifier: "EDGE", icon: "ICON_UV_EDGESEL", name: "Edge", description: "Edge selection mode" },
    EnumItem { value: 4, value_expr: "UV_SELECT_FACE", identifier: "FACE", icon: "ICON_UV_FACESEL", name: "Face", description: "Face selection mode" },
];
pub const RNA_ENUM_SNAP_ELEMENT_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 256, value_expr: "SCE_SNAP_TO_INCREMENT", identifier: "INCREMENT", icon: "ICON_SNAP_INCREMENT", name: "Increment", description: "Snap to increments" },
    EnumItem { value: 128, value_expr: "SCE_SNAP_TO_GRID", identifier: "GRID", icon: "ICON_SNAP_GRID", name: "Grid", description: "Snap to grid" },
    EnumItem { value: 4096, value_expr: "SCE_SNAP_TO_ORIGIN", identifier: "ORIGIN", icon: "ICON_OBJECT_ORIGIN", name: "Origin", description: "Snap to origins" },
    EnumItem { value: 5, value_expr: "SCE_SNAP_TO_VERTEX", identifier: "VERTEX", icon: "ICON_SNAP_VERTEX", name: "Vertex", description: "Snap to vertices" },
    EnumItem { value: 16, value_expr: "SCE_SNAP_TO_EDGE", identifier: "EDGE", icon: "ICON_SNAP_EDGE", name: "Edge", description: "Snap to edges" },
    EnumItem { value: 32, value_expr: "SCE_SNAP_TO_FACE", identifier: "FACE", icon: "ICON_SNAP_FACE", name: "Face", description: "Snap by projecting onto faces" },
    EnumItem { value: 64, value_expr: "SCE_SNAP_TO_VOLUME", identifier: "VOLUME", icon: "ICON_SNAP_VOLUME", name: "Volume", description: "Snap to volume" },
    EnumItem { value: 2, value_expr: "SCE_SNAP_TO_EDGE_MIDPOINT", identifier: "EDGE_MIDPOINT", icon: "ICON_SNAP_MIDPOINT", name: "Edge Center", description: "Snap to the middle of edges" },
    EnumItem { value: 8, value_expr: "SCE_SNAP_TO_EDGE_PERPENDICULAR", identifier: "EDGE_PERPENDICULAR", icon: "ICON_SNAP_PERPENDICULAR", name: "Edge Perpendicular", description: "Snap to the nearest point on an edge" },
    EnumItem { value: 2048, value_expr: "SCE_SNAP_TO_FACE_MIDPOINT", identifier: "FACE_MIDPOINT", icon: "ICON_SNAP_FACE_CENTER", name: "Face Center", description: "Snap to the middle of faces" },
    EnumItem { value: 1024, value_expr: "SCE_SNAP_INDIVIDUAL_PROJECT", identifier: "FACE_PROJECT", icon: "ICON_SNAP_FACE", name: "Face Project", description: "Snap by projecting onto faces" },
    EnumItem { value: 512, value_expr: "SCE_SNAP_INDIVIDUAL_NEAREST", identifier: "FACE_NEAREST", icon: "ICON_SNAP_FACE_NEAREST", name: "Face Nearest", description: "Snap to nearest point on faces" },
];
pub const RNA_ENUM_SNAP_ELEMENT_BASE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 256, value_expr: "SCE_SNAP_TO_INCREMENT", identifier: "INCREMENT", icon: "ICON_SNAP_INCREMENT", name: "Increment", description: "Snap to increments" },
    EnumItem { value: 128, value_expr: "SCE_SNAP_TO_GRID", identifier: "GRID", icon: "ICON_SNAP_GRID", name: "Grid", description: "Snap to grid" },
    EnumItem { value: 4096, value_expr: "SCE_SNAP_TO_ORIGIN", identifier: "ORIGIN", icon: "ICON_OBJECT_ORIGIN", name: "Origin", description: "Snap to origins" },
    EnumItem { value: 5, value_expr: "SCE_SNAP_TO_VERTEX", identifier: "VERTEX", icon: "ICON_SNAP_VERTEX", name: "Vertex", description: "Snap to vertices" },
    EnumItem { value: 16, value_expr: "SCE_SNAP_TO_EDGE", identifier: "EDGE", icon: "ICON_SNAP_EDGE", name: "Edge", description: "Snap to edges" },
    EnumItem { value: 32, value_expr: "SCE_SNAP_TO_FACE", identifier: "FACE", icon: "ICON_SNAP_FACE", name: "Face", description: "Snap by projecting onto faces" },
    EnumItem { value: 64, value_expr: "SCE_SNAP_TO_VOLUME", identifier: "VOLUME", icon: "ICON_SNAP_VOLUME", name: "Volume", description: "Snap to volume" },
    EnumItem { value: 2, value_expr: "SCE_SNAP_TO_EDGE_MIDPOINT", identifier: "EDGE_MIDPOINT", icon: "ICON_SNAP_MIDPOINT", name: "Edge Center", description: "Snap to the middle of edges" },
    EnumItem { value: 8, value_expr: "SCE_SNAP_TO_EDGE_PERPENDICULAR", identifier: "EDGE_PERPENDICULAR", icon: "ICON_SNAP_PERPENDICULAR", name: "Edge Perpendicular", description: "Snap to the nearest point on an edge" },
    EnumItem { value: 2048, value_expr: "SCE_SNAP_TO_FACE_MIDPOINT", identifier: "FACE_MIDPOINT", icon: "ICON_SNAP_FACE_CENTER", name: "Face Center", description: "Snap to the middle of faces" },
];
pub const RNA_ENUM_SNAP_ANIMATION_ELEMENT_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "SCE_SNAP_TO_FRAME", identifier: "FRAME", icon: "", name: "Frame", description: "Snap to frame" },
    EnumItem { value: 2, value_expr: "SCE_SNAP_TO_SECOND", identifier: "SECOND", icon: "", name: "Second", description: "Snap to seconds" },
    EnumItem { value: 4, value_expr: "SCE_SNAP_TO_MARKERS", identifier: "MARKER", icon: "", name: "Nearest Marker", description: "Snap to nearest marker" },
];
pub const SNAP_UV_ELEMENT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 256, value_expr: "SCE_SNAP_TO_INCREMENT", identifier: "INCREMENT", icon: "ICON_SNAP_INCREMENT", name: "Increment", description: "Snap to increments of grid" },
    EnumItem { value: 128, value_expr: "SCE_SNAP_TO_GRID", identifier: "GRID", icon: "ICON_SNAP_GRID", name: "Grid", description: "Snap to grid" },
    EnumItem { value: 5, value_expr: "SCE_SNAP_TO_VERTEX", identifier: "VERTEX", icon: "ICON_SNAP_VERTEX", name: "Vertex", description: "Snap to vertices" },
];
pub const RNA_ENUM_SNAP_PLAYHEAD_ELEMENT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "SCE_SNAP_TO_FRAME", identifier: "FRAME", icon: "", name: "Frames", description: "Snap to frame increments" },
    EnumItem { value: 2, value_expr: "SCE_SNAP_TO_SECOND", identifier: "SECOND", icon: "", name: "Seconds", description: "Snap to second increments" },
    EnumItem { value: 4, value_expr: "SCE_SNAP_TO_MARKERS", identifier: "MARKER", icon: "", name: "Markers", description: "Snap to markers" },
    EnumItem { value: 8, value_expr: "SCE_SNAP_TO_KEYS", identifier: "KEY", icon: "", name: "Keyframes", description: "Snap to keyframes" },
    EnumItem { value: 16, value_expr: "SCE_SNAP_TO_STRIPS", identifier: "Strip", icon: "", name: "Strips", description: "Snap to Strips" },
];
pub const RNA_ENUM_SCENE_DISPLAY_AA_METHODS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_DISPLAY_AA_OFF", identifier: "OFF", icon: "", name: "No Anti-Aliasing", description: "Scene will be rendering without any anti-aliasing" },
    EnumItem { value: 1, value_expr: "SCE_DISPLAY_AA_FXAA", identifier: "FXAA", icon: "", name: "Single Pass Anti-Aliasing", description: "Scene will be rendered using a single pass anti-aliasing method (FXAA)" },
    EnumItem { value: 5, value_expr: "SCE_DISPLAY_AA_SAMPLES_5", identifier: "5", icon: "", name: "5 Samples", description: "Scene will be rendered using 5 anti-aliasing samples" },
    EnumItem { value: 8, value_expr: "SCE_DISPLAY_AA_SAMPLES_8", identifier: "8", icon: "", name: "8 Samples", description: "Scene will be rendered using 8 anti-aliasing samples" },
    EnumItem { value: 11, value_expr: "SCE_DISPLAY_AA_SAMPLES_11", identifier: "11", icon: "", name: "11 Samples", description: "Scene will be rendered using 11 anti-aliasing samples" },
    EnumItem { value: 16, value_expr: "SCE_DISPLAY_AA_SAMPLES_16", identifier: "16", icon: "", name: "16 Samples", description: "Scene will be rendered using 16 anti-aliasing samples" },
    EnumItem { value: 32, value_expr: "SCE_DISPLAY_AA_SAMPLES_32", identifier: "32", icon: "", name: "32 Samples", description: "Scene will be rendered using 32 anti-aliasing samples" },
];
pub const RNA_ENUM_CURVE_FIT_METHOD_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CURVE_PAINT_FIT_METHOD_REFIT", identifier: "REFIT", icon: "", name: "Refit", description: "Incrementally refit the curve (high quality)" },
    EnumItem { value: 1, value_expr: "CURVE_PAINT_FIT_METHOD_SPLIT", identifier: "SPLIT", icon: "", name: "Split", description: "Split the curve until the tolerance is met (fast)" },
];
pub const RNA_ENUM_MEDIA_TYPE_ALL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "MEDIA_TYPE_IMAGE", identifier: "IMAGE", icon: "ICON_NONE", name: "Image", description: "" },
    EnumItem { value: 1, value_expr: "MEDIA_TYPE_MULTI_LAYER_IMAGE", identifier: "MULTI_LAYER_IMAGE", icon: "ICON_NONE", name: "Multi-Layer EXR", description: "" },
    EnumItem { value: 2, value_expr: "MEDIA_TYPE_VIDEO", identifier: "VIDEO", icon: "ICON_NONE", name: "Video", description: "" },
];
pub const RNA_ENUM_MEDIA_TYPE_IMAGE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "MEDIA_TYPE_IMAGE", identifier: "IMAGE", icon: "ICON_NONE", name: "Image", description: "" },
    EnumItem { value: 1, value_expr: "MEDIA_TYPE_MULTI_LAYER_IMAGE", identifier: "MULTI_LAYER_IMAGE", icon: "ICON_NONE", name: "Multi-Layer EXR", description: "" },
];
pub const IMAGE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 37, value_expr: "R_IMF_IMTYPE_AVIF", identifier: "AVIF", icon: "", name: "AVIF (.avif)", description: "Output image in AVIF format" },
    EnumItem { value: 4, value_expr: "R_IMF_IMTYPE_JPEG90", identifier: "JPEG", icon: "", name: "JPEG (.jpg)", description: "Output image in JPEG format" },
    EnumItem { value: 23, value_expr: "R_IMF_IMTYPE_OPENEXR", identifier: "OPEN_EXR", icon: "", name: "OpenEXR (.exr)", description: "Output image in OpenEXR format" },
    EnumItem { value: 17, value_expr: "R_IMF_IMTYPE_PNG", identifier: "PNG", icon: "", name: "PNG (.png)", description: "Output image in PNG format" },
    EnumItem { value: 35, value_expr: "R_IMF_IMTYPE_WEBP", identifier: "WEBP", icon: "", name: "WebP (.webp)", description: "Output image in WebP format" },
    EnumItem { value: 0, value_expr: "RNA_ENUM_ITEM_SEPR", identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 20, value_expr: "R_IMF_IMTYPE_BMP", identifier: "BMP", icon: "", name: "Bitmap (.bmp)", description: "Output image in bitmap format" },
    EnumItem { value: 26, value_expr: "R_IMF_IMTYPE_CINEON", identifier: "CINEON", icon: "", name: "Cineon (.cin)", description: "Output image in Cineon format" },
    EnumItem { value: 27, value_expr: "R_IMF_IMTYPE_DPX", identifier: "DPX", icon: "", name: "DPX (.dpx)", description: "Output image in DPX format" },
    EnumItem { value: 1, value_expr: "R_IMF_IMTYPE_IRIS", identifier: "IRIS", icon: "", name: "Iris (.rgb)", description: "Output image in SGI IRIS format" },
    EnumItem { value: 30, value_expr: "R_IMF_IMTYPE_JP2", identifier: "JPEG2000", icon: "", name: "JPEG 2000 (.jp2)", description: "Output image in JPEG 2000 format" },
    EnumItem { value: 21, value_expr: "R_IMF_IMTYPE_RADHDR", identifier: "HDR", icon: "", name: "Radiance HDR (.hdr)", description: "Output image in Radiance HDR format" },
    EnumItem { value: 0, value_expr: "R_IMF_IMTYPE_TARGA", identifier: "TARGA", icon: "", name: "Targa (.tga)", description: "Output image in Targa format" },
    EnumItem { value: 14, value_expr: "R_IMF_IMTYPE_RAWTGA", identifier: "TARGA_RAW", icon: "", name: "Targa Raw (.tga)", description: "Output image in uncompressed Targa format" },
    EnumItem { value: 22, value_expr: "R_IMF_IMTYPE_TIFF", identifier: "TIFF", icon: "", name: "TIFF (.tif)", description: "Output image in TIFF format" },
];
pub const MULTI_LAYER_IMAGE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 28, value_expr: "R_IMF_IMTYPE_MULTILAYER", identifier: "OPEN_EXR_MULTILAYER", icon: "", name: "OpenEXR MultiLayer (.exr)", description: "Output image in multilayer OpenEXR format" },
];
pub const VIDEO_IMAGE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 24, value_expr: "R_IMF_IMTYPE_FFMPEG", identifier: "FFMPEG", icon: "ICON_FILE_MOVIE", name: "FFmpeg Video", description: "" },
];
pub const RNA_ENUM_IMAGE_TYPE_ALL_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 37, value_expr: "R_IMF_IMTYPE_AVIF", identifier: "AVIF", icon: "", name: "AVIF (.avif)", description: "Output image in AVIF format" },
    EnumItem { value: 4, value_expr: "R_IMF_IMTYPE_JPEG90", identifier: "JPEG", icon: "", name: "JPEG (.jpg)", description: "Output image in JPEG format" },
    EnumItem { value: 23, value_expr: "R_IMF_IMTYPE_OPENEXR", identifier: "OPEN_EXR", icon: "", name: "OpenEXR (.exr)", description: "Output image in OpenEXR format" },
    EnumItem { value: 17, value_expr: "R_IMF_IMTYPE_PNG", identifier: "PNG", icon: "", name: "PNG (.png)", description: "Output image in PNG format" },
    EnumItem { value: 35, value_expr: "R_IMF_IMTYPE_WEBP", identifier: "WEBP", icon: "", name: "WebP (.webp)", description: "Output image in WebP format" },
    EnumItem { value: 0, value_expr: "RNA_ENUM_ITEM_SEPR", identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 20, value_expr: "R_IMF_IMTYPE_BMP", identifier: "BMP", icon: "", name: "Bitmap (.bmp)", description: "Output image in bitmap format" },
    EnumItem { value: 26, value_expr: "R_IMF_IMTYPE_CINEON", identifier: "CINEON", icon: "", name: "Cineon (.cin)", description: "Output image in Cineon format" },
    EnumItem { value: 27, value_expr: "R_IMF_IMTYPE_DPX", identifier: "DPX", icon: "", name: "DPX (.dpx)", description: "Output image in DPX format" },
    EnumItem { value: 1, value_expr: "R_IMF_IMTYPE_IRIS", identifier: "IRIS", icon: "", name: "Iris (.rgb)", description: "Output image in SGI IRIS format" },
    EnumItem { value: 30, value_expr: "R_IMF_IMTYPE_JP2", identifier: "JPEG2000", icon: "", name: "JPEG 2000 (.jp2)", description: "Output image in JPEG 2000 format" },
    EnumItem { value: 21, value_expr: "R_IMF_IMTYPE_RADHDR", identifier: "HDR", icon: "", name: "Radiance HDR (.hdr)", description: "Output image in Radiance HDR format" },
    EnumItem { value: 0, value_expr: "R_IMF_IMTYPE_TARGA", identifier: "TARGA", icon: "", name: "Targa (.tga)", description: "Output image in Targa format" },
    EnumItem { value: 14, value_expr: "R_IMF_IMTYPE_RAWTGA", identifier: "TARGA_RAW", icon: "", name: "Targa Raw (.tga)", description: "Output image in uncompressed Targa format" },
    EnumItem { value: 22, value_expr: "R_IMF_IMTYPE_TIFF", identifier: "TIFF", icon: "", name: "TIFF (.tif)", description: "Output image in TIFF format" },
    EnumItem { value: 28, value_expr: "R_IMF_IMTYPE_MULTILAYER", identifier: "OPEN_EXR_MULTILAYER", icon: "", name: "OpenEXR MultiLayer (.exr)", description: "Output image in multilayer OpenEXR format" },
    EnumItem { value: 24, value_expr: "R_IMF_IMTYPE_FFMPEG", identifier: "FFMPEG", icon: "ICON_FILE_MOVIE", name: "FFmpeg Video", description: "" },
];
pub const RNA_ENUM_IMAGE_COLOR_MODE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 8, value_expr: "int(ImColorMode::BW)", identifier: "BW", icon: "", name: "BW", description: "Images are saved with grayscale data (if supported)" },
    EnumItem { value: 16, value_expr: "int(ImColorMode::BW_A)", identifier: "BW_A", icon: "", name: "BW+A", description: "Images are saved with grayscale and alpha data (if supported)" },
    EnumItem { value: 24, value_expr: "int(ImColorMode::RGB)", identifier: "RGB", icon: "", name: "RGB", description: "Images are saved with RGB (color) data" },
    EnumItem { value: 32, value_expr: "int(ImColorMode::RGBA)", identifier: "RGBA", icon: "", name: "RGBA", description: "Images are saved with RGB and Alpha data (if supported)" },
];
pub const RNA_ENUM_IMAGE_COLOR_DEPTH_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "R_IMF_CHAN_DEPTH_8", identifier: "8", icon: "", name: "8", description: "8-bit color channels" },
    EnumItem { value: 4, value_expr: "R_IMF_CHAN_DEPTH_10", identifier: "10", icon: "", name: "10", description: "10-bit color channels" },
    EnumItem { value: 8, value_expr: "R_IMF_CHAN_DEPTH_12", identifier: "12", icon: "", name: "12", description: "12-bit color channels" },
    EnumItem { value: 16, value_expr: "R_IMF_CHAN_DEPTH_16", identifier: "16", icon: "", name: "16", description: "16-bit color channels" },
    EnumItem { value: 64, value_expr: "R_IMF_CHAN_DEPTH_32", identifier: "32", icon: "", name: "32", description: "32-bit color channels" },
];
pub const RNA_ENUM_NORMAL_SPACE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "R_BAKE_SPACE_OBJECT", identifier: "OBJECT", icon: "", name: "Object", description: "Bake the normals in object space" },
    EnumItem { value: 3, value_expr: "R_BAKE_SPACE_TANGENT", identifier: "TANGENT", icon: "", name: "Tangent", description: "Bake the normals in tangent space" },
];
pub const RNA_ENUM_NORMAL_SWIZZLE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_BAKE_POSX", identifier: "POS_X", icon: "", name: "+X", description: "" },
    EnumItem { value: 1, value_expr: "R_BAKE_POSY", identifier: "POS_Y", icon: "", name: "+Y", description: "" },
    EnumItem { value: 2, value_expr: "R_BAKE_POSZ", identifier: "POS_Z", icon: "", name: "+Z", description: "" },
    EnumItem { value: 3, value_expr: "R_BAKE_NEGX", identifier: "NEG_X", icon: "", name: "-X", description: "" },
    EnumItem { value: 4, value_expr: "R_BAKE_NEGY", identifier: "NEG_Y", icon: "", name: "-Y", description: "" },
    EnumItem { value: 5, value_expr: "R_BAKE_NEGZ", identifier: "NEG_Z", icon: "", name: "-Z", description: "" },
];
pub const RNA_ENUM_BAKE_MARGIN_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_BAKE_ADJACENT_FACES", identifier: "ADJACENT_FACES", icon: "", name: "Adjacent Faces", description: "Use pixels from adjacent faces across UV seams" },
    EnumItem { value: 1, value_expr: "R_BAKE_EXTEND", identifier: "EXTEND", icon: "", name: "Extend", description: "Extend border pixels outwards" },
];
pub const RNA_ENUM_BAKE_TARGET_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_BAKE_TARGET_IMAGE_TEXTURES", identifier: "IMAGE_TEXTURES", icon: "", name: "Image Textures", description: "Bake to image data-blocks associated with active image texture nodes in materials" },
    EnumItem { value: 1, value_expr: "R_BAKE_TARGET_VERTEX_COLORS", identifier: "VERTEX_COLORS", icon: "", name: "Active Color Attribute", description: "Bake to the active color attribute on meshes" },
];
pub const RNA_ENUM_BAKE_SAVE_MODE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_BAKE_SAVE_INTERNAL", identifier: "INTERNAL", icon: "", name: "Internal", description: "Save the baking map in an internal image data-block" },
    EnumItem { value: 1, value_expr: "R_BAKE_SAVE_EXTERNAL", identifier: "EXTERNAL", icon: "", name: "External", description: "Save the baking map in an external file" },
];
pub const RNA_ENUM_BAKE_VIEW_FROM_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_BAKE_VIEW_FROM_ABOVE_SURFACE", identifier: "ABOVE_SURFACE", icon: "", name: "Above Surface", description: "Cast rays from above the surface" },
    EnumItem { value: 1, value_expr: "R_BAKE_VIEW_FROM_ACTIVE_CAMERA", identifier: "ACTIVE_CAMERA", icon: "", name: "Active Camera", description: "Use the active camera's position to cast rays" },
];
pub const RNA_ENUM_VIEWS_FORMAT_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_IMF_VIEWS_INDIVIDUAL", identifier: "INDIVIDUAL", icon: "", name: "Individual", description: "Individual files for each view with the prefix as defined by the scene views" },
    EnumItem { value: 1, value_expr: "R_IMF_VIEWS_STEREO_3D", identifier: "STEREO_3D", icon: "", name: "Stereo 3D", description: "Single file with an encoded stereo pair" },
];
pub const RNA_ENUM_VIEWS_FORMAT_MULTILAYER_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_IMF_VIEWS_INDIVIDUAL", identifier: "INDIVIDUAL", icon: "", name: "Individual", description: "Individual files for each view with the prefix as defined by the scene views" },
    EnumItem { value: 2, value_expr: "R_IMF_VIEWS_MULTIVIEW", identifier: "MULTIVIEW", icon: "", name: "Multi-View", description: "Single file with all the views" },
];
pub const RNA_ENUM_VIEWS_FORMAT_MULTIVIEW_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_IMF_VIEWS_INDIVIDUAL", identifier: "INDIVIDUAL", icon: "", name: "Individual", description: "Individual files for each view with the prefix as defined by the scene views" },
    EnumItem { value: 1, value_expr: "R_IMF_VIEWS_STEREO_3D", identifier: "STEREO_3D", icon: "", name: "Stereo 3D", description: "Single file with an encoded stereo pair" },
    EnumItem { value: 2, value_expr: "R_IMF_VIEWS_MULTIVIEW", identifier: "MULTIVIEW", icon: "", name: "Multi-View", description: "Single file with all the views" },
];
pub const RNA_ENUM_STEREO3D_DISPLAY_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "S3D_DISPLAY_ANAGLYPH", identifier: "ANAGLYPH", icon: "", name: "Anaglyph", description: "Render views for left and right eyes as two differently filtered colors in a single image (anaglyph glasses are required)" },
    EnumItem { value: 1, value_expr: "S3D_DISPLAY_INTERLACE", identifier: "INTERLACE", icon: "", name: "Interlace", description: "Render views for left and right eyes interlaced in a single image (3D-ready monitor is required)" },
    EnumItem { value: 2, value_expr: "S3D_DISPLAY_PAGEFLIP", identifier: "TIMESEQUENTIAL", icon: "", name: "Time Sequential", description: "Render alternate eyes (also known as page flip, quad buffer support in the graphic card is required)" },
    EnumItem { value: 3, value_expr: "S3D_DISPLAY_SIDEBYSIDE", identifier: "SIDEBYSIDE", icon: "", name: "Side-by-Side", description: "Render views for left and right eyes side-by-side" },
    EnumItem { value: 4, value_expr: "S3D_DISPLAY_TOPBOTTOM", identifier: "TOPBOTTOM", icon: "", name: "Top-Bottom", description: "Render views for left and right eyes one above another" },
];
pub const RNA_ENUM_STEREO3D_ANAGLYPH_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "S3D_ANAGLYPH_REDCYAN", identifier: "RED_CYAN", icon: "", name: "Red-Cyan", description: "" },
    EnumItem { value: 1, value_expr: "S3D_ANAGLYPH_GREENMAGENTA", identifier: "GREEN_MAGENTA", icon: "", name: "Green-Magenta", description: "" },
    EnumItem { value: 2, value_expr: "S3D_ANAGLYPH_YELLOWBLUE", identifier: "YELLOW_BLUE", icon: "", name: "Yellow-Blue", description: "" },
];
pub const RNA_ENUM_STEREO3D_INTERLACE_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "S3D_INTERLACE_ROW", identifier: "ROW_INTERLEAVED", icon: "", name: "Row Interleaved", description: "" },
    EnumItem { value: 1, value_expr: "S3D_INTERLACE_COLUMN", identifier: "COLUMN_INTERLEAVED", icon: "", name: "Column Interleaved", description: "" },
    EnumItem { value: 2, value_expr: "S3D_INTERLACE_CHECKERBOARD", identifier: "CHECKERBOARD_INTERLEAVED", icon: "", name: "Checkerboard Interleaved", description: "" },
];
pub const RNA_ENUM_BAKE_PASS_FILTER_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_BAKE_PASS_FILTER_NONE", identifier: "NONE", icon: "", name: "None", description: "" },
    EnumItem { value: 2, value_expr: "R_BAKE_PASS_FILTER_EMIT", identifier: "EMIT", icon: "", name: "Emit", description: "" },
    EnumItem { value: 64, value_expr: "R_BAKE_PASS_FILTER_DIRECT", identifier: "DIRECT", icon: "", name: "Direct", description: "" },
    EnumItem { value: 128, value_expr: "R_BAKE_PASS_FILTER_INDIRECT", identifier: "INDIRECT", icon: "", name: "Indirect", description: "" },
    EnumItem { value: 256, value_expr: "R_BAKE_PASS_FILTER_COLOR", identifier: "COLOR", icon: "", name: "Color", description: "" },
    EnumItem { value: 4, value_expr: "R_BAKE_PASS_FILTER_DIFFUSE", identifier: "DIFFUSE", icon: "", name: "Diffuse", description: "" },
    EnumItem { value: 8, value_expr: "R_BAKE_PASS_FILTER_GLOSSY", identifier: "GLOSSY", icon: "", name: "Glossy", description: "" },
    EnumItem { value: 16, value_expr: "R_BAKE_PASS_FILTER_TRANSM", identifier: "TRANSMISSION", icon: "", name: "Transmission", description: "" },
];
pub const RNA_ENUM_VIEW_LAYER_AOV_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "AOV_TYPE_COLOR", identifier: "COLOR", icon: "", name: "Color", description: "" },
    EnumItem { value: 0, value_expr: "AOV_TYPE_VALUE", identifier: "VALUE", icon: "", name: "Value", description: "" },
];
pub const RNA_ENUM_TRANSFORM_PIVOT_FULL_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "V3D_AROUND_CENTER_BOUNDS", identifier: "BOUNDING_BOX_CENTER", icon: "ICON_PIVOT_BOUNDBOX", name: "Bounding Box Center", description: "Pivot around bounding box center of selected object(s)" },
    EnumItem { value: 1, value_expr: "V3D_AROUND_CURSOR", identifier: "CURSOR", icon: "ICON_PIVOT_CURSOR", name: "3D Cursor", description: "Pivot around the 3D cursor" },
    EnumItem { value: 2, value_expr: "V3D_AROUND_LOCAL_ORIGINS", identifier: "INDIVIDUAL_ORIGINS", icon: "ICON_PIVOT_INDIVIDUAL", name: "Individual Origins", description: "Pivot around each object's own origin" },
    EnumItem { value: 3, value_expr: "V3D_AROUND_CENTER_MEDIAN", identifier: "MEDIAN_POINT", icon: "ICON_PIVOT_MEDIAN", name: "Median Point", description: "Pivot around the median point of selected objects" },
    EnumItem { value: 4, value_expr: "V3D_AROUND_ACTIVE", identifier: "ACTIVE_ELEMENT", icon: "ICON_PIVOT_ACTIVE", name: "Active Element", description: "Pivot around active object" },
];
pub const RNA_ENUM_TRANSFORM_ORIENTATION_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "V3D_ORIENT_GLOBAL", identifier: "GLOBAL", icon: "ICON_ORIENTATION_GLOBAL", name: "Global", description: "Align the transformation axes to world space" },
    EnumItem { value: 1, value_expr: "V3D_ORIENT_LOCAL", identifier: "LOCAL", icon: "ICON_ORIENTATION_LOCAL", name: "Local", description: "Align the transformation axes to the selected objects' local space" },
    EnumItem { value: 2, value_expr: "V3D_ORIENT_NORMAL", identifier: "NORMAL", icon: "ICON_ORIENTATION_NORMAL", name: "Normal", description: "Align the transformation axes to average normal of selected elements (bone Y axis for pose mode)" },
    EnumItem { value: 4, value_expr: "V3D_ORIENT_GIMBAL", identifier: "GIMBAL", icon: "ICON_ORIENTATION_GIMBAL", name: "Gimbal", description: "Align each axis to the Euler rotation axis as used for input" },
    EnumItem { value: 3, value_expr: "V3D_ORIENT_VIEW", identifier: "VIEW", icon: "ICON_ORIENTATION_VIEW", name: "View", description: "Align the transformation axes to the window" },
    EnumItem { value: 5, value_expr: "V3D_ORIENT_CURSOR", identifier: "CURSOR", icon: "ICON_ORIENTATION_CURSOR", name: "Cursor", description: "Align the transformation axes to the 3D cursor" },
    EnumItem { value: 6, value_expr: "V3D_ORIENT_PARENT", identifier: "PARENT", icon: "ICON_ORIENTATION_PARENT", name: "Parent", description: "Align the transformation axes to the object's parent space" },
];
pub const PLANE_DEPTH_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "V3D_PLACE_DEPTH_SURFACE", identifier: "SURFACE", icon: "", name: "Surface", description: "Start placing on the surface, using the 3D cursor position as a fallback" },
    EnumItem { value: 1, value_expr: "V3D_PLACE_DEPTH_CURSOR_PLANE", identifier: "CURSOR_PLANE", icon: "", name: "Cursor Plane", description: "Start placement using a point projected onto the orientation axis at the 3D cursor position" },
    EnumItem { value: 2, value_expr: "V3D_PLACE_DEPTH_CURSOR_VIEW", identifier: "CURSOR_VIEW", icon: "", name: "Cursor View", description: "Start placement using a point projected onto the view plane at the 3D cursor position" },
];
pub const PLANE_ORIENTATION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "V3D_PLACE_ORIENT_SURFACE", identifier: "SURFACE", icon: "ICON_SNAP_NORMAL", name: "Surface", description: "Use the surface normal (using the transform orientation as a fallback)" },
    EnumItem { value: 1, value_expr: "V3D_PLACE_ORIENT_DEFAULT", identifier: "DEFAULT", icon: "ICON_ORIENTATION_GLOBAL", name: "Default", description: "Use the current transform orientation" },
];
pub const SNAP_TO_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2111, value_expr: "SCE_SNAP_TO_GEOM", identifier: "GEOMETRY", icon: "", name: "Geometry", description: "Snap to all geometry" },
    EnumItem { value: 0, value_expr: "SCE_SNAP_TO_NONE", identifier: "DEFAULT", icon: "", name: "Default", description: "Use the current snap settings" },
];
pub const RNA_ENUM_GREASE_PENCIL_SELECTMODE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "GP_SELECTMODE_POINT", identifier: "POINT", icon: "ICON_GP_SELECT_POINTS", name: "Point", description: "Select only points" },
    EnumItem { value: 1, value_expr: "GP_SELECTMODE_STROKE", identifier: "STROKE", icon: "ICON_GP_SELECT_STROKES", name: "Stroke", description: "Select all stroke points" },
    EnumItem { value: 2, value_expr: "GP_SELECTMODE_SEGMENT", identifier: "SEGMENT", icon: "ICON_GP_SELECT_BETWEEN_STROKES", name: "Segment", description: "Select all stroke points between other strokes" },
];
pub const EEVEE_RESOLUTION_SCALE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "1", identifier: "1", icon: "", name: "1:1", description: "Full resolution" },
    EnumItem { value: 2, value_expr: "2", identifier: "2", icon: "", name: "1:2", description: "Render this effect at 50% render resolution" },
    EnumItem { value: 4, value_expr: "4", identifier: "4", icon: "", name: "1:4", description: "Render this effect at 25% render resolution" },
    EnumItem { value: 8, value_expr: "8", identifier: "8", icon: "", name: "1:8", description: "Render this effect at 12.5% render resolution" },
    EnumItem { value: 16, value_expr: "16", identifier: "16", icon: "", name: "1:16", description: "Render this effect at 6.25% render resolution" },
];
pub const AUTO_KEY_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "AUTOKEY_MODE_NORMAL & ~AUTOKEY_ON", identifier: "ADD_REPLACE_KEYS", icon: "", name: "Add & Replace", description: "" },
    EnumItem { value: 4, value_expr: "AUTOKEY_MODE_EDITKEYS & ~AUTOKEY_ON", identifier: "REPLACE_KEYS", icon: "", name: "Replace", description: "" },
];
pub const DRAW_GROUPUSER_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "OB_DRAW_GROUPUSER_NONE", identifier: "NONE", icon: "", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "OB_DRAW_GROUPUSER_ACTIVE", identifier: "ACTIVE", icon: "", name: "Active", description: "Show vertices with no weights in the active group" },
    EnumItem { value: 2, value_expr: "OB_DRAW_GROUPUSER_ALL", identifier: "ALL", icon: "", name: "All", description: "Show vertices with no weights in any group" },
];
pub const VERTEX_GROUP_SELECT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "WT_VGROUP_ALL", identifier: "ALL", icon: "", name: "All", description: "All Vertex Groups" },
    EnumItem { value: 3, value_expr: "WT_VGROUP_BONE_DEFORM", identifier: "BONE_DEFORM", icon: "", name: "Deform", description: "Vertex Groups assigned to Deform Bones" },
    EnumItem { value: 4, value_expr: "WT_VGROUP_BONE_DEFORM_OFF", identifier: "OTHER_DEFORM", icon: "", name: "Other", description: "Vertex Groups assigned to non Deform Bones" },
];
pub const GPENCIL_STROKE_PLACEMENT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "GP_PROJECT_VIEWSPACE", identifier: "ORIGIN", icon: "ICON_OBJECT_ORIGIN", name: "Origin", description: "Draw stroke at Object origin" },
    EnumItem { value: 33, value_expr: "GP_PROJECT_VIEWSPACE | GP_PROJECT_CURSOR", identifier: "CURSOR", icon: "ICON_PIVOT_CURSOR", name: "3D Cursor", description: "Draw stroke at 3D cursor location" },
    EnumItem { value: 5, value_expr: "GP_PROJECT_VIEWSPACE | GP_PROJECT_DEPTH_VIEW", identifier: "SURFACE", icon: "ICON_SNAP_FACE", name: "Surface", description: "Stick stroke to surfaces" },
    EnumItem { value: 9, value_expr: "GP_PROJECT_VIEWSPACE | GP_PROJECT_DEPTH_STROKE", identifier: "STROKE", icon: "ICON_STROKE", name: "Stroke", description: "Stick stroke to other strokes" },
];
pub const GPENCIL_STROKE_SNAP_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "", name: "All Points", description: "Snap to all points" },
    EnumItem { value: 16, value_expr: "GP_PROJECT_DEPTH_STROKE_ENDPOINTS", identifier: "ENDS", icon: "", name: "End Points", description: "Snap to first and last points and interpolate" },
    EnumItem { value: 64, value_expr: "GP_PROJECT_DEPTH_STROKE_FIRST", identifier: "FIRST", icon: "", name: "First Point", description: "Snap to first point" },
];
pub const ANNOTATION_STROKE_PLACEMENT_VIEW2D_ITEMS: &[EnumItem] = &[
    EnumItem { value: 33, value_expr: "GP_PROJECT_VIEWSPACE | GP_PROJECT_CURSOR", identifier: "IMAGE", icon: "ICON_IMAGE_DATA", name: "Image", description: "Stick stroke to the image" },
    EnumItem { value: 0, value_expr: "0", identifier: "VIEW", icon: "ICON_RESTRICT_VIEW_ON", name: "View", description: "Stick stroke to the view" },
];
pub const ANNOTATION_STROKE_PLACEMENT_VIEW3D_ITEMS: &[EnumItem] = &[
    EnumItem { value: 33, value_expr: "GP_PROJECT_VIEWSPACE | GP_PROJECT_CURSOR", identifier: "CURSOR", icon: "ICON_PIVOT_CURSOR", name: "3D Cursor", description: "Draw stroke at 3D cursor location" },
    EnumItem { value: 0, value_expr: "0", identifier: "VIEW", icon: "ICON_RESTRICT_VIEW_ON", name: "View", description: "Stick stroke to the view" },
    EnumItem { value: 5, value_expr: "GP_PROJECT_VIEWSPACE | GP_PROJECT_DEPTH_VIEW", identifier: "SURFACE", icon: "ICON_FACESEL", name: "Surface", description: "Stick stroke to surfaces" },
];
pub const UV_STICKY_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "UV_STICKY_DISABLE", identifier: "DISABLED", icon: "ICON_STICKY_UVS_DISABLE", name: "Disabled", description: "Sticky vertex selection disabled" },
    EnumItem { value: 0, value_expr: "UV_STICKY_LOCATION", identifier: "SHARED_LOCATION", icon: "ICON_STICKY_UVS_LOC", name: "Shared Location", description: "Select UVs that are at the same location and share a mesh vertex" },
    EnumItem { value: 2, value_expr: "UV_STICKY_VERT", identifier: "SHARED_VERTEX", icon: "ICON_STICKY_UVS_VERT", name: "Shared Vertex", description: "Select UVs that share a mesh vertex, whether or not they are at the same location" },
];
pub const WORKSPACE_TOOL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "SCE_WORKSPACE_TOOL_DEFAULT", identifier: "DEFAULT", icon: "", name: "Active Tool", description: "" },
    EnumItem { value: 0, value_expr: "SCE_WORKSPACE_TOOL_FALLBACK", identifier: "FALLBACK", icon: "", name: "Select", description: "" },
];
pub const PIVOT_POINTS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "V3D_AROUND_CENTER_BOUNDS", identifier: "CENTER", icon: "ICON_PIVOT_BOUNDBOX", name: "Bounding Box Center", description: "" },
    EnumItem { value: 3, value_expr: "V3D_AROUND_CENTER_MEDIAN", identifier: "MEDIAN", icon: "ICON_PIVOT_MEDIAN", name: "Median Point", description: "" },
    EnumItem { value: 1, value_expr: "V3D_AROUND_CURSOR", identifier: "CURSOR", icon: "ICON_PIVOT_CURSOR", name: "2D Cursor", description: "Pivot around the 2D cursor" },
    EnumItem { value: 2, value_expr: "V3D_AROUND_LOCAL_ORIGINS", identifier: "INDIVIDUAL_ORIGINS", icon: "ICON_PIVOT_INDIVIDUAL", name: "Individual Origins", description: "Pivot around each selected island's own median point" },
];
pub const CURVE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CU_POLY", identifier: "POLY", icon: "", name: "Poly", description: "" },
    EnumItem { value: 1, value_expr: "CU_BEZIER", identifier: "BEZIER", icon: "", name: "Bézier", description: "" },
];
pub const DEPTH_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CURVE_PAINT_PROJECT_CURSOR", identifier: "CURSOR", icon: "", name: "Cursor", description: "" },
    EnumItem { value: 1, value_expr: "CURVE_PAINT_PROJECT_SURFACE", identifier: "SURFACE", icon: "", name: "Surface", description: "" },
];
pub const SURFACE_PLANE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "CURVE_PAINT_SURFACE_PLANE_NORMAL_VIEW", identifier: "NORMAL_VIEW", icon: "", name: "Normal to Surface", description: "Draw in a plane perpendicular to the surface" },
    EnumItem { value: 1, value_expr: "CURVE_PAINT_SURFACE_PLANE_NORMAL_SURFACE", identifier: "NORMAL_SURFACE", icon: "", name: "Tangent to Surface", description: "Draw in the surface plane" },
    EnumItem { value: 2, value_expr: "CURVE_PAINT_SURFACE_PLANE_VIEW", identifier: "VIEW", icon: "", name: "View", description: "Draw in a plane aligned to the viewport" },
];
pub const STAT_TYPE: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_STATVIS_OVERHANG", identifier: "OVERHANG", icon: "", name: "Overhang", description: "" },
    EnumItem { value: 1, value_expr: "SCE_STATVIS_THICKNESS", identifier: "THICKNESS", icon: "", name: "Thickness", description: "" },
    EnumItem { value: 2, value_expr: "SCE_STATVIS_INTERSECT", identifier: "INTERSECT", icon: "", name: "Intersect", description: "" },
    EnumItem { value: 3, value_expr: "SCE_STATVIS_DISTORT", identifier: "DISTORT", icon: "", name: "Distortion", description: "" },
    EnumItem { value: 4, value_expr: "SCE_STATVIS_SHARP", identifier: "SHARP", icon: "", name: "Sharp", description: "" },
];
pub const UNIT_SYSTEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "USER_UNIT_NONE", identifier: "NONE", icon: "", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "USER_UNIT_METRIC", identifier: "METRIC", icon: "", name: "Metric", description: "" },
    EnumItem { value: 2, value_expr: "USER_UNIT_IMPERIAL", identifier: "IMPERIAL", icon: "", name: "Imperial", description: "" },
];
pub const ROTATION_UNITS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "DEGREES", icon: "", name: "Degrees", description: "Use degrees for measuring angles and rotations" },
    EnumItem { value: 2, value_expr: "USER_UNIT_ROT_RADIANS", identifier: "RADIANS", icon: "", name: "Radians", description: "" },
];
pub const EDGE_TYPE_NEGATION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "INCLUSIVE", icon: "", name: "Inclusive", description: "Select feature edges satisfying the given edge type conditions" },
    EnumItem { value: 4, value_expr: "FREESTYLE_LINESET_FE_NOT", identifier: "EXCLUSIVE", icon: "", name: "Exclusive", description: "Select feature edges not satisfying the given edge type conditions" },
];
pub const EDGE_TYPE_COMBINATION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "OR", icon: "", name: "Logical OR", description: "Select feature edges satisfying at least one of edge type conditions" },
    EnumItem { value: 8, value_expr: "FREESTYLE_LINESET_FE_AND", identifier: "AND", icon: "", name: "Logical AND", description: "Select feature edges satisfying all edge type conditions" },
];
pub const COLLECTION_NEGATION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "INCLUSIVE", icon: "", name: "Inclusive", description: "Select feature edges belonging to some object in the group" },
    EnumItem { value: 16, value_expr: "FREESTYLE_LINESET_GR_NOT", identifier: "EXCLUSIVE", icon: "", name: "Exclusive", description: "Select feature edges not belonging to any object in the group" },
];
pub const FACE_MARK_NEGATION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "INCLUSIVE", icon: "", name: "Inclusive", description: "Select feature edges satisfying the given face mark conditions" },
    EnumItem { value: 32, value_expr: "FREESTYLE_LINESET_FM_NOT", identifier: "EXCLUSIVE", icon: "", name: "Exclusive", description: "Select feature edges not satisfying the given face mark conditions" },
];
pub const FACE_MARK_CONDITION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "ONE", icon: "", name: "One Face", description: "Select a feature edge if either of its adjacent faces is marked" },
    EnumItem { value: 64, value_expr: "FREESTYLE_LINESET_FM_BOTH", identifier: "BOTH", icon: "", name: "Both Faces", description: "Select a feature edge if both of its adjacent faces are marked" },
];
pub const FREESTYLE_UI_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "FREESTYLE_CONTROL_SCRIPT_MODE", identifier: "SCRIPT", icon: "", name: "Python Scripting", description: "Advanced mode for using style modules written in Python" },
    EnumItem { value: 2, value_expr: "FREESTYLE_CONTROL_EDITOR_MODE", identifier: "EDITOR", icon: "", name: "Parameter Editor", description: "Basic mode for interactive style parameter editing" },
];
pub const VISIBILITY_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "FREESTYLE_QI_VISIBLE", identifier: "VISIBLE", icon: "", name: "Visible", description: "Select visible feature edges" },
    EnumItem { value: 2, value_expr: "FREESTYLE_QI_HIDDEN", identifier: "HIDDEN", icon: "", name: "Hidden", description: "Select hidden feature edges" },
    EnumItem { value: 3, value_expr: "FREESTYLE_QI_RANGE", identifier: "RANGE", icon: "", name: "Quantitative Invisibility", description: "Select feature edges within a range of quantitative invisibility (QI) values" },
];
pub const BAKE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_BAKE_NORMALS", identifier: "NORMALS", icon: "", name: "Normals", description: "Bake normals" },
    EnumItem { value: 1, value_expr: "R_BAKE_DISPLACEMENT", identifier: "DISPLACEMENT", icon: "", name: "Displacement", description: "Bake displacement" },
    EnumItem { value: 3, value_expr: "R_BAKE_VECTOR_DISPLACEMENT", identifier: "VECTOR_DISPLACEMENT", icon: "", name: "Vector Displacement", description: "Bake vector displacement" },
];
pub const DISPLACEMENT_SPACE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "R_BAKE_SPACE_OBJECT", identifier: "OBJECT", icon: "", name: "Object", description: "Bake the displacement in object space" },
    EnumItem { value: 3, value_expr: "R_BAKE_SPACE_TANGENT", identifier: "TANGENT", icon: "", name: "Tangent", description: "Bake the displacement in tangent space" },
];
pub const STEREO3D_DISPLAY_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "S3D_DISPLAY_ANAGLYPH", identifier: "ANAGLYPH", icon: "", name: "Anaglyph", description: "Render views for left and right eyes as two differently filtered colors in a single image (anaglyph glasses are required)" },
    EnumItem { value: 1, value_expr: "S3D_DISPLAY_INTERLACE", identifier: "INTERLACE", icon: "", name: "Interlace", description: "Render views for left and right eyes interlaced in a single image (3D-ready monitor is required)" },
    EnumItem { value: 3, value_expr: "S3D_DISPLAY_SIDEBYSIDE", identifier: "SIDEBYSIDE", icon: "", name: "Side-by-Side", description: "Render views for left and right eyes side-by-side" },
    EnumItem { value: 4, value_expr: "S3D_DISPLAY_TOPBOTTOM", identifier: "TOPBOTTOM", icon: "", name: "Top-Bottom", description: "Render views for left and right eyes one above another" },
];
pub const JP2_CODEC_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_IMF_JP2_CODEC_JP2", identifier: "JP2", icon: "", name: "JP2", description: "" },
    EnumItem { value: 1, value_expr: "R_IMF_JP2_CODEC_J2K", identifier: "J2K", icon: "", name: "J2K", description: "" },
];
pub const TIFF_CODEC_ITEMS: &[EnumItem] = &[
    EnumItem { value: 3, value_expr: "R_IMF_TIFF_CODEC_NONE", identifier: "NONE", icon: "", name: "None", description: "" },
    EnumItem { value: 0, value_expr: "R_IMF_TIFF_CODEC_DEFLATE", identifier: "DEFLATE", icon: "", name: "Deflate", description: "" },
    EnumItem { value: 1, value_expr: "R_IMF_TIFF_CODEC_LZW", identifier: "LZW", icon: "", name: "LZW", description: "" },
    EnumItem { value: 2, value_expr: "R_IMF_TIFF_CODEC_PACKBITS", identifier: "PACKBITS", icon: "", name: "Pack Bits", description: "" },
];
pub const COLOR_MANAGEMENT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "R_IMF_COLOR_MANAGEMENT_FOLLOW_SCENE", identifier: "FOLLOW_SCENE", icon: "", name: "Follow Scene", description: "" },
    EnumItem { value: 1, value_expr: "R_IMF_COLOR_MANAGEMENT_OVERRIDE", identifier: "OVERRIDE", icon: "", name: "Override", description: "" },
];
pub const FFMPEG_FORMAT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "FFMPEG_MPEG4", identifier: "MPEG4", icon: "", name: "MPEG-4", description: "" },
    EnumItem { value: 9, value_expr: "FFMPEG_MKV", identifier: "MKV", icon: "", name: "Matroska", description: "" },
    EnumItem { value: 12, value_expr: "FFMPEG_WEBM", identifier: "WEBM", icon: "", name: "WebM", description: "" },
    EnumItem { value: 0, value_expr: "RNA_ENUM_ITEM_SEPR", identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 3, value_expr: "FFMPEG_AVI", identifier: "AVI", icon: "", name: "AVI", description: "" },
    EnumItem { value: 5, value_expr: "FFMPEG_DV", identifier: "DV", icon: "", name: "DV", description: "" },
    EnumItem { value: 8, value_expr: "FFMPEG_FLV", identifier: "FLASH", icon: "", name: "Flash", description: "" },
    EnumItem { value: 0, value_expr: "FFMPEG_MPEG1", identifier: "MPEG1", icon: "", name: "MPEG-1", description: "" },
    EnumItem { value: 1, value_expr: "FFMPEG_MPEG2", identifier: "MPEG2", icon: "", name: "MPEG-2", description: "" },
    EnumItem { value: 10, value_expr: "FFMPEG_OGG", identifier: "OGG", icon: "", name: "Ogg", description: "" },
    EnumItem { value: 4, value_expr: "FFMPEG_MOV", identifier: "QUICKTIME", icon: "", name: "QuickTime", description: "" },
];
pub const FFMPEG_CODEC_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "FFMPEG_CODEC_ID_NONE", identifier: "NONE", icon: "", name: "No Video", description: "Disables video output, for audio-only renders" },
    EnumItem { value: 226, value_expr: "FFMPEG_CODEC_ID_AV1", identifier: "AV1", icon: "", name: "AV1", description: "" },
    EnumItem { value: 27, value_expr: "FFMPEG_CODEC_ID_H264", identifier: "H264", icon: "", name: "H.264", description: "" },
    EnumItem { value: 173, value_expr: "FFMPEG_CODEC_ID_H265", identifier: "H265", icon: "", name: "H.265 / HEVC", description: "" },
    EnumItem { value: 167, value_expr: "FFMPEG_CODEC_ID_VP9", identifier: "WEBM", icon: "", name: "WebM / VP9", description: "" },
    EnumItem { value: 0, value_expr: "RNA_ENUM_ITEM_SEPR", identifier: "", icon: "", name: "", description: "" },
    EnumItem { value: 99, value_expr: "FFMPEG_CODEC_ID_DNXHD", identifier: "DNXHD", icon: "", name: "DNxHD", description: "" },
    EnumItem { value: 24, value_expr: "FFMPEG_CODEC_ID_DVVIDEO", identifier: "DV", icon: "", name: "DV", description: "" },
    EnumItem { value: 33, value_expr: "FFMPEG_CODEC_ID_FFV1", identifier: "FFV1", icon: "", name: "FFmpeg video codec #1", description: "" },
    EnumItem { value: 21, value_expr: "FFMPEG_CODEC_ID_FLV1", identifier: "FLASH", icon: "", name: "Flash Video", description: "" },
    EnumItem { value: 25, value_expr: "FFMPEG_CODEC_ID_HUFFYUV", identifier: "HUFFYUV", icon: "", name: "HuffYUV", description: "" },
    EnumItem { value: 1, value_expr: "FFMPEG_CODEC_ID_MPEG1VIDEO", identifier: "MPEG1", icon: "", name: "MPEG-1", description: "" },
    EnumItem { value: 2, value_expr: "FFMPEG_CODEC_ID_MPEG2VIDEO", identifier: "MPEG2", icon: "", name: "MPEG-2", description: "" },
    EnumItem { value: 12, value_expr: "FFMPEG_CODEC_ID_MPEG4", identifier: "MPEG4", icon: "", name: "MPEG-4 (divx)", description: "" },
    EnumItem { value: 61, value_expr: "FFMPEG_CODEC_ID_PNG", identifier: "PNG", icon: "", name: "PNG", description: "" },
    EnumItem { value: 147, value_expr: "FFMPEG_CODEC_ID_PRORES", identifier: "PRORES", icon: "", name: "ProRes", description: "" },
    EnumItem { value: 55, value_expr: "FFMPEG_CODEC_ID_QTRLE", identifier: "QTRLE", icon: "", name: "QuickTime Animation", description: "" },
    EnumItem { value: 30, value_expr: "FFMPEG_CODEC_ID_THEORA", identifier: "THEORA", icon: "", name: "Theora", description: "" },
];
pub const FFMPEG_PRESET_ITEMS: &[EnumItem] = &[
    EnumItem { value: 11, value_expr: "FFM_PRESET_BEST", identifier: "BEST", icon: "", name: "Slowest", description: "Recommended if you have lots of time and want the best compression efficiency" },
    EnumItem { value: 10, value_expr: "FFM_PRESET_GOOD", identifier: "GOOD", icon: "", name: "Good", description: "The default and recommended for most applications" },
    EnumItem { value: 12, value_expr: "FFM_PRESET_REALTIME", identifier: "REALTIME", icon: "", name: "Realtime", description: "Recommended for fast encoding" },
];
pub const FFMPEG_ENCODER_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "FFM_ENCODER_SOFTWARE", identifier: "SOFTWARE", icon: "", name: "Software", description: "Encode video on the CPU. This is usually slowest, but can be better quality or smaller file size" },
    EnumItem { value: 1, value_expr: "FFM_ENCODER_HARDWARE", identifier: "HARDWARE", icon: "", name: "Hardware", description: "Encode video using hardware acceleration when available. This is usually faster, but can result in lower quality or larger file size" },
];
pub const FFMPEG_PRORES_PROFILES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "FFM_PRORES_PROFILE_422_PROXY", identifier: "422_PROXY", icon: "", name: "ProRes 422 Proxy", description: "" },
    EnumItem { value: 1, value_expr: "FFM_PRORES_PROFILE_422_LT", identifier: "422_LT", icon: "", name: "ProRes 422 LT", description: "" },
    EnumItem { value: 2, value_expr: "FFM_PRORES_PROFILE_422_STD", identifier: "422_STD", icon: "", name: "ProRes 422", description: "" },
    EnumItem { value: 3, value_expr: "FFM_PRORES_PROFILE_422_HQ", identifier: "422_HQ", icon: "", name: "ProRes 422 HQ", description: "" },
    EnumItem { value: 4, value_expr: "FFM_PRORES_PROFILE_4444", identifier: "4444", icon: "", name: "ProRes 4444", description: "" },
    EnumItem { value: 5, value_expr: "FFM_PRORES_PROFILE_4444_XQ", identifier: "4444_XQ", icon: "", name: "ProRes 4444 XQ", description: "" },
];
pub const FFMPEG_CRF_ITEMS: &[EnumItem] = &[
    EnumItem { value: -1, value_expr: "FFM_CRF_NONE", identifier: "NONE", icon: "", name: "Constant Bitrate", description: "Configure constant bit rate, rather than constant output quality" },
    EnumItem { value: 0, value_expr: "FFM_CRF_LOSSLESS", identifier: "LOSSLESS", icon: "", name: "Lossless", description: "" },
    EnumItem { value: 17, value_expr: "FFM_CRF_PERC_LOSSLESS", identifier: "PERC_LOSSLESS", icon: "", name: "Perceptually Lossless", description: "" },
    EnumItem { value: 20, value_expr: "FFM_CRF_HIGH", identifier: "HIGH", icon: "", name: "High Quality", description: "" },
    EnumItem { value: 23, value_expr: "FFM_CRF_MEDIUM", identifier: "MEDIUM", icon: "", name: "Medium Quality", description: "" },
    EnumItem { value: 26, value_expr: "FFM_CRF_LOW", identifier: "LOW", icon: "", name: "Low Quality", description: "" },
    EnumItem { value: 29, value_expr: "FFM_CRF_VERYLOW", identifier: "VERYLOW", icon: "", name: "Very Low Quality", description: "" },
    EnumItem { value: 32, value_expr: "FFM_CRF_LOWEST", identifier: "LOWEST", icon: "", name: "Lowest Quality", description: "" },
    EnumItem { value: 128, value_expr: "FFM_CRF_CUSTOM", identifier: "CUSTOM", icon: "", name: "Custom Quality", description: "Set a custom Constant Rate Factor (CRF)." },
];
pub const FFMPEG_AUDIO_CODEC_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "FFMPEG_CODEC_ID_NONE", identifier: "NONE", icon: "", name: "No Audio", description: "Disables audio output, for video-only renders" },
    EnumItem { value: 86018, value_expr: "FFMPEG_CODEC_ID_AAC", identifier: "AAC", icon: "", name: "AAC", description: "" },
    EnumItem { value: 86019, value_expr: "FFMPEG_CODEC_ID_AC3", identifier: "AC3", icon: "", name: "AC3", description: "" },
    EnumItem { value: 86028, value_expr: "FFMPEG_CODEC_ID_FLAC", identifier: "FLAC", icon: "", name: "FLAC", description: "" },
    EnumItem { value: 86016, value_expr: "FFMPEG_CODEC_ID_MP2", identifier: "MP2", icon: "", name: "MP2", description: "" },
    EnumItem { value: 86017, value_expr: "FFMPEG_CODEC_ID_MP3", identifier: "MP3", icon: "", name: "MP3", description: "" },
    EnumItem { value: 86076, value_expr: "FFMPEG_CODEC_ID_OPUS", identifier: "OPUS", icon: "", name: "Opus", description: "" },
    EnumItem { value: 65536, value_expr: "FFMPEG_CODEC_ID_PCM_S16LE", identifier: "PCM", icon: "", name: "PCM", description: "" },
    EnumItem { value: 86021, value_expr: "FFMPEG_CODEC_ID_VORBIS", identifier: "VORBIS", icon: "", name: "Vorbis", description: "" },
];
pub const AUDIO_CHANNEL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "FFM_CHANNELS_MONO", identifier: "MONO", icon: "", name: "Mono", description: "Set audio channels to mono" },
    EnumItem { value: 2, value_expr: "FFM_CHANNELS_STEREO", identifier: "STEREO", icon: "", name: "Stereo", description: "Set audio channels to stereo" },
    EnumItem { value: 4, value_expr: "FFM_CHANNELS_SURROUND4", identifier: "SURROUND4", icon: "", name: "4 Channels", description: "Set audio channels to 4 channels" },
    EnumItem { value: 6, value_expr: "FFM_CHANNELS_SURROUND51", identifier: "SURROUND51", icon: "", name: "5.1 Surround", description: "Set audio channels to 5.1 surround sound" },
    EnumItem { value: 8, value_expr: "FFM_CHANNELS_SURROUND71", identifier: "SURROUND71", icon: "", name: "7.1 Surround", description: "Set audio channels to 7.1 surround sound" },
];
pub const PIXEL_SIZE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "AUTO", icon: "", name: "Automatic", description: "Automatic pixel size, depends on the user interface scale" },
    EnumItem { value: 1, value_expr: "1", identifier: "1", icon: "", name: "1", description: "Render at full resolution" },
    EnumItem { value: 2, value_expr: "2", identifier: "2", icon: "", name: "2", description: "Render at 50% resolution" },
    EnumItem { value: 4, value_expr: "4", identifier: "4", icon: "", name: "4", description: "Render at 25% resolution" },
    EnumItem { value: 8, value_expr: "8", identifier: "8", icon: "", name: "8", description: "Render at 12.5% resolution" },
];
pub const ANISOTROPIC_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "1", identifier: "FILTER_0", icon: "", name: "Off", description: "Turn off anisotropic filtering" },
    EnumItem { value: 2, value_expr: "2", identifier: "FILTER_2", icon: "", name: "2", description: "Use 2 samples for anisotropic filtering" },
    EnumItem { value: 4, value_expr: "4", identifier: "FILTER_4", icon: "", name: "4", description: "Use 4 samples for anisotropic filtering" },
    EnumItem { value: 8, value_expr: "8", identifier: "FILTER_8", icon: "", name: "8", description: "Use 8 samples for anisotropic filtering" },
    EnumItem { value: 16, value_expr: "16", identifier: "FILTER_16", icon: "", name: "16", description: "Use 16 samples for anisotropic filtering" },
];
pub const THREADS_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "AUTO", icon: "", name: "Auto-Detect", description: "Automatically determine the number of threads, based on CPUs" },
    EnumItem { value: 524288, value_expr: "R_FIXED_THREADS", identifier: "FIXED", icon: "", name: "Fixed", description: "Manually determine the number of threads" },
];
pub const ENGINE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "BLENDER_EEVEE", icon: "", name: "EEVEE", description: "" },
];
pub const FREESTYLE_THICKNESS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "R_LINE_THICKNESS_ABSOLUTE", identifier: "ABSOLUTE", icon: "", name: "Absolute", description: "Specify unit line thickness in pixels" },
    EnumItem { value: 2, value_expr: "R_LINE_THICKNESS_RELATIVE", identifier: "RELATIVE", icon: "", name: "Relative", description: "Unit line thickness is scaled by the proportion of the present vertical image resolution to 480 pixels" },
];
pub const VIEWS_FORMAT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_VIEWS_FORMAT_STEREO_3D", identifier: "STEREO_3D", icon: "", name: "Stereo 3D", description: "Single stereo camera system, adjust the stereo settings in the camera panel" },
    EnumItem { value: 1, value_expr: "SCE_VIEWS_FORMAT_MULTIVIEW", identifier: "MULTIVIEW", icon: "", name: "Multi-View", description: "Multi camera system, adjust the cameras individually" },
];
pub const MOTION_BLUR_POSITION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "SCE_MB_START", identifier: "START", icon: "", name: "Start on Frame", description: "The shutter opens at the current frame" },
    EnumItem { value: 0, value_expr: "SCE_MB_CENTER", identifier: "CENTER", icon: "", name: "Center on Frame", description: "The shutter is open during the current frame" },
    EnumItem { value: 2, value_expr: "SCE_MB_END", identifier: "END", icon: "", name: "End on Frame", description: "The shutter closes at the current frame" },
];
pub const HAIR_SHAPE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_HAIR_SHAPE_STRAND", identifier: "STRAND", icon: "", name: "Strand", description: "" },
    EnumItem { value: 1, value_expr: "SCE_HAIR_SHAPE_STRIP", identifier: "STRIP", icon: "", name: "Strip", description: "" },
    EnumItem { value: 2, value_expr: "SCE_HAIR_SHAPE_CYLINDER", identifier: "CYLINDER", icon: "", name: "Cylinder", description: "" },
];
pub const META_INPUT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "SCENE", icon: "", name: "Scene", description: "Use metadata from the current scene" },
    EnumItem { value: 4096, value_expr: "R_STAMP_STRIPMETA", identifier: "STRIPS", icon: "", name: "Sequencer Strips", description: "Use metadata from the strips in the sequencer" },
];
pub const COMPOSITOR_DEVICE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_COMPOSITOR_DEVICE_CPU", identifier: "CPU", icon: "", name: "CPU", description: "" },
    EnumItem { value: 1, value_expr: "SCE_COMPOSITOR_DEVICE_GPU", identifier: "GPU", icon: "", name: "GPU", description: "" },
];
pub const COMPOSITOR_PRECISION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_COMPOSITOR_PRECISION_AUTO", identifier: "AUTO", icon: "", name: "Auto", description: "Full precision for final renders, half precision otherwise" },
    EnumItem { value: 1, value_expr: "SCE_COMPOSITOR_PRECISION_FULL", identifier: "FULL", icon: "", name: "Full", description: "Full precision" },
];
pub const COMPOSITOR_DENOISE_DEVICE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_COMPOSITOR_DENOISE_DEVICE_AUTO", identifier: "AUTO", icon: "", name: "Auto", description: "Use the same device used by the compositor to process the denoise node" },
    EnumItem { value: 1, value_expr: "SCE_COMPOSITOR_DENOISE_DEVICE_CPU", identifier: "CPU", icon: "", name: "CPU", description: "Use the CPU to process the denoise node" },
    EnumItem { value: 2, value_expr: "SCE_COMPOSITOR_DENOISE_DEVICE_GPU", identifier: "GPU", icon: "", name: "GPU", description: "Use the GPU to process the denoise node if available, otherwise fallback to CPU" },
];
pub const COMPOSITOR_DENOISE_QUALITY_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_COMPOSITOR_DENOISE_HIGH", identifier: "HIGH", icon: "", name: "High", description: "High quality" },
    EnumItem { value: 1, value_expr: "SCE_COMPOSITOR_DENOISE_BALANCED", identifier: "BALANCED", icon: "", name: "Balanced", description: "Balanced between performance and quality" },
    EnumItem { value: 2, value_expr: "SCE_COMPOSITOR_DENOISE_FAST", identifier: "FAST", icon: "", name: "Fast", description: "High performance" },
];
pub const EEVEE_SHADOW_SIZE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 128, value_expr: "128", identifier: "128", icon: "", name: "128 px", description: "" },
    EnumItem { value: 256, value_expr: "256", identifier: "256", icon: "", name: "256 px", description: "" },
    EnumItem { value: 512, value_expr: "512", identifier: "512", icon: "", name: "512 px", description: "" },
    EnumItem { value: 1024, value_expr: "1024", identifier: "1024", icon: "", name: "1024 px", description: "" },
    EnumItem { value: 2048, value_expr: "2048", identifier: "2048", icon: "", name: "2048 px", description: "" },
    EnumItem { value: 4096, value_expr: "4096", identifier: "4096", icon: "", name: "4096 px", description: "" },
];
pub const EEVEE_POOL_SIZE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 16, value_expr: "16", identifier: "16", icon: "", name: "16 MB", description: "" },
    EnumItem { value: 32, value_expr: "32", identifier: "32", icon: "", name: "32 MB", description: "" },
    EnumItem { value: 64, value_expr: "64", identifier: "64", icon: "", name: "64 MB", description: "" },
    EnumItem { value: 128, value_expr: "128", identifier: "128", icon: "", name: "128 MB", description: "" },
    EnumItem { value: 256, value_expr: "256", identifier: "256", icon: "", name: "256 MB", description: "" },
    EnumItem { value: 512, value_expr: "512", identifier: "512", icon: "", name: "512 MB", description: "" },
    EnumItem { value: 1024, value_expr: "1024", identifier: "1024", icon: "", name: "1 GB", description: "" },
];
pub const EEVEE_SHADOW_POOL_SIZE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 16, value_expr: "16", identifier: "16", icon: "", name: "16 MB", description: "" },
    EnumItem { value: 32, value_expr: "32", identifier: "32", icon: "", name: "32 MB", description: "" },
    EnumItem { value: 64, value_expr: "64", identifier: "64", icon: "", name: "64 MB", description: "" },
    EnumItem { value: 128, value_expr: "128", identifier: "128", icon: "", name: "128 MB", description: "" },
    EnumItem { value: 256, value_expr: "256", identifier: "256", icon: "", name: "256 MB", description: "" },
    EnumItem { value: 512, value_expr: "512", identifier: "512", icon: "", name: "512 MB", description: "" },
    EnumItem { value: 1024, value_expr: "1024", identifier: "1024", icon: "", name: "1 GB", description: "" },
    EnumItem { value: 1536, value_expr: "1536", identifier: "1536", icon: "", name: "1.5 GB", description: "" },
    EnumItem { value: 2048, value_expr: "2048", identifier: "2048", icon: "", name: "2 GB", description: "" },
];
pub const EEVEE_GI_VISIBILITY_SIZE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 8, value_expr: "8", identifier: "8", icon: "", name: "8 px", description: "" },
    EnumItem { value: 16, value_expr: "16", identifier: "16", icon: "", name: "16 px", description: "" },
    EnumItem { value: 32, value_expr: "32", identifier: "32", icon: "", name: "32 px", description: "" },
    EnumItem { value: 64, value_expr: "64", identifier: "64", icon: "", name: "64 px", description: "" },
];
pub const RAY_TRACING_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "RAYTRACE_EEVEE_METHOD_PROBE", identifier: "PROBE", icon: "", name: "Light Probe", description: "Use light probes to find scene intersection" },
    EnumItem { value: 1, value_expr: "RAYTRACE_EEVEE_METHOD_SCREEN", identifier: "SCREEN", icon: "", name: "Screen-Trace", description: "Raytrace against the depth buffer. Fallback to light probes for invalid rays." },
];
pub const FAST_GI_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "FAST_GI_AO_ONLY", identifier: "AMBIENT_OCCLUSION_ONLY", icon: "", name: "Ambient Occlusion", description: "Use ambient occlusion instead of full global illumination" },
    EnumItem { value: 0, value_expr: "FAST_GI_FULL", identifier: "GLOBAL_ILLUMINATION", icon: "", name: "Global Illumination", description: "Compute global illumination taking into account light bouncing off surrounding objects" },
];
pub const HYDRA_EXPORT_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_HYDRA_EXPORT_HYDRA", identifier: "HYDRA", icon: "", name: "Hydra", description: "Fast interactive editing through native Hydra integration" },
    EnumItem { value: 1, value_expr: "SCE_HYDRA_EXPORT_USD", identifier: "USD", icon: "", name: "USD", description: "Export scene through USD file, for accurate comparison with USD file export" },
];
pub const AUDIO_DISTANCE_MODEL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "", name: "None", description: "No distance attenuation" },
    EnumItem { value: 1, value_expr: "1", identifier: "INVERSE", icon: "", name: "Inverse", description: "Inverse distance model" },
    EnumItem { value: 2, value_expr: "2", identifier: "INVERSE_CLAMPED", icon: "", name: "Inverse Clamped", description: "Inverse distance model with clamping" },
    EnumItem { value: 3, value_expr: "3", identifier: "LINEAR", icon: "", name: "Linear", description: "Linear distance model" },
    EnumItem { value: 4, value_expr: "4", identifier: "LINEAR_CLAMPED", icon: "", name: "Linear Clamped", description: "Linear distance model with clamping" },
    EnumItem { value: 5, value_expr: "5", identifier: "EXPONENT", icon: "", name: "Exponential", description: "Exponential distance model" },
    EnumItem { value: 6, value_expr: "6", identifier: "EXPONENT_CLAMPED", icon: "", name: "Exponential Clamped", description: "Exponential distance model with clamping" },
];
pub const SYNC_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "", name: "Play Every Frame", description: "Do not sync, play every frame" },
    EnumItem { value: 8, value_expr: "SCE_FRAME_DROP", identifier: "FRAME_DROP", icon: "", name: "Frame Dropping", description: "Drop frames if playback is too slow" },
    EnumItem { value: 2, value_expr: "AUDIO_SYNC", identifier: "AUDIO_SYNC", icon: "", name: "Sync to Audio", description: "Sync to audio playback, dropping frames" },
];
pub const PLAYBACK_LOOP_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_LOOP_MODE_INFINITE", identifier: "INFINITE", icon: "", name: "Infinite", description: "After the last frame, jump back to the first and keep playing, infinitely" },
    EnumItem { value: 1, value_expr: "SCE_LOOP_MODE_STOP_END_FRAME", identifier: "STOP_END_FRAME", icon: "", name: "Stop at End Frame", description: "Stop playback at the last frame, without looping" },
    EnumItem { value: 2, value_expr: "SCE_LOOP_MODE_STOP_START_FRAME", identifier: "STOP_START_FRAME", icon: "", name: "Stop at Start Frame", description: "After the last frame, jump back to the first and stop playback" },
    EnumItem { value: 3, value_expr: "SCE_LOOP_MODE_RESTORE", identifier: "RESTORE", icon: "", name: "Restore Frame", description: "After the last frame, stop at the frame the playback started from" },
    EnumItem { value: 4, value_expr: "SCE_LOOP_MODE_BOUNCE", identifier: "BOUNCE", icon: "", name: "Bounce", description: "At the last frame, reverse playback" },
];
pub const TIME_JUMP_UNIT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SCE_TIME_JUMP_FRAME", identifier: "FRAME", icon: "", name: "Frame", description: "Jump by frames" },
    EnumItem { value: 1, value_expr: "SCE_TIME_JUMP_SECOND", identifier: "SECOND", icon: "", name: "Second", description: "Jump by seconds" },
];

pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("rna_enum_exr_codec_items_data", RNA_ENUM_EXR_CODEC_ITEMS_DATA),
    ("rna_enum_snap_source_items_data", RNA_ENUM_SNAP_SOURCE_ITEMS_DATA),
    ("rna_enum_proportional_falloff_items_data", RNA_ENUM_PROPORTIONAL_FALLOFF_ITEMS_DATA),
    ("rna_enum_proportional_falloff_curve_only_items_data", RNA_ENUM_PROPORTIONAL_FALLOFF_CURVE_ONLY_ITEMS_DATA),
    ("rna_enum_mesh_select_mode_items_data", RNA_ENUM_MESH_SELECT_MODE_ITEMS_DATA),
    ("rna_enum_mesh_select_mode_uv_items_data", RNA_ENUM_MESH_SELECT_MODE_UV_ITEMS_DATA),
    ("rna_enum_snap_element_items_data", RNA_ENUM_SNAP_ELEMENT_ITEMS_DATA),
    ("rna_enum_snap_element_base_items", RNA_ENUM_SNAP_ELEMENT_BASE_ITEMS),
    ("rna_enum_snap_animation_element_items_data", RNA_ENUM_SNAP_ANIMATION_ELEMENT_ITEMS_DATA),
    ("snap_uv_element_items", SNAP_UV_ELEMENT_ITEMS),
    ("rna_enum_snap_playhead_element_items", RNA_ENUM_SNAP_PLAYHEAD_ELEMENT_ITEMS),
    ("rna_enum_scene_display_aa_methods", RNA_ENUM_SCENE_DISPLAY_AA_METHODS),
    ("rna_enum_curve_fit_method_items_data", RNA_ENUM_CURVE_FIT_METHOD_ITEMS_DATA),
    ("rna_enum_media_type_all_items", RNA_ENUM_MEDIA_TYPE_ALL_ITEMS),
    ("rna_enum_media_type_image_items", RNA_ENUM_MEDIA_TYPE_IMAGE_ITEMS),
    ("image_type_items", IMAGE_TYPE_ITEMS),
    ("multi_layer_image_type_items", MULTI_LAYER_IMAGE_TYPE_ITEMS),
    ("video_image_type_items", VIDEO_IMAGE_TYPE_ITEMS),
    ("rna_enum_image_type_all_items_data", RNA_ENUM_IMAGE_TYPE_ALL_ITEMS_DATA),
    ("rna_enum_image_color_mode_items_data", RNA_ENUM_IMAGE_COLOR_MODE_ITEMS_DATA),
    ("rna_enum_image_color_depth_items_data", RNA_ENUM_IMAGE_COLOR_DEPTH_ITEMS_DATA),
    ("rna_enum_normal_space_items_data", RNA_ENUM_NORMAL_SPACE_ITEMS_DATA),
    ("rna_enum_normal_swizzle_items_data", RNA_ENUM_NORMAL_SWIZZLE_ITEMS_DATA),
    ("rna_enum_bake_margin_type_items_data", RNA_ENUM_BAKE_MARGIN_TYPE_ITEMS_DATA),
    ("rna_enum_bake_target_items_data", RNA_ENUM_BAKE_TARGET_ITEMS_DATA),
    ("rna_enum_bake_save_mode_items_data", RNA_ENUM_BAKE_SAVE_MODE_ITEMS_DATA),
    ("rna_enum_bake_view_from_items", RNA_ENUM_BAKE_VIEW_FROM_ITEMS),
    ("rna_enum_views_format_items_data", RNA_ENUM_VIEWS_FORMAT_ITEMS_DATA),
    ("rna_enum_views_format_multilayer_items_data", RNA_ENUM_VIEWS_FORMAT_MULTILAYER_ITEMS_DATA),
    ("rna_enum_views_format_multiview_items_data", RNA_ENUM_VIEWS_FORMAT_MULTIVIEW_ITEMS_DATA),
    ("rna_enum_stereo3d_display_items_data", RNA_ENUM_STEREO3D_DISPLAY_ITEMS_DATA),
    ("rna_enum_stereo3d_anaglyph_type_items_data", RNA_ENUM_STEREO3D_ANAGLYPH_TYPE_ITEMS_DATA),
    ("rna_enum_stereo3d_interlace_type_items_data", RNA_ENUM_STEREO3D_INTERLACE_TYPE_ITEMS_DATA),
    ("rna_enum_bake_pass_filter_type_items_data", RNA_ENUM_BAKE_PASS_FILTER_TYPE_ITEMS_DATA),
    ("rna_enum_view_layer_aov_type_items", RNA_ENUM_VIEW_LAYER_AOV_TYPE_ITEMS),
    ("rna_enum_transform_pivot_full_items_data", RNA_ENUM_TRANSFORM_PIVOT_FULL_ITEMS_DATA),
    ("rna_enum_transform_orientation_items_data", RNA_ENUM_TRANSFORM_ORIENTATION_ITEMS_DATA),
    ("plane_depth_items", PLANE_DEPTH_ITEMS),
    ("plane_orientation_items", PLANE_ORIENTATION_ITEMS),
    ("snap_to_items", SNAP_TO_ITEMS),
    ("rna_enum_grease_pencil_selectmode_items_data", RNA_ENUM_GREASE_PENCIL_SELECTMODE_ITEMS_DATA),
    ("eevee_resolution_scale_items", EEVEE_RESOLUTION_SCALE_ITEMS),
    ("auto_key_items", AUTO_KEY_ITEMS),
    ("draw_groupuser_items", DRAW_GROUPUSER_ITEMS),
    ("vertex_group_select_items", VERTEX_GROUP_SELECT_ITEMS),
    ("gpencil_stroke_placement_items", GPENCIL_STROKE_PLACEMENT_ITEMS),
    ("gpencil_stroke_snap_items", GPENCIL_STROKE_SNAP_ITEMS),
    ("annotation_stroke_placement_view2d_items", ANNOTATION_STROKE_PLACEMENT_VIEW2D_ITEMS),
    ("annotation_stroke_placement_view3d_items", ANNOTATION_STROKE_PLACEMENT_VIEW3D_ITEMS),
    ("uv_sticky_mode_items", UV_STICKY_MODE_ITEMS),
    ("workspace_tool_items", WORKSPACE_TOOL_ITEMS),
    ("pivot_points", PIVOT_POINTS),
    ("curve_type_items", CURVE_TYPE_ITEMS),
    ("depth_mode_items", DEPTH_MODE_ITEMS),
    ("surface_plane_items", SURFACE_PLANE_ITEMS),
    ("stat_type", STAT_TYPE),
    ("unit_systems", UNIT_SYSTEMS),
    ("rotation_units", ROTATION_UNITS),
    ("edge_type_negation_items", EDGE_TYPE_NEGATION_ITEMS),
    ("edge_type_combination_items", EDGE_TYPE_COMBINATION_ITEMS),
    ("collection_negation_items", COLLECTION_NEGATION_ITEMS),
    ("face_mark_negation_items", FACE_MARK_NEGATION_ITEMS),
    ("face_mark_condition_items", FACE_MARK_CONDITION_ITEMS),
    ("freestyle_ui_mode_items", FREESTYLE_UI_MODE_ITEMS),
    ("visibility_items", VISIBILITY_ITEMS),
    ("bake_type_items", BAKE_TYPE_ITEMS),
    ("displacement_space_items", DISPLACEMENT_SPACE_ITEMS),
    ("stereo3d_display_items", STEREO3D_DISPLAY_ITEMS),
    ("jp2_codec_items", JP2_CODEC_ITEMS),
    ("tiff_codec_items", TIFF_CODEC_ITEMS),
    ("color_management_items", COLOR_MANAGEMENT_ITEMS),
    ("ffmpeg_format_items", FFMPEG_FORMAT_ITEMS),
    ("ffmpeg_codec_items", FFMPEG_CODEC_ITEMS),
    ("ffmpeg_preset_items", FFMPEG_PRESET_ITEMS),
    ("ffmpeg_encoder_items", FFMPEG_ENCODER_ITEMS),
    ("ffmpeg_prores_profiles_items", FFMPEG_PRORES_PROFILES_ITEMS),
    ("ffmpeg_crf_items", FFMPEG_CRF_ITEMS),
    ("ffmpeg_audio_codec_items", FFMPEG_AUDIO_CODEC_ITEMS),
    ("audio_channel_items", AUDIO_CHANNEL_ITEMS),
    ("pixel_size_items", PIXEL_SIZE_ITEMS),
    ("anisotropic_items", ANISOTROPIC_ITEMS),
    ("threads_mode_items", THREADS_MODE_ITEMS),
    ("engine_items", ENGINE_ITEMS),
    ("freestyle_thickness_items", FREESTYLE_THICKNESS_ITEMS),
    ("views_format_items", VIEWS_FORMAT_ITEMS),
    ("motion_blur_position_items", MOTION_BLUR_POSITION_ITEMS),
    ("hair_shape_type_items", HAIR_SHAPE_TYPE_ITEMS),
    ("meta_input_items", META_INPUT_ITEMS),
    ("compositor_device_items", COMPOSITOR_DEVICE_ITEMS),
    ("compositor_precision_items", COMPOSITOR_PRECISION_ITEMS),
    ("compositor_denoise_device_items", COMPOSITOR_DENOISE_DEVICE_ITEMS),
    ("compositor_denoise_quality_items", COMPOSITOR_DENOISE_QUALITY_ITEMS),
    ("eevee_shadow_size_items", EEVEE_SHADOW_SIZE_ITEMS),
    ("eevee_pool_size_items", EEVEE_POOL_SIZE_ITEMS),
    ("eevee_shadow_pool_size_items", EEVEE_SHADOW_POOL_SIZE_ITEMS),
    ("eevee_gi_visibility_size_items", EEVEE_GI_VISIBILITY_SIZE_ITEMS),
    ("ray_tracing_method_items", RAY_TRACING_METHOD_ITEMS),
    ("fast_gi_method_items", FAST_GI_METHOD_ITEMS),
    ("hydra_export_method_items", HYDRA_EXPORT_METHOD_ITEMS),
    ("audio_distance_model_items", AUDIO_DISTANCE_MODEL_ITEMS),
    ("sync_mode_items", SYNC_MODE_ITEMS),
    ("playback_loop_mode_items", PLAYBACK_LOOP_MODE_ITEMS),
    ("time_jump_unit_items", TIME_JUMP_UNIT_ITEMS),
];

/// Span aliases used by `.items(...)` in the original, mapped to their table.
pub const ENUM_ALIASES: &[(&str, &str)] = &[
    ("rna_enum_bake_margin_type_items", "rna_enum_bake_margin_type_items_data"),
    ("rna_enum_bake_pass_filter_type_items", "rna_enum_bake_pass_filter_type_items_data"),
    ("rna_enum_bake_save_mode_items", "rna_enum_bake_save_mode_items_data"),
    ("rna_enum_bake_target_items", "rna_enum_bake_target_items_data"),
    ("rna_enum_curve_fit_method_items", "rna_enum_curve_fit_method_items_data"),
    ("rna_enum_exr_codec_items", "rna_enum_exr_codec_items_data"),
    ("rna_enum_grease_pencil_selectmode_items", "rna_enum_grease_pencil_selectmode_items_data"),
    ("rna_enum_image_color_depth_items", "rna_enum_image_color_depth_items_data"),
    ("rna_enum_image_color_mode_items", "rna_enum_image_color_mode_items_data"),
    ("rna_enum_image_type_all_items", "rna_enum_image_type_all_items_data"),
    ("rna_enum_mesh_select_mode_items", "rna_enum_mesh_select_mode_items_data"),
    ("rna_enum_mesh_select_mode_uv_items", "rna_enum_mesh_select_mode_uv_items_data"),
    ("rna_enum_normal_space_items", "rna_enum_normal_space_items_data"),
    ("rna_enum_normal_swizzle_items", "rna_enum_normal_swizzle_items_data"),
    ("rna_enum_proportional_falloff_curve_only_items", "rna_enum_proportional_falloff_curve_only_items_data"),
    ("rna_enum_proportional_falloff_items", "rna_enum_proportional_falloff_items_data"),
    ("rna_enum_snap_animation_element_items", "rna_enum_snap_animation_element_items_data"),
    ("rna_enum_snap_element_individual_items", "rna_enum_snap_element_items_data[last2]"),
    ("rna_enum_snap_element_items", "rna_enum_snap_element_items_data"),
    ("rna_enum_snap_source_items", "rna_enum_snap_source_items_data"),
    ("rna_enum_stereo3d_anaglyph_type_items", "rna_enum_stereo3d_anaglyph_type_items_data"),
    ("rna_enum_stereo3d_display_items", "rna_enum_stereo3d_display_items_data"),
    ("rna_enum_stereo3d_interlace_type_items", "rna_enum_stereo3d_interlace_type_items_data"),
    ("rna_enum_transform_orientation_items", "rna_enum_transform_orientation_items_data"),
    ("rna_enum_transform_pivot_full_items", "rna_enum_transform_pivot_full_items_data"),
    ("rna_enum_views_format_items", "rna_enum_views_format_items_data"),
    ("rna_enum_views_format_multilayer_items", "rna_enum_views_format_multilayer_items_data"),
    ("rna_enum_views_format_multiview_items", "rna_enum_views_format_multiview_items_data"),
];

// ---- Struct / property / function definitions ----

pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "GPencilInterpolateSettings", base: "", label: "Grease Pencil Interpolate Settings", description: "Settings for Grease Pencil interpolation tools", sdna: "GP_Interpolate_Settings", path_func: "",
        modifiers: &["sdna(\"GP_Interpolate_Settings\")", "label(\"Grease Pencil Interpolate Settings\")", "description(\"Settings for Grease Pencil interpolation tools\")", "undo(false)"],
        properties: &[
            PropertyDef { identifier: "interpolation_curve", kind: "pointer", subtype: "", array_dims: "", label: "Interpolation Curve", description: "Custom curve to control 'sequence' interpolation between Grease Pencil frames", sdna: "custom_ipo", sdna_flag: "", struct_type: "CurveMapping", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"custom_ipo\")", "struct_type(\"CurveMapping\")", "label(\"Interpolation Curve\")", "description(\"Custom curve to control 'sequence' interpolation between Grease Pencil frames\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "TransformOrientation", base: "", label: "", description: "", sdna: "", path_func: "",
        modifiers: &[],
        properties: &[
            PropertyDef { identifier: "matrix", kind: "float_array", subtype: "PROP_MATRIX", array_dims: "{3, 3}", label: "", description: "", sdna: "mat", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TRANSFORM"], modifiers: &["sdna(\"mat\")", "update(NC_SCENE | ND_TRANSFORM)"] },
            PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "Name", description: "Name of the custom transform orientation", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TRANSFORM"], modifiers: &["name_property()", "label(\"Name\")", "description(\"Name of the custom transform orientation\")", "update(NC_SCENE | ND_TRANSFORM)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "TransformOrientationSlot", base: "", label: "Orientation Slot", description: "", sdna: "TransformOrientationSlot", path_func: "rna_TransformOrientationSlot_path",
        modifiers: &["sdna(\"TransformOrientationSlot\")", "path_func(\"rna_TransformOrientationSlot_path\")", "label(\"Orientation Slot\")"],
        properties: &[
            PropertyDef { identifier: "type", kind: "enum", subtype: "", array_dims: "", label: "Orientation", description: "Transformation orientation", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_transform_orientation_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_TransformOrientationSlot_type_get", "rna_TransformOrientationSlot_type_set", "rna_TransformOrientation_with_scene_itemf"], updates: &["NC_SCENE | ND_TRANSFORM"], modifiers: &["items(rna_enum_transform_orientation_items)", "funcs(\"rna_TransformOrientationSlot_type_get\",\n             \"rna_TransformOrientationSlot_type_set\",\n             \"rna_TransformOrientation_with_scene_itemf\")", "label(\"Orientation\")", "description(\"Transformation orientation\")", "update(NC_SCENE | ND_TRANSFORM)"] },
            PropertyDef { identifier: "custom_orientation", kind: "pointer", subtype: "", array_dims: "", label: "Current Transform Orientation", description: "", sdna: "", sdna_flag: "", struct_type: "TransformOrientation", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_TransformOrientationSlot_get"], updates: &[], modifiers: &["struct_type(\"TransformOrientation\")", "funcs(\"rna_TransformOrientationSlot_get\")", "label(\"Current Transform Orientation\")"] },
            PropertyDef { identifier: "use", kind: "bool", subtype: "", array_dims: "", label: "Use", description: "Use scene orientation instead of a custom setting", sdna: "flag", sdna_flag: "SELECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"flag\", SELECT)", "label(\"Use\")", "description(\"Use scene orientation instead of a custom setting\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "View3DCursor", base: "", label: "3D Cursor", description: "", sdna: "View3DCursor", path_func: "rna_View3DCursor_path",
        modifiers: &["sdna(\"View3DCursor\")", "path_func(\"rna_View3DCursor_path\")", "label(\"3D Cursor\")", "icon(ICON_CURSOR)", "undo(false)"],
        properties: &[
            PropertyDef { identifier: "location", kind: "float_array", subtype: "PROP_XYZ_LENGTH", array_dims: "3", label: "Location", description: "", sdna: "location", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (Some(-10000.0_f64), Some(10000.0_f64)), default_value: "", step: None, precision: Some(4_i32), funcs: &[], updates: &["NC_WINDOW"], modifiers: &["animatable(false)", "sdna(\"location\")", "label(\"Location\")", "soft_range(-10000.0, 10000.0)", "precision(4)", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "rotation_quaternion", kind: "float_array", subtype: "PROP_QUATERNION", array_dims: "4", label: "Quaternion Rotation", description: "Rotation in quaternions (keep normalized)", sdna: "rotation_quaternion", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_WINDOW"], modifiers: &["animatable(false)", "sdna(\"rotation_quaternion\")", "label(\"Quaternion Rotation\")", "description(\"Rotation in quaternions (keep normalized)\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "rotation_axis_angle", kind: "float_array", subtype: "PROP_AXISANGLE", array_dims: "4", label: "Axis-Angle Rotation", description: "Angle of Rotation for Axis-Angle rotation representation", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "rna_default_axis_angle", step: None, precision: None, funcs: &["rna_View3DCursor_rotation_axis_angle_get", "rna_View3DCursor_rotation_axis_angle_set"], updates: &["NC_WINDOW"], modifiers: &["animatable(false)", "funcs(\"rna_View3DCursor_rotation_axis_angle_get\",\n             \"rna_View3DCursor_rotation_axis_angle_set\")", "default_value(rna_default_axis_angle)", "label(\"Axis-Angle Rotation\")", "description(\"Angle of Rotation for Axis-Angle rotation representation\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "rotation_euler", kind: "float_array", subtype: "PROP_EULER", array_dims: "3", label: "Euler Rotation", description: "3D rotation", sdna: "rotation_euler", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (Some(-3.4028235e+38_f64), Some(3.4028235e+38_f64)), default_value: "", step: Some(100.0_f64), precision: None, funcs: &[], updates: &["NC_WINDOW"], modifiers: &["animatable(false)", "sdna(\"rotation_euler\")", "label(\"Euler Rotation\")", "description(\"3D rotation\")", "soft_range(-FLT_MAX, FLT_MAX)", "step(100)", "precision(RNA_TRANSLATION_PREC_DEFAULT)", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "rotation_mode", kind: "enum", subtype: "", array_dims: "", label: "Rotation Mode", description: "The kind of rotation to apply, values from other rotation modes are not used", sdna: "rotation_mode", sdna_flag: "", struct_type: "", items: "rna_enum_object_rotation_mode_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_View3DCursor_rotation_mode_set"], updates: &["NC_WINDOW"], modifiers: &["animatable(false)", "sdna(\"rotation_mode\")", "items(rna_enum_object_rotation_mode_items)", "funcs(nullptr, \"rna_View3DCursor_rotation_mode_set\")", "label(\"Rotation Mode\")", "description(\"The kind of rotation to apply, values from other rotation modes are not used\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "matrix", kind: "float_array", subtype: "PROP_MATRIX", array_dims: "{4, 4}", label: "Transform Matrix", description: "Matrix combining location and rotation of the cursor", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_View3DCursor_matrix_get", "rna_View3DCursor_matrix_set"], updates: &["NC_WINDOW"], modifiers: &["py_copy()", "label(\"Transform Matrix\")", "description(\"Matrix combining location and rotation of the cursor\")", "funcs(\"rna_View3DCursor_matrix_get\", \"rna_View3DCursor_matrix_set\")", "update(NC_WINDOW)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ToolSettings", base: "", label: "Tool Settings", description: "", sdna: "", path_func: "rna_ToolSettings_path",
        modifiers: &["path_func(\"rna_ToolSettings_path\")", "label(\"Tool Settings\")", "undo(false)"],
        properties: &[
            PropertyDef { identifier: "sculpt", kind: "pointer", subtype: "", array_dims: "", label: "Sculpt", description: "", sdna: "", sdna_flag: "", struct_type: "Sculpt", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"Sculpt\")", "label(\"Sculpt\")"] },
            PropertyDef { identifier: "curves_sculpt", kind: "pointer", subtype: "", array_dims: "", label: "Curves Sculpt", description: "", sdna: "", sdna_flag: "", struct_type: "CurvesSculpt", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"CurvesSculpt\")", "label(\"Curves Sculpt\")"] },
            PropertyDef { identifier: "use_auto_normalize", kind: "bool", subtype: "", array_dims: "", label: "Weight Paint Auto-Normalize", description: "Ensure all bone-deforming vertex groups add up to 1.0 while weight painting or assigning to vertices", sdna: "auto_normalize", sdna_flag: "1", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_update_active_object_data\""], modifiers: &["context_update()", "deg_sync_only()", "sdna(\"auto_normalize\", 1)", "label(\"Weight Paint Auto-Normalize\")", "description(\"Ensure all bone-deforming vertex groups add up \"\n          \"to 1.0 while weight painting or assigning to vertices\")", "update(\"rna_Scene_update_active_object_data\")"] },
            PropertyDef { identifier: "use_lock_relative", kind: "bool", subtype: "", array_dims: "", label: "Weight Paint Lock-Relative", description: "Display bone-deforming groups as if all locked deform groups were deleted, and the remaining ones were re-normalized", sdna: "wpaint_lock_relative", sdna_flag: "1", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_update_active_object_data\""], modifiers: &["context_update()", "deg_sync_only()", "sdna(\"wpaint_lock_relative\", 1)", "label(\"Weight Paint Lock-Relative\")", "description(\"Display bone-deforming groups as if all locked deform groups \"\n          \"were deleted, and the remaining ones were re-normalized\")", "update(\"rna_Scene_update_active_object_data\")"] },
            PropertyDef { identifier: "use_multipaint", kind: "bool", subtype: "", array_dims: "", label: "Weight Paint Multi-Paint", description: "Paint across the weights of all selected bones, maintaining their relative influence", sdna: "multipaint", sdna_flag: "1", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_update_active_object_data\""], modifiers: &["context_update()", "deg_sync_only()", "sdna(\"multipaint\", 1)", "label(\"Weight Paint Multi-Paint\")", "description(\"Paint across the weights of all selected bones, \"\n          \"maintaining their relative influence\")", "update(\"rna_Scene_update_active_object_data\")"] },
            PropertyDef { identifier: "vertex_group_user", kind: "enum", subtype: "", array_dims: "", label: "Mask Non-Group Vertices", description: "Display unweighted vertices", sdna: "weightuser", sdna_flag: "", struct_type: "", items: "draw_groupuser_items", range: (None, None), soft_range: (None, None), default_value: "OB_DRAW_GROUPUSER_ACTIVE", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_update_active_object_data\""], modifiers: &["context_update()", "deg_sync_only()", "sdna(\"weightuser\")", "items(draw_groupuser_items)", "default_value(OB_DRAW_GROUPUSER_ACTIVE)", "label(\"Mask Non-Group Vertices\")", "description(\"Display unweighted vertices\")", "update(\"rna_Scene_update_active_object_data\")"] },
            PropertyDef { identifier: "vertex_group_subset", kind: "enum", subtype: "", array_dims: "", label: "Subset", description: "Filter Vertex groups for Display", sdna: "vgroupsubset", sdna_flag: "", struct_type: "", items: "vertex_group_select_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_update_active_object_data\""], modifiers: &["context_update()", "deg_sync_only()", "sdna(\"vgroupsubset\")", "items(vertex_group_select_items)", "label(\"Subset\")", "description(\"Filter Vertex groups for Display\")", "update(\"rna_Scene_update_active_object_data\")"] },
            PropertyDef { identifier: "vertex_paint", kind: "pointer", subtype: "", array_dims: "", label: "Vertex Paint", description: "", sdna: "vpaint", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"vpaint\")", "label(\"Vertex Paint\")"] },
            PropertyDef { identifier: "weight_paint", kind: "pointer", subtype: "", array_dims: "", label: "Weight Paint", description: "", sdna: "wpaint", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"wpaint\")", "label(\"Weight Paint\")"] },
            PropertyDef { identifier: "image_paint", kind: "pointer", subtype: "", array_dims: "", label: "Image Paint", description: "", sdna: "imapaint", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"imapaint\")", "label(\"Image Paint\")"] },
            PropertyDef { identifier: "paint_mode", kind: "pointer", subtype: "", array_dims: "", label: "Paint Mode", description: "", sdna: "paint_mode", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"paint_mode\")", "label(\"Paint Mode\")"] },
            PropertyDef { identifier: "uv_sculpt", kind: "pointer", subtype: "", array_dims: "", label: "UV Sculpt", description: "", sdna: "uvsculpt", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"uvsculpt\")", "label(\"UV Sculpt\")"] },
            PropertyDef { identifier: "gpencil_paint", kind: "pointer", subtype: "", array_dims: "", label: "Grease Pencil Paint", description: "", sdna: "gp_paint", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"gp_paint\")", "label(\"Grease Pencil Paint\")"] },
            PropertyDef { identifier: "gpencil_vertex_paint", kind: "pointer", subtype: "", array_dims: "", label: "Grease Pencil Vertex Paint", description: "", sdna: "gp_vertexpaint", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"gp_vertexpaint\")", "label(\"Grease Pencil Vertex Paint\")"] },
            PropertyDef { identifier: "gpencil_sculpt_paint", kind: "pointer", subtype: "", array_dims: "", label: "Grease Pencil Sculpt Paint", description: "", sdna: "gp_sculptpaint", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"gp_sculptpaint\")", "label(\"Grease Pencil Sculpt Paint\")"] },
            PropertyDef { identifier: "gpencil_weight_paint", kind: "pointer", subtype: "", array_dims: "", label: "Grease Pencil Weight Paint", description: "", sdna: "gp_weightpaint", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"gp_weightpaint\")", "label(\"Grease Pencil Weight Paint\")"] },
            PropertyDef { identifier: "particle_edit", kind: "pointer", subtype: "", array_dims: "", label: "Particle Edit", description: "", sdna: "particle", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"particle\")", "label(\"Particle Edit\")"] },
            PropertyDef { identifier: "uv_sculpt_lock_borders", kind: "bool", subtype: "", array_dims: "", label: "Lock Borders", description: "Disable editing of boundary edges", sdna: "uv_sculpt_settings", sdna_flag: "UV_SCULPT_LOCK_BORDERS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"uv_sculpt_settings\", UV_SCULPT_LOCK_BORDERS)", "deg_sync_only()", "label(\"Lock Borders\")", "description(\"Disable editing of boundary edges\")"] },
            PropertyDef { identifier: "uv_sculpt_all_islands", kind: "bool", subtype: "", array_dims: "", label: "Sculpt All Islands", description: "Brush operates on all islands", sdna: "uv_sculpt_settings", sdna_flag: "UV_SCULPT_ALL_ISLANDS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"uv_sculpt_settings\", UV_SCULPT_ALL_ISLANDS)", "deg_sync_only()", "label(\"Sculpt All Islands\")", "description(\"Brush operates on all islands\")"] },
            PropertyDef { identifier: "lock_object_mode", kind: "bool", subtype: "", array_dims: "", label: "Lock Object Modes", description: "Restrict selection to objects using the same mode as the active object, to prevent accidental mode switch when selecting", sdna: "object_flag", sdna_flag: "SCE_OBJECT_MODE_LOCK", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"object_flag\", SCE_OBJECT_MODE_LOCK)", "deg_sync_only()", "label(\"Lock Object Modes\")", "description(\"Restrict selection to objects using the same mode as the active \"\n          \"object, to prevent accidental mode switch when selecting\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "workspace_tool_type", kind: "enum", subtype: "", array_dims: "", label: "Drag", description: "Action when dragging in the viewport", sdna: "workspace_tool_type", sdna_flag: "", struct_type: "", items: "workspace_tool_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"workspace_tool_type\")", "deg_sync_only()", "items(workspace_tool_items)", "translation_context(BLT_I18NCONTEXT_EDITOR_VIEW3D)", "label(\"Drag\")", "description(\"Action when dragging in the viewport\")"] },
            PropertyDef { identifier: "use_proportional_edit", kind: "bool", subtype: "", array_dims: "", label: "Proportional Editing", description: "Proportional edit mode", sdna: "proportional_edit", sdna_flag: "PROP_EDIT_USE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"proportional_edit\", PROP_EDIT_USE)", "deg_sync_only()", "label(\"Proportional Editing\")", "description(\"Proportional edit mode\")", "icon(ICON_PROP_ON)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_proportional_edit_objects", kind: "bool", subtype: "", array_dims: "", label: "Proportional Editing Objects", description: "Proportional editing object mode", sdna: "proportional_objects", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"proportional_objects\")", "deg_sync_only()", "label(\"Proportional Editing Objects\")", "description(\"Proportional editing object mode\")", "icon(ICON_PROP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_proportional_projected", kind: "bool", subtype: "", array_dims: "", label: "Projected from View", description: "Proportional Editing using screen space locations", sdna: "proportional_edit", sdna_flag: "PROP_EDIT_PROJECTED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"proportional_edit\", PROP_EDIT_PROJECTED)", "deg_sync_only()", "label(\"Projected from View\")", "description(\"Proportional Editing using screen space locations\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_proportional_connected", kind: "bool", subtype: "", array_dims: "", label: "Connected Only", description: "Proportional Editing using connected geometry only", sdna: "proportional_edit", sdna_flag: "PROP_EDIT_CONNECTED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"proportional_edit\", PROP_EDIT_CONNECTED)", "deg_sync_only()", "label(\"Connected Only\")", "description(\"Proportional Editing using connected geometry only\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_proportional_edit_mask", kind: "bool", subtype: "", array_dims: "", label: "Proportional Editing Objects", description: "Proportional editing mask mode", sdna: "proportional_mask", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"proportional_mask\")", "deg_sync_only()", "label(\"Proportional Editing Objects\")", "description(\"Proportional editing mask mode\")", "icon(ICON_PROP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_proportional_action", kind: "bool", subtype: "", array_dims: "", label: "Proportional Editing Actions", description: "Proportional editing in action editor", sdna: "proportional_action", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"proportional_action\")", "deg_sync_only()", "label(\"Proportional Editing Actions\")", "description(\"Proportional editing in action editor\")", "icon(ICON_PROP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_proportional_fcurve", kind: "bool", subtype: "", array_dims: "", label: "Proportional Editing F-Curves", description: "Proportional editing in F-Curve editor", sdna: "proportional_fcurve", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"proportional_fcurve\")", "deg_sync_only()", "label(\"Proportional Editing F-Curves\")", "description(\"Proportional editing in F-Curve editor\")", "icon(ICON_PROP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "lock_markers", kind: "bool", subtype: "", array_dims: "", label: "Lock Markers", description: "Prevent marker editing", sdna: "lock_markers", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"lock_markers\")", "deg_sync_only()", "label(\"Lock Markers\")", "description(\"Prevent marker editing\")"] },
            PropertyDef { identifier: "proportional_edit_falloff", kind: "enum", subtype: "", array_dims: "", label: "Proportional Editing Falloff", description: "Falloff type for proportional editing mode", sdna: "prop_mode", sdna_flag: "", struct_type: "", items: "rna_enum_proportional_falloff_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"prop_mode\")", "deg_sync_only()", "items(rna_enum_proportional_falloff_items)", "label(\"Proportional Editing Falloff\")", "description(\"Falloff type for proportional editing mode\")", "translation_context(BLT_I18NCONTEXT_ID_CURVE_LEGACY)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "proportional_size", kind: "float", subtype: "", array_dims: "", label: "Proportional Size", description: "Display size for proportional editing circle", sdna: "proportional_size", sdna_flag: "", struct_type: "", items: "", range: (Some(1e-05_f64), Some(5000.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"proportional_size\")", "deg_sync_only()", "label(\"Proportional Size\")", "description(\"Display size for proportional editing circle\")", "range(0.00001, 5000.0)"] },
            PropertyDef { identifier: "proportional_distance", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Proportional Size", description: "Display size for proportional editing circle", sdna: "proportional_size", sdna_flag: "", struct_type: "", items: "", range: (Some(1e-05_f64), Some(5000.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"proportional_size\")", "deg_sync_only()", "label(\"Proportional Size\")", "description(\"Display size for proportional editing circle\")", "range(0.00001, 5000.0)"] },
            PropertyDef { identifier: "double_threshold", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Merge Threshold", description: "Threshold distance for Auto Merge", sdna: "doublimit", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (Some(0.0_f64), Some(0.1_f64)), default_value: "", step: Some(0.01_f64), precision: Some(6_i32), funcs: &[], updates: &[], modifiers: &["sdna(\"doublimit\")", "deg_sync_only()", "label(\"Merge Threshold\")", "description(\"Threshold distance for Auto Merge\")", "range(0.0, 1.0)", "soft_range(0.0, 0.1)", "step(0.01)", "precision(6)"] },
            PropertyDef { identifier: "transform_pivot_point", kind: "enum", subtype: "", array_dims: "", label: "Transform Pivot Point", description: "Pivot center for rotation/scaling", sdna: "transform_pivot_point", sdna_flag: "", struct_type: "", items: "rna_enum_transform_pivot_full_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"transform_pivot_point\")", "deg_sync_only()", "items(rna_enum_transform_pivot_full_items)", "label(\"Transform Pivot Point\")", "description(\"Pivot center for rotation/scaling\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_transform_pivot_point_align", kind: "bool", subtype: "", array_dims: "", label: "Only Locations", description: "Only transform object locations, without affecting rotation or scaling", sdna: "transform_flag", sdna_flag: "SCE_XFORM_AXIS_ALIGN", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TRANSFORM"], modifiers: &["sdna(\"transform_flag\", SCE_XFORM_AXIS_ALIGN)", "deg_sync_only()", "label(\"Only Locations\")", "description(\"Only transform object locations, without affecting rotation or scaling\")", "update(NC_SCENE | ND_TRANSFORM)"] },
            PropertyDef { identifier: "use_transform_data_origin", kind: "bool", subtype: "", array_dims: "", label: "Transform Origins", description: "Transform object origins, while leaving the shape in place", sdna: "transform_flag", sdna_flag: "SCE_XFORM_DATA_ORIGIN", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TRANSFORM"], modifiers: &["sdna(\"transform_flag\", SCE_XFORM_DATA_ORIGIN)", "deg_sync_only()", "label(\"Transform Origins\")", "description(\"Transform object origins, while leaving the shape in place\")", "update(NC_SCENE | ND_TRANSFORM)"] },
            PropertyDef { identifier: "use_transform_skip_children", kind: "bool", subtype: "", array_dims: "", label: "Transform Parents", description: "Transform the parents, leaving the children in place", sdna: "transform_flag", sdna_flag: "SCE_XFORM_SKIP_CHILDREN", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TRANSFORM"], modifiers: &["sdna(\"transform_flag\", SCE_XFORM_SKIP_CHILDREN)", "deg_sync_only()", "label(\"Transform Parents\")", "description(\"Transform the parents, leaving the children in place\")", "update(NC_SCENE | ND_TRANSFORM)"] },
            PropertyDef { identifier: "use_transform_data_pivot", kind: "bool", subtype: "", array_dims: "", label: "Transform Pivot", description: "Transform sculpt pivot, while leaving the shape in place", sdna: "transform_flag", sdna_flag: "SCE_XFORM_SCULPT_PIVOT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TRANSFORM"], modifiers: &["sdna(\"transform_flag\", SCE_XFORM_SCULPT_PIVOT)", "deg_sync_only()", "label(\"Transform Pivot\")", "description(\"Transform sculpt pivot, while leaving the shape in place\")", "update(NC_SCENE | ND_TRANSFORM)"] },
            PropertyDef { identifier: "use_transform_correct_face_attributes", kind: "bool", subtype: "", array_dims: "", label: "Correct Face Attributes", description: "Correct data such as UVs and color attributes when transforming", sdna: "uvcalc_flag", sdna_flag: "UVCALC_TRANSFORM_CORRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"uvcalc_flag\", UVCALC_TRANSFORM_CORRECT)", "deg_sync_only()", "label(\"Correct Face Attributes\")", "description(\"Correct data such as UVs and color attributes when transforming\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_transform_correct_keep_connected", kind: "bool", subtype: "", array_dims: "", label: "Keep Connected", description: "During the Face Attributes correction, merge attributes connected to the same vertex", sdna: "uvcalc_flag", sdna_flag: "UVCALC_TRANSFORM_CORRECT_KEEP_CONNECTED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"uvcalc_flag\", UVCALC_TRANSFORM_CORRECT_KEEP_CONNECTED)", "deg_sync_only()", "label(\"Keep Connected\")", "description(\"During the Face Attributes correction, merge attributes connected to the same vertex\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_mesh_automerge", kind: "bool", subtype: "", array_dims: "", label: "Auto Merge Vertices", description: "Automatically merge vertices moved to the same location", sdna: "automerge", sdna_flag: "AUTO_MERGE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"automerge\", AUTO_MERGE)", "deg_sync_only()", "label(\"Auto Merge Vertices\")", "description(\"Automatically merge vertices moved to the same location\")", "icon(ICON_AUTOMERGE_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_mesh_automerge_and_split", kind: "bool", subtype: "", array_dims: "", label: "Split Edges & Faces", description: "Automatically split edges and faces", sdna: "automerge", sdna_flag: "AUTO_MERGE_AND_SPLIT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"automerge\", AUTO_MERGE_AND_SPLIT)", "deg_sync_only()", "label(\"Split Edges & Faces\")", "description(\"Automatically split edges and faces\")", "icon(ICON_AUTOMERGE_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap", kind: "bool", subtype: "", array_dims: "", label: "Snap", description: "Snap during transform", sdna: "snap_flag", sdna_flag: "SCE_SNAP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag\", SCE_SNAP)", "deg_sync_only()", "label(\"Snap\")", "description(\"Snap during transform\")", "icon(ICON_SNAP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_node", kind: "bool", subtype: "", array_dims: "", label: "Snap", description: "Snap Node during transform", sdna: "snap_flag_node", sdna_flag: "SCE_SNAP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag_node\", SCE_SNAP)", "deg_sync_only()", "label(\"Snap\")", "description(\"Snap Node during transform\")", "icon(ICON_SNAP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_sequencer", kind: "bool", subtype: "", array_dims: "", label: "Use Snapping", description: "Snap strips during transform", sdna: "snap_flag_seq", sdna_flag: "SCE_SNAP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag_seq\", SCE_SNAP)", "deg_sync_only()", "label(\"Use Snapping\")", "description(\"Snap strips during transform\")", "icon(ICON_SNAP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_uv", kind: "bool", subtype: "", array_dims: "", label: "Snap", description: "Snap UV during transform", sdna: "snap_uv_flag", sdna_flag: "SCE_SNAP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_uv_flag\", SCE_SNAP)", "deg_sync_only()", "label(\"Snap\")", "description(\"Snap UV during transform\")", "icon(ICON_SNAP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_align_rotation", kind: "bool", subtype: "", array_dims: "", label: "Align Rotation to Target", description: "Align rotation with the snapping target", sdna: "snap_flag", sdna_flag: "SCE_SNAP_ROTATE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag\", SCE_SNAP_ROTATE)", "deg_sync_only()", "label(\"Align Rotation to Target\")", "description(\"Align rotation with the snapping target\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_grid_absolute", kind: "bool", subtype: "", array_dims: "", label: "Absolute Increment Snap", description: "Absolute grid alignment while translating (based on the pivot center)", sdna: "snap_flag", sdna_flag: "SCE_SNAP_ABS_GRID", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag\", SCE_SNAP_ABS_GRID)", "deg_sync_only()", "label(\"Absolute Increment Snap\")", "description(\"Absolute grid alignment while translating (based on the pivot center)\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_angle_increment_2d", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Rotation Increment", description: "Angle used for rotation increments in 2D editors", sdna: "snap_angle_increment_2d", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: Some(100.0_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_angle_increment_2d\")", "label(\"Rotation Increment\")", "description(\"Angle used for rotation increments in 2D editors\")", "range(0, DEG2RADF(180.0f))", "soft_range(DEG2RADF(1.0f), DEG2RADF(180.0f))", "step(100.0f)", "precision(2)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_angle_increment_2d_precision", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Rotation Precision Increment", description: "Precision angle used for rotation increments in 2D editors", sdna: "snap_angle_increment_2d_precision", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_angle_increment_2d_precision\")", "label(\"Rotation Precision Increment\")", "description(\"Precision angle used for rotation increments in 2D editors\")", "range(0, DEG2RADF(180.0f))", "soft_range(DEG2RADF(0.1f), DEG2RADF(180.0f))", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_angle_increment_3d", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Rotation Increment", description: "Angle used for rotation increments in 3D editors", sdna: "snap_angle_increment_3d", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: Some(100.0_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_angle_increment_3d\")", "label(\"Rotation Increment\")", "description(\"Angle used for rotation increments in 3D editors\")", "range(0, DEG2RADF(180.0f))", "soft_range(DEG2RADF(1.0f), DEG2RADF(180.0f))", "step(100.0f)", "precision(2)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_angle_increment_3d_precision", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Rotation Precision Increment", description: "Precision angle used for rotation increments in 3D editors", sdna: "snap_angle_increment_3d_precision", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_angle_increment_3d_precision\")", "label(\"Rotation Precision Increment\")", "description(\"Precision angle used for rotation increments in 3D editors\")", "range(0, DEG2RADF(180.0f))", "soft_range(DEG2RADF(0.1f), DEG2RADF(180.0f))", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_elements", kind: "enum_flag", subtype: "", array_dims: "", label: "Snap Element", description: "Type of element to snap to", sdna: "snap_mode", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_snap_element_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_ToolSettings_snap_mode_get", "rna_ToolSettings_snap_mode_set"], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna_bitflag(\"snap_mode\")", "deg_sync_only()", "items(rna_enum_snap_element_items)", "funcs(\"rna_ToolSettings_snap_mode_get\", \"rna_ToolSettings_snap_mode_set\")", "label(\"Snap Element\")", "description(\"Type of element to snap to\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_elements_base", kind: "enum_flag", subtype: "", array_dims: "", label: "Snap Element", description: "Type of element for the \"Snap Base\" to snap to", sdna: "snap_mode", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_snap_element_base_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_ToolSettings_snap_mode_get", "rna_ToolSettings_snap_mode_set"], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna_bitflag(\"snap_mode\")", "deg_sync_only()", "items(rna_enum_snap_element_base_items)", "funcs(\"rna_ToolSettings_snap_mode_get\", \"rna_ToolSettings_snap_mode_set\")", "label(\"Snap Element\")", "description(\"Type of element for the \\\"Snap Base\\\" to snap to\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_elements_individual", kind: "enum_flag", subtype: "", array_dims: "", label: "Project Mode", description: "Type of element for individual transformed elements to snap to", sdna: "snap_mode", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_snap_element_individual_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_ToolSettings_snap_mode_get", "rna_ToolSettings_snap_mode_set"], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna_bitflag(\"snap_mode\")", "deg_sync_only()", "items(rna_enum_snap_element_individual_items)", "funcs(\"rna_ToolSettings_snap_mode_get\", \"rna_ToolSettings_snap_mode_set\")", "label(\"Project Mode\")", "description(\"Type of element for individual transformed elements to snap to\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_face_nearest_steps", kind: "int", subtype: "PROP_FACTOR", array_dims: "", label: "Face Nearest Steps", description: "Number of steps to break transformation into for face nearest snapping", sdna: "snap_face_nearest_steps", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(100.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"snap_face_nearest_steps\")", "deg_sync_only()", "range(1, 100)", "label(\"Face Nearest Steps\")", "description(\"Number of steps to break transformation into for face nearest snapping\")"] },
            PropertyDef { identifier: "use_snap_to_same_target", kind: "bool", subtype: "", array_dims: "", label: "Snap to Same Target", description: "Snap only to target that source was initially near (\"Face Nearest\" only)", sdna: "snap_flag", sdna_flag: "SCE_SNAP_KEEP_ON_SAME_OBJECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"snap_flag\", SCE_SNAP_KEEP_ON_SAME_OBJECT)", "deg_sync_only()", "label(\"Snap to Same Target\")", "description(\"Snap only to target that source was initially near (\\\"Face Nearest\\\" only)\")"] },
            PropertyDef { identifier: "use_snap_anim", kind: "bool", subtype: "", array_dims: "", label: "Snap", description: "Enable snapping when transforming keyframes", sdna: "snap_flag_anim", sdna_flag: "SCE_SNAP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag_anim\", SCE_SNAP)", "deg_sync_only()", "label(\"Snap\")", "description(\"Enable snapping when transforming keyframes\")", "icon(ICON_SNAP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_driver", kind: "bool", subtype: "", array_dims: "", label: "Snap", description: "Enable snapping when transforming keys in the Driver Editor", sdna: "snap_flag_driver", sdna_flag: "SCE_SNAP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag_driver\", SCE_SNAP)", "deg_sync_only()", "label(\"Snap\")", "description(\"Enable snapping when transforming keys in the Driver Editor\")", "icon(ICON_SNAP_OFF, 1)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_time_absolute", kind: "bool", subtype: "", array_dims: "", label: "Absolute Time Snap", description: "Absolute time alignment when transforming keyframes", sdna: "snap_flag_anim", sdna_flag: "SCE_SNAP_ABS_TIME_STEP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag_anim\", SCE_SNAP_ABS_TIME_STEP)", "deg_sync_only()", "label(\"Absolute Time Snap\")", "description(\"Absolute time alignment when transforming keyframes\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_driver_absolute", kind: "bool", subtype: "", array_dims: "", label: "Absolute Snap", description: "Snap to full values", sdna: "snap_flag_driver", sdna_flag: "SCE_SNAP_ABS_TIME_STEP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag_driver\", SCE_SNAP_ABS_TIME_STEP)", "deg_sync_only()", "label(\"Absolute Snap\")", "description(\"Snap to full values\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_anim_element", kind: "enum", subtype: "", array_dims: "", label: "Snap Animation Element", description: "Type of element to snap to", sdna: "snap_anim_mode", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_snap_animation_element_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna_bitflag(\"snap_anim_mode\")", "deg_sync_only()", "items(rna_enum_snap_animation_element_items)", "label(\"Snap Animation Element\")", "description(\"Type of element to snap to\")", "translation_context(BLT_I18NCONTEXT_UNIT)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_playhead", kind: "bool", subtype: "", array_dims: "", label: "Use Snapping", description: "Snap playhead when scrubbing", sdna: "snap_flag_playhead", sdna_flag: "SCE_SNAP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "false", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag_playhead\", SCE_SNAP)", "icon(ICON_PLAYHEAD_SNAP_OFF, 1)", "deg_sync_only()", "label(\"Use Snapping\")", "description(\"Snap playhead when scrubbing\")", "default_value(false)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_playhead_element", kind: "enum_flag", subtype: "", array_dims: "", label: "Snap Playhead Element", description: "Type of element to snap to", sdna: "snap_playhead_mode", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_snap_playhead_element_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna_bitflag(\"snap_playhead_mode\")", "deg_sync_only()", "items(rna_enum_snap_playhead_element_items)", "label(\"Snap Playhead Element\")", "description(\"Type of element to snap to\")", "translation_context(BLT_I18NCONTEXT_UNIT)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_playhead_frame_step", kind: "int", subtype: "", array_dims: "", label: "Frame Step", description: "At which interval to snap to frames", sdna: "snap_step_frames", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(32768.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_step_frames\")", "range(1, 32768)", "label(\"Frame Step\")", "description(\"At which interval to snap to frames\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_playhead_second_step", kind: "int", subtype: "", array_dims: "", label: "Second Step", description: "At which interval to snap to seconds", sdna: "snap_step_seconds", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(32768.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_step_seconds\")", "label(\"Second Step\")", "description(\"At which interval to snap to seconds\")", "range(1, 32768)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "playhead_snap_distance", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Snap Distance", description: "Maximum distance for snapping in pixels", sdna: "playhead_snap_distance", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (Some(1.0_f64), Some(100.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"playhead_snap_distance\")", "soft_range(1, 100)", "label(\"Snap Distance\")", "description(\"Maximum distance for snapping in pixels\")"] },
            PropertyDef { identifier: "snap_uv_element", kind: "enum_flag", subtype: "", array_dims: "", label: "Snap UV Element", description: "Type of element to snap to", sdna: "snap_uv_mode", sdna_flag: "bitflag", struct_type: "", items: "snap_uv_element_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_ToolSettings_snap_uv_mode_set"], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna_bitflag(\"snap_uv_mode\")", "deg_sync_only()", "funcs(nullptr, \"rna_ToolSettings_snap_uv_mode_set\")", "items(snap_uv_element_items)", "label(\"Snap UV Element\")", "description(\"Type of element to snap to\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_target", kind: "enum", subtype: "", array_dims: "", label: "Snap Target", description: "Which part to snap onto the target", sdna: "snap_target", sdna_flag: "", struct_type: "", items: "rna_enum_snap_source_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_target\")", "deg_sync_only()", "items(rna_enum_snap_source_items)", "label(\"Snap Target\")", "description(\"Which part to snap onto the target\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_peel_object", kind: "bool", subtype: "", array_dims: "", label: "Snap Peel Object", description: "Consider objects as whole when finding volume center", sdna: "snap_flag", sdna_flag: "SCE_SNAP_PEEL_OBJECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag\", SCE_SNAP_PEEL_OBJECT)", "deg_sync_only()", "label(\"Snap Peel Object\")", "description(\"Consider objects as whole when finding volume center\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_backface_culling", kind: "bool", subtype: "", array_dims: "", label: "Backface Culling", description: "Exclude back facing geometry from snapping", sdna: "snap_flag", sdna_flag: "SCE_SNAP_BACKFACE_CULLING", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag\", SCE_SNAP_BACKFACE_CULLING)", "deg_sync_only()", "label(\"Backface Culling\")", "description(\"Exclude back facing geometry from snapping\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_self", kind: "bool", subtype: "", array_dims: "", label: "Snap onto Active", description: "Snap onto itself only if enabled (edit mode only)", sdna: "snap_flag", sdna_flag: "negative:SCE_SNAP_NOT_TO_ACTIVE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna_negative(\"snap_flag\", SCE_SNAP_NOT_TO_ACTIVE)", "deg_sync_only()", "label(\"Snap onto Active\")", "description(\"Snap onto itself only if enabled (edit mode only)\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_edit", kind: "bool", subtype: "", array_dims: "", label: "Snap onto Edited", description: "Snap onto non-active objects in edit mode (edit mode only)", sdna: "snap_flag", sdna_flag: "SCE_SNAP_TO_INCLUDE_EDITED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag\", SCE_SNAP_TO_INCLUDE_EDITED)", "deg_sync_only()", "label(\"Snap onto Edited\")", "description(\"Snap onto non-active objects in edit mode (edit mode only)\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_nonedit", kind: "bool", subtype: "", array_dims: "", label: "Snap onto Non-edited", description: "Snap onto objects not in edit mode (edit mode only)", sdna: "snap_flag", sdna_flag: "SCE_SNAP_TO_INCLUDE_NONEDITED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag\", SCE_SNAP_TO_INCLUDE_NONEDITED)", "deg_sync_only()", "label(\"Snap onto Non-edited\")", "description(\"Snap onto objects not in edit mode (edit mode only)\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_selectable", kind: "bool", subtype: "", array_dims: "", label: "Snap onto Selectable Only", description: "Snap only onto objects that are selectable", sdna: "snap_flag", sdna_flag: "SCE_SNAP_TO_ONLY_SELECTABLE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_flag\", SCE_SNAP_TO_ONLY_SELECTABLE)", "deg_sync_only()", "label(\"Snap onto Selectable Only\")", "description(\"Snap only onto objects that are selectable\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_translate", kind: "bool", subtype: "", array_dims: "", label: "Use Snap for Translation", description: "Move is affected by snapping settings", sdna: "snap_transform_mode_flag", sdna_flag: "SCE_SNAP_TRANSFORM_MODE_TRANSLATE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_transform_mode_flag\", SCE_SNAP_TRANSFORM_MODE_TRANSLATE)", "deg_sync_only()", "label(\"Use Snap for Translation\")", "description(\"Move is affected by snapping settings\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_rotate", kind: "bool", subtype: "", array_dims: "", label: "Use Snap for Rotation", description: "Rotate is affected by the snapping settings", sdna: "snap_transform_mode_flag", sdna_flag: "SCE_SNAP_TRANSFORM_MODE_ROTATE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "false", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_transform_mode_flag\", SCE_SNAP_TRANSFORM_MODE_ROTATE)", "deg_sync_only()", "default_value(false)", "label(\"Use Snap for Rotation\")", "description(\"Rotate is affected by the snapping settings\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_snap_scale", kind: "bool", subtype: "", array_dims: "", label: "Use Snap for Scale", description: "Scale is affected by snapping settings", sdna: "snap_transform_mode_flag", sdna_flag: "SCE_SNAP_TRANSFORM_MODE_SCALE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "false", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_transform_mode_flag\", SCE_SNAP_TRANSFORM_MODE_SCALE)", "deg_sync_only()", "default_value(false)", "label(\"Use Snap for Scale\")", "description(\"Scale is affected by snapping settings\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "plane_axis", kind: "enum", subtype: "", array_dims: "", label: "Plane Axis", description: "The axis used for placing the base region", sdna: "plane_axis", sdna_flag: "", struct_type: "", items: "rna_enum_axis_xyz_items", range: (None, None), soft_range: (None, None), default_value: "2", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"plane_axis\")", "deg_sync_only()", "items(rna_enum_axis_xyz_items)", "default_value(2)", "label(\"Plane Axis\")", "description(\"The axis used for placing the base region\")"] },
            PropertyDef { identifier: "plane_axis_auto", kind: "bool", subtype: "", array_dims: "", label: "Auto Axis", description: "Select the closest axis when placing objects (surface overrides)", sdna: "use_plane_axis_auto", sdna_flag: "1", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "true", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"use_plane_axis_auto\", 1)", "deg_sync_only()", "default_value(true)", "label(\"Auto Axis\")", "description(\"Select the closest axis when placing objects \"\n          \"(surface overrides)\")"] },
            PropertyDef { identifier: "plane_depth", kind: "enum", subtype: "", array_dims: "", label: "Position", description: "The initial depth used when placing the cursor", sdna: "plane_depth", sdna_flag: "", struct_type: "", items: "plane_depth_items", range: (None, None), soft_range: (None, None), default_value: "V3D_PLACE_DEPTH_SURFACE", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"plane_depth\")", "deg_sync_only()", "items(plane_depth_items)", "default_value(V3D_PLACE_DEPTH_SURFACE)", "label(\"Position\")", "description(\"The initial depth used when placing the cursor\")"] },
            PropertyDef { identifier: "plane_orientation", kind: "enum", subtype: "", array_dims: "", label: "Orientation", description: "The initial depth used when placing the cursor", sdna: "plane_orient", sdna_flag: "", struct_type: "", items: "plane_orientation_items", range: (None, None), soft_range: (None, None), default_value: "V3D_PLACE_ORIENT_SURFACE", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"plane_orient\")", "deg_sync_only()", "items(plane_orientation_items)", "default_value(V3D_PLACE_ORIENT_SURFACE)", "label(\"Orientation\")", "description(\"The initial depth used when placing the cursor\")"] },
            PropertyDef { identifier: "snap_elements_tool", kind: "enum", subtype: "", array_dims: "", label: "Snap to", description: "The target to use while snapping", sdna: "snap_mode_tools", sdna_flag: "", struct_type: "", items: "snap_to_items", range: (None, None), soft_range: (None, None), default_value: "SCE_SNAP_TO_GEOM", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"snap_mode_tools\")", "deg_sync_only()", "items(snap_to_items)", "default_value(SCE_SNAP_TO_GEOM)", "label(\"Snap to\")", "description(\"The target to use while snapping\")"] },
            PropertyDef { identifier: "use_gpencil_draw_additive", kind: "bool", subtype: "", array_dims: "", label: "Use Additive Drawing", description: "When creating new frames, the strokes from the previous/active frame are included as the basis for the new one", sdna: "gpencil_flags", sdna_flag: "GP_TOOL_FLAG_RETAIN_LAST", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"gpencil_flags\", GP_TOOL_FLAG_RETAIN_LAST)", "deg_sync_only()", "label(\"Use Additive Drawing\")", "description(\"When creating new frames, the strokes from the previous/active frame \"\n          \"are included as the basis for the new one\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_gpencil_draw_onback", kind: "bool", subtype: "", array_dims: "", label: "Draw Strokes on Back", description: "New strokes are drawn below of all strokes in the layer", sdna: "gpencil_flags", sdna_flag: "GP_TOOL_FLAG_PAINT_ONBACK", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"gpencil_flags\", GP_TOOL_FLAG_PAINT_ONBACK)", "deg_sync_only()", "label(\"Draw Strokes on Back\")", "description(\"New strokes are drawn below of all strokes in the layer\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_gpencil_thumbnail_list", kind: "bool", subtype: "", array_dims: "", label: "Compact List", description: "Show compact list of colors instead of thumbnails", sdna: "gpencil_flags", sdna_flag: "negative:GP_TOOL_FLAG_THUMBNAIL_LIST", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna_negative(\"gpencil_flags\", GP_TOOL_FLAG_THUMBNAIL_LIST)", "deg_sync_only()", "label(\"Compact List\")", "description(\"Show compact list of colors instead of thumbnails\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_gpencil_weight_data_add", kind: "bool", subtype: "", array_dims: "", label: "Add weight data for new strokes", description: "Weight data for new strokes is added according to the current vertex group and weight. If no vertex group selected, weight is not added.", sdna: "gpencil_flags", sdna_flag: "GP_TOOL_FLAG_CREATE_WEIGHTS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"gpencil_flags\", GP_TOOL_FLAG_CREATE_WEIGHTS)", "deg_sync_only()", "label(\"Add weight data for new strokes\")", "description(\"Weight data for new strokes is added according to the current vertex \"\n          \"group and weight. If no vertex group selected, weight is not added.\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "use_gpencil_automerge_strokes", kind: "bool", subtype: "", array_dims: "", label: "Automerge", description: "Join the last drawn stroke with previous strokes in the active layer by distance", sdna: "gpencil_flags", sdna_flag: "GP_TOOL_FLAG_AUTOMERGE_STROKE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "false", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"gpencil_flags\", GP_TOOL_FLAG_AUTOMERGE_STROKE)", "deg_sync_only()", "default_value(false)", "icon(ICON_AUTOMERGE_OFF, 1)", "label(\"Automerge\")", "description(\"Join the last drawn stroke with previous strokes in the active layer by distance\")", "animatable(false)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "gpencil_sculpt", kind: "pointer", subtype: "", array_dims: "", label: "Grease Pencil Sculpt", description: "Settings for stroke sculpting tools and brushes", sdna: "gp_sculpt", sdna_flag: "", struct_type: "GPencilSculptSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"gp_sculpt\")", "deg_sync_only()", "never_null()", "struct_type(\"GPencilSculptSettings\")", "label(\"Grease Pencil Sculpt\")", "description(\"Settings for stroke sculpting tools and brushes\")"] },
            PropertyDef { identifier: "gpencil_interpolate", kind: "pointer", subtype: "", array_dims: "", label: "Grease Pencil Interpolate", description: "Settings for Grease Pencil interpolation tools", sdna: "gp_interpolate", sdna_flag: "", struct_type: "GPencilInterpolateSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"gp_interpolate\")", "deg_sync_only()", "never_null()", "struct_type(\"GPencilInterpolateSettings\")", "label(\"Grease Pencil Interpolate\")", "description(\"Settings for Grease Pencil interpolation tools\")"] },
            PropertyDef { identifier: "gpencil_stroke_placement_view3d", kind: "enum", subtype: "", array_dims: "", label: "Stroke Placement (3D View)", description: "", sdna: "gpencil_v3d_align", sdna_flag: "bitflag", struct_type: "", items: "gpencil_stroke_placement_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna_bitflag(\"gpencil_v3d_align\")", "deg_sync_only()", "items(gpencil_stroke_placement_items)", "label(\"Stroke Placement (3D View)\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "gpencil_stroke_snap_mode", kind: "enum", subtype: "", array_dims: "", label: "Stroke Snap", description: "", sdna: "gpencil_v3d_align", sdna_flag: "bitflag", struct_type: "", items: "gpencil_stroke_snap_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna_bitflag(\"gpencil_v3d_align\")", "deg_sync_only()", "items(gpencil_stroke_snap_items)", "label(\"Stroke Snap\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "gpencil_surface_offset", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Surface Offset", description: "Offset along the normal when drawing on surfaces", sdna: "gpencil_surface_offset", sdna_flag: "", struct_type: "", items: "", range: (Some(-3.4028235e+38_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.0_f64), Some(1.0_f64)), default_value: "0.150f", step: Some(0.1_f64), precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"gpencil_surface_offset\")", "deg_sync_only()", "label(\"Surface Offset\")", "description(\"Offset along the normal when drawing on surfaces\")", "range(-FLT_MAX, FLT_MAX)", "soft_range(0.0f, 1.0f)", "step(0.1f)", "default_value(0.150f)"] },
            PropertyDef { identifier: "use_gpencil_project_only_selected", kind: "bool", subtype: "", array_dims: "", label: "Project Onto Selected", description: "Project the strokes only onto selected objects", sdna: "gpencil_v3d_align", sdna_flag: "GP_PROJECT_DEPTH_ONLY_SELECTED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna(\"gpencil_v3d_align\", GP_PROJECT_DEPTH_ONLY_SELECTED)", "deg_sync_only()", "label(\"Project Onto Selected\")", "description(\"Project the strokes only onto selected objects\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "gpencil_selectmode_edit", kind: "enum", subtype: "", array_dims: "", label: "Select Mode", description: "", sdna: "gpencil_selectmode_edit", sdna_flag: "", struct_type: "", items: "rna_enum_grease_pencil_selectmode_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_VIEW3D"], modifiers: &["sdna(\"gpencil_selectmode_edit\")", "deg_sync_only()", "items(rna_enum_grease_pencil_selectmode_items)", "label(\"Select Mode\")", "animatable(false)", "context_update()", "update(NC_SPACE | ND_SPACE_VIEW3D)"] },
            PropertyDef { identifier: "use_gpencil_select_mask_point", kind: "bool", subtype: "", array_dims: "", label: "Selection Mask", description: "Only sculpt selected stroke points", sdna: "gpencil_selectmode_sculpt", sdna_flag: "GP_SCULPT_MASK_SELECTMODE_POINT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_mask_point_update\""], modifiers: &["sdna(\"gpencil_selectmode_sculpt\", GP_SCULPT_MASK_SELECTMODE_POINT)", "deg_sync_only()", "label(\"Selection Mask\")", "description(\"Only sculpt selected stroke points\")", "icon(ICON_GP_SELECT_POINTS)", "animatable(false)", "context_update()", "update(NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_mask_point_update\")"] },
            PropertyDef { identifier: "use_gpencil_select_mask_stroke", kind: "bool", subtype: "", array_dims: "", label: "Selection Mask", description: "Only sculpt selected strokes", sdna: "gpencil_selectmode_sculpt", sdna_flag: "GP_SCULPT_MASK_SELECTMODE_STROKE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_mask_stroke_update\""], modifiers: &["sdna(\"gpencil_selectmode_sculpt\", GP_SCULPT_MASK_SELECTMODE_STROKE)", "deg_sync_only()", "label(\"Selection Mask\")", "description(\"Only sculpt selected strokes\")", "icon(ICON_GP_SELECT_STROKES)", "animatable(false)", "context_update()", "update(NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_mask_stroke_update\")"] },
            PropertyDef { identifier: "use_gpencil_select_mask_segment", kind: "bool", subtype: "", array_dims: "", label: "Selection Mask", description: "Only sculpt selected stroke points between other strokes", sdna: "gpencil_selectmode_sculpt", sdna_flag: "GP_SCULPT_MASK_SELECTMODE_SEGMENT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_mask_segment_update\""], modifiers: &["sdna(\"gpencil_selectmode_sculpt\", GP_SCULPT_MASK_SELECTMODE_SEGMENT)", "deg_sync_only()", "label(\"Selection Mask\")", "description(\"Only sculpt selected stroke points between other strokes\")", "icon(ICON_GP_SELECT_BETWEEN_STROKES)", "animatable(false)", "context_update()", "update(NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_mask_segment_update\")"] },
            PropertyDef { identifier: "use_gpencil_vertex_select_mask_point", kind: "bool", subtype: "", array_dims: "", label: "Selection Mask", description: "Only paint selected stroke points", sdna: "gpencil_selectmode_vertex", sdna_flag: "GP_VERTEX_MASK_SELECTMODE_POINT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_vertex_mask_point_update\""], modifiers: &["sdna(\"gpencil_selectmode_vertex\", GP_VERTEX_MASK_SELECTMODE_POINT)", "deg_sync_only()", "label(\"Selection Mask\")", "description(\"Only paint selected stroke points\")", "icon(ICON_GP_SELECT_POINTS)", "animatable(false)", "context_update()", "update(NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_vertex_mask_point_update\")"] },
            PropertyDef { identifier: "use_gpencil_vertex_select_mask_stroke", kind: "bool", subtype: "", array_dims: "", label: "Selection Mask", description: "Only paint selected strokes", sdna: "gpencil_selectmode_vertex", sdna_flag: "GP_VERTEX_MASK_SELECTMODE_STROKE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_vertex_mask_stroke_update\""], modifiers: &["sdna(\"gpencil_selectmode_vertex\", GP_VERTEX_MASK_SELECTMODE_STROKE)", "deg_sync_only()", "label(\"Selection Mask\")", "description(\"Only paint selected strokes\")", "icon(ICON_GP_SELECT_STROKES)", "animatable(false)", "context_update()", "update(NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_vertex_mask_stroke_update\")"] },
            PropertyDef { identifier: "use_gpencil_vertex_select_mask_segment", kind: "bool", subtype: "", array_dims: "", label: "Selection Mask", description: "Only paint selected stroke points between other strokes", sdna: "gpencil_selectmode_vertex", sdna_flag: "GP_VERTEX_MASK_SELECTMODE_SEGMENT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_vertex_mask_segment_update\""], modifiers: &["sdna(\"gpencil_selectmode_vertex\", GP_VERTEX_MASK_SELECTMODE_SEGMENT)", "deg_sync_only()", "label(\"Selection Mask\")", "description(\"Only paint selected stroke points between other strokes\")", "icon(ICON_GP_SELECT_BETWEEN_STROKES)", "animatable(false)", "context_update()", "update(NC_SPACE | ND_SPACE_VIEW3D, \"rna_Gpencil_vertex_mask_segment_update\")"] },
            PropertyDef { identifier: "use_grease_pencil_multi_frame_editing", kind: "bool", subtype: "", array_dims: "", label: "Multi-frame Editing", description: "Enable multi-frame editing", sdna: "gpencil_flags", sdna_flag: "GP_USE_MULTI_FRAME_EDITING", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA, \"rna_all_grease_pencil_update\""], modifiers: &["sdna(\"gpencil_flags\", GP_USE_MULTI_FRAME_EDITING)", "deg_sync_only()", "label(\"Multi-frame Editing\")", "description(\"Enable multi-frame editing\")", "icon(ICON_GP_MULTIFRAME_EDITING)", "animatable(false)", "context_update()", "update(NC_GPENCIL | ND_DATA, \"rna_all_grease_pencil_update\")"] },
            PropertyDef { identifier: "annotation_stroke_placement_view2d", kind: "enum", subtype: "", array_dims: "", label: "Stroke Placement (2D View)", description: "", sdna: "gpencil_v2d_align", sdna_flag: "bitflag", struct_type: "", items: "annotation_stroke_placement_view2d_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna_bitflag(\"gpencil_v2d_align\")", "deg_sync_only()", "items(annotation_stroke_placement_view2d_items)", "label(\"Stroke Placement (2D View)\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "annotation_stroke_placement_view3d", kind: "enum", subtype: "", array_dims: "", label: "Annotation Stroke Placement (3D View)", description: "How annotation strokes are orientated in 3D space", sdna: "annotate_v3d_align", sdna_flag: "bitflag", struct_type: "", items: "annotation_stroke_placement_view3d_items", range: (None, None), soft_range: (None, None), default_value: "GP_PROJECT_VIEWSPACE | GP_PROJECT_CURSOR", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna_bitflag(\"annotate_v3d_align\")", "deg_sync_only()", "items(annotation_stroke_placement_view3d_items)", "default_value(GP_PROJECT_VIEWSPACE | GP_PROJECT_CURSOR)", "label(\"Annotation Stroke Placement (3D View)\")", "description(\"How annotation strokes are orientated in 3D space\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "use_annotation_stroke_endpoints", kind: "bool", subtype: "", array_dims: "", label: "Only Endpoints", description: "Only use the first and last parts of the stroke for snapping", sdna: "annotate_v3d_align", sdna_flag: "GP_PROJECT_DEPTH_STROKE_ENDPOINTS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna(\"annotate_v3d_align\", GP_PROJECT_DEPTH_STROKE_ENDPOINTS)", "deg_sync_only()", "label(\"Only Endpoints\")", "description(\"Only use the first and last parts of the stroke for snapping\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "use_annotation_project_only_selected", kind: "bool", subtype: "", array_dims: "", label: "Project Onto Selected", description: "Project the strokes only onto selected objects", sdna: "annotate_v3d_align", sdna_flag: "GP_PROJECT_DEPTH_ONLY_SELECTED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna(\"annotate_v3d_align\", GP_PROJECT_DEPTH_ONLY_SELECTED)", "deg_sync_only()", "label(\"Project Onto Selected\")", "description(\"Project the strokes only onto selected objects\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "annotation_thickness", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Annotation Stroke Thickness", description: "Thickness of annotation strokes", sdna: "annotate_thickness", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(10.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna(\"annotate_thickness\")", "deg_sync_only()", "range(1, 10)", "label(\"Annotation Stroke Thickness\")", "description(\"Thickness of annotation strokes\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "use_keyframe_insert_auto", kind: "bool", subtype: "", array_dims: "", label: "Auto Keying", description: "Automatically insert keyframes on modified properties", sdna: "autokey_mode", sdna_flag: "AUTOKEY_ON", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_ANIMATION | ND_KEYFRAME_AUTO"], modifiers: &["sdna(\"autokey_mode\", AUTOKEY_ON)", "deg_sync_only()", "label(\"Auto Keying\")", "description(\"Automatically insert keyframes on modified properties\")", "icon(ICON_RECORD_OFF, 1)", "update(NC_ANIMATION | ND_KEYFRAME_AUTO)"] },
            PropertyDef { identifier: "auto_keying_mode", kind: "enum", subtype: "", array_dims: "", label: "Auto-Keying Mode", description: "Can add additional constraints on when auto keying can insert keyframes", sdna: "autokey_mode", sdna_flag: "bitflag", struct_type: "", items: "auto_key_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna_bitflag(\"autokey_mode\")", "deg_sync_only()", "items(auto_key_items)", "label(\"Auto-Keying Mode\")", "description(\"Can add additional constraints on when auto keying can insert keyframes\")"] },
            PropertyDef { identifier: "use_record_with_nla", kind: "bool", subtype: "", array_dims: "", label: "Layered", description: "Add a new NLA Track + Strip for every loop/pass made over the animation to allow non-destructive tweaking", sdna: "keying_flag", sdna_flag: "AUTOKEY_FLAG_LAYERED_RECORD", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"keying_flag\", AUTOKEY_FLAG_LAYERED_RECORD)", "deg_sync_only()", "label(\"Layered\")", "description(\"Add a new NLA Track + Strip for every loop/pass made over the animation \"\n          \"to allow non-destructive tweaking\")"] },
            PropertyDef { identifier: "use_keyframe_insert_keyingset", kind: "bool", subtype: "", array_dims: "", label: "Auto Keyframe Insert Keying Set", description: "Automatic keyframe insertion using active Keying Set only", sdna: "keying_flag", sdna_flag: "AUTOKEY_FLAG_ONLYKEYINGSET", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"keying_flag\", AUTOKEY_FLAG_ONLYKEYINGSET)", "deg_sync_only()", "label(\"Auto Keyframe Insert Keying Set\")", "description(\"Automatic keyframe insertion using active Keying Set only\")", "icon(ICON_KEYINGSET)"] },
            PropertyDef { identifier: "use_keyframe_cycle_aware", kind: "bool", subtype: "", array_dims: "", label: "Cycle-Aware Keying", description: "For channels with cyclic extrapolation, keyframe insertion is automatically remapped inside the cycle time range, and keeps ends in sync. Curves newly added to actions with a Manual Frame Range and Cyclic Animation are automatically made cyclic.", sdna: "keying_flag", sdna_flag: "KEYING_FLAG_CYCLEAWARE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"keying_flag\", KEYING_FLAG_CYCLEAWARE)", "deg_sync_only()", "label(\"Cycle-Aware Keying\")", "description(\"For channels with cyclic extrapolation, keyframe insertion is automatically \"\n          \"remapped inside the cycle time range, and keeps ends in sync. Curves newly added to \"\n          \"actions with a Manual Frame Range and Cyclic Animation are automatically made cyclic.\")"] },
            PropertyDef { identifier: "keyframe_type", kind: "enum", subtype: "", array_dims: "", label: "New Keyframe Type", description: "Type of keyframes to create when inserting keyframes", sdna: "keyframe_type", sdna_flag: "", struct_type: "", items: "rna_enum_beztriple_keyframe_type_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"keyframe_type\")", "deg_sync_only()", "items(rna_enum_beztriple_keyframe_type_items)", "label(\"New Keyframe Type\")", "description(\"Type of keyframes to create when inserting keyframes\")", "translation_context(BLT_I18NCONTEXT_ID_ACTION)", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "anim_mirror_object", kind: "pointer", subtype: "", array_dims: "", label: "Mirror Object", description: "Object to mirror over. Leave empty and name a bone to always mirror over that bone of the active armature", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["editable()", "label(\"Mirror Object\")", "description(\"Object to mirror over. Leave empty and name a bone to always mirror \"\n          \"over that bone of the active armature\")"] },
            PropertyDef { identifier: "anim_mirror_bone", kind: "string", subtype: "", array_dims: "", label: "Mirror Bone", description: "Bone to use for the mirroring", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["name_property()", "label(\"Mirror Bone\")", "description(\"Bone to use for the mirroring\")"] },
            PropertyDef { identifier: "anim_relative_object", kind: "pointer", subtype: "", array_dims: "", label: "Relative Object", description: "Object to which matrices are made relative", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["editable()", "label(\"Relative Object\")", "description(\"Object to which matrices are made relative\")"] },
            PropertyDef { identifier: "anim_fix_to_cam_use_loc", kind: "bool", subtype: "", array_dims: "", label: "Use Location for Camera Fix", description: "Create location keys when fixing to the scene camera", sdna: "fix_to_cam_flag", sdna_flag: "FIX_TO_CAM_FLAG_USE_LOC", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"fix_to_cam_flag\", FIX_TO_CAM_FLAG_USE_LOC)", "label(\"Use Location for Camera Fix\")", "description(\"Create location keys when fixing to the scene camera\")"] },
            PropertyDef { identifier: "anim_fix_to_cam_use_rot", kind: "bool", subtype: "", array_dims: "", label: "Use Rotation for Camera Fix", description: "Create rotation keys when fixing to the scene camera", sdna: "fix_to_cam_flag", sdna_flag: "FIX_TO_CAM_FLAG_USE_ROT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"fix_to_cam_flag\", FIX_TO_CAM_FLAG_USE_ROT)", "label(\"Use Rotation for Camera Fix\")", "description(\"Create rotation keys when fixing to the scene camera\")"] },
            PropertyDef { identifier: "anim_fix_to_cam_use_scale", kind: "bool", subtype: "", array_dims: "", label: "Use Scale for Camera Fix", description: "Create scale keys when fixing to the scene camera", sdna: "fix_to_cam_flag", sdna_flag: "FIX_TO_CAM_FLAG_USE_SCALE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"fix_to_cam_flag\", FIX_TO_CAM_FLAG_USE_SCALE)", "label(\"Use Scale for Camera Fix\")", "description(\"Create scale keys when fixing to the scene camera\")"] },
            PropertyDef { identifier: "uv_select_mode", kind: "enum", subtype: "", array_dims: "", label: "UV Selection Mode", description: "UV selection and display mode", sdna: "uv_selectmode", sdna_flag: "", struct_type: "", items: "rna_enum_mesh_select_mode_uv_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_IMAGE, \"rna_Scene_uv_select_mode_update\""], modifiers: &["sdna(\"uv_selectmode\")", "deg_sync_only()", "force_undo()", "items(rna_enum_mesh_select_mode_uv_items)", "label(\"UV Selection Mode\")", "description(\"UV selection and display mode\")", "context_update()", "update(NC_SPACE | ND_SPACE_IMAGE, \"rna_Scene_uv_select_mode_update\")"] },
            PropertyDef { identifier: "uv_sticky_select_mode", kind: "enum", subtype: "", array_dims: "", label: "Sticky Selection Mode", description: "Method for extending UV vertex selection", sdna: "uv_sticky", sdna_flag: "", struct_type: "", items: "uv_sticky_mode_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_IMAGE, \"rna_Scene_uv_sticky_select_mode_update\""], modifiers: &["sdna(\"uv_sticky\")", "deg_sync_only()", "force_undo()", "items(uv_sticky_mode_items)", "label(\"Sticky Selection Mode\")", "description(\"Method for extending UV vertex selection\")", "context_update()", "update(NC_SPACE | ND_SPACE_IMAGE, \"rna_Scene_uv_sticky_select_mode_update\")"] },
            PropertyDef { identifier: "use_uv_select_sync", kind: "bool", subtype: "", array_dims: "", label: "UV Sync Selection", description: "Keep UV and edit mode mesh selection in sync", sdna: "uv_flag", sdna_flag: "UV_FLAG_SELECT_SYNC", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_IMAGE, \"rna_Scene_uv_select_sync_update\""], modifiers: &["sdna(\"uv_flag\", UV_FLAG_SELECT_SYNC)", "deg_sync_only()", "force_undo()", "label(\"UV Sync Selection\")", "description(\"Keep UV and edit mode mesh selection in sync\")", "icon(ICON_UV_SYNC_SELECT)", "context_update()", "update(NC_SPACE | ND_SPACE_IMAGE, \"rna_Scene_uv_select_sync_update\")"] },
            PropertyDef { identifier: "use_uv_select_island", kind: "bool", subtype: "", array_dims: "", label: "UV Island Selection", description: "Island selection", sdna: "uv_flag", sdna_flag: "UV_FLAG_SELECT_ISLAND", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_IMAGE"], modifiers: &["sdna(\"uv_flag\", UV_FLAG_SELECT_ISLAND)", "deg_sync_only()", "force_undo()", "label(\"UV Island Selection\")", "description(\"Island selection\")", "icon(ICON_UV_ISLANDSEL)", "update(NC_SPACE | ND_SPACE_IMAGE)"] },
            PropertyDef { identifier: "show_uv_local_view", kind: "bool", subtype: "", array_dims: "", label: "UV Local View", description: "Display only faces with the currently displayed image assigned", sdna: "uv_flag", sdna_flag: "UV_FLAG_SHOW_SAME_IMAGE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_IMAGE"], modifiers: &["sdna(\"uv_flag\", UV_FLAG_SHOW_SAME_IMAGE)", "deg_sync_only()", "label(\"UV Local View\")", "description(\"Display only faces with the currently displayed image assigned\")", "update(NC_SPACE | ND_SPACE_IMAGE)"] },
            PropertyDef { identifier: "use_uv_custom_region", kind: "bool", subtype: "", array_dims: "", label: "UV Custom Region", description: "Custom defined region", sdna: "uv_flag", sdna_flag: "UV_FLAG_CUSTOM_REGION", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_IMAGE"], modifiers: &["sdna(\"uv_flag\", UV_FLAG_CUSTOM_REGION)", "skip_save()", "label(\"UV Custom Region\")", "description(\"Custom defined region\")", "update(NC_SPACE | ND_SPACE_IMAGE)"] },
            PropertyDef { identifier: "mesh_select_mode", kind: "bool_array", subtype: "", array_dims: "3", label: "Mesh Selection Mode", description: "Which mesh elements selection works on", sdna: "selectmode", sdna_flag: "bitset:1 << 0", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_Scene_editmesh_select_mode_set"], updates: &["\"rna_Scene_editmesh_select_mode_update\""], modifiers: &["sdna_bitset(\"selectmode\", 1 << 0)", "deg_sync_only()", "force_undo()", "funcs(nullptr, \"rna_Scene_editmesh_select_mode_set\")", "editable_func(\"rna_ID_owner_editable_if_in_bmain\")", "label(\"Mesh Selection Mode\")", "description(\"Which mesh elements selection works on\")", "context_update()", "update(\"rna_Scene_editmesh_select_mode_update\")"] },
            PropertyDef { identifier: "vertex_group_weight", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Vertex Group Weight", description: "Weight to assign in vertex groups", sdna: "vgroup_weight", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"vgroup_weight\")", "deg_sync_only()", "label(\"Vertex Group Weight\")", "description(\"Weight to assign in vertex groups\")"] },
            PropertyDef { identifier: "use_edge_path_live_unwrap", kind: "bool", subtype: "", array_dims: "", label: "Live Unwrap", description: "Changing edge seams recalculates UV unwrap", sdna: "edge_mode_live_unwrap", sdna_flag: "1", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"edge_mode_live_unwrap\", 1)", "deg_sync_only()", "label(\"Live Unwrap\")", "description(\"Changing edge seams recalculates UV unwrap\")"] },
            PropertyDef { identifier: "normal_vector", kind: "float_array", subtype: "PROP_XYZ", array_dims: "3", label: "Normal Vector", description: "Normal vector used to copy, add or multiply", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (Some(-10000.0_f64), Some(10000.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &[], modifiers: &["label(\"Normal Vector\")", "description(\"Normal vector used to copy, add or multiply\")", "soft_range(-10000.0, 10000.0)", "step(1)"] },
            PropertyDef { identifier: "curve_paint_settings", kind: "pointer", subtype: "", array_dims: "", label: "Curve Paint Settings", description: "", sdna: "", sdna_flag: "", struct_type: "CurvePaintSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"CurvePaintSettings\")", "label(\"Curve Paint Settings\")", "description(nullptr)"] },
            PropertyDef { identifier: "statvis", kind: "pointer", subtype: "", array_dims: "", label: "Mesh Statistics Visualization", description: "", sdna: "", sdna_flag: "", struct_type: "MeshStatVis", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"MeshStatVis\")", "label(\"Mesh Statistics Visualization\")", "description(nullptr)"] },
            PropertyDef { identifier: "custom_bevel_profile_preset", kind: "pointer", subtype: "", array_dims: "", label: "Curve Profile Widget", description: "Used for defining a profile's path", sdna: "custom_bevel_profile_preset", sdna_flag: "", struct_type: "CurveProfile", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"custom_bevel_profile_preset\")", "struct_type(\"CurveProfile\")", "label(\"Curve Profile Widget\")", "description(\"Used for defining a profile's path\")"] },
            PropertyDef { identifier: "sequencer_tool_settings", kind: "pointer", subtype: "", array_dims: "", label: "Sequencer Tool Settings", description: "", sdna: "", sdna_flag: "", struct_type: "SequencerToolSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"SequencerToolSettings\")", "label(\"Sequencer Tool Settings\")", "description(nullptr)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SequencerToolSettings", base: "", label: "Sequencer Tool Settings", description: "", sdna: "", path_func: "rna_SequencerToolSettings_path",
        modifiers: &["path_func(\"rna_SequencerToolSettings_path\")", "label(\"Sequencer Tool Settings\")", "undo(false)"],
        properties: &[
            PropertyDef { identifier: "fit_method", kind: "enum", subtype: "", array_dims: "", label: "Fit Method", description: "Scale fit method", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_strip_scale_method_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["items(rna_enum_strip_scale_method_items)", "label(\"Fit Method\")", "description(\"Scale fit method\")"] },
            PropertyDef { identifier: "snap_to_current_frame", kind: "bool", subtype: "", array_dims: "", label: "Current Frame", description: "Snap to current frame", sdna: "snap_mode", sdna_flag: "SEQ_SNAP_TO_CURRENT_FRAME", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_mode\", SEQ_SNAP_TO_CURRENT_FRAME)", "label(\"Current Frame\")", "description(\"Snap to current frame\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_to_hold_offset", kind: "bool", subtype: "", array_dims: "", label: "Holds", description: "Snap to underlying strip content start and end in cases where the strip length extends beyond this range, producing holds", sdna: "snap_mode", sdna_flag: "SEQ_SNAP_TO_STRIP_HOLD", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_mode\", SEQ_SNAP_TO_STRIP_HOLD)", "label(\"Holds\")", "description(\"Snap to underlying strip content start and end in cases where the \"\n          \"strip length extends beyond this range, producing holds\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_to_markers", kind: "bool", subtype: "", array_dims: "", label: "Markers", description: "Snap to markers", sdna: "snap_mode", sdna_flag: "SEQ_SNAP_TO_MARKERS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_mode\", SEQ_SNAP_TO_MARKERS)", "label(\"Markers\")", "description(\"Snap to markers\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_to_retiming_keys", kind: "bool", subtype: "", array_dims: "", label: "Retiming Keys", description: "Snap to retiming keys", sdna: "snap_mode", sdna_flag: "SEQ_SNAP_TO_RETIMING", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_mode\", SEQ_SNAP_TO_RETIMING)", "label(\"Retiming Keys\")", "description(\"Snap to retiming keys\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_to_frame_range", kind: "bool", subtype: "", array_dims: "", label: "Frame Range", description: "Snap to preview or scene start and end frame", sdna: "snap_mode", sdna_flag: "SEQ_SNAP_TO_FRAME_RANGE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_mode\", SEQ_SNAP_TO_FRAME_RANGE)", "label(\"Frame Range\")", "description(\"Snap to preview or scene start and end frame\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_to_borders", kind: "bool", subtype: "", array_dims: "", label: "Borders", description: "Snap to preview borders", sdna: "snap_mode", sdna_flag: "SEQ_SNAP_TO_PREVIEW_BORDERS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_mode\", SEQ_SNAP_TO_PREVIEW_BORDERS)", "label(\"Borders\")", "description(\"Snap to preview borders\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_to_center", kind: "bool", subtype: "", array_dims: "", label: "Center", description: "Snap to preview center", sdna: "snap_mode", sdna_flag: "SEQ_SNAP_TO_PREVIEW_CENTER", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_mode\", SEQ_SNAP_TO_PREVIEW_CENTER)", "label(\"Center\")", "description(\"Snap to preview center\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_to_strips_preview", kind: "bool", subtype: "", array_dims: "", label: "Other Strips", description: "Snap to borders and origins of deselected, visible strips", sdna: "snap_mode", sdna_flag: "SEQ_SNAP_TO_STRIPS_PREVIEW", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_TOOLSETTINGS"], modifiers: &["sdna(\"snap_mode\", SEQ_SNAP_TO_STRIPS_PREVIEW)", "label(\"Other Strips\")", "description(\"Snap to borders and origins of deselected, visible strips\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropertyDef { identifier: "snap_ignore_muted", kind: "bool", subtype: "", array_dims: "", label: "Ignore Muted Strips", description: "Don't snap to hidden strips", sdna: "snap_flag", sdna_flag: "SEQ_SNAP_IGNORE_MUTED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"snap_flag\", SEQ_SNAP_IGNORE_MUTED)", "label(\"Ignore Muted Strips\")", "description(\"Don't snap to hidden strips\")"] },
            PropertyDef { identifier: "snap_ignore_sound", kind: "bool", subtype: "", array_dims: "", label: "Ignore Sound Strips", description: "Don't snap to sound strips", sdna: "snap_flag", sdna_flag: "SEQ_SNAP_IGNORE_SOUND", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"snap_flag\", SEQ_SNAP_IGNORE_SOUND)", "label(\"Ignore Sound Strips\")", "description(\"Don't snap to sound strips\")"] },
            PropertyDef { identifier: "use_snap_current_frame_to_strips", kind: "bool", subtype: "", array_dims: "", label: "Snap Current Frame to Strips", description: "Snap current frame to strip start or end", sdna: "snap_flag", sdna_flag: "SEQ_SNAP_CURRENT_FRAME_TO_STRIPS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"snap_flag\", SEQ_SNAP_CURRENT_FRAME_TO_STRIPS)", "label(\"Snap Current Frame to Strips\")", "description(\"Snap current frame to strip start or end\")"] },
            PropertyDef { identifier: "snap_to_all_channels", kind: "bool", subtype: "", array_dims: "", label: "All Channels", description: "Allow snapping to any channel. If disabled, only snap to strips currently on the same channel as transformed strips", sdna: "snap_flag", sdna_flag: "SEQ_SNAP_TO_ALL_CHANNEL_STRIPS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"snap_flag\", SEQ_SNAP_TO_ALL_CHANNEL_STRIPS)", "label(\"All Channels\")", "description(\"Allow snapping to any channel. If disabled, only snap to strips \"\n          \"currently on the same channel as transformed strips\")"] },
            PropertyDef { identifier: "snap_distance", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Snapping Distance", description: "Maximum distance for snapping in pixels", sdna: "snap_distance", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (Some(0.0_f64), Some(50.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"snap_distance\")", "soft_range(0, 50)", "label(\"Snapping Distance\")", "description(\"Maximum distance for snapping in pixels\")"] },
            PropertyDef { identifier: "overlap_mode", kind: "enum", subtype: "", array_dims: "", label: "Overlap Mode", description: "How to resolve overlap after transformation", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_strip_overlap_mode_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["items(rna_enum_strip_overlap_mode_items)", "label(\"Overlap Mode\")", "description(\"How to resolve overlap after transformation\")"] },
            PropertyDef { identifier: "ripple_all_channels", kind: "bool", subtype: "", array_dims: "", label: "All Channels", description: "Ripple strips on other channels too, else only strips on the same channels as the edited strips", sdna: "ripple_flag", sdna_flag: "SEQ_RIPPLE_ALL_CHANNELS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"ripple_flag\", SEQ_RIPPLE_ALL_CHANNELS)", "label(\"All Channels\")", "description(\"Ripple strips on other channels too, else only strips on the same \"\n          \"channels as the edited strips\")"] },
            PropertyDef { identifier: "ripple_markers", kind: "bool", subtype: "", array_dims: "", label: "Markers", description: "Ripple markers along with strips", sdna: "ripple_flag", sdna_flag: "SEQ_RIPPLE_MARKERS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"ripple_flag\", SEQ_RIPPLE_MARKERS)", "label(\"Markers\")", "description(\"Ripple markers along with strips\")"] },
            PropertyDef { identifier: "ripple_clear_ranges", kind: "bool", subtype: "", array_dims: "", label: "Clear Ranges", description: "Delete strip contents inside the removed ranges on rippled channels so later strips close the full gap, else ripple later strips only as far as they can", sdna: "ripple_flag", sdna_flag: "SEQ_RIPPLE_CLEAR_RANGES", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"ripple_flag\", SEQ_RIPPLE_CLEAR_RANGES)", "label(\"Clear Ranges\")", "description(\"Delete strip contents inside the removed ranges on rippled channels so later strips \"\n          \"close the full gap, else ripple later strips only as far as they can\")"] },
            PropertyDef { identifier: "ripple_insert", kind: "bool", subtype: "", array_dims: "", label: "Insert", description: "Split strips at the leftmost edited handle and push the remainder aside, else ripple only as far as needed to resolve the overlap", sdna: "ripple_flag", sdna_flag: "SEQ_RIPPLE_INSERT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_SEQUENCER"], modifiers: &["sdna(\"ripple_flag\", SEQ_RIPPLE_INSERT)", "label(\"Insert\")", "description(\"Split strips at the leftmost edited handle and push the remainder \"\n          \"aside, else ripple only as far as needed to resolve the overlap\")", "update(NC_SPACE | ND_SPACE_SEQUENCER)"] },
            PropertyDef { identifier: "pivot_point", kind: "enum", subtype: "", array_dims: "", label: "Pivot Point", description: "Rotation or scaling pivot point", sdna: "", sdna_flag: "", struct_type: "", items: "pivot_points", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_SEQUENCER"], modifiers: &["items(pivot_points)", "label(\"Pivot Point\")", "description(\"Rotation or scaling pivot point\")", "update(NC_SPACE | ND_SPACE_SEQUENCER)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "CurvePaintSettings", base: "", label: "Curve Paint Settings", description: "", sdna: "", path_func: "rna_CurvePaintSettings_path",
        modifiers: &["path_func(\"rna_CurvePaintSettings_path\")", "label(\"Curve Paint Settings\")", "undo(false)"],
        properties: &[
            PropertyDef { identifier: "curve_type", kind: "enum", subtype: "", array_dims: "", label: "Type", description: "Type of curve to use for new strokes", sdna: "curve_type", sdna_flag: "", struct_type: "", items: "curve_type_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "sdna(\"curve_type\")", "items(curve_type_items)", "label(\"Type\")", "description(\"Type of curve to use for new strokes\")"] },
            PropertyDef { identifier: "use_corners_detect", kind: "bool", subtype: "", array_dims: "", label: "Detect Corners", description: "Detect corners and use non-aligned handles", sdna: "flag", sdna_flag: "CURVE_PAINT_FLAG_CORNERS_DETECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "sdna(\"flag\", CURVE_PAINT_FLAG_CORNERS_DETECT)", "label(\"Detect Corners\")", "description(\"Detect corners and use non-aligned handles\")"] },
            PropertyDef { identifier: "use_pressure_radius", kind: "bool", subtype: "", array_dims: "", label: "Use Pressure", description: "Map tablet pressure to curve radius", sdna: "flag", sdna_flag: "CURVE_PAINT_FLAG_PRESSURE_RADIUS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "sdna(\"flag\", CURVE_PAINT_FLAG_PRESSURE_RADIUS)", "icon(ICON_STYLUS_PRESSURE)", "label(\"Use Pressure\")", "description(\"Map tablet pressure to curve radius\")"] },
            PropertyDef { identifier: "use_stroke_endpoints", kind: "bool", subtype: "", array_dims: "", label: "Only First", description: "Use the start of the stroke for the depth", sdna: "flag", sdna_flag: "CURVE_PAINT_FLAG_DEPTH_STROKE_ENDPOINTS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "sdna(\"flag\", CURVE_PAINT_FLAG_DEPTH_STROKE_ENDPOINTS)", "label(\"Only First\")", "description(\"Use the start of the stroke for the depth\")"] },
            PropertyDef { identifier: "use_offset_absolute", kind: "bool", subtype: "", array_dims: "", label: "Absolute Offset", description: "Apply a fixed offset (don't scale by the radius)", sdna: "flag", sdna_flag: "CURVE_PAINT_FLAG_DEPTH_STROKE_OFFSET_ABS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "sdna(\"flag\", CURVE_PAINT_FLAG_DEPTH_STROKE_OFFSET_ABS)", "label(\"Absolute Offset\")", "description(\"Apply a fixed offset (don't scale by the radius)\")"] },
            PropertyDef { identifier: "use_project_only_selected", kind: "bool", subtype: "", array_dims: "", label: "Project Onto Selected", description: "Project the strokes only onto selected objects", sdna: "flag", sdna_flag: "CURVE_PAINT_FLAG_DEPTH_ONLY_SELECTED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "sdna(\"flag\", CURVE_PAINT_FLAG_DEPTH_ONLY_SELECTED)", "label(\"Project Onto Selected\")", "description(\"Project the strokes only onto selected objects\")"] },
            PropertyDef { identifier: "error_threshold", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Tolerance", description: "Allow deviation for a smoother, less precise line", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(100.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "range(1, 100)", "label(\"Tolerance\")", "description(\"Allow deviation for a smoother, less precise line\")"] },
            PropertyDef { identifier: "fit_method", kind: "enum", subtype: "PROP_PIXEL", array_dims: "", label: "Method", description: "Curve fitting method", sdna: "fit_method", sdna_flag: "", struct_type: "", items: "rna_enum_curve_fit_method_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "sdna(\"fit_method\")", "items(rna_enum_curve_fit_method_items)", "label(\"Method\")", "description(\"Curve fitting method\")"] },
            PropertyDef { identifier: "corner_angle", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Corner Angle", description: "Angles above this are considered corners", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "range(0, M_PI)", "label(\"Corner Angle\")", "description(\"Angles above this are considered corners\")"] },
            PropertyDef { identifier: "radius_min", kind: "float", subtype: "", array_dims: "", label: "Radius Min", description: "Minimum radius when the minimum pressure is applied (also the minimum when tapering)", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100.0_f64)), soft_range: (Some(0.0_f64), Some(10.0_f64)), default_value: "", step: None, precision: Some(2_i32), funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "range(0.0, 100.0)", "soft_range(0.0f, 10.0)", "precision(2)", "label(\"Radius Min\")", "description(\"Minimum radius when the minimum pressure is applied (also the minimum when tapering)\")"] },
            PropertyDef { identifier: "radius_max", kind: "float", subtype: "", array_dims: "", label: "Radius Max", description: "Radius to use when the maximum pressure is applied (or when a tablet isn't used)", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100.0_f64)), soft_range: (Some(0.0_f64), Some(10.0_f64)), default_value: "", step: None, precision: Some(2_i32), funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "range(0.0, 100.0)", "soft_range(0.0f, 10.0)", "precision(2)", "label(\"Radius Max\")", "description(\"Radius to use when the maximum pressure is applied (or when a tablet isn't used)\")"] },
            PropertyDef { identifier: "radius_taper_start", kind: "float", subtype: "", array_dims: "", label: "Radius Min", description: "Taper factor for the radius of each point along the curve", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "range(0.0, 1.0)", "step(1)", "precision(2)", "label(\"Radius Min\")", "description(\"Taper factor for the radius of each point along the curve\")"] },
            PropertyDef { identifier: "radius_taper_end", kind: "float", subtype: "", array_dims: "", label: "Radius Max", description: "Taper factor for the radius of each point along the curve", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(10.0_f64)), soft_range: (Some(0.0_f64), Some(1.0_f64)), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "range(0.0, 10.0)", "soft_range(0.0f, 1.0)", "step(1)", "precision(2)", "label(\"Radius Max\")", "description(\"Taper factor for the radius of each point along the curve\")"] },
            PropertyDef { identifier: "surface_offset", kind: "float", subtype: "", array_dims: "", label: "Offset", description: "Offset the stroke from the surface", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(-10.0_f64), Some(10.0_f64)), soft_range: (Some(-1.0_f64), Some(1.0_f64)), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "range(-10.0, 10.0)", "soft_range(-1.0f, 1.0)", "step(1)", "precision(2)", "label(\"Offset\")", "description(\"Offset the stroke from the surface\")"] },
            PropertyDef { identifier: "depth_mode", kind: "enum", subtype: "", array_dims: "", label: "Depth", description: "Method of projecting depth", sdna: "depth_mode", sdna_flag: "", struct_type: "", items: "depth_mode_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "sdna(\"depth_mode\")", "items(depth_mode_items)", "label(\"Depth\")", "description(\"Method of projecting depth\")"] },
            PropertyDef { identifier: "surface_plane", kind: "enum", subtype: "", array_dims: "", label: "Plane", description: "Plane for projected stroke", sdna: "surface_plane", sdna_flag: "", struct_type: "", items: "surface_plane_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["deg_sync_only()", "sdna(\"surface_plane\")", "items(surface_plane_items)", "label(\"Plane\")", "description(\"Plane for projected stroke\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "MeshStatVis", base: "", label: "Mesh Visualize Statistics", description: "", sdna: "", path_func: "rna_MeshStatVis_path",
        modifiers: &["path_func(\"rna_MeshStatVis_path\")", "label(\"Mesh Visualize Statistics\")", "undo(false)"],
        properties: &[
            PropertyDef { identifier: "type", kind: "enum", subtype: "", array_dims: "", label: "Type", description: "Type of data to visualize/check", sdna: "", sdna_flag: "", struct_type: "", items: "stat_type", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["items(stat_type)", "label(\"Type\")", "description(\"Type of data to visualize/check\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "overhang_min", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Overhang Min", description: "Minimum angle to display", sdna: "overhang_min", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"overhang_min\")", "range(0.0f, DEG2RADF(180.0f))", "label(\"Overhang Min\")", "description(\"Minimum angle to display\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "overhang_max", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Overhang Max", description: "Maximum angle to display", sdna: "overhang_max", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"overhang_max\")", "range(0.0f, DEG2RADF(180.0f))", "label(\"Overhang Max\")", "description(\"Maximum angle to display\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "overhang_axis", kind: "enum", subtype: "", array_dims: "", label: "Axis", description: "", sdna: "overhang_axis", sdna_flag: "", struct_type: "", items: "rna_enum_object_axis_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"overhang_axis\")", "items(rna_enum_object_axis_items)", "label(\"Axis\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "thickness_min", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Thickness Min", description: "Minimum for measuring thickness", sdna: "thickness_min", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1000.0_f64)), soft_range: (Some(0.0_f64), Some(100.0_f64)), default_value: "", step: Some(0.001_f64), precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"thickness_min\")", "range(0.0f, 1000.0)", "soft_range(0.0f, 100.0)", "step(0.001)", "label(\"Thickness Min\")", "description(\"Minimum for measuring thickness\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "thickness_max", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Thickness Max", description: "Maximum for measuring thickness", sdna: "thickness_max", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1000.0_f64)), soft_range: (Some(0.0_f64), Some(100.0_f64)), default_value: "", step: Some(0.001_f64), precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"thickness_max\")", "range(0.0f, 1000.0)", "soft_range(0.0f, 100.0)", "step(0.001)", "label(\"Thickness Max\")", "description(\"Maximum for measuring thickness\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "thickness_samples", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Samples", description: "Number of samples to test per face", sdna: "thickness_samples", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(32.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"thickness_samples\")", "range(1, 32)", "label(\"Samples\")", "description(\"Number of samples to test per face\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "distort_min", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Distort Min", description: "Minimum angle to display", sdna: "distort_min", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"distort_min\")", "range(0.0f, DEG2RADF(180.0f))", "label(\"Distort Min\")", "description(\"Minimum angle to display\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "distort_max", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Distort Max", description: "Maximum angle to display", sdna: "distort_max", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"distort_max\")", "range(0.0f, DEG2RADF(180.0f))", "label(\"Distort Max\")", "description(\"Maximum angle to display\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "sharp_min", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Sharpness Min", description: "Minimum angle to display", sdna: "sharp_min", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"sharp_min\")", "range(-DEG2RADF(180.0f), DEG2RADF(180.0f))", "label(\"Sharpness Min\")", "description(\"Minimum angle to display\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
            PropertyDef { identifier: "sharp_max", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Sharpness Max", description: "Maximum angle to display", sdna: "sharp_max", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_EditMesh_update\""], modifiers: &["sdna(\"sharp_max\")", "range(-DEG2RADF(180.0f), DEG2RADF(180.0f))", "label(\"Sharpness Max\")", "description(\"Maximum angle to display\")", "context_update()", "update(\"rna_EditMesh_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "UnitSettings", base: "", label: "Unit Settings", description: "", sdna: "", path_func: "rna_UnitSettings_path",
        modifiers: &["label(\"Unit Settings\")", "nested(brna, \"Scene\")", "path_func(\"rna_UnitSettings_path\")"],
        properties: &[
            PropertyDef { identifier: "system", kind: "enum", subtype: "", array_dims: "", label: "Unit System", description: "The unit system to use for user interface controls", sdna: "", sdna_flag: "", struct_type: "", items: "unit_systems", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_WINDOW, \"rna_UnitSettings_system_update\""], modifiers: &["items(unit_systems)", "label(\"Unit System\")", "description(\"The unit system to use for user interface controls\")", "update(NC_WINDOW, \"rna_UnitSettings_system_update\")"] },
            PropertyDef { identifier: "system_rotation", kind: "enum", subtype: "", array_dims: "", label: "Rotation Units", description: "Unit to use for displaying/editing rotation values", sdna: "", sdna_flag: "", struct_type: "", items: "rotation_units", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_WINDOW"], modifiers: &["items(rotation_units)", "label(\"Rotation Units\")", "description(\"Unit to use for displaying/editing rotation values\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "scale_length", kind: "float", subtype: "PROP_UNSIGNED", array_dims: "", label: "Unit Scale", description: "Scale to use when converting between Blender units and dimensions. When working at microscopic or astronomical scale, a small or large unit scale respectively can be used to avoid numerical precision problems", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1e-09_f64), Some(1000000000.0_f64)), soft_range: (Some(0.001_f64), Some(100.0_f64)), default_value: "", step: Some(0.1_f64), precision: Some(6_i32), funcs: &[], updates: &["NC_WINDOW"], modifiers: &["label(\"Unit Scale\")", "description(\"Scale to use when converting between Blender units and dimensions.\"\n          \" When working at microscopic or astronomical scale, a small or large unit scale\"\n          \" respectively can be used to avoid numerical precision problems\")", "range(1e-9f, 1e+9f)", "soft_range(0.001, 100.0)", "step(0.1)", "precision(6)", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "use_separate", kind: "bool", subtype: "", array_dims: "", label: "Separate Units", description: "Display units in pairs (e.g. 1m 0cm)", sdna: "flag", sdna_flag: "USER_UNIT_OPT_SPLIT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_WINDOW"], modifiers: &["sdna(\"flag\", USER_UNIT_OPT_SPLIT)", "label(\"Separate Units\")", "description(\"Display units in pairs (e.g. 1m 0cm)\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "length_unit", kind: "enum", subtype: "", array_dims: "", label: "Length Unit", description: "Unit that will be used to display length values", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_dummy_DEFAULT_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_UnitSettings_length_unit_itemf"], updates: &["NC_WINDOW"], modifiers: &["items(rna_enum_dummy_DEFAULT_items)", "funcs(nullptr, nullptr, \"rna_UnitSettings_length_unit_itemf\")", "label(\"Length Unit\")", "description(\"Unit that will be used to display length values\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "mass_unit", kind: "enum", subtype: "", array_dims: "", label: "Mass Unit", description: "Unit that will be used to display mass values", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_dummy_DEFAULT_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_UnitSettings_mass_unit_itemf"], updates: &["NC_WINDOW"], modifiers: &["items(rna_enum_dummy_DEFAULT_items)", "funcs(nullptr, nullptr, \"rna_UnitSettings_mass_unit_itemf\")", "label(\"Mass Unit\")", "description(\"Unit that will be used to display mass values\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "time_unit", kind: "enum", subtype: "", array_dims: "", label: "Time Unit", description: "Unit that will be used to display time values", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_dummy_DEFAULT_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_UnitSettings_time_unit_itemf"], updates: &["NC_WINDOW"], modifiers: &["items(rna_enum_dummy_DEFAULT_items)", "funcs(nullptr, nullptr, \"rna_UnitSettings_time_unit_itemf\")", "label(\"Time Unit\")", "description(\"Unit that will be used to display time values\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "temperature_unit", kind: "enum", subtype: "", array_dims: "", label: "Temperature Unit", description: "Unit that will be used to display temperature values", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_dummy_DEFAULT_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_UnitSettings_temperature_unit_itemf"], updates: &["NC_WINDOW"], modifiers: &["items(rna_enum_dummy_DEFAULT_items)", "funcs(nullptr, nullptr, \"rna_UnitSettings_temperature_unit_itemf\")", "label(\"Temperature Unit\")", "description(\"Unit that will be used to display temperature values\")", "update(NC_WINDOW)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ViewLayerEEVEE", base: "", label: "EEVEE Settings", description: "View Layer settings for EEVEE", sdna: "", path_func: "rna_ViewLayerEEVEE_path",
        modifiers: &["path_func(\"rna_ViewLayerEEVEE_path\")", "label(\"EEVEE Settings\")", "description(\"View Layer settings for EEVEE\")"],
        properties: &[
            PropertyDef { identifier: "use_pass_volume_direct", kind: "bool", subtype: "", array_dims: "", label: "Volume Light", description: "Deliver volume direct light pass", sdna: "render_passes", sdna_flag: "EEVEE_RENDER_PASS_VOLUME_LIGHT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"render_passes\", EEVEE_RENDER_PASS_VOLUME_LIGHT)", "label(\"Volume Light\")", "description(\"Deliver volume direct light pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "use_pass_bloom", kind: "bool", subtype: "", array_dims: "", label: "Bloom", description: "Deliver bloom pass (deprecated)", sdna: "render_passes", sdna_flag: "0", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"render_passes\", 0)", "label(\"Bloom\")", "description(\"Deliver bloom pass (deprecated)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "use_pass_transparent", kind: "bool", subtype: "", array_dims: "", label: "Transparent", description: "Deliver alpha blended surfaces in a separate pass", sdna: "render_passes", sdna_flag: "EEVEE_RENDER_PASS_TRANSPARENT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"render_passes\", EEVEE_RENDER_PASS_TRANSPARENT)", "label(\"Transparent\")", "description(\"Deliver alpha blended surfaces in a separate pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "ambient_occlusion_distance", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Distance", description: "Distance of object that contribute to the ambient occlusion effect", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100000.0_f64)), soft_range: (Some(0.0_f64), Some(100.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(0.0f, 100000.0f)", "soft_range(0.0f, 100.0f)", "step(1)", "label(\"Distance\")", "description(\"Distance of object that contribute to the ambient occlusion effect\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "denoising_store_passes", kind: "bool", subtype: "", array_dims: "", label: "Denoising Data", description: "Deliver denoising passes", sdna: "denoising_pass_flags", sdna_flag: "EEVEE_DENOISING_PASS_STORE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"denoising_pass_flags\", EEVEE_DENOISING_PASS_STORE)", "label(\"Denoising Data\")", "description(\"Deliver denoising passes\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "denoising_pass_use_albedo_roughness_weighting", kind: "bool", subtype: "", array_dims: "", label: "Denoising Pass Albedo Roughness Weighting", description: "Use roughness-based weighting of the albedo for the denoising feature passes", sdna: "denoising_pass_flags", sdna_flag: "EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"denoising_pass_flags\", EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING)", "label(\"Denoising Pass Albedo Roughness Weighting\")", "description(\"Use roughness-based weighting of the albedo for the denoising feature passes\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "AOVs", base: "", label: "List of AOVs", description: "Collection of AOVs", sdna: "ViewLayer", path_func: "",
        modifiers: &["sdna(\"ViewLayer\")", "label(\"List of AOVs\")", "description(\"Collection of AOVs\")"],
        properties: &[
        ],
        functions: &[
            FunctionDef {
                identifier: "add", callback: "BKE_view_layer_add_aov", description: "", modifiers: &[],
                params: &[
                    PropertyDef { identifier: "aov", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Newly created AOV", sdna: "", sdna_flag: "", struct_type: "AOV", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"AOV\")", "label(\"\")", "description(\"Newly created AOV\")", "never_null()", "function_return()"] },
                ],
            },
            FunctionDef {
                identifier: "remove", callback: "rna_ViewLayer_remove_aov", description: "Remove an AOV", modifiers: &["description(\"Remove an AOV\")", "use_reports()"],
                params: &[
                    PropertyDef { identifier: "aov", kind: "pointer", subtype: "", array_dims: "", label: "", description: "AOV to remove", sdna: "", sdna_flag: "", struct_type: "AOV", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"AOV\")", "label(\"\")", "description(\"AOV to remove\")", "never_null()", "required()"] },
                ],
            },
        ],
    },
    StructDef {
        name: "AOV", base: "", label: "Shader AOV", description: "", sdna: "ViewLayerAOV", path_func: "",
        modifiers: &["sdna(\"ViewLayerAOV\")", "label(\"Shader AOV\")"],
        properties: &[
            PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "Name", description: "Name of the AOV", sdna: "name", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"name\")", "animatable(false)", "label(\"Name\")", "description(\"Name of the AOV\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "name_property()"] },
            PropertyDef { identifier: "is_valid", kind: "bool", subtype: "", array_dims: "", label: "Valid", description: "Is the name of the AOV conflicting", sdna: "flag", sdna_flag: "negative:AOV_CONFLICT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna_negative(\"flag\", AOV_CONFLICT)", "label(\"Valid\")", "description(\"Is the name of the AOV conflicting\")"] },
            PropertyDef { identifier: "type", kind: "enum", subtype: "", array_dims: "", label: "Type", description: "Data type of the AOV", sdna: "type", sdna_flag: "", struct_type: "", items: "rna_enum_view_layer_aov_type_items", range: (None, None), soft_range: (None, None), default_value: "AOV_TYPE_COLOR", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"type\")", "items(rna_enum_view_layer_aov_type_items)", "default_value(AOV_TYPE_COLOR)", "label(\"Type\")", "description(\"Data type of the AOV\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Lightgroups", base: "", label: "List of Lightgroups", description: "Collection of Lightgroups", sdna: "ViewLayer", path_func: "",
        modifiers: &["sdna(\"ViewLayer\")", "label(\"List of Lightgroups\")", "description(\"Collection of Lightgroups\")"],
        properties: &[
        ],
        functions: &[
            FunctionDef {
                identifier: "add", callback: "BKE_view_layer_add_lightgroup", description: "", modifiers: &[],
                params: &[
                    PropertyDef { identifier: "lightgroup", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Newly created Lightgroup", sdna: "", sdna_flag: "", struct_type: "Lightgroup", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"Lightgroup\")", "label(\"\")", "description(\"Newly created Lightgroup\")", "never_null()", "function_return()"] },
                    PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "Name", description: "Name of newly created lightgroup", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"Name\")", "description(\"Name of newly created lightgroup\")"] },
                ],
            },
            FunctionDef {
                identifier: "remove", callback: "BKE_view_layer_remove_lightgroup", description: "Remove given light group", modifiers: &["description(\"Remove given light group\")"],
                params: &[
                    PropertyDef { identifier: "lightgroup", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Lightgroup to remove", sdna: "", sdna_flag: "", struct_type: "Lightgroup", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"Lightgroup\")", "label(\"\")", "description(\"Lightgroup to remove\")", "never_null()", "required()"] },
                ],
            },
        ],
    },
    StructDef {
        name: "Lightgroup", base: "", label: "Light Group", description: "", sdna: "ViewLayerLightgroup", path_func: "",
        modifiers: &["sdna(\"ViewLayerLightgroup\")", "label(\"Light Group\")"],
        properties: &[
            PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "Name", description: "Name of the Lightgroup", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_ViewLayerLightgroup_name_get", "rna_ViewLayerLightgroup_name_length", "rna_ViewLayerLightgroup_name_set"], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["animatable(false)", "funcs(\"rna_ViewLayerLightgroup_name_get\",\n             \"rna_ViewLayerLightgroup_name_length\",\n             \"rna_ViewLayerLightgroup_name_set\")", "label(\"Name\")", "description(\"Name of the Lightgroup\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "name_property()"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ViewLayerCommon", base: "", label: "", description: "", sdna: "", path_func: "",
        modifiers: &["note(\"properties shared by scene ViewLayer (scene=true) and non-scene variant; conditional branches flattened in modifiers\")"],
        properties: &[
            PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "Name", description: "View layer name", sdna: "name", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_ViewLayer_name_set"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["funcs(nullptr, nullptr, \"rna_ViewLayer_name_set\")", "editable_func(\"rna_ID_owner_editable_if_in_bmain\")", "sdna(\"name\")", "label(\"Name\")", "description(\"View layer name\")", "name_property()", "update(NC_SCENE | ND_RENDER_OPTIONS)", "editable(false)"] },
            PropertyDef { identifier: "material_override", kind: "pointer", subtype: "", array_dims: "", label: "Material Override", description: "Material to override all other materials in this view layer", sdna: "mat_override", sdna_flag: "", struct_type: "Material", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_override_update\""], modifiers: &["sdna(\"mat_override\")", "struct_type(\"Material\")", "editable()", "overridable_library()", "label(\"Material Override\")", "description(\"Material to override all other materials in this view layer\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_override_update\")"] },
            PropertyDef { identifier: "world_override", kind: "pointer", subtype: "", array_dims: "", label: "World Override", description: "Override world in this view layer", sdna: "world_override", sdna_flag: "", struct_type: "World", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_override_update\""], modifiers: &["sdna(\"world_override\")", "struct_type(\"World\")", "editable()", "overridable_library()", "label(\"World Override\")", "description(\"Override world in this view layer\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_override_update\")"] },
            PropertyDef { identifier: "samples", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Samples", description: "Override number of render samples for this view layer, 0 will use the scene setting", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Samples\")", "description(\"Override number of render samples for this view layer, \"\n            \"0 will use the scene setting\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "pass_alpha_threshold", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Alpha Threshold", description: "Z, Index, normal, UV and vector passes are only affected by surfaces with alpha transparency equal to or higher than this threshold", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Alpha Threshold\")", "description(\"Z, Index, normal, UV and vector passes are only affected by surfaces with \"\n            \"alpha transparency equal to or higher than this threshold\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "eevee", kind: "pointer", subtype: "", array_dims: "", label: "EEVEE Settings", description: "View layer settings for EEVEE", sdna: "", sdna_flag: "", struct_type: "ViewLayerEEVEE", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"ViewLayerEEVEE\")", "label(\"EEVEE Settings\")", "description(\"View layer settings for EEVEE\")"] },
            PropertyDef { identifier: "aovs", kind: "collection", subtype: "", array_dims: "", label: "Shader AOV", description: "", sdna: "aovs", sdna_flag: "", struct_type: "AOV", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"aovs\")", "struct_type(\"AOV\")", "label(\"Shader AOV\")"] },
            PropertyDef { identifier: "active_aov", kind: "pointer", subtype: "", array_dims: "", label: "Shader AOV", description: "Active AOV", sdna: "", sdna_flag: "", struct_type: "AOV", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"AOV\")", "editable(false)", "label(\"Shader AOV\")", "description(\"Active AOV\")"] },
            PropertyDef { identifier: "active_aov_index", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Active AOV Index", description: "Index of active AOV", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_ViewLayer_active_aov_index_get", "rna_ViewLayer_active_aov_index_set", "rna_ViewLayer_active_aov_index_range"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["funcs(\"rna_ViewLayer_active_aov_index_get\",\n               \"rna_ViewLayer_active_aov_index_set\",\n               \"rna_ViewLayer_active_aov_index_range\")", "label(\"Active AOV Index\")", "description(\"Index of active AOV\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "lightgroups", kind: "collection", subtype: "", array_dims: "", label: "Light Groups", description: "", sdna: "lightgroups", sdna_flag: "", struct_type: "Lightgroup", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"lightgroups\")", "struct_type(\"Lightgroup\")", "label(\"Light Groups\")"] },
            PropertyDef { identifier: "active_lightgroup", kind: "pointer", subtype: "", array_dims: "", label: "Light Groups", description: "Active Lightgroup", sdna: "", sdna_flag: "", struct_type: "Lightgroup", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"Lightgroup\")", "editable(false)", "label(\"Light Groups\")", "description(\"Active Lightgroup\")"] },
            PropertyDef { identifier: "active_lightgroup_index", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Active Lightgroup Index", description: "Index of active lightgroup", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_ViewLayer_active_lightgroup_index_get", "rna_ViewLayer_active_lightgroup_index_set", "rna_ViewLayer_active_lightgroup_index_range"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["funcs(\"rna_ViewLayer_active_lightgroup_index_get\",\n               \"rna_ViewLayer_active_lightgroup_index_set\",\n               \"rna_ViewLayer_active_lightgroup_index_range\")", "label(\"Active Lightgroup Index\")", "description(\"Index of active lightgroup\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_pass_cryptomatte_object", kind: "bool", subtype: "", array_dims: "", label: "Cryptomatte Object", description: "Render cryptomatte object pass, for isolating objects in compositing", sdna: "cryptomatte_flag", sdna_flag: "VIEW_LAYER_CRYPTOMATTE_OBJECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"cryptomatte_flag\", VIEW_LAYER_CRYPTOMATTE_OBJECT)", "label(\"Cryptomatte Object\")", "description(\"Render cryptomatte object pass, for isolating objects in compositing\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "use_pass_cryptomatte_material", kind: "bool", subtype: "", array_dims: "", label: "Cryptomatte Material", description: "Render cryptomatte material pass, for isolating materials in compositing", sdna: "cryptomatte_flag", sdna_flag: "VIEW_LAYER_CRYPTOMATTE_MATERIAL", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"cryptomatte_flag\", VIEW_LAYER_CRYPTOMATTE_MATERIAL)", "label(\"Cryptomatte Material\")", "description(\"Render cryptomatte material pass, for isolating materials in compositing\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "use_pass_cryptomatte_asset", kind: "bool", subtype: "", array_dims: "", label: "Cryptomatte Asset", description: "Render cryptomatte asset pass, for isolating groups of objects with the same parent", sdna: "cryptomatte_flag", sdna_flag: "VIEW_LAYER_CRYPTOMATTE_ASSET", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"cryptomatte_flag\", VIEW_LAYER_CRYPTOMATTE_ASSET)", "label(\"Cryptomatte Asset\")", "description(\"Render cryptomatte asset pass, for isolating groups of objects with the same parent\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "pass_cryptomatte_depth", kind: "int", subtype: "", array_dims: "", label: "Cryptomatte Levels", description: "Sets how many unique objects can be distinguished per pixel", sdna: "cryptomatte_levels", sdna_flag: "", struct_type: "", items: "", range: (Some(2.0_f64), Some(16.0_f64)), soft_range: (None, None), default_value: "", step: Some(2.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"cryptomatte_levels\")", "range(2.0, 16.0)", "label(\"Cryptomatte Levels\")", "description(\"Sets how many unique objects can be distinguished per pixel\")", "step(2.0)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "use_pass_cryptomatte_accurate", kind: "bool", subtype: "", array_dims: "", label: "Cryptomatte Accurate", description: "Generate a more accurate cryptomatte pass", sdna: "cryptomatte_flag", sdna_flag: "VIEW_LAYER_CRYPTOMATTE_ACCURATE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"cryptomatte_flag\", VIEW_LAYER_CRYPTOMATTE_ACCURATE)", "label(\"Cryptomatte Accurate\")", "description(\"Generate a more accurate cryptomatte pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "use_solid", kind: "bool", subtype: "", array_dims: "", label: "Solid", description: "Render Solid faces in this Layer", sdna: "layflag", sdna_flag: "SCE_LAY_SOLID", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"layflag\", SCE_LAY_SOLID)", "label(\"Solid\")", "description(\"Render Solid faces in this Layer\")", "update(NC_SCENE | ND_RENDER_OPTIONS)", "editable(false)"] },
            PropertyDef { identifier: "use_sky", kind: "bool", subtype: "", array_dims: "", label: "Sky", description: "Render Sky in this Layer", sdna: "layflag", sdna_flag: "SCE_LAY_SKY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\""], modifiers: &["sdna(\"layflag\", SCE_LAY_SKY)", "label(\"Sky\")", "description(\"Render Sky in this Layer\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_ao", kind: "bool", subtype: "", array_dims: "", label: "Ambient Occlusion", description: "Render Ambient Occlusion in this Layer", sdna: "layflag", sdna_flag: "SCE_LAY_AO", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\""], modifiers: &["sdna(\"layflag\", SCE_LAY_AO)", "label(\"Ambient Occlusion\")", "description(\"Render Ambient Occlusion in this Layer\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_strand", kind: "bool", subtype: "", array_dims: "", label: "Strand", description: "Render Strands in this Layer", sdna: "layflag", sdna_flag: "SCE_LAY_STRAND", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"layflag\", SCE_LAY_STRAND)", "label(\"Strand\")", "description(\"Render Strands in this Layer\")", "update(NC_SCENE | ND_RENDER_OPTIONS)", "editable(false)"] },
            PropertyDef { identifier: "use_volumes", kind: "bool", subtype: "", array_dims: "", label: "Volumes", description: "Render volumes in this Layer", sdna: "layflag", sdna_flag: "SCE_LAY_VOLUMES", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"layflag\", SCE_LAY_VOLUMES)", "label(\"Volumes\")", "description(\"Render volumes in this Layer\")", "update(NC_SCENE | ND_RENDER_OPTIONS)", "editable(false)"] },
            PropertyDef { identifier: "use_motion_blur", kind: "bool", subtype: "", array_dims: "", label: "Motion Blur", description: "Render motion blur in this Layer, if enabled in the scene", sdna: "layflag", sdna_flag: "SCE_LAY_MOTION_BLUR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"layflag\", SCE_LAY_MOTION_BLUR)", "label(\"Motion Blur\")", "description(\"Render motion blur in this Layer, if enabled in the scene\")", "update(NC_SCENE | ND_RENDER_OPTIONS)", "editable(false)"] },
            PropertyDef { identifier: "use_grease_pencil", kind: "bool", subtype: "", array_dims: "", label: "Grease Pencil", description: "Render Grease Pencil on this layer", sdna: "layflag", sdna_flag: "SCE_LAY_GREASE_PENCIL", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"layflag\", SCE_LAY_GREASE_PENCIL)", "label(\"Grease Pencil\")", "description(\"Render Grease Pencil on this layer\")", "update(NC_SCENE | ND_RENDER_OPTIONS)", "editable(false)"] },
            PropertyDef { identifier: "use_pass_combined", kind: "bool", subtype: "", array_dims: "", label: "Combined", description: "Deliver full combined RGBA buffer", sdna: "passflag", sdna_flag: "SCE_PASS_COMBINED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_COMBINED)", "label(\"Combined\")", "description(\"Deliver full combined RGBA buffer\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_z", kind: "bool", subtype: "", array_dims: "", label: "Depth", description: "Deliver depth values pass", sdna: "passflag", sdna_flag: "SCE_PASS_DEPTH", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_DEPTH)", "label(\"Depth\")", "description(\"Deliver depth values pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_vector", kind: "bool", subtype: "", array_dims: "", label: "Vector", description: "Deliver speed vector pass", sdna: "passflag", sdna_flag: "SCE_PASS_VECTOR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_VECTOR)", "label(\"Vector\")", "description(\"Deliver speed vector pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_position", kind: "bool", subtype: "", array_dims: "", label: "Position", description: "Deliver position pass", sdna: "passflag", sdna_flag: "SCE_PASS_POSITION", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_POSITION)", "label(\"Position\")", "description(\"Deliver position pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_normal", kind: "bool", subtype: "", array_dims: "", label: "Normal", description: "Deliver normal pass", sdna: "passflag", sdna_flag: "SCE_PASS_NORMAL", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_NORMAL)", "label(\"Normal\")", "description(\"Deliver normal pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_uv", kind: "bool", subtype: "", array_dims: "", label: "UV", description: "Deliver texture UV pass", sdna: "passflag", sdna_flag: "SCE_PASS_UV", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_UV)", "label(\"UV\")", "description(\"Deliver texture UV pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_mist", kind: "bool", subtype: "", array_dims: "", label: "Mist", description: "Deliver mist factor pass (0.0 to 1.0)", sdna: "passflag", sdna_flag: "SCE_PASS_MIST", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_MIST)", "label(\"Mist\")", "description(\"Deliver mist factor pass (0.0 to 1.0)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_object_index", kind: "bool", subtype: "", array_dims: "", label: "Object Index", description: "Deliver object index pass", sdna: "passflag", sdna_flag: "SCE_PASS_INDEXOB", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_INDEXOB)", "label(\"Object Index\")", "description(\"Deliver object index pass\")", "translation_context(BLT_I18NCONTEXT_ID_SCENE)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_material_index", kind: "bool", subtype: "", array_dims: "", label: "Material Index", description: "Deliver material index pass", sdna: "passflag", sdna_flag: "SCE_PASS_INDEXMA", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_INDEXMA)", "label(\"Material Index\")", "description(\"Deliver material index pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_shadow", kind: "bool", subtype: "", array_dims: "", label: "Shadow", description: "Deliver shadow pass", sdna: "passflag", sdna_flag: "SCE_PASS_SHADOW", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_SHADOW)", "label(\"Shadow\")", "description(\"Deliver shadow pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_ambient_occlusion", kind: "bool", subtype: "", array_dims: "", label: "Ambient Occlusion", description: "Deliver Ambient Occlusion pass", sdna: "passflag", sdna_flag: "SCE_PASS_AO", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_AO)", "label(\"Ambient Occlusion\")", "description(\"Deliver Ambient Occlusion pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_emit", kind: "bool", subtype: "", array_dims: "", label: "Emission", description: "Deliver emission pass", sdna: "passflag", sdna_flag: "SCE_PASS_EMIT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_EMIT)", "label(\"Emission\")", "description(\"Deliver emission pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_environment", kind: "bool", subtype: "", array_dims: "", label: "Environment", description: "Deliver environment lighting pass", sdna: "passflag", sdna_flag: "SCE_PASS_ENVIRONMENT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_ENVIRONMENT)", "label(\"Environment\")", "description(\"Deliver environment lighting pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_diffuse_direct", kind: "bool", subtype: "", array_dims: "", label: "Diffuse Direct", description: "Deliver diffuse direct pass", sdna: "passflag", sdna_flag: "SCE_PASS_DIFFUSE_DIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_DIFFUSE_DIRECT)", "label(\"Diffuse Direct\")", "description(\"Deliver diffuse direct pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_diffuse_indirect", kind: "bool", subtype: "", array_dims: "", label: "Diffuse Indirect", description: "Deliver diffuse indirect pass", sdna: "passflag", sdna_flag: "SCE_PASS_DIFFUSE_INDIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_DIFFUSE_INDIRECT)", "label(\"Diffuse Indirect\")", "description(\"Deliver diffuse indirect pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_diffuse_color", kind: "bool", subtype: "", array_dims: "", label: "Diffuse Color", description: "Deliver diffuse color pass", sdna: "passflag", sdna_flag: "SCE_PASS_DIFFUSE_COLOR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_DIFFUSE_COLOR)", "label(\"Diffuse Color\")", "description(\"Deliver diffuse color pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_glossy_direct", kind: "bool", subtype: "", array_dims: "", label: "Glossy Direct", description: "Deliver glossy direct pass", sdna: "passflag", sdna_flag: "SCE_PASS_GLOSSY_DIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_GLOSSY_DIRECT)", "label(\"Glossy Direct\")", "description(\"Deliver glossy direct pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_glossy_indirect", kind: "bool", subtype: "", array_dims: "", label: "Glossy Indirect", description: "Deliver glossy indirect pass", sdna: "passflag", sdna_flag: "SCE_PASS_GLOSSY_INDIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_GLOSSY_INDIRECT)", "label(\"Glossy Indirect\")", "description(\"Deliver glossy indirect pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_glossy_color", kind: "bool", subtype: "", array_dims: "", label: "Glossy Color", description: "Deliver glossy color pass", sdna: "passflag", sdna_flag: "SCE_PASS_GLOSSY_COLOR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_GLOSSY_COLOR)", "label(\"Glossy Color\")", "description(\"Deliver glossy color pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_transmission_direct", kind: "bool", subtype: "", array_dims: "", label: "Transmission Direct", description: "Deliver transmission direct pass", sdna: "passflag", sdna_flag: "SCE_PASS_TRANSM_DIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_TRANSM_DIRECT)", "label(\"Transmission Direct\")", "description(\"Deliver transmission direct pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_transmission_indirect", kind: "bool", subtype: "", array_dims: "", label: "Transmission Indirect", description: "Deliver transmission indirect pass", sdna: "passflag", sdna_flag: "SCE_PASS_TRANSM_INDIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_TRANSM_INDIRECT)", "label(\"Transmission Indirect\")", "description(\"Deliver transmission indirect pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_transmission_color", kind: "bool", subtype: "", array_dims: "", label: "Transmission Color", description: "Deliver transmission color pass", sdna: "passflag", sdna_flag: "SCE_PASS_TRANSM_COLOR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_TRANSM_COLOR)", "label(\"Transmission Color\")", "description(\"Deliver transmission color pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_subsurface_direct", kind: "bool", subtype: "", array_dims: "", label: "Subsurface Direct", description: "Deliver subsurface direct pass", sdna: "passflag", sdna_flag: "SCE_PASS_SUBSURFACE_DIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_SUBSURFACE_DIRECT)", "label(\"Subsurface Direct\")", "description(\"Deliver subsurface direct pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_subsurface_indirect", kind: "bool", subtype: "", array_dims: "", label: "Subsurface Indirect", description: "Deliver subsurface indirect pass", sdna: "passflag", sdna_flag: "SCE_PASS_SUBSURFACE_INDIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_SUBSURFACE_INDIRECT)", "label(\"Subsurface Indirect\")", "description(\"Deliver subsurface indirect pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
            PropertyDef { identifier: "use_pass_subsurface_color", kind: "bool", subtype: "", array_dims: "", label: "Subsurface Color", description: "Deliver subsurface color pass", sdna: "passflag", sdna_flag: "SCE_PASS_SUBSURFACE_COLOR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"passflag\", SCE_PASS_SUBSURFACE_COLOR)", "label(\"Subsurface Color\")", "description(\"Deliver subsurface color pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")", "editable(false)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "FreestyleModules", base: "", label: "Style Modules", description: "A list of style modules (to be applied from top to bottom)", sdna: "FreestyleSettings", path_func: "",
        modifiers: &["sdna(\"FreestyleSettings\")", "label(\"Style Modules\")", "description(\"A list of style modules (to be applied from top to bottom)\")"],
        properties: &[
        ],
        functions: &[
            FunctionDef {
                identifier: "new", callback: "rna_FreestyleSettings_module_add", description: "Add a style module to scene render layer Freestyle settings", modifiers: &["description(\"Add a style module to scene render layer Freestyle settings\")", "use_self_id()"],
                params: &[
                    PropertyDef { identifier: "module", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Newly created style module", sdna: "", sdna_flag: "", struct_type: "FreestyleModuleSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"FreestyleModuleSettings\")", "label(\"\")", "description(\"Newly created style module\")", "never_null()", "function_return()"] },
                ],
            },
            FunctionDef {
                identifier: "remove", callback: "rna_FreestyleSettings_module_remove", description: "Remove a style module from scene render layer Freestyle settings", modifiers: &["description(\"Remove a style module from scene render layer Freestyle settings\")", "use_self_id()", "use_reports()"],
                params: &[
                    PropertyDef { identifier: "module", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Style module to remove", sdna: "", sdna_flag: "", struct_type: "FreestyleModuleSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"FreestyleModuleSettings\")", "label(\"\")", "description(\"Style module to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ],
            },
        ],
    },
    StructDef {
        name: "Linesets", base: "", label: "Line Sets", description: "Line sets for associating lines and style parameters", sdna: "FreestyleSettings", path_func: "",
        modifiers: &["sdna(\"FreestyleSettings\")", "label(\"Line Sets\")", "description(\"Line sets for associating lines and style parameters\")", "external_def(\"rna_def_freestyle_settings(\")"],
        properties: &[
            PropertyDef { identifier: "active", kind: "pointer", subtype: "", array_dims: "", label: "Active Line Set", description: "Active line set being displayed", sdna: "", sdna_flag: "", struct_type: "FreestyleLineSet", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_FreestyleSettings_active_lineset_get"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["struct_type(\"FreestyleLineSet\")", "funcs(\"rna_FreestyleSettings_active_lineset_get\")", "label(\"Active Line Set\")", "description(\"Active line set being displayed\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "active_index", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Active Line Set Index", description: "Index of active line set slot", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_FreestyleSettings_active_lineset_index_get", "rna_FreestyleSettings_active_lineset_index_set", "rna_FreestyleSettings_active_lineset_index_range"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["funcs(\"rna_FreestyleSettings_active_lineset_index_get\",\n             \"rna_FreestyleSettings_active_lineset_index_set\",\n             \"rna_FreestyleSettings_active_lineset_index_range\")", "label(\"Active Line Set Index\")", "description(\"Index of active line set slot\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
        ],
        functions: &[
            FunctionDef {
                identifier: "new", callback: "rna_FreestyleSettings_lineset_add", description: "Add a line set to scene render layer Freestyle settings", modifiers: &["description(\"Add a line set to scene render layer Freestyle settings\")", "use_main()", "use_self_id()"],
                params: &[
                    PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "", description: "New name for the line set (not unique)", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "\"LineSet\"", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"\")", "description(\"New name for the line set (not unique)\")", "default_value(\"LineSet\")", "required()"] },
                    PropertyDef { identifier: "lineset", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Newly created line set", sdna: "", sdna_flag: "", struct_type: "FreestyleLineSet", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"FreestyleLineSet\")", "label(\"\")", "description(\"Newly created line set\")", "never_null()", "function_return()"] },
                ],
            },
            FunctionDef {
                identifier: "remove", callback: "rna_FreestyleSettings_lineset_remove", description: "Remove a line set from scene render layer Freestyle settings", modifiers: &["description(\"Remove a line set from scene render layer Freestyle settings\")", "use_self_id()", "use_reports()"],
                params: &[
                    PropertyDef { identifier: "lineset", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Line set to remove", sdna: "", sdna_flag: "", struct_type: "FreestyleLineSet", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"FreestyleLineSet\")", "label(\"\")", "description(\"Line set to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ],
            },
        ],
    },
    StructDef {
        name: "FreestyleLineSet", base: "", label: "Freestyle Line Set", description: "Line set for associating lines and style parameters", sdna: "", path_func: "",
        modifiers: &["label(\"Freestyle Line Set\")", "description(\"Line set for associating lines and style parameters\")"],
        properties: &[
            PropertyDef { identifier: "linestyle", kind: "pointer", subtype: "", array_dims: "", label: "Line Style", description: "Line style settings", sdna: "", sdna_flag: "", struct_type: "FreestyleLineStyle", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_FreestyleLineSet_linestyle_get", "rna_FreestyleLineSet_linestyle_set"], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["struct_type(\"FreestyleLineStyle\")", "editable()", "never_null()", "funcs(\"rna_FreestyleLineSet_linestyle_get\", \"rna_FreestyleLineSet_linestyle_set\")", "label(\"Line Style\")", "description(\"Line style settings\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "Line Set Name", description: "Line set name", sdna: "name", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"name\")", "label(\"Line Set Name\")", "description(\"Line set name\")", "update(NC_SCENE | ND_RENDER_OPTIONS)", "name_property()"] },
            PropertyDef { identifier: "show_render", kind: "bool", subtype: "", array_dims: "", label: "Render", description: "Enable or disable this line set during stroke rendering", sdna: "flags", sdna_flag: "FREESTYLE_LINESET_ENABLED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"flags\", FREESTYLE_LINESET_ENABLED)", "label(\"Render\")", "description(\"Enable or disable this line set during stroke rendering\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_by_visibility", kind: "bool", subtype: "", array_dims: "", label: "Selection by Visibility", description: "Select feature edges based on visibility", sdna: "selection", sdna_flag: "FREESTYLE_SEL_VISIBILITY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"selection\", FREESTYLE_SEL_VISIBILITY)", "label(\"Selection by Visibility\")", "description(\"Select feature edges based on visibility\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_by_edge_types", kind: "bool", subtype: "", array_dims: "", label: "Selection by Edge Types", description: "Select feature edges based on edge types", sdna: "selection", sdna_flag: "FREESTYLE_SEL_EDGE_TYPES", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"selection\", FREESTYLE_SEL_EDGE_TYPES)", "label(\"Selection by Edge Types\")", "description(\"Select feature edges based on edge types\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_by_collection", kind: "bool", subtype: "", array_dims: "", label: "Selection by Collection", description: "Select feature edges based on a collection of objects", sdna: "selection", sdna_flag: "FREESTYLE_SEL_GROUP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"selection\", FREESTYLE_SEL_GROUP)", "label(\"Selection by Collection\")", "description(\"Select feature edges based on a collection of objects\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_by_image_border", kind: "bool", subtype: "", array_dims: "", label: "Selection by Image Border", description: "Select feature edges by image border (less memory consumption)", sdna: "selection", sdna_flag: "FREESTYLE_SEL_IMAGE_BORDER", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"selection\", FREESTYLE_SEL_IMAGE_BORDER)", "label(\"Selection by Image Border\")", "description(\"Select feature edges by image border (less memory consumption)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_by_face_marks", kind: "bool", subtype: "", array_dims: "", label: "Selection by Face Marks", description: "Select feature edges by face marks", sdna: "selection", sdna_flag: "FREESTYLE_SEL_FACE_MARK", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"selection\", FREESTYLE_SEL_FACE_MARK)", "label(\"Selection by Face Marks\")", "description(\"Select feature edges by face marks\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "edge_type_negation", kind: "enum", subtype: "", array_dims: "", label: "Edge Type Negation", description: "Specify either inclusion or exclusion of feature edges selected by edge types", sdna: "flags", sdna_flag: "bitflag", struct_type: "", items: "edge_type_negation_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna_bitflag(\"flags\")", "items(edge_type_negation_items)", "label(\"Edge Type Negation\")", "description(\"Specify either inclusion or exclusion of feature edges selected by edge types\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "edge_type_combination", kind: "enum", subtype: "", array_dims: "", label: "Edge Type Combination", description: "Specify a logical combination of selection conditions on feature edge types", sdna: "flags", sdna_flag: "bitflag", struct_type: "", items: "edge_type_combination_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna_bitflag(\"flags\")", "items(edge_type_combination_items)", "label(\"Edge Type Combination\")", "description(\"Specify a logical combination of selection conditions on feature edge types\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "collection", kind: "pointer", subtype: "", array_dims: "", label: "Collection", description: "A collection of objects based on which feature edges are selected", sdna: "group", sdna_flag: "", struct_type: "Collection", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"group\")", "struct_type(\"Collection\")", "editable()", "label(\"Collection\")", "description(\"A collection of objects based on which feature edges are selected\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "collection_negation", kind: "enum", subtype: "", array_dims: "", label: "Collection Negation", description: "Specify either inclusion or exclusion of feature edges belonging to a collection of objects", sdna: "flags", sdna_flag: "bitflag", struct_type: "", items: "collection_negation_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna_bitflag(\"flags\")", "items(collection_negation_items)", "label(\"Collection Negation\")", "description(\"Specify either inclusion or exclusion of feature edges belonging to a \"\n          \"collection of objects\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "face_mark_negation", kind: "enum", subtype: "", array_dims: "", label: "Face Mark Negation", description: "Specify either inclusion or exclusion of feature edges selected by face marks", sdna: "flags", sdna_flag: "bitflag", struct_type: "", items: "face_mark_negation_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna_bitflag(\"flags\")", "items(face_mark_negation_items)", "label(\"Face Mark Negation\")", "description(\"Specify either inclusion or exclusion of feature edges selected by face marks\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "face_mark_condition", kind: "enum", subtype: "", array_dims: "", label: "Face Mark Condition", description: "Specify a feature edge selection condition based on face marks", sdna: "flags", sdna_flag: "bitflag", struct_type: "", items: "face_mark_condition_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna_bitflag(\"flags\")", "items(face_mark_condition_items)", "label(\"Face Mark Condition\")", "description(\"Specify a feature edge selection condition based on face marks\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_silhouette", kind: "bool", subtype: "", array_dims: "", label: "Silhouette", description: "Select silhouettes (edges at the boundary of visible and hidden faces)", sdna: "edge_types", sdna_flag: "FREESTYLE_FE_SILHOUETTE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"edge_types\", FREESTYLE_FE_SILHOUETTE)", "label(\"Silhouette\")", "description(\"Select silhouettes (edges at the boundary of visible and hidden faces)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_border", kind: "bool", subtype: "", array_dims: "", label: "Border", description: "Select border edges (open mesh edges)", sdna: "edge_types", sdna_flag: "FREESTYLE_FE_BORDER", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"edge_types\", FREESTYLE_FE_BORDER)", "label(\"Border\")", "description(\"Select border edges (open mesh edges)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_crease", kind: "bool", subtype: "", array_dims: "", label: "Crease", description: "Select crease edges (those between two faces making an angle smaller than the Crease Angle)", sdna: "edge_types", sdna_flag: "FREESTYLE_FE_CREASE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"edge_types\", FREESTYLE_FE_CREASE)", "label(\"Crease\")", "description(\"Select crease edges (those between two faces making an angle smaller \"\n          \"than the Crease Angle)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_ridge_valley", kind: "bool", subtype: "", array_dims: "", label: "Ridge & Valley", description: "Select ridges and valleys (boundary lines between convex and concave areas of surface)", sdna: "edge_types", sdna_flag: "FREESTYLE_FE_RIDGE_VALLEY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"edge_types\", FREESTYLE_FE_RIDGE_VALLEY)", "label(\"Ridge & Valley\")", "description(\"Select ridges and valleys (boundary lines between convex and concave areas of surface)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_suggestive_contour", kind: "bool", subtype: "", array_dims: "", label: "Suggestive Contour", description: "Select suggestive contours (almost silhouette/contour edges)", sdna: "edge_types", sdna_flag: "FREESTYLE_FE_SUGGESTIVE_CONTOUR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"edge_types\", FREESTYLE_FE_SUGGESTIVE_CONTOUR)", "label(\"Suggestive Contour\")", "description(\"Select suggestive contours (almost silhouette/contour edges)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_material_boundary", kind: "bool", subtype: "", array_dims: "", label: "Material Boundary", description: "Select edges at material boundaries", sdna: "edge_types", sdna_flag: "FREESTYLE_FE_MATERIAL_BOUNDARY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"edge_types\", FREESTYLE_FE_MATERIAL_BOUNDARY)", "label(\"Material Boundary\")", "description(\"Select edges at material boundaries\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_contour", kind: "bool", subtype: "", array_dims: "", label: "Contour", description: "Select contours (outer silhouettes of each object)", sdna: "edge_types", sdna_flag: "FREESTYLE_FE_CONTOUR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"edge_types\", FREESTYLE_FE_CONTOUR)", "label(\"Contour\")", "description(\"Select contours (outer silhouettes of each object)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_external_contour", kind: "bool", subtype: "", array_dims: "", label: "External Contour", description: "Select external contours (outer silhouettes of occluding and occluded objects)", sdna: "edge_types", sdna_flag: "FREESTYLE_FE_EXTERNAL_CONTOUR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"edge_types\", FREESTYLE_FE_EXTERNAL_CONTOUR)", "label(\"External Contour\")", "description(\"Select external contours (outer silhouettes of occluding and occluded objects)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "select_edge_mark", kind: "bool", subtype: "", array_dims: "", label: "Edge Mark", description: "Select edge marks (edges annotated by Freestyle edge marks)", sdna: "edge_types", sdna_flag: "FREESTYLE_FE_EDGE_MARK", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"edge_types\", FREESTYLE_FE_EDGE_MARK)", "label(\"Edge Mark\")", "description(\"Select edge marks (edges annotated by Freestyle edge marks)\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "exclude_silhouette", kind: "bool", subtype: "", array_dims: "", label: "Silhouette", description: "Exclude silhouette edges", sdna: "exclude_edge_types", sdna_flag: "FREESTYLE_FE_SILHOUETTE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"exclude_edge_types\", FREESTYLE_FE_SILHOUETTE)", "label(\"Silhouette\")", "description(\"Exclude silhouette edges\")", "icon(ICON_X)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "exclude_border", kind: "bool", subtype: "", array_dims: "", label: "Border", description: "Exclude border edges", sdna: "exclude_edge_types", sdna_flag: "FREESTYLE_FE_BORDER", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"exclude_edge_types\", FREESTYLE_FE_BORDER)", "label(\"Border\")", "description(\"Exclude border edges\")", "icon(ICON_X)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "exclude_crease", kind: "bool", subtype: "", array_dims: "", label: "Crease", description: "Exclude crease edges", sdna: "exclude_edge_types", sdna_flag: "FREESTYLE_FE_CREASE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"exclude_edge_types\", FREESTYLE_FE_CREASE)", "label(\"Crease\")", "description(\"Exclude crease edges\")", "icon(ICON_X)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "exclude_ridge_valley", kind: "bool", subtype: "", array_dims: "", label: "Ridge & Valley", description: "Exclude ridges and valleys", sdna: "exclude_edge_types", sdna_flag: "FREESTYLE_FE_RIDGE_VALLEY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"exclude_edge_types\", FREESTYLE_FE_RIDGE_VALLEY)", "label(\"Ridge & Valley\")", "description(\"Exclude ridges and valleys\")", "icon(ICON_X)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "exclude_suggestive_contour", kind: "bool", subtype: "", array_dims: "", label: "Suggestive Contour", description: "Exclude suggestive contours", sdna: "exclude_edge_types", sdna_flag: "FREESTYLE_FE_SUGGESTIVE_CONTOUR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"exclude_edge_types\", FREESTYLE_FE_SUGGESTIVE_CONTOUR)", "label(\"Suggestive Contour\")", "description(\"Exclude suggestive contours\")", "icon(ICON_X)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "exclude_material_boundary", kind: "bool", subtype: "", array_dims: "", label: "Material Boundary", description: "Exclude edges at material boundaries", sdna: "exclude_edge_types", sdna_flag: "FREESTYLE_FE_MATERIAL_BOUNDARY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"exclude_edge_types\", FREESTYLE_FE_MATERIAL_BOUNDARY)", "label(\"Material Boundary\")", "description(\"Exclude edges at material boundaries\")", "icon(ICON_X)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "exclude_contour", kind: "bool", subtype: "", array_dims: "", label: "Contour", description: "Exclude contours", sdna: "exclude_edge_types", sdna_flag: "FREESTYLE_FE_CONTOUR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"exclude_edge_types\", FREESTYLE_FE_CONTOUR)", "label(\"Contour\")", "description(\"Exclude contours\")", "icon(ICON_X)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "exclude_external_contour", kind: "bool", subtype: "", array_dims: "", label: "External Contour", description: "Exclude external contours", sdna: "exclude_edge_types", sdna_flag: "FREESTYLE_FE_EXTERNAL_CONTOUR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"exclude_edge_types\", FREESTYLE_FE_EXTERNAL_CONTOUR)", "label(\"External Contour\")", "description(\"Exclude external contours\")", "icon(ICON_X)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "exclude_edge_mark", kind: "bool", subtype: "", array_dims: "", label: "Edge Mark", description: "Exclude edge marks", sdna: "exclude_edge_types", sdna_flag: "FREESTYLE_FE_EDGE_MARK", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"exclude_edge_types\", FREESTYLE_FE_EDGE_MARK)", "label(\"Edge Mark\")", "description(\"Exclude edge marks\")", "icon(ICON_X)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "visibility", kind: "enum", subtype: "", array_dims: "", label: "Visibility", description: "Determine how to use visibility for feature edge selection", sdna: "qi", sdna_flag: "", struct_type: "", items: "visibility_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"qi\")", "items(visibility_items)", "label(\"Visibility\")", "description(\"Determine how to use visibility for feature edge selection\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "qi_start", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Start", description: "First QI value of the QI range", sdna: "qi_start", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(2147483647.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"qi_start\")", "range(0, INT_MAX)", "label(\"Start\")", "description(\"First QI value of the QI range\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "qi_end", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "End", description: "Last QI value of the QI range", sdna: "qi_end", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(2147483647.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"qi_end\")", "range(0, INT_MAX)", "label(\"End\")", "description(\"Last QI value of the QI range\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "FreestyleModuleSettings", base: "", label: "Freestyle Module", description: "Style module configuration for specifying a style module", sdna: "FreestyleModuleConfig", path_func: "",
        modifiers: &["sdna(\"FreestyleModuleConfig\")", "label(\"Freestyle Module\")", "description(\"Style module configuration for specifying a style module\")"],
        properties: &[
            PropertyDef { identifier: "script", kind: "pointer", subtype: "", array_dims: "", label: "Style Module", description: "Python script to define a style module", sdna: "", sdna_flag: "", struct_type: "Text", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["struct_type(\"Text\")", "editable()", "label(\"Style Module\")", "description(\"Python script to define a style module\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "use", kind: "bool", subtype: "", array_dims: "", label: "Use", description: "Enable or disable this style module during stroke rendering", sdna: "is_displayed", sdna_flag: "1", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"is_displayed\", 1)", "label(\"Use\")", "description(\"Enable or disable this style module during stroke rendering\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "FreestyleSettings", base: "", label: "Freestyle Settings", description: "Freestyle settings for a ViewLayer data-block", sdna: "FreestyleConfig", path_func: "",
        modifiers: &["sdna(\"FreestyleConfig\")", "nested(brna, \"ViewLayer\")", "label(\"Freestyle Settings\")", "description(\"Freestyle settings for a ViewLayer data-block\")"],
        properties: &[
            PropertyDef { identifier: "modules", kind: "collection", subtype: "", array_dims: "", label: "Style Modules", description: "A list of style modules (to be applied from top to bottom)", sdna: "modules", sdna_flag: "", struct_type: "FreestyleModuleSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"modules\")", "struct_type(\"FreestyleModuleSettings\")", "label(\"Style Modules\")", "description(\"A list of style modules (to be applied from top to bottom)\")"] },
            PropertyDef { identifier: "mode", kind: "enum", subtype: "", array_dims: "", label: "Control Mode", description: "Select the Freestyle control mode", sdna: "mode", sdna_flag: "", struct_type: "", items: "freestyle_ui_mode_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"mode\")", "items(freestyle_ui_mode_items)", "label(\"Control Mode\")", "description(\"Select the Freestyle control mode\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "use_culling", kind: "bool", subtype: "", array_dims: "", label: "Culling", description: "If enabled, out-of-view edges are ignored", sdna: "flags", sdna_flag: "FREESTYLE_CULLING", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"flags\", FREESTYLE_CULLING)", "label(\"Culling\")", "description(\"If enabled, out-of-view edges are ignored\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "use_suggestive_contours", kind: "bool", subtype: "", array_dims: "", label: "Suggestive Contours", description: "Enable suggestive contours", sdna: "flags", sdna_flag: "FREESTYLE_SUGGESTIVE_CONTOURS_FLAG", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"flags\", FREESTYLE_SUGGESTIVE_CONTOURS_FLAG)", "label(\"Suggestive Contours\")", "description(\"Enable suggestive contours\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "use_ridges_and_valleys", kind: "bool", subtype: "", array_dims: "", label: "Ridges and Valleys", description: "Enable ridges and valleys", sdna: "flags", sdna_flag: "FREESTYLE_RIDGES_AND_VALLEYS_FLAG", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"flags\", FREESTYLE_RIDGES_AND_VALLEYS_FLAG)", "label(\"Ridges and Valleys\")", "description(\"Enable ridges and valleys\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "use_material_boundaries", kind: "bool", subtype: "", array_dims: "", label: "Material Boundaries", description: "Enable material boundaries", sdna: "flags", sdna_flag: "FREESTYLE_MATERIAL_BOUNDARIES_FLAG", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"flags\", FREESTYLE_MATERIAL_BOUNDARIES_FLAG)", "label(\"Material Boundaries\")", "description(\"Enable material boundaries\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "use_smoothness", kind: "bool", subtype: "", array_dims: "", label: "Face Smoothness", description: "Take face smoothness into account in view map calculation", sdna: "flags", sdna_flag: "FREESTYLE_FACE_SMOOTHNESS_FLAG", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"flags\", FREESTYLE_FACE_SMOOTHNESS_FLAG)", "label(\"Face Smoothness\")", "description(\"Take face smoothness into account in view map calculation\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "use_view_map_cache", kind: "bool", subtype: "", array_dims: "", label: "View Map Cache", description: "Keep the computed view map and avoid recalculating it if mesh geometry is unchanged", sdna: "flags", sdna_flag: "FREESTYLE_VIEW_MAP_CACHE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_use_view_map_cache_update\""], modifiers: &["sdna(\"flags\", FREESTYLE_VIEW_MAP_CACHE)", "label(\"View Map Cache\")", "description(\"Keep the computed view map and avoid recalculating it if mesh geometry is unchanged\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_use_view_map_cache_update\")"] },
            PropertyDef { identifier: "as_render_pass", kind: "bool", subtype: "", array_dims: "", label: "As Render Pass", description: "Renders Freestyle output to a separate pass instead of overlaying it on the Combined pass", sdna: "flags", sdna_flag: "FREESTYLE_AS_RENDER_PASS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\""], modifiers: &["sdna(\"flags\", FREESTYLE_AS_RENDER_PASS)", "label(\"As Render Pass\")", "description(\"Renders Freestyle output to a separate pass instead of overlaying it on the Combined \"\n          \"pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_ViewLayer_pass_update\")"] },
            PropertyDef { identifier: "sphere_radius", kind: "float", subtype: "", array_dims: "", label: "Sphere Radius", description: "Sphere radius for computing curvatures", sdna: "sphere_radius", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1000.0_f64)), soft_range: (None, None), default_value: "1.0", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"sphere_radius\")", "default_value(1.0)", "range(0.0, 1000.0)", "label(\"Sphere Radius\")", "description(\"Sphere radius for computing curvatures\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "kr_derivative_epsilon", kind: "float", subtype: "", array_dims: "", label: "Kr Derivative Epsilon", description: "Kr derivative epsilon for computing suggestive contours", sdna: "dkr_epsilon", sdna_flag: "", struct_type: "", items: "", range: (Some(-1000.0_f64), Some(1000.0_f64)), soft_range: (None, None), default_value: "0.0", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["default_value(0.0)", "sdna(\"dkr_epsilon\")", "range(-1000.0, 1000.0)", "label(\"Kr Derivative Epsilon\")", "description(\"Kr derivative epsilon for computing suggestive contours\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "crease_angle", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Crease Angle", description: "Angular threshold for detecting crease edges", sdna: "crease_angle", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"crease_angle\")", "range(0.0, DEG2RAD(180.0))", "label(\"Crease Angle\")", "description(\"Angular threshold for detecting crease edges\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "linesets", kind: "collection", subtype: "", array_dims: "", label: "Line Sets", description: "", sdna: "linesets", sdna_flag: "", struct_type: "FreestyleLineSet", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"linesets\")", "struct_type(\"FreestyleLineSet\")", "label(\"Line Sets\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "BakeSettings", base: "", label: "Bake Data", description: "Bake data for a Scene data-block", sdna: "BakeData", path_func: "rna_BakeSettings_path",
        modifiers: &["sdna(\"BakeData\")", "nested(brna, \"RenderSettings\")", "label(\"Bake Data\")", "description(\"Bake data for a Scene data-block\")", "path_func(\"rna_BakeSettings_path\")"],
        properties: &[
            PropertyDef { identifier: "type", kind: "enum", subtype: "", array_dims: "", label: "Bake Type", description: "Choose shading information to bake into the image", sdna: "", sdna_flag: "", struct_type: "", items: "bake_type_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(bake_type_items)", "label(\"Bake Type\")", "description(\"Choose shading information to bake into the image\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "cage_object", kind: "pointer", subtype: "", array_dims: "", label: "Cage Object", description: "Object to use as cage instead of calculating the cage from the active object with cage extrusion", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Cage Object\")", "description(\"Object to use as cage \"\n          \"instead of calculating the cage from the active object with cage extrusion\")", "editable()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "filepath", kind: "string", subtype: "PROP_FILEPATH", array_dims: "", label: "File Path", description: "Image filepath to use when saving externally", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"File Path\")", "description(\"Image filepath to use when saving externally\")", "path_supports_blend_relative()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "width", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Width", description: "Horizontal dimension of the baking map", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(4.0_f64), Some(10000.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(4, 10000)", "label(\"Width\")", "description(\"Horizontal dimension of the baking map\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "height", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Height", description: "Vertical dimension of the baking map", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(4.0_f64), Some(10000.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(4, 10000)", "label(\"Height\")", "description(\"Vertical dimension of the baking map\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "margin", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Margin", description: "Extends the baked result as a post process filter", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), None), soft_range: (Some(0.0_f64), Some(64.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(0, SHRT_MAX)", "soft_range(0, 64)", "label(\"Margin\")", "description(\"Extends the baked result as a post process filter\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "margin_type", kind: "enum", subtype: "", array_dims: "", label: "Margin Type", description: "Algorithm to extend the baked result", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_bake_margin_type_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(rna_enum_bake_margin_type_items)", "label(\"Margin Type\")", "description(\"Algorithm to extend the baked result\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "max_ray_distance", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Max Ray Distance", description: "The maximum ray distance for matching points between the active and selected objects. If zero, there is no limit.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.0_f64), Some(1.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(0.0, FLT_MAX)", "soft_range(0.0, 1.0)", "step(1)", "label(\"Max Ray Distance\")", "description(\"The maximum ray distance for matching points between the active and \"\n          \"selected objects. If zero, there is no limit.\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "cage_extrusion", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Cage Extrusion", description: "Inflate the active object by the specified distance for baking. This helps matching to points nearer to the outside of the selected object meshes.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.0_f64), Some(1.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(0.0, FLT_MAX)", "soft_range(0.0, 1.0)", "step(1)", "label(\"Cage Extrusion\")", "description(\"Inflate the active object by the specified distance for baking. This helps matching to \"\n          \"points nearer to the outside of the selected object meshes.\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "normal_space", kind: "enum", subtype: "", array_dims: "", label: "Normal Space", description: "Choose normal space for baking", sdna: "normal_space", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_normal_space_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"normal_space\")", "items(rna_enum_normal_space_items)", "label(\"Normal Space\")", "description(\"Choose normal space for baking\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "normal_r", kind: "enum", subtype: "", array_dims: "", label: "Normal Space", description: "Axis to bake in red channel", sdna: "normal_swizzle[0]", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_normal_swizzle_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"normal_swizzle[0]\")", "items(rna_enum_normal_swizzle_items)", "label(\"Normal Space\")", "description(\"Axis to bake in red channel\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "normal_g", kind: "enum", subtype: "", array_dims: "", label: "Normal Space", description: "Axis to bake in green channel", sdna: "normal_swizzle[1]", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_normal_swizzle_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"normal_swizzle[1]\")", "items(rna_enum_normal_swizzle_items)", "label(\"Normal Space\")", "description(\"Axis to bake in green channel\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "normal_b", kind: "enum", subtype: "", array_dims: "", label: "Normal Space", description: "Axis to bake in blue channel", sdna: "normal_swizzle[2]", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_normal_swizzle_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"normal_swizzle[2]\")", "items(rna_enum_normal_swizzle_items)", "label(\"Normal Space\")", "description(\"Axis to bake in blue channel\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "image_settings", kind: "pointer", subtype: "", array_dims: "", label: "Image Format", description: "", sdna: "im_format", sdna_flag: "", struct_type: "ImageFormatSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"im_format\")", "struct_type(\"ImageFormatSettings\")", "label(\"Image Format\")"] },
            PropertyDef { identifier: "target", kind: "enum", subtype: "", array_dims: "", label: "Target", description: "Where to output the baked map", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_bake_target_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(rna_enum_bake_target_items)", "label(\"Target\")", "description(\"Where to output the baked map\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "save_mode", kind: "enum", subtype: "", array_dims: "", label: "Save Mode", description: "Where to save baked image textures", sdna: "save_mode", sdna_flag: "bitflag", struct_type: "", items: "rna_enum_bake_save_mode_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"save_mode\")", "items(rna_enum_bake_save_mode_items)", "label(\"Save Mode\")", "description(\"Where to save baked image textures\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "view_from", kind: "enum", subtype: "", array_dims: "", label: "View From", description: "Source of reflection ray directions", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_bake_view_from_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(rna_enum_bake_view_from_items)", "label(\"View From\")", "description(\"Source of reflection ray directions\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_selected_to_active", kind: "bool", subtype: "", array_dims: "", label: "Selected to Active", description: "Bake shading on the surface of selected objects to the active object", sdna: "flag", sdna_flag: "R_BAKE_TO_ACTIVE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", R_BAKE_TO_ACTIVE)", "label(\"Selected to Active\")", "description(\"Bake shading on the surface of selected objects to the active object\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_clear", kind: "bool", subtype: "", array_dims: "", label: "Clear", description: "Clear Images before baking (internal only)", sdna: "flag", sdna_flag: "R_BAKE_CLEAR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", R_BAKE_CLEAR)", "label(\"Clear\")", "description(\"Clear Images before baking (internal only)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_split_materials", kind: "bool", subtype: "", array_dims: "", label: "Split Materials", description: "Split external images per material (external only)", sdna: "flag", sdna_flag: "R_BAKE_SPLIT_MAT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", R_BAKE_SPLIT_MAT)", "label(\"Split Materials\")", "description(\"Split external images per material (external only)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_automatic_name", kind: "bool", subtype: "", array_dims: "", label: "Automatic Name", description: "Automatically name the output file with the pass type (external only)", sdna: "flag", sdna_flag: "R_BAKE_AUTO_NAME", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", R_BAKE_AUTO_NAME)", "label(\"Automatic Name\")", "description(\"Automatically name the output file with the pass type (external only)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_cage", kind: "bool", subtype: "", array_dims: "", label: "Cage", description: "Cast rays to active object from a cage", sdna: "flag", sdna_flag: "R_BAKE_CAGE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", R_BAKE_CAGE)", "label(\"Cage\")", "description(\"Cast rays to active object from a cage\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_pass_emit", kind: "bool", subtype: "", array_dims: "", label: "Emission", description: "Add emission contribution", sdna: "pass_filter", sdna_flag: "R_BAKE_PASS_FILTER_EMIT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"pass_filter\", R_BAKE_PASS_FILTER_EMIT)", "label(\"Emission\")", "description(\"Add emission contribution\")"] },
            PropertyDef { identifier: "use_pass_direct", kind: "bool", subtype: "", array_dims: "", label: "Direct", description: "Add direct lighting contribution", sdna: "pass_filter", sdna_flag: "R_BAKE_PASS_FILTER_DIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"pass_filter\", R_BAKE_PASS_FILTER_DIRECT)", "label(\"Direct\")", "description(\"Add direct lighting contribution\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_pass_indirect", kind: "bool", subtype: "", array_dims: "", label: "Indirect", description: "Add indirect lighting contribution", sdna: "pass_filter", sdna_flag: "R_BAKE_PASS_FILTER_INDIRECT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"pass_filter\", R_BAKE_PASS_FILTER_INDIRECT)", "label(\"Indirect\")", "description(\"Add indirect lighting contribution\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_pass_color", kind: "bool", subtype: "", array_dims: "", label: "Color", description: "Color the pass", sdna: "pass_filter", sdna_flag: "R_BAKE_PASS_FILTER_COLOR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"pass_filter\", R_BAKE_PASS_FILTER_COLOR)", "label(\"Color\")", "description(\"Color the pass\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_pass_diffuse", kind: "bool", subtype: "", array_dims: "", label: "Diffuse", description: "Add diffuse contribution", sdna: "pass_filter", sdna_flag: "R_BAKE_PASS_FILTER_DIFFUSE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"pass_filter\", R_BAKE_PASS_FILTER_DIFFUSE)", "label(\"Diffuse\")", "description(\"Add diffuse contribution\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_pass_glossy", kind: "bool", subtype: "", array_dims: "", label: "Glossy", description: "Add glossy contribution", sdna: "pass_filter", sdna_flag: "R_BAKE_PASS_FILTER_GLOSSY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"pass_filter\", R_BAKE_PASS_FILTER_GLOSSY)", "label(\"Glossy\")", "description(\"Add glossy contribution\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_pass_transmission", kind: "bool", subtype: "", array_dims: "", label: "Transmission", description: "Add transmission contribution", sdna: "pass_filter", sdna_flag: "R_BAKE_PASS_FILTER_TRANSM", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"pass_filter\", R_BAKE_PASS_FILTER_TRANSM)", "label(\"Transmission\")", "description(\"Add transmission contribution\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "pass_filter", kind: "enum_flag", subtype: "", array_dims: "", label: "Pass Filter", description: "Passes to include in the active baking pass", sdna: "pass_filter", sdna_flag: "", struct_type: "", items: "rna_enum_bake_pass_filter_type_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"pass_filter\")", "items(rna_enum_bake_pass_filter_type_items)", "label(\"Pass Filter\")", "description(\"Passes to include in the active baking pass\")", "editable(false)"] },
            PropertyDef { identifier: "use_multires", kind: "bool", subtype: "", array_dims: "", label: "Bake from Multires", description: "Bake directly from multires object", sdna: "flag", sdna_flag: "R_BAKE_MULTIRES", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", R_BAKE_MULTIRES)", "label(\"Bake from Multires\")", "description(\"Bake directly from multires object\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_lores_mesh", kind: "bool", subtype: "", array_dims: "", label: "Low Resolution Mesh", description: "Calculate heights against unsubdivided low resolution mesh", sdna: "flag", sdna_flag: "R_BAKE_LORES_MESH", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", R_BAKE_LORES_MESH)", "label(\"Low Resolution Mesh\")", "description(\"Calculate heights against unsubdivided low resolution mesh\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "displacement_space", kind: "enum", subtype: "", array_dims: "", label: "Displacement Space", description: "Choose displacement space for baking", sdna: "displacement_space", sdna_flag: "", struct_type: "", items: "displacement_space_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"displacement_space\")", "items(displacement_space_items)", "label(\"Displacement Space\")", "description(\"Choose displacement space for baking\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ViewLayers", base: "", label: "Render Layers", description: "Collection of render layers", sdna: "Scene", path_func: "",
        modifiers: &["sdna(\"Scene\")", "label(\"Render Layers\")", "description(\"Collection of render layers\")"],
        properties: &[
        ],
        functions: &[
            FunctionDef {
                identifier: "new", callback: "rna_ViewLayer_new", description: "Add a view layer to scene", modifiers: &["description(\"Add a view layer to scene\")", "use_self_id()", "use_main()"],
                params: &[
                    PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "", description: "New name for the view layer (not unique)", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "\"ViewLayer\"", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"\")", "description(\"New name for the view layer (not unique)\")", "default_value(\"ViewLayer\")", "required()"] },
                    PropertyDef { identifier: "result", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Newly created view layer", sdna: "", sdna_flag: "", struct_type: "ViewLayer", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"ViewLayer\")", "label(\"\")", "description(\"Newly created view layer\")", "never_null()", "function_return()"] },
                ],
            },
            FunctionDef {
                identifier: "remove", callback: "rna_ViewLayer_remove", description: "Remove a view layer", modifiers: &["description(\"Remove a view layer\")", "use_self_id()", "use_main()", "use_reports()"],
                params: &[
                    PropertyDef { identifier: "layer", kind: "pointer", subtype: "", array_dims: "", label: "", description: "View layer to remove", sdna: "", sdna_flag: "", struct_type: "ViewLayer", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"ViewLayer\")", "label(\"\")", "description(\"View layer to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ],
            },
            FunctionDef {
                identifier: "move", callback: "rna_ViewLayer_move", description: "Move a view layer", modifiers: &["description(\"Move a view layer\")", "use_self_id()", "use_main()", "use_reports()"],
                params: &[
                    PropertyDef { identifier: "from_index", kind: "int", subtype: "", array_dims: "", label: "From Index", description: "Index to move", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, Some(2147483647.0_f64)), soft_range: (Some(0.0_f64), Some(10000.0_f64)), default_value: "-1", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"From Index\")", "description(\"Index to move\")", "default_value(-1)", "range(INT_MIN, INT_MAX)", "soft_range(0, 10000)", "required()"] },
                    PropertyDef { identifier: "to_index", kind: "int", subtype: "", array_dims: "", label: "To Index", description: "Target index", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, Some(2147483647.0_f64)), soft_range: (Some(0.0_f64), Some(10000.0_f64)), default_value: "-1", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"To Index\")", "description(\"Target index\")", "default_value(-1)", "range(INT_MIN, INT_MAX)", "soft_range(0, 10000)", "required()"] },
                ],
            },
        ],
    },
    StructDef {
        name: "SceneRenderView", base: "", label: "Scene Render View", description: "Render viewpoint for 3D stereo and multiview rendering", sdna: "", path_func: "rna_SceneRenderView_path",
        modifiers: &["label(\"Scene Render View\")", "description(\"Render viewpoint for 3D stereo and multiview rendering\")", "icon(ICON_RESTRICT_RENDER_OFF)", "path_func(\"rna_SceneRenderView_path\")"],
        properties: &[
            PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "Name", description: "Render view name", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_SceneRenderView_name_set"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["funcs(nullptr, nullptr, \"rna_SceneRenderView_name_set\")", "label(\"Name\")", "description(\"Render view name\")", "name_property()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "file_suffix", kind: "string", subtype: "", array_dims: "", label: "File Suffix", description: "Suffix added to the render images for this view", sdna: "suffix", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"suffix\")", "label(\"File Suffix\")", "description(\"Suffix added to the render images for this view\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "camera_suffix", kind: "string", subtype: "", array_dims: "", label: "Camera Suffix", description: "Suffix to identify the cameras to use, and added to the render images for this view", sdna: "suffix", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"suffix\")", "label(\"Camera Suffix\")", "description(\"Suffix to identify the cameras to use, and added to the render images for this view\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use", kind: "bool", subtype: "", array_dims: "", label: "Enabled", description: "Disable or enable the render view", sdna: "viewflag", sdna_flag: "negative:SCE_VIEW_DISABLE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS | NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["sdna_negative(\"viewflag\", SCE_VIEW_DISABLE)", "animatable(false)", "label(\"Enabled\")", "description(\"Disable or enable the render view\")", "update(NC_SCENE | ND_RENDER_OPTIONS | NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "RenderViews", base: "", label: "Render Views", description: "Collection of render views", sdna: "RenderData", path_func: "",
        modifiers: &["sdna(\"RenderData\")", "label(\"Render Views\")", "description(\"Collection of render views\")"],
        properties: &[
            PropertyDef { identifier: "active_index", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Active View Index", description: "Active index in render view array", sdna: "actview", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_RenderSettings_active_view_index_get", "rna_RenderSettings_active_view_index_set", "rna_RenderSettings_active_view_index_range"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"actview\")", "funcs(\"rna_RenderSettings_active_view_index_get\",\n             \"rna_RenderSettings_active_view_index_set\",\n             \"rna_RenderSettings_active_view_index_range\")", "label(\"Active View Index\")", "description(\"Active index in render view array\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "active", kind: "pointer", subtype: "", array_dims: "", label: "Active Render View", description: "Active Render View", sdna: "", sdna_flag: "", struct_type: "SceneRenderView", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_RenderSettings_active_view_get", "rna_RenderSettings_active_view_set"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["struct_type(\"SceneRenderView\")", "funcs(\"rna_RenderSettings_active_view_get\", \"rna_RenderSettings_active_view_set\")", "editable()", "never_null()", "label(\"Active Render View\")", "description(\"Active Render View\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
        ],
        functions: &[
            FunctionDef {
                identifier: "new", callback: "rna_RenderView_new", description: "Add a render view to scene", modifiers: &["description(\"Add a render view to scene\")", "use_self_id()"],
                params: &[
                    PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "", description: "New name for the render view (not unique)", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "\"RenderView\"", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"\")", "description(\"New name for the render view (not unique)\")", "default_value(\"RenderView\")", "required()"] },
                    PropertyDef { identifier: "result", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Newly created render view", sdna: "", sdna_flag: "", struct_type: "SceneRenderView", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"SceneRenderView\")", "label(\"\")", "description(\"Newly created render view\")", "never_null()", "function_return()"] },
                ],
            },
            FunctionDef {
                identifier: "remove", callback: "rna_RenderView_remove", description: "Remove a render view", modifiers: &["description(\"Remove a render view\")", "use_main()", "use_reports()", "use_self_id()"],
                params: &[
                    PropertyDef { identifier: "view", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Render view to remove", sdna: "", sdna_flag: "", struct_type: "SceneRenderView", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"SceneRenderView\")", "label(\"\")", "description(\"Render view to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ],
            },
        ],
    },
    StructDef {
        name: "Stereo3dFormat", base: "", label: "Stereo Output", description: "Settings for stereo output", sdna: "Stereo3dFormat", path_func: "",
        modifiers: &["sdna(\"Stereo3dFormat\")", "label(\"Stereo Output\")", "description(\"Settings for stereo output\")"],
        properties: &[
            PropertyDef { identifier: "display_mode", kind: "enum", subtype: "", array_dims: "", label: "Stereo Mode", description: "", sdna: "display_mode", sdna_flag: "", struct_type: "", items: "stereo3d_display_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\""], modifiers: &["sdna(\"display_mode\")", "items(stereo3d_display_items)", "label(\"Stereo Mode\")", "update(NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\")"] },
            PropertyDef { identifier: "anaglyph_type", kind: "enum", subtype: "", array_dims: "", label: "Anaglyph Type", description: "", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_stereo3d_anaglyph_type_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\""], modifiers: &["items(rna_enum_stereo3d_anaglyph_type_items)", "label(\"Anaglyph Type\")", "update(NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\")"] },
            PropertyDef { identifier: "interlace_type", kind: "enum", subtype: "", array_dims: "", label: "Interlace Type", description: "", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_stereo3d_interlace_type_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\""], modifiers: &["items(rna_enum_stereo3d_interlace_type_items)", "label(\"Interlace Type\")", "update(NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\")"] },
            PropertyDef { identifier: "use_interlace_swap", kind: "bool", subtype: "", array_dims: "", label: "Swap Left/Right", description: "Swap left and right stereo channels", sdna: "flag", sdna_flag: "S3D_INTERLACE_SWAP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\""], modifiers: &["sdna(\"flag\", S3D_INTERLACE_SWAP)", "label(\"Swap Left/Right\")", "description(\"Swap left and right stereo channels\")", "update(NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\")"] },
            PropertyDef { identifier: "use_sidebyside_crosseyed", kind: "bool", subtype: "", array_dims: "", label: "Cross-Eyed", description: "Right eye should see left image and vice versa", sdna: "flag", sdna_flag: "S3D_SIDEBYSIDE_CROSSEYED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\""], modifiers: &["sdna(\"flag\", S3D_SIDEBYSIDE_CROSSEYED)", "label(\"Cross-Eyed\")", "description(\"Right eye should see left image and vice versa\")", "update(NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\")"] },
            PropertyDef { identifier: "use_squeezed_frame", kind: "bool", subtype: "", array_dims: "", label: "Squeezed Frame", description: "Combine both views in a squeezed image", sdna: "flag", sdna_flag: "S3D_SQUEEZED_FRAME", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\""], modifiers: &["sdna(\"flag\", S3D_SQUEEZED_FRAME)", "label(\"Squeezed Frame\")", "description(\"Combine both views in a squeezed image\")", "update(NC_IMAGE | ND_DISPLAY, \"rna_Stereo3dFormat_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ImageFormatSettings", base: "", label: "Image Format", description: "Settings for image formats", sdna: "ImageFormatData", path_func: "rna_ImageFormatSettings_path",
        modifiers: &["sdna(\"ImageFormatData\")", "nested(brna, \"Scene\")", "path_func(\"rna_ImageFormatSettings_path\")", "label(\"Image Format\")", "description(\"Settings for image formats\")"],
        properties: &[
            PropertyDef { identifier: "media_type", kind: "enum", subtype: "", array_dims: "", label: "Media Type", description: "The type of media to save", sdna: "media_type", sdna_flag: "", struct_type: "", items: "rna_enum_media_type_all_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_ImageFormatSettings_media_type_set", "rna_ImageFormatSettings_media_type_itemf"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"media_type\")", "items(rna_enum_media_type_all_items)", "funcs(nullptr,\n             \"rna_ImageFormatSettings_media_type_set\",\n             \"rna_ImageFormatSettings_media_type_itemf\")", "label(\"Media Type\")", "description(\"The type of media to save\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "file_format", kind: "enum", subtype: "", array_dims: "", label: "File Format", description: "File format to save the rendered images as", sdna: "imtype", sdna_flag: "", struct_type: "", items: "rna_enum_image_type_all_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_ImageFormatSettings_file_format_set", "rna_ImageFormatSettings_file_format_itemf"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"imtype\")", "items(rna_enum_image_type_all_items)", "funcs(nullptr,\n             \"rna_ImageFormatSettings_file_format_set\",\n             \"rna_ImageFormatSettings_file_format_itemf\")", "label(\"File Format\")", "description(\"File format to save the rendered images as\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "color_mode", kind: "enum", subtype: "", array_dims: "", label: "Color Mode", description: "Choose BW for saving grayscale images, BW+A for saving grayscale and alpha channels, RGB for saving red, green and blue channels, and RGBA for saving red, green, blue and alpha channels", sdna: "color_mode", sdna_flag: "", struct_type: "", items: "rna_enum_image_color_mode_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_ImageFormatSettings_color_mode_itemf"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"color_mode\")", "items(rna_enum_image_color_mode_items)", "funcs(nullptr, nullptr, \"rna_ImageFormatSettings_color_mode_itemf\")", "label(\"Color Mode\")", "description(\"Choose BW for saving grayscale images, BW+A for saving grayscale and alpha channels, \"\n          \"RGB for saving red, green and blue channels, \"\n          \"and RGBA for saving red, green, blue and alpha channels\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "color_depth", kind: "enum", subtype: "", array_dims: "", label: "Color Depth", description: "Bit depth per channel", sdna: "depth", sdna_flag: "", struct_type: "", items: "rna_enum_image_color_depth_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_ImageFormatSettings_color_depth_itemf"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"depth\")", "items(rna_enum_image_color_depth_items)", "funcs(nullptr, nullptr, \"rna_ImageFormatSettings_color_depth_itemf\")", "label(\"Color Depth\")", "description(\"Bit depth per channel\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "quality", kind: "int", subtype: "PROP_PERCENTAGE", array_dims: "", label: "Quality", description: "Quality for image formats that support lossy compression", sdna: "quality", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"quality\")", "range(0, 100)", "label(\"Quality\")", "description(\"Quality for image formats that support lossy compression\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "compression", kind: "int", subtype: "PROP_PERCENTAGE", array_dims: "", label: "Compression", description: "Amount of time to determine best compression: 0 = no compression with fast file output, 100 = maximum lossless compression with slow file output", sdna: "compress", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"compress\")", "range(0, 100)", "label(\"Compression\")", "description(\"Amount of time to determine best compression: \"\n          \"0 = no compression with fast file output, \"\n          \"100 = maximum lossless compression with slow file output\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_preview", kind: "bool", subtype: "", array_dims: "", label: "Preview", description: "When rendering animations, save JPG preview images in same directory", sdna: "flag", sdna_flag: "R_IMF_FLAG_PREVIEW_JPG", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", R_IMF_FLAG_PREVIEW_JPG)", "label(\"Preview\")", "description(\"When rendering animations, save JPG preview images in same directory\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "exr_codec", kind: "enum", subtype: "", array_dims: "", label: "Codec", description: "Compression codec settings for OpenEXR", sdna: "exr_codec", sdna_flag: "", struct_type: "", items: "rna_enum_exr_codec_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_ImageFormatSettings_exr_codec_itemf"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"exr_codec\")", "items(rna_enum_exr_codec_items)", "funcs(nullptr, nullptr, \"rna_ImageFormatSettings_exr_codec_itemf\")", "label(\"Codec\")", "description(\"Compression codec settings for OpenEXR\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_exr_interleave", kind: "bool", subtype: "", array_dims: "", label: "Interleave", description: "Use legacy interleaved storage of views, layers and passes for compatibility with applications that do not support more efficient multi-part OpenEXR files.", sdna: "exr_flag", sdna_flag: "negative:R_IMF_EXR_FLAG_MULTIPART", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_negative(\"exr_flag\", R_IMF_EXR_FLAG_MULTIPART)", "label(\"Interleave\")", "description(\"Use legacy interleaved storage of views, layers and passes for compatibility with \"\n          \"applications that do not support more efficient multi-part OpenEXR files.\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_jpeg2k_ycc", kind: "bool", subtype: "", array_dims: "", label: "YCC", description: "Save luminance-chrominance-chrominance channels instead of RGB colors", sdna: "jp2_flag", sdna_flag: "R_IMF_JP2_FLAG_YCC", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"jp2_flag\", R_IMF_JP2_FLAG_YCC)", "label(\"YCC\")", "description(\"Save luminance-chrominance-chrominance channels instead of RGB colors\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_jpeg2k_cinema_preset", kind: "bool", subtype: "", array_dims: "", label: "Cinema", description: "Use OpenJPEG Cinema Preset", sdna: "jp2_flag", sdna_flag: "R_IMF_JP2_FLAG_CINE_PRESET", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"jp2_flag\", R_IMF_JP2_FLAG_CINE_PRESET)", "label(\"Cinema\")", "description(\"Use OpenJPEG Cinema Preset\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_jpeg2k_cinema_48", kind: "bool", subtype: "", array_dims: "", label: "Cinema (48)", description: "Use OpenJPEG Cinema Preset (48fps)", sdna: "jp2_flag", sdna_flag: "R_IMF_JP2_FLAG_CINE_48", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"jp2_flag\", R_IMF_JP2_FLAG_CINE_48)", "label(\"Cinema (48)\")", "description(\"Use OpenJPEG Cinema Preset (48fps)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "jpeg2k_codec", kind: "enum", subtype: "", array_dims: "", label: "Codec", description: "Codec settings for JPEG 2000", sdna: "jp2_codec", sdna_flag: "", struct_type: "", items: "jp2_codec_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"jp2_codec\")", "items(jp2_codec_items)", "label(\"Codec\")", "description(\"Codec settings for JPEG 2000\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "tiff_codec", kind: "enum", subtype: "", array_dims: "", label: "Compression", description: "Compression mode for TIFF", sdna: "tiff_codec", sdna_flag: "", struct_type: "", items: "tiff_codec_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"tiff_codec\")", "items(tiff_codec_items)", "label(\"Compression\")", "description(\"Compression mode for TIFF\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_cineon_log", kind: "bool", subtype: "", array_dims: "", label: "Log", description: "Convert to logarithmic color space", sdna: "cineon_flag", sdna_flag: "R_IMF_CINEON_FLAG_LOG", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"cineon_flag\", R_IMF_CINEON_FLAG_LOG)", "label(\"Log\")", "description(\"Convert to logarithmic color space\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "cineon_black", kind: "int", subtype: "", array_dims: "", label: "Black", description: "Log conversion reference blackpoint", sdna: "cineon_black", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1024.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"cineon_black\")", "range(0, 1024)", "label(\"Black\")", "description(\"Log conversion reference blackpoint\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "cineon_white", kind: "int", subtype: "", array_dims: "", label: "White", description: "Log conversion reference whitepoint", sdna: "cineon_white", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1024.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"cineon_white\")", "range(0, 1024)", "label(\"White\")", "description(\"Log conversion reference whitepoint\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "cineon_gamma", kind: "float", subtype: "", array_dims: "", label: "Gamma", description: "Log conversion gamma", sdna: "cineon_gamma", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(10.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"cineon_gamma\")", "range(0.0f, 10.0f)", "label(\"Gamma\")", "description(\"Log conversion gamma\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "views_format", kind: "enum", subtype: "", array_dims: "", label: "Views Format", description: "Format of multiview media", sdna: "views_format", sdna_flag: "", struct_type: "", items: "rna_enum_views_format_multiview_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_ImageFormatSettings_views_format_itemf"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"views_format\")", "items(rna_enum_views_format_multiview_items)", "funcs(nullptr, nullptr, \"rna_ImageFormatSettings_views_format_itemf\")", "label(\"Views Format\")", "description(\"Format of multiview media\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "stereo_3d_format", kind: "pointer", subtype: "", array_dims: "", label: "Stereo 3D Format", description: "Settings for stereo 3D", sdna: "stereo3d_format", sdna_flag: "", struct_type: "Stereo3dFormat", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"stereo3d_format\")", "never_null()", "struct_type(\"Stereo3dFormat\")", "label(\"Stereo 3D Format\")", "description(\"Settings for stereo 3D\")"] },
            PropertyDef { identifier: "color_management", kind: "enum", subtype: "", array_dims: "", label: "Color Management", description: "Which color management settings to use for file saving", sdna: "", sdna_flag: "", struct_type: "", items: "color_management_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_ImageFormatSettings_color_management_set"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(color_management_items)", "label(\"Color Management\")", "description(\"Which color management settings to use for file saving\")", "funcs(nullptr, \"rna_ImageFormatSettings_color_management_set\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "view_settings", kind: "pointer", subtype: "", array_dims: "", label: "View Settings", description: "Color management settings applied on image before saving", sdna: "", sdna_flag: "", struct_type: "ColorManagedViewSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"ColorManagedViewSettings\")", "label(\"View Settings\")", "description(\"Color management settings applied on image before saving\")"] },
            PropertyDef { identifier: "display_settings", kind: "pointer", subtype: "", array_dims: "", label: "Display Settings", description: "Settings of device saved image would be displayed on", sdna: "", sdna_flag: "", struct_type: "ColorManagedDisplaySettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"ColorManagedDisplaySettings\")", "label(\"Display Settings\")", "description(\"Settings of device saved image would be displayed on\")"] },
            PropertyDef { identifier: "linear_colorspace_settings", kind: "pointer", subtype: "", array_dims: "", label: "Color Space Settings", description: "Output color space settings", sdna: "", sdna_flag: "", struct_type: "ColorManagedInputColorspaceSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"ColorManagedInputColorspaceSettings\")", "label(\"Color Space Settings\")", "description(\"Output color space settings\")"] },
            PropertyDef { identifier: "has_linear_colorspace", kind: "bool", subtype: "", array_dims: "", label: "Has Linear Color Space", description: "File format expects linear color space", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_ImageFormatSettings_has_linear_colorspace_get"], updates: &[], modifiers: &["funcs(\"rna_ImageFormatSettings_has_linear_colorspace_get\")", "editable(false)", "label(\"Has Linear Color Space\")", "description(\"File format expects linear color space\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "FFmpegSettings", base: "", label: "FFmpeg Settings", description: "FFmpeg related settings for the scene", sdna: "FFMpegCodecData", path_func: "rna_FFmpegSettings_path",
        modifiers: &["sdna(\"FFMpegCodecData\")", "path_func(\"rna_FFmpegSettings_path\")", "label(\"FFmpeg Settings\")", "description(\"FFmpeg related settings for the scene\")"],
        properties: &[
            PropertyDef { identifier: "format", kind: "enum", subtype: "", array_dims: "", label: "Container", description: "Output file container", sdna: "type", sdna_flag: "bitflag", struct_type: "", items: "ffmpeg_format_items", range: (None, None), soft_range: (None, None), default_value: "FFMPEG_MKV", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna_bitflag(\"type\")", "animatable(false)", "items(ffmpeg_format_items)", "default_value(FFMPEG_MKV)", "label(\"Container\")", "description(\"Output file container\")"] },
            PropertyDef { identifier: "codec", kind: "enum", subtype: "", array_dims: "", label: "Video Codec", description: "FFmpeg codec to use for video output", sdna: "codec", sdna_flag: "bitflag", struct_type: "", items: "ffmpeg_codec_items", range: (None, None), soft_range: (None, None), default_value: "FFMPEG_CODEC_ID_H264", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_FFmpegSettings_codec_update\""], modifiers: &["sdna_bitflag(\"codec\")", "animatable(false)", "items(ffmpeg_codec_items)", "default_value(FFMPEG_CODEC_ID_H264)", "label(\"Video Codec\")", "description(\"FFmpeg codec to use for video output\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_FFmpegSettings_codec_update\")"] },
            PropertyDef { identifier: "video_bitrate", kind: "int", subtype: "", array_dims: "", label: "Bitrate", description: "Video bitrate (kbit/s)", sdna: "video_bitrate", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"video_bitrate\")", "animatable(false)", "label(\"Bitrate\")", "description(\"Video bitrate (kbit/s)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "minrate", kind: "int", subtype: "", array_dims: "", label: "Min Rate", description: "Rate control: min rate (kbit/s)", sdna: "rc_min_rate", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"rc_min_rate\")", "animatable(false)", "label(\"Min Rate\")", "description(\"Rate control: min rate (kbit/s)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "maxrate", kind: "int", subtype: "", array_dims: "", label: "Max Rate", description: "Rate control: max rate (kbit/s)", sdna: "rc_max_rate", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"rc_max_rate\")", "animatable(false)", "label(\"Max Rate\")", "description(\"Rate control: max rate (kbit/s)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "muxrate", kind: "int", subtype: "", array_dims: "", label: "Mux Rate", description: "Mux rate (bits/second)", sdna: "mux_rate", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100000000.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"mux_rate\")", "animatable(false)", "range(0, 100000000)", "label(\"Mux Rate\")", "description(\"Mux rate (bits/second)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "gopsize", kind: "int", subtype: "", array_dims: "", label: "Keyframe Interval", description: "Distance between key frames, also known as GOP size; influences file size and seekability", sdna: "gop_size", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(500.0_f64)), soft_range: (None, None), default_value: "25", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"gop_size\")", "animatable(false)", "range(0, 500)", "default_value(25)", "label(\"Keyframe Interval\")", "description(\"Distance between key frames, also known as GOP size; \"\n          \"influences file size and seekability\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "max_b_frames", kind: "int", subtype: "", array_dims: "", label: "Max B-Frames", description: "Maximum number of B-frames between non-B-frames; influences file size and seekability", sdna: "max_b_frames", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(16.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"max_b_frames\")", "animatable(false)", "range(0, 16)", "label(\"Max B-Frames\")", "description(\"Maximum number of B-frames between non-B-frames; influences file size and seekability\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_max_b_frames", kind: "bool", subtype: "", array_dims: "", label: "Use Max B-Frames", description: "Set a maximum number of B-frames", sdna: "flags", sdna_flag: "FFMPEG_USE_MAX_B_FRAMES", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flags\", FFMPEG_USE_MAX_B_FRAMES)", "animatable(false)", "label(\"Use Max B-Frames\")", "description(\"Set a maximum number of B-frames\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "buffersize", kind: "int", subtype: "", array_dims: "", label: "Buffersize", description: "Rate control: buffer size (kb)", sdna: "rc_buffer_size", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(2000.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"rc_buffer_size\")", "animatable(false)", "range(0, 2000)", "label(\"Buffersize\")", "description(\"Rate control: buffer size (kb)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "packetsize", kind: "int", subtype: "", array_dims: "", label: "Mux Packet Size", description: "Mux packet size (byte)", sdna: "mux_packet_size", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(16384.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"mux_packet_size\")", "animatable(false)", "range(0, 16384)", "label(\"Mux Packet Size\")", "description(\"Mux packet size (byte)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "constant_rate_factor", kind: "enum", subtype: "", array_dims: "", label: "Output Quality", description: "Constant Rate Factor (CRF); tradeoff between video quality and file size", sdna: "constant_rate_factor", sdna_flag: "", struct_type: "", items: "ffmpeg_crf_items", range: (None, None), soft_range: (None, None), default_value: "FFM_CRF_MEDIUM", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"constant_rate_factor\")", "animatable(false)", "items(ffmpeg_crf_items)", "default_value(FFM_CRF_MEDIUM)", "label(\"Output Quality\")", "description(\"Constant Rate Factor (CRF); tradeoff between video quality and file size\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "custom_constant_rate_factor", kind: "int", subtype: "", array_dims: "", label: "CRF", description: "A smaller Constant Rate Factor (CRF) results in better video quality but larger file size. The range of allowed CRF values is dependent on the codec.", sdna: "custom_constant_rate_factor", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(63.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"custom_constant_rate_factor\")", "animatable(false)", "range(0, 63)", "label(\"CRF\")", "description(\"A smaller Constant Rate Factor (CRF) results in better video quality but larger file \"\n          \"size. \"\n          \"The range of allowed CRF values is dependent on the codec.\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "encoder", kind: "enum", subtype: "", array_dims: "", label: "Encoder", description: "Video encoding device", sdna: "encoder", sdna_flag: "", struct_type: "", items: "ffmpeg_encoder_items", range: (None, None), soft_range: (None, None), default_value: "FFM_ENCODER_SOFTWARE", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"encoder\")", "animatable(false)", "items(ffmpeg_encoder_items)", "default_value(FFM_ENCODER_SOFTWARE)", "label(\"Encoder\")", "description(\"Video encoding device\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "hardware_encoder_available", kind: "bool", subtype: "", array_dims: "", label: "Hardware Encoder Available", description: "Whether hardware video encoding is likely to be available for the current codec, bit depth, quality and resolution settings", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_FFmpegSettings_hardware_encoder_available_get"], updates: &[], modifiers: &["funcs(\"rna_FFmpegSettings_hardware_encoder_available_get\")", "editable(false)", "label(\"Hardware Encoder Available\")", "description(\"Whether hardware video encoding is likely to be available for the \"\n          \"current codec, bit depth, quality and resolution settings\")"] },
            PropertyDef { identifier: "ffmpeg_preset", kind: "enum", subtype: "", array_dims: "", label: "Encoding Speed", description: "Tradeoff between encoding speed and compression ratio", sdna: "ffmpeg_preset", sdna_flag: "bitflag", struct_type: "", items: "ffmpeg_preset_items", range: (None, None), soft_range: (None, None), default_value: "FFM_PRESET_GOOD", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"ffmpeg_preset\")", "animatable(false)", "items(ffmpeg_preset_items)", "default_value(FFM_PRESET_GOOD)", "label(\"Encoding Speed\")", "description(\"Tradeoff between encoding speed and compression ratio\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "ffmpeg_prores_profile", kind: "enum", subtype: "", array_dims: "", label: "Profile", description: "ProRes Profile", sdna: "ffmpeg_prores_profile", sdna_flag: "bitflag", struct_type: "", items: "ffmpeg_prores_profiles_items", range: (None, None), soft_range: (None, None), default_value: "FFM_PRORES_PROFILE_422_STD", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"ffmpeg_prores_profile\")", "animatable(false)", "items(ffmpeg_prores_profiles_items)", "default_value(FFM_PRORES_PROFILE_422_STD)", "label(\"Profile\")", "description(\"ProRes Profile\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_autosplit", kind: "bool", subtype: "", array_dims: "", label: "Autosplit Output", description: "Autosplit output at 2GB boundary", sdna: "flags", sdna_flag: "FFMPEG_AUTOSPLIT_OUTPUT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flags\", FFMPEG_AUTOSPLIT_OUTPUT)", "animatable(false)", "label(\"Autosplit Output\")", "description(\"Autosplit output at 2GB boundary\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_lossless_output", kind: "bool", subtype: "", array_dims: "", label: "Lossless Output", description: "Use lossless output for video streams", sdna: "flags", sdna_flag: "FFMPEG_LOSSLESS_OUTPUT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_FFmpegSettings_lossless_output_set"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flags\", FFMPEG_LOSSLESS_OUTPUT)", "animatable(false)", "funcs(nullptr, \"rna_FFmpegSettings_lossless_output_set\")", "label(\"Lossless Output\")", "description(\"Use lossless output for video streams\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "audio_codec", kind: "enum", subtype: "", array_dims: "", label: "Audio Codec", description: "FFmpeg audio codec to use", sdna: "audio_codec", sdna_flag: "bitflag", struct_type: "", items: "ffmpeg_audio_codec_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"audio_codec\")", "animatable(false)", "items(ffmpeg_audio_codec_items)", "label(\"Audio Codec\")", "description(\"FFmpeg audio codec to use\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "audio_bitrate", kind: "int", subtype: "", array_dims: "", label: "Bitrate", description: "Audio bitrate (kb/s)", sdna: "audio_bitrate", sdna_flag: "", struct_type: "", items: "", range: (Some(32.0_f64), Some(2048.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"audio_bitrate\")", "animatable(false)", "range(32, 2048)", "label(\"Bitrate\")", "description(\"Audio bitrate (kb/s)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "audio_volume", kind: "float", subtype: "", array_dims: "", label: "Volume", description: "Audio volume", sdna: "audio_volume", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"audio_volume\")", "animatable(false)", "range(0.0f, 1.0f)", "label(\"Volume\")", "description(\"Audio volume\")", "translation_context(BLT_I18NCONTEXT_ID_SOUND)", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "audio_mixrate", kind: "int", subtype: "", array_dims: "", label: "Sample Rate", description: "Audio sample rate (samples/s)", sdna: "audio_mixrate", sdna_flag: "", struct_type: "", items: "", range: (Some(8000.0_f64), Some(192000.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"audio_mixrate\")", "animatable(false)", "range(8000, 192000)", "label(\"Sample Rate\")", "description(\"Audio sample rate (samples/s)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "audio_channels", kind: "enum", subtype: "", array_dims: "", label: "Audio Channels", description: "Audio channel count", sdna: "audio_channels", sdna_flag: "", struct_type: "", items: "audio_channel_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"audio_channels\")", "animatable(false)", "items(audio_channel_items)", "label(\"Audio Channels\")", "description(\"Audio channel count\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "RenderSettings", base: "", label: "Render Data", description: "Rendering settings for a Scene data-block", sdna: "RenderData", path_func: "rna_RenderSettings_path",
        modifiers: &["sdna(\"RenderData\")", "nested(brna, \"Scene\")", "path_func(\"rna_RenderSettings_path\")", "label(\"Render Data\")", "description(\"Rendering settings for a Scene data-block\")"],
        properties: &[
            PropertyDef { identifier: "image_settings", kind: "pointer", subtype: "", array_dims: "", label: "Image Format", description: "", sdna: "im_format", sdna_flag: "", struct_type: "ImageFormatSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"im_format\")", "struct_type(\"ImageFormatSettings\")", "label(\"Image Format\")"] },
            PropertyDef { identifier: "resolution_x", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Resolution X", description: "Number of horizontal pixels in the rendered image", sdna: "xsch", sdna_flag: "", struct_type: "", items: "", range: (Some(4.0_f64), Some(65536.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneCamera_update\""], modifiers: &["sdna(\"xsch\")", "proportional()", "animatable(false)", "range(4, 65536)", "label(\"Resolution X\")", "description(\"Number of horizontal pixels in the rendered image\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneCamera_update\")"] },
            PropertyDef { identifier: "resolution_y", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Resolution Y", description: "Number of vertical pixels in the rendered image", sdna: "ysch", sdna_flag: "", struct_type: "", items: "", range: (Some(4.0_f64), Some(65536.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneCamera_update\""], modifiers: &["sdna(\"ysch\")", "proportional()", "animatable(false)", "range(4, 65536)", "label(\"Resolution Y\")", "description(\"Number of vertical pixels in the rendered image\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneCamera_update\")"] },
            PropertyDef { identifier: "resolution_percentage", kind: "int", subtype: "PROP_PERCENTAGE", array_dims: "", label: "Resolution Scale", description: "Percentage scale for render resolution", sdna: "size", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), None), soft_range: (Some(1.0_f64), Some(100.0_f64)), default_value: "", step: Some(10.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneSequencer_update\""], modifiers: &["sdna(\"size\")", "animatable(false)", "range(1, SHRT_MAX)", "soft_range(1, 100)", "step(10)", "label(\"Resolution Scale\")", "description(\"Percentage scale for render resolution\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneSequencer_update\")"] },
            PropertyDef { identifier: "preview_pixel_size", kind: "enum", subtype: "", array_dims: "", label: "Pixel Size", description: "Pixel size for viewport rendering", sdna: "preview_pixel_size", sdna_flag: "", struct_type: "", items: "pixel_size_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"preview_pixel_size\")", "items(pixel_size_items)", "label(\"Pixel Size\")", "description(\"Pixel size for viewport rendering\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "pixel_aspect_x", kind: "float", subtype: "", array_dims: "", label: "Pixel Aspect X", description: "Horizontal aspect ratio - for anamorphic or non-square pixel output", sdna: "xasp", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(200.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneCamera_update\""], modifiers: &["sdna(\"xasp\")", "proportional()", "animatable(false)", "range(1.0f, 200.0f)", "label(\"Pixel Aspect X\")", "description(\"Horizontal aspect ratio - for anamorphic or non-square pixel output\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneCamera_update\")"] },
            PropertyDef { identifier: "pixel_aspect_y", kind: "float", subtype: "", array_dims: "", label: "Pixel Aspect Y", description: "Vertical aspect ratio - for anamorphic or non-square pixel output", sdna: "yasp", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(200.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneCamera_update\""], modifiers: &["sdna(\"yasp\")", "proportional()", "animatable(false)", "range(1.0f, 200.0f)", "label(\"Pixel Aspect Y\")", "description(\"Vertical aspect ratio - for anamorphic or non-square pixel output\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneCamera_update\")"] },
            PropertyDef { identifier: "ppm_factor", kind: "float", subtype: "", array_dims: "", label: "PPM Factor", description: "The pixel density meta-data written to supported image formats. This value is multiplied by the PPM-base which defines the unit (typically inches or meters)", sdna: "ppm_factor", sdna_flag: "", struct_type: "", items: "", range: (Some(1e-05_f64), Some(1000000.0_f64)), soft_range: (Some(0.0001_f64), Some(10000.0_f64)), default_value: "", step: Some(2.0_f64), precision: Some(2_i32), funcs: &[], updates: &[], modifiers: &["sdna(\"ppm_factor\")", "animatable(false)", "range(1e-5f, 1e6f)", "soft_range(0.0001f, 10000.0f)", "step(2)", "precision(2)", "label(\"PPM Factor\")", "description(\"The pixel density meta-data written to supported image formats. \"\n          \"This value is multiplied by the PPM-base which defines the unit \"\n          \"(typically inches or meters)\")"] },
            PropertyDef { identifier: "ppm_base", kind: "float", subtype: "", array_dims: "", label: "PPM Base", description: "The base unit for pixels per meter.", sdna: "ppm_base", sdna_flag: "", struct_type: "", items: "", range: (Some(1e-05_f64), Some(1000000.0_f64)), soft_range: (Some(0.0001_f64), Some(10000.0_f64)), default_value: "", step: Some(2.0_f64), precision: Some(4_i32), funcs: &[], updates: &[], modifiers: &["sdna(\"ppm_base\")", "animatable(false)", "range(1e-5f, 1e6f)", "soft_range(0.0001f, 10000.0f)", "step(2)", "precision(4)", "label(\"PPM Base\")", "description(\"The base unit for pixels per meter.\")"] },
            PropertyDef { identifier: "ffmpeg", kind: "pointer", subtype: "", array_dims: "", label: "FFmpeg Settings", description: "FFmpeg related settings for the scene", sdna: "ffcodecdata", sdna_flag: "", struct_type: "FFmpegSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"FFmpegSettings\")", "sdna(\"ffcodecdata\")", "never_unlink()", "never_null()", "label(\"FFmpeg Settings\")", "description(\"FFmpeg related settings for the scene\")"] },
            PropertyDef { identifier: "fps", kind: "int", subtype: "", array_dims: "", label: "FPS", description: "Framerate, expressed in frames per second", sdna: "frs_sec", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), None), soft_range: (Some(1.0_f64), Some(240.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_fps_update\""], modifiers: &["sdna(\"frs_sec\")", "animatable(false)", "range(1, SHRT_MAX)", "soft_range(1, 240)", "label(\"FPS\")", "description(\"Framerate, expressed in frames per second\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_fps_update\")"] },
            PropertyDef { identifier: "fps_base", kind: "float", subtype: "", array_dims: "", label: "FPS Base", description: "Framerate base", sdna: "frs_sec_base", sdna_flag: "", struct_type: "", items: "", range: (Some(1e-05_f64), Some(1000000.0_f64)), soft_range: (Some(0.1_f64), Some(120.0_f64)), default_value: "", step: Some(2.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_fps_update\""], modifiers: &["sdna(\"frs_sec_base\")", "animatable(false)", "range(1e-5f, 1e6f)", "soft_range(0.1f, 120.0f)", "step(2)", "label(\"FPS Base\")", "description(\"Framerate base\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_fps_update\")"] },
            PropertyDef { identifier: "frame_map_old", kind: "int", subtype: "", array_dims: "", label: "Frame Map Old", description: "Old mapping value in frames", sdna: "framapto", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(900.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME, \"rna_Scene_framelen_update\""], modifiers: &["sdna(\"framapto\")", "animatable(false)", "range(1, 900)", "label(\"Frame Map Old\")", "description(\"Old mapping value in frames\")", "update(NC_SCENE | ND_FRAME, \"rna_Scene_framelen_update\")"] },
            PropertyDef { identifier: "frame_map_new", kind: "int", subtype: "", array_dims: "", label: "Frame Map New", description: "How many frames the Map Old will last", sdna: "images", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(900.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME, \"rna_Scene_framelen_update\""], modifiers: &["sdna(\"images\")", "animatable(false)", "range(1, 900)", "label(\"Frame Map New\")", "description(\"How many frames the Map Old will last\")", "update(NC_SCENE | ND_FRAME, \"rna_Scene_framelen_update\")"] },
            PropertyDef { identifier: "dither_intensity", kind: "float", subtype: "", array_dims: "", label: "Dither Intensity", description: "Amount of dithering noise added to the rendered image to break up banding", sdna: "dither_intensity", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.0_f64), Some(2.0_f64)), default_value: "", step: Some(0.1_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"dither_intensity\")", "range(0.0, FLT_MAX)", "soft_range(0.0, 2.0)", "step(0.1)", "precision(2)", "label(\"Dither Intensity\")", "description(\"Amount of dithering noise added to the rendered image to break up banding\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "filter_size", kind: "float", subtype: "PROP_PIXEL", array_dims: "", label: "Filter Size", description: "Width over which the reconstruction filter combines samples", sdna: "gauss", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(500.0_f64)), soft_range: (Some(0.01_f64), Some(10.0_f64)), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"gauss\")", "range(0.0f, 500.0f)", "soft_range(0.01f, 10.0f)", "step(1)", "precision(2)", "label(\"Filter Size\")", "description(\"Width over which the reconstruction filter combines samples\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "film_transparent", kind: "bool", subtype: "", array_dims: "", label: "Transparent", description: "World background is transparent, for compositing the render over another background", sdna: "alphamode", sdna_flag: "R_ALPHAPREMUL", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\""], modifiers: &["sdna(\"alphamode\", R_ALPHAPREMUL)", "label(\"Transparent\")", "description(\"World background is transparent, for compositing the render over another background\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\")"] },
            PropertyDef { identifier: "use_freestyle", kind: "bool", subtype: "", array_dims: "", label: "Use Freestyle", description: "Draw stylized strokes using Freestyle", sdna: "mode", sdna_flag: "R_EDGE_FRS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_use_freestyle_update\""], modifiers: &["animatable(false)", "sdna(\"mode\", R_EDGE_FRS)", "label(\"Use Freestyle\")", "description(\"Draw stylized strokes using Freestyle\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_use_freestyle_update\")"] },
            PropertyDef { identifier: "threads", kind: "int", subtype: "", array_dims: "", label: "Threads", description: "Maximum number of CPU cores to use simultaneously while rendering (for multi-core/CPU systems)", sdna: "threads", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_RenderSettings_threads_get"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"threads\")", "range(1, BLENDER_MAX_THREADS)", "funcs(\"rna_RenderSettings_threads_get\")", "label(\"Threads\")", "description(\"Maximum number of CPU cores to use simultaneously while rendering \"\n          \"(for multi-core/CPU systems)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "threads_mode", kind: "enum", subtype: "", array_dims: "", label: "Threads Mode", description: "Determine the amount of render threads used", sdna: "mode", sdna_flag: "bitflag", struct_type: "", items: "threads_mode_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_RenderSettings_threads_mode_get"], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"mode\")", "items(threads_mode_items)", "funcs(\"rna_RenderSettings_threads_mode_get\")", "label(\"Threads Mode\")", "description(\"Determine the amount of render threads used\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_motion_blur", kind: "bool", subtype: "", array_dims: "", label: "Motion Blur", description: "Use multi-sampled 3D scene motion blur", sdna: "mode", sdna_flag: "R_MBLUR", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\""], modifiers: &["sdna(\"mode\", R_MBLUR)", "label(\"Motion Blur\")", "description(\"Use multi-sampled 3D scene motion blur\")", "animatable(false)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\")"] },
            PropertyDef { identifier: "motion_blur_shutter", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Shutter", description: "Time taken in frames between shutter open and close", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.01_f64), Some(1.0_f64)), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\""], modifiers: &["range(0.0f, FLT_MAX)", "soft_range(0.01f, 1.0f)", "step(1)", "precision(2)", "label(\"Shutter\")", "description(\"Time taken in frames between shutter open and close\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\")"] },
            PropertyDef { identifier: "motion_blur_position", kind: "enum", subtype: "", array_dims: "", label: "Motion Blur Position", description: "Offset for the shutter's time interval, allows to change the motion blur trails", sdna: "", sdna_flag: "", struct_type: "", items: "motion_blur_position_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(motion_blur_position_items)", "label(\"Motion Blur Position\")", "description(\"Offset for the shutter's time interval, \"\n          \"allows to change the motion blur trails\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "motion_blur_shutter_curve", kind: "pointer", subtype: "", array_dims: "", label: "Shutter Curve", description: "Curve defining the shutter's openness over time", sdna: "mblur_shutter_curve", sdna_flag: "", struct_type: "CurveMapping", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"mblur_shutter_curve\")", "struct_type(\"CurveMapping\")", "label(\"Shutter Curve\")", "description(\"Curve defining the shutter's openness over time\")"] },
            PropertyDef { identifier: "hair_type", kind: "enum", subtype: "", array_dims: "", label: "Curves Shape Type", description: "Curves shape type", sdna: "", sdna_flag: "", struct_type: "", items: "hair_shape_type_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\""], modifiers: &["items(hair_shape_type_items)", "label(\"Curves Shape Type\")", "description(\"Curves shape type\")", "translation_context(BLT_I18NCONTEXT_ID_CURVES)", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\")"] },
            PropertyDef { identifier: "hair_subdiv", kind: "int", subtype: "", array_dims: "", label: "Additional Subdivision", description: "Additional subdivision along the curves", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\""], modifiers: &["range(0, 3)", "label(\"Additional Subdivision\")", "description(\"Additional subdivision along the curves\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\")"] },
            PropertyDef { identifier: "use_high_quality_normals", kind: "bool", subtype: "", array_dims: "", label: "High Quality Normals", description: "Use high quality tangent space at the cost of lower performance", sdna: "perf_flag", sdna_flag: "SCE_PERF_HQ_NORMALS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_mesh_quality_update\""], modifiers: &["sdna(\"perf_flag\", SCE_PERF_HQ_NORMALS)", "label(\"High Quality Normals\")", "description(\"Use high quality tangent space at the cost of lower performance\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_mesh_quality_update\")"] },
            PropertyDef { identifier: "anisotropic_filter", kind: "enum", subtype: "", array_dims: "", label: "Anisotropic Filtering", description: "Quality of anisotropic filtering in materials", sdna: "anisotropic_filter", sdna_flag: "", struct_type: "", items: "anisotropic_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\""], modifiers: &["sdna(\"anisotropic_filter\")", "items(anisotropic_items)", "label(\"Anisotropic Filtering\")", "description(\"Quality of anisotropic filtering in materials\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_render_update\")"] },
            PropertyDef { identifier: "use_border", kind: "bool", subtype: "", array_dims: "", label: "Render Region", description: "Render a user-defined render region, within the frame size", sdna: "mode", sdna_flag: "R_BORDER", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"mode\", R_BORDER)", "animatable(false)", "label(\"Render Region\")", "description(\"Render a user-defined render region, within the frame size\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "border_min_x", kind: "float", subtype: "", array_dims: "", label: "Region Minimum X", description: "Minimum X value for the render region", sdna: "border.xmin", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"border.xmin\")", "range(0.0f, 1.0f)", "animatable(false)", "label(\"Region Minimum X\")", "description(\"Minimum X value for the render region\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "border_min_y", kind: "float", subtype: "", array_dims: "", label: "Region Minimum Y", description: "Minimum Y value for the render region", sdna: "border.ymin", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"border.ymin\")", "range(0.0f, 1.0f)", "animatable(false)", "label(\"Region Minimum Y\")", "description(\"Minimum Y value for the render region\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "border_max_x", kind: "float", subtype: "", array_dims: "", label: "Region Maximum X", description: "Maximum X value for the render region", sdna: "border.xmax", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"border.xmax\")", "range(0.0f, 1.0f)", "animatable(false)", "label(\"Region Maximum X\")", "description(\"Maximum X value for the render region\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "border_max_y", kind: "float", subtype: "", array_dims: "", label: "Region Maximum Y", description: "Maximum Y value for the render region", sdna: "border.ymax", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"border.ymax\")", "range(0.0f, 1.0f)", "animatable(false)", "label(\"Region Maximum Y\")", "description(\"Maximum Y value for the render region\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_crop_to_border", kind: "bool", subtype: "", array_dims: "", label: "Crop to Render Region", description: "Crop the rendered frame to the defined render region size", sdna: "mode", sdna_flag: "R_CROP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"mode\", R_CROP)", "animatable(false)", "label(\"Crop to Render Region\")", "description(\"Crop the rendered frame to the defined render region size\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_placeholder", kind: "bool", subtype: "", array_dims: "", label: "Placeholders", description: "Create empty placeholder files while rendering frames (similar to Unix 'touch')", sdna: "mode", sdna_flag: "R_TOUCH", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"mode\", R_TOUCH)", "animatable(false)", "label(\"Placeholders\")", "description(\"Create empty placeholder files while rendering frames (similar to Unix 'touch')\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_overwrite", kind: "bool", subtype: "", array_dims: "", label: "Overwrite", description: "Overwrite existing files while rendering", sdna: "mode", sdna_flag: "negative:R_NO_OVERWRITE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_negative(\"mode\", R_NO_OVERWRITE)", "label(\"Overwrite\")", "description(\"Overwrite existing files while rendering\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "save_output", kind: "bool", subtype: "", array_dims: "", label: "Save Output", description: "Write frames to disk for animation renders", sdna: "mode", sdna_flag: "R_SAVE_OUTPUT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"mode\", R_SAVE_OUTPUT)", "label(\"Save Output\")", "description(\"Write frames to disk for animation renders\")", "animatable(false)", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_compositing", kind: "bool", subtype: "", array_dims: "", label: "Compositing", description: "Process the render result through the compositing pipeline, if a compositing node group is assigned to the scene", sdna: "scemode", sdna_flag: "R_DOCOMP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"scemode\", R_DOCOMP)", "animatable(false)", "label(\"Compositing\")", "description(\"Process the render result through the compositing pipeline, \"\n          \"if a compositing node group is assigned to the scene\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_sequencer", kind: "bool", subtype: "", array_dims: "", label: "Sequencer", description: "Process the render (and composited) result through the video sequence editor pipeline, if sequencer strips exist", sdna: "scemode", sdna_flag: "R_DOSEQ", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"scemode\", R_DOSEQ)", "animatable(false)", "label(\"Sequencer\")", "description(\"Process the render (and composited) result through the video sequence \"\n          \"editor pipeline, if sequencer strips exist\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_file_extension", kind: "bool", subtype: "", array_dims: "", label: "File Extensions", description: "Add the file format extensions to the rendered file name (eg: filename + .jpg)", sdna: "scemode", sdna_flag: "R_EXTENSION", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"scemode\", R_EXTENSION)", "animatable(false)", "label(\"File Extensions\")", "description(\"Add the file format extensions to the rendered file name (eg: filename + .jpg)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "file_extension", kind: "string", subtype: "", array_dims: "", label: "Extension", description: "The file extension used for saving renders", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_SceneRender_file_ext_get", "rna_SceneRender_file_ext_length"], updates: &[], modifiers: &["funcs(\"rna_SceneRender_file_ext_get\", \"rna_SceneRender_file_ext_length\")", "label(\"Extension\")", "description(\"The file extension used for saving renders\")", "editable(false)"] },
            PropertyDef { identifier: "is_movie_format", kind: "bool", subtype: "", array_dims: "", label: "Movie Format", description: "When true the format is a movie", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_RenderSettings_is_movie_format_get"], updates: &[], modifiers: &["funcs(\"rna_RenderSettings_is_movie_format_get\")", "editable(false)", "label(\"Movie Format\")", "description(\"When true the format is a movie\")"] },
            PropertyDef { identifier: "use_lock_interface", kind: "bool", subtype: "", array_dims: "", label: "Lock Interface", description: "Lock interface during rendering in favor of giving more memory to the renderer", sdna: "use_lock_interface", sdna_flag: "1", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"use_lock_interface\", 1)", "animatable(false)", "icon(ICON_UNLOCKED, true)", "label(\"Lock Interface\")", "description(\"Lock interface during rendering in favor of giving more memory to the renderer\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "filepath", kind: "string", subtype: "PROP_FILEPATH", array_dims: "", label: "Output Path", description: "Directory/name to save animations, # characters define the position and padding of frame numbers", sdna: "pic", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"pic\")", "path_output()", "path_supports_blend_relative()", "path_supports_templates()", "path_template_type(PROP_VARIABLES_RENDER_OUTPUT)", "label(\"Output Path\")", "description(\"Directory/name to save animations, # characters define the position \"\n          \"and padding of frame numbers\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_render_cache", kind: "bool", subtype: "", array_dims: "", label: "Cache Result", description: "Save render cache to EXR files (useful for heavy compositing, Note: affects indirectly rendered scenes)", sdna: "scemode", sdna_flag: "R_EXR_CACHE_FILE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"scemode\", R_EXR_CACHE_FILE)", "animatable(false)", "label(\"Cache Result\")", "description(\"Save render cache to EXR files (useful for heavy compositing, \"\n          \"Note: affects indirectly rendered scenes)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_time", kind: "bool", subtype: "", array_dims: "", label: "Stamp Time", description: "Include the rendered frame timecode as HH:MM:SS.FF in image metadata", sdna: "stamp", sdna_flag: "R_STAMP_TIME", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_TIME)", "label(\"Stamp Time\")", "description(\"Include the rendered frame timecode as HH:MM:SS.FF in image metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_date", kind: "bool", subtype: "", array_dims: "", label: "Stamp Date", description: "Include the current date in image/video metadata", sdna: "stamp", sdna_flag: "R_STAMP_DATE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_DATE)", "label(\"Stamp Date\")", "description(\"Include the current date in image/video metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_frame", kind: "bool", subtype: "", array_dims: "", label: "Stamp Frame", description: "Include the frame number in image metadata", sdna: "stamp", sdna_flag: "R_STAMP_FRAME", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_FRAME)", "label(\"Stamp Frame\")", "description(\"Include the frame number in image metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_frame_range", kind: "bool", subtype: "", array_dims: "", label: "Stamp Frame", description: "Include the rendered frame range in image/video metadata", sdna: "stamp", sdna_flag: "R_STAMP_FRAME_RANGE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_FRAME_RANGE)", "label(\"Stamp Frame\")", "description(\"Include the rendered frame range in image/video metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_camera", kind: "bool", subtype: "", array_dims: "", label: "Stamp Camera", description: "Include the name of the active camera in image metadata", sdna: "stamp", sdna_flag: "R_STAMP_CAMERA", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_CAMERA)", "label(\"Stamp Camera\")", "description(\"Include the name of the active camera in image metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_lens", kind: "bool", subtype: "", array_dims: "", label: "Stamp Lens", description: "Include the active camera's lens in image metadata", sdna: "stamp", sdna_flag: "R_STAMP_CAMERALENS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_CAMERALENS)", "label(\"Stamp Lens\")", "description(\"Include the active camera's lens in image metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_scene", kind: "bool", subtype: "", array_dims: "", label: "Stamp Scene", description: "Include the name of the active scene in image/video metadata", sdna: "stamp", sdna_flag: "R_STAMP_SCENE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_SCENE)", "label(\"Stamp Scene\")", "description(\"Include the name of the active scene in image/video metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_note", kind: "bool", subtype: "", array_dims: "", label: "Stamp Note", description: "Include a custom note in image/video metadata", sdna: "stamp", sdna_flag: "R_STAMP_NOTE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_NOTE)", "label(\"Stamp Note\")", "description(\"Include a custom note in image/video metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_marker", kind: "bool", subtype: "", array_dims: "", label: "Stamp Marker", description: "Include the name of the last marker in image metadata", sdna: "stamp", sdna_flag: "R_STAMP_MARKER", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_MARKER)", "label(\"Stamp Marker\")", "description(\"Include the name of the last marker in image metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_filename", kind: "bool", subtype: "", array_dims: "", label: "Stamp Filename", description: "Include the .blend filename in image/video metadata", sdna: "stamp", sdna_flag: "R_STAMP_FILENAME", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_FILENAME)", "label(\"Stamp Filename\")", "description(\"Include the .blend filename in image/video metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_sequencer_strip", kind: "bool", subtype: "", array_dims: "", label: "Stamp Sequence Strip", description: "Include the name of the foreground sequence strip in image metadata", sdna: "stamp", sdna_flag: "R_STAMP_SEQSTRIP", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_SEQSTRIP)", "label(\"Stamp Sequence Strip\")", "description(\"Include the name of the foreground sequence strip in image metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_render_time", kind: "bool", subtype: "", array_dims: "", label: "Stamp Render Time", description: "Include the render time in image metadata", sdna: "stamp", sdna_flag: "R_STAMP_RENDERTIME", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_RENDERTIME)", "label(\"Stamp Render Time\")", "description(\"Include the render time in image metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "stamp_note_text", kind: "string", subtype: "", array_dims: "", label: "Stamp Note Text", description: "Custom text to appear in the stamp note", sdna: "stamp_udata", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp_udata\")", "label(\"Stamp Note Text\")", "description(\"Custom text to appear in the stamp note\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp", kind: "bool", subtype: "", array_dims: "", label: "Stamp Output", description: "Render the stamp info text in the rendered image", sdna: "stamp", sdna_flag: "R_STAMP_DRAW", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_DRAW)", "label(\"Stamp Output\")", "description(\"Render the stamp info text in the rendered image\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_labels", kind: "bool", subtype: "", array_dims: "", label: "Stamp Labels", description: "Display stamp labels (\"Camera\" in front of camera name, etc.)", sdna: "stamp", sdna_flag: "negative:R_STAMP_HIDE_LABELS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_negative(\"stamp\", R_STAMP_HIDE_LABELS)", "label(\"Stamp Labels\")", "description(\"Display stamp labels (\\\"Camera\\\" in front of camera name, etc.)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "metadata_input", kind: "enum", subtype: "", array_dims: "", label: "Metadata Input", description: "Where to take the metadata from", sdna: "stamp", sdna_flag: "bitflag", struct_type: "", items: "meta_input_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna_bitflag(\"stamp\")", "items(meta_input_items)", "label(\"Metadata Input\")", "description(\"Where to take the metadata from\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_memory", kind: "bool", subtype: "", array_dims: "", label: "Stamp Peak Memory", description: "Include the peak memory usage in image metadata", sdna: "stamp", sdna_flag: "R_STAMP_MEMORY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_MEMORY)", "label(\"Stamp Peak Memory\")", "description(\"Include the peak memory usage in image metadata\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_stamp_hostname", kind: "bool", subtype: "", array_dims: "", label: "Stamp Hostname", description: "Include the hostname of the machine that rendered the frame", sdna: "stamp", sdna_flag: "R_STAMP_HOSTNAME", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp\", R_STAMP_HOSTNAME)", "label(\"Stamp Hostname\")", "description(\"Include the hostname of the machine that rendered the frame\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "stamp_font_size", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Font Size", description: "Size of the font used when rendering stamp text", sdna: "stamp_font_id", sdna_flag: "", struct_type: "", items: "", range: (Some(8.0_f64), Some(64.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"stamp_font_id\")", "range(8, 64)", "label(\"Font Size\")", "description(\"Size of the font used when rendering stamp text\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "stamp_foreground", kind: "float_array", subtype: "PROP_COLOR_GAMMA", array_dims: "4", label: "Text Color", description: "Color to use for stamp text", sdna: "fg_stamp", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"fg_stamp\")", "range(0.0, 1.0)", "label(\"Text Color\")", "description(\"Color to use for stamp text\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "stamp_background", kind: "float_array", subtype: "PROP_COLOR_GAMMA", array_dims: "4", label: "Background", description: "Color to use behind stamp text", sdna: "bg_stamp", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"bg_stamp\")", "range(0.0, 1.0)", "label(\"Background\")", "description(\"Color to use behind stamp text\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "sequencer_gl_preview", kind: "enum", subtype: "", array_dims: "", label: "Sequencer Preview Shading", description: "Display method used in the sequencer view", sdna: "seq_prev_type", sdna_flag: "", struct_type: "", items: "rna_enum_shading_type_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_SEQUENCER, \"rna_SceneSequencer_update\""], modifiers: &["sdna(\"seq_prev_type\")", "items(rna_enum_shading_type_items)", "label(\"Sequencer Preview Shading\")", "description(\"Display method used in the sequencer view\")", "update(NC_SCENE | ND_SEQUENCER, \"rna_SceneSequencer_update\")"] },
            PropertyDef { identifier: "use_sequencer_override_scene_strip", kind: "bool", subtype: "", array_dims: "", label: "Override Scene Settings", description: "Use Workbench render and world settings from the sequencer scene, instead of each strip's scene", sdna: "seq_flag", sdna_flag: "R_SEQ_OVERRIDE_SCENE_SETTINGS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_SEQUENCER, \"rna_SceneSequencer_update\""], modifiers: &["sdna(\"seq_flag\", R_SEQ_OVERRIDE_SCENE_SETTINGS)", "label(\"Override Scene Settings\")", "description(\"Use Workbench render and world settings from the sequencer scene, \"\n          \"instead of each strip's scene\")", "update(NC_SCENE | ND_SEQUENCER, \"rna_SceneSequencer_update\")"] },
            PropertyDef { identifier: "use_single_layer", kind: "bool", subtype: "", array_dims: "", label: "Render Single Layer", description: "Only render the active layer. Only affects rendering from the interface, ignored for rendering from command line.", sdna: "scemode", sdna_flag: "R_SINGLE_LAYER", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"scemode\", R_SINGLE_LAYER)", "label(\"Render Single Layer\")", "description(\"Only render the active layer. Only affects rendering from the \"\n          \"interface, ignored for rendering from command line.\")", "animatable(false)", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "views", kind: "collection", subtype: "", array_dims: "", label: "Render Views", description: "", sdna: "", sdna_flag: "", struct_type: "SceneRenderView", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"SceneRenderView\")", "label(\"Render Views\")"] },
            PropertyDef { identifier: "stereo_views", kind: "collection", subtype: "", array_dims: "", label: "Render Views", description: "", sdna: "views", sdna_flag: "", struct_type: "SceneRenderView", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_RenderSettings_stereoViews_begin", "rna_iterator_listbase_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get"], updates: &[], modifiers: &["sdna(\"views\")", "funcs(\"rna_RenderSettings_stereoViews_begin\",\n             \"rna_iterator_listbase_next\",\n             \"rna_iterator_listbase_end\",\n             \"rna_iterator_listbase_get\")", "struct_type(\"SceneRenderView\")", "label(\"Render Views\")"] },
            PropertyDef { identifier: "use_multiview", kind: "bool", subtype: "", array_dims: "", label: "Multiple Views", description: "Use multiple views in the scene", sdna: "scemode", sdna_flag: "R_MULTIVIEW", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_WINDOW"], modifiers: &["sdna(\"scemode\", R_MULTIVIEW)", "label(\"Multiple Views\")", "description(\"Use multiple views in the scene\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "views_format", kind: "enum", subtype: "", array_dims: "", label: "Setup Stereo Mode", description: "", sdna: "", sdna_flag: "", struct_type: "", items: "views_format_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_RenderSettings_views_format_set"], updates: &["NC_WINDOW"], modifiers: &["items(views_format_items)", "animatable(false)", "label(\"Setup Stereo Mode\")", "funcs(nullptr, \"rna_RenderSettings_views_format_set\")", "update(NC_WINDOW)"] },
            PropertyDef { identifier: "engine", kind: "enum", subtype: "", array_dims: "", label: "Engine", description: "Engine to use for rendering", sdna: "", sdna_flag: "", struct_type: "", items: "engine_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_RenderSettings_engine_get", "rna_RenderSettings_engine_set", "rna_RenderSettings_engine_itemf"], updates: &["NC_WINDOW, \"rna_RenderSettings_engine_update\""], modifiers: &["items(engine_items)", "funcs(\"rna_RenderSettings_engine_get\",\n             \"rna_RenderSettings_engine_set\",\n             \"rna_RenderSettings_engine_itemf\")", "animatable(false)", "label(\"Engine\")", "description(\"Engine to use for rendering\")", "update(NC_WINDOW, \"rna_RenderSettings_engine_update\")"] },
            PropertyDef { identifier: "has_multiple_engines", kind: "bool", subtype: "", array_dims: "", label: "Multiple Engines", description: "More than one rendering engine is available", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_RenderSettings_multiple_engines_get"], updates: &[], modifiers: &["funcs(\"rna_RenderSettings_multiple_engines_get\")", "editable(false)", "label(\"Multiple Engines\")", "description(\"More than one rendering engine is available\")"] },
            PropertyDef { identifier: "use_spherical_stereo", kind: "bool", subtype: "", array_dims: "", label: "Use Spherical Stereo", description: "Active render engine supports spherical stereo rendering", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_RenderSettings_use_spherical_stereo_get"], updates: &[], modifiers: &["funcs(\"rna_RenderSettings_use_spherical_stereo_get\")", "editable(false)", "label(\"Use Spherical Stereo\")", "description(\"Active render engine supports spherical stereo rendering\")"] },
            PropertyDef { identifier: "use_simplify", kind: "bool", subtype: "", array_dims: "", label: "Use Simplify", description: "Enable simplification of scene for quicker preview renders", sdna: "mode", sdna_flag: "R_SIMPLIFY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_use_simplify_update\""], modifiers: &["sdna(\"mode\", R_SIMPLIFY)", "label(\"Use Simplify\")", "description(\"Enable simplification of scene for quicker preview renders\")", "context_update()", "update(\"rna_Scene_use_simplify_update\")"] },
            PropertyDef { identifier: "simplify_subdivision", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Simplify Subdivision", description: "Global maximum subdivision level", sdna: "simplify_subsurf", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (Some(0.0_f64), Some(6.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_simplify_update\""], modifiers: &["sdna(\"simplify_subsurf\")", "soft_range(0, 6)", "label(\"Simplify Subdivision\")", "description(\"Global maximum subdivision level\")", "update(\"rna_Scene_simplify_update\")"] },
            PropertyDef { identifier: "simplify_child_particles", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Simplify Child Particles", description: "Global child particles percentage", sdna: "simplify_particles", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_simplify_update\""], modifiers: &["sdna(\"simplify_particles\")", "label(\"Simplify Child Particles\")", "description(\"Global child particles percentage\")", "update(\"rna_Scene_simplify_update\")"] },
            PropertyDef { identifier: "simplify_subdivision_render", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Simplify Subdivision", description: "Global maximum subdivision level during rendering", sdna: "simplify_subsurf_render", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (Some(0.0_f64), Some(6.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_simplify_update\""], modifiers: &["sdna(\"simplify_subsurf_render\")", "soft_range(0, 6)", "label(\"Simplify Subdivision\")", "description(\"Global maximum subdivision level during rendering\")", "update(\"rna_Scene_simplify_update\")"] },
            PropertyDef { identifier: "simplify_child_particles_render", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Simplify Child Particles", description: "Global child particles percentage during rendering", sdna: "simplify_particles_render", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "1.0f", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_simplify_update\""], modifiers: &["sdna(\"simplify_particles_render\")", "default_value(1.0f)", "label(\"Simplify Child Particles\")", "description(\"Global child particles percentage during rendering\")", "update(\"rna_Scene_simplify_update\")"] },
            PropertyDef { identifier: "simplify_volumes", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Simplify Volumes", description: "Resolution percentage of volume objects in viewport", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_simplify_volume_update\""], modifiers: &["range(0.0, 1.0f)", "label(\"Simplify Volumes\")", "description(\"Resolution percentage of volume objects in viewport\")", "context_update()", "update(\"rna_Scene_simplify_volume_update\")"] },
            PropertyDef { identifier: "use_simplify_normals", kind: "bool", subtype: "", array_dims: "", label: "Mesh Normals", description: "Skip computing custom normals and face corner normals for displaying meshes in the viewport", sdna: "mode", sdna_flag: "R_SIMPLIFY_NORMALS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_use_simplify_normals_update\""], modifiers: &["sdna(\"mode\", R_SIMPLIFY_NORMALS)", "label(\"Mesh Normals\")", "description(\"Skip computing custom normals and face corner normals for displaying \"\n          \"meshes in the viewport\")", "update(\"rna_Scene_use_simplify_normals_update\")"] },
            PropertyDef { identifier: "use_texture_cache", kind: "bool", subtype: "", array_dims: "", label: "Texture Cache", description: "Load texture tiles at appropriate resolution on demand to reduce memory usage. This avoids loading all textures into memory, at the cost of extra disk space and some performance", sdna: "scemode", sdna_flag: "R_USE_TEXTURE_CACHE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"scemode\", R_USE_TEXTURE_CACHE)", "animatable(false)", "label(\"Texture Cache\")", "description(\"Load texture tiles at appropriate resolution on demand to reduce memory usage. This \"\n          \"avoids \"\n          \"loading all textures into memory, at the cost of extra disk space and some performance\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_auto_generate_texture_cache", kind: "bool", subtype: "", array_dims: "", label: "Auto Generate Texture Cache", description: "Automatically create tx files from image files when rendering, if the files do not exist or are outdated. The path to store the texture cache files is configured in the preferences", sdna: "scemode", sdna_flag: "R_TEXTURE_CACHE_AUTO_GENERATE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"scemode\", R_TEXTURE_CACHE_AUTO_GENERATE)", "animatable(false)", "label(\"Auto Generate Texture Cache\")", "description(\"Automatically create tx files from image files when rendering, if the \"\n          \"files do not exist or are outdated. The path to store the texture \"\n          \"cache files is configured in the preferences\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "simplify_gpencil", kind: "bool", subtype: "", array_dims: "", label: "Simplify", description: "Simplify Grease Pencil drawing", sdna: "simplify_gpencil", sdna_flag: "SIMPLIFY_GPENCIL_ENABLE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna(\"simplify_gpencil\", SIMPLIFY_GPENCIL_ENABLE)", "label(\"Simplify\")", "description(\"Simplify Grease Pencil drawing\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "simplify_gpencil_onplay", kind: "bool", subtype: "", array_dims: "", label: "Playback Only", description: "Simplify Grease Pencil only during animation playback", sdna: "simplify_gpencil", sdna_flag: "SIMPLIFY_GPENCIL_ON_PLAY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna(\"simplify_gpencil\", SIMPLIFY_GPENCIL_ON_PLAY)", "label(\"Playback Only\")", "description(\"Simplify Grease Pencil only during animation playback\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "simplify_gpencil_antialiasing", kind: "bool", subtype: "", array_dims: "", label: "Antialiasing", description: "Use Antialiasing to smooth stroke edges", sdna: "simplify_gpencil", sdna_flag: "negative:SIMPLIFY_GPENCIL_AA", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna_negative(\"simplify_gpencil\", SIMPLIFY_GPENCIL_AA)", "label(\"Antialiasing\")", "description(\"Use Antialiasing to smooth stroke edges\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "simplify_gpencil_view_fill", kind: "bool", subtype: "", array_dims: "", label: "Fill", description: "Display fill strokes in the viewport", sdna: "simplify_gpencil", sdna_flag: "negative:SIMPLIFY_GPENCIL_FILL", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna_negative(\"simplify_gpencil\", SIMPLIFY_GPENCIL_FILL)", "label(\"Fill\")", "description(\"Display fill strokes in the viewport\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "simplify_gpencil_modifier", kind: "bool", subtype: "", array_dims: "", label: "Modifiers", description: "Display modifiers", sdna: "simplify_gpencil", sdna_flag: "negative:SIMPLIFY_GPENCIL_MODIFIER", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna_negative(\"simplify_gpencil\", SIMPLIFY_GPENCIL_MODIFIER)", "label(\"Modifiers\")", "description(\"Display modifiers\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "simplify_gpencil_shader_fx", kind: "bool", subtype: "", array_dims: "", label: "Shader Effects", description: "Display Shader Effects", sdna: "simplify_gpencil", sdna_flag: "negative:SIMPLIFY_GPENCIL_FX", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna_negative(\"simplify_gpencil\", SIMPLIFY_GPENCIL_FX)", "label(\"Shader Effects\")", "description(\"Display Shader Effects\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "simplify_gpencil_tint", kind: "bool", subtype: "", array_dims: "", label: "Layers Tinting", description: "Display layer tint", sdna: "simplify_gpencil", sdna_flag: "negative:SIMPLIFY_GPENCIL_TINT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_GPENCIL | ND_DATA"], modifiers: &["sdna_negative(\"simplify_gpencil\", SIMPLIFY_GPENCIL_TINT)", "label(\"Layers Tinting\")", "description(\"Display layer tint\")", "update(NC_GPENCIL | ND_DATA)"] },
            PropertyDef { identifier: "use_persistent_data", kind: "bool", subtype: "", array_dims: "", label: "Persistent Data", description: "Keep render data around for faster re-renders and animation renders, at the cost of increased memory usage", sdna: "mode", sdna_flag: "R_PERSISTENT_DATA", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Scene_use_persistent_data_update\""], modifiers: &["sdna(\"mode\", R_PERSISTENT_DATA)", "label(\"Persistent Data\")", "description(\"Keep render data around for faster re-renders and animation renders, \"\n          \"at the cost of increased memory usage\")", "update(\"rna_Scene_use_persistent_data_update\")"] },
            PropertyDef { identifier: "line_thickness_mode", kind: "enum", subtype: "", array_dims: "", label: "Line Thickness Mode", description: "Line thickness mode for Freestyle line drawing", sdna: "line_thickness_mode", sdna_flag: "", struct_type: "", items: "freestyle_thickness_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"line_thickness_mode\")", "items(freestyle_thickness_items)", "label(\"Line Thickness Mode\")", "description(\"Line thickness mode for Freestyle line drawing\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "line_thickness", kind: "float", subtype: "PROP_PIXEL", array_dims: "", label: "Line Thickness", description: "Line thickness in pixels", sdna: "unit_line_thickness", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(10000.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\""], modifiers: &["sdna(\"unit_line_thickness\")", "range(0.0f, 10000.0f)", "label(\"Line Thickness\")", "description(\"Line thickness in pixels\")", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_Scene_freestyle_update\")"] },
            PropertyDef { identifier: "bake", kind: "pointer", subtype: "", array_dims: "", label: "Bake Data", description: "", sdna: "bake", sdna_flag: "", struct_type: "BakeSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"bake\")", "struct_type(\"BakeSettings\")", "label(\"Bake Data\")"] },
            PropertyDef { identifier: "compositor_device", kind: "enum", subtype: "", array_dims: "", label: "Compositor Device", description: "Set how compositing is executed", sdna: "", sdna_flag: "", struct_type: "", items: "compositor_device_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["items(compositor_device_items)", "label(\"Compositor Device\")", "description(\"Set how compositing is executed\")", "update(NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "use_compositor_frames_cache", kind: "bool", subtype: "", array_dims: "", label: "Compositor Frames Cache", description: "Cache the result of the interactive compositor across frames", sdna: "compositor_cache_flags", sdna_flag: "SCE_COMPOSITOR_CACHE_FRAMES", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"compositor_cache_flags\", SCE_COMPOSITOR_CACHE_FRAMES)", "label(\"Compositor Frames Cache\")", "description(\"Cache the result of the interactive compositor across frames\")", "update(NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "compositor_precision", kind: "enum", subtype: "", array_dims: "", label: "Compositor Precision", description: "The precision of compositor intermediate result", sdna: "compositor_precision", sdna_flag: "", struct_type: "", items: "compositor_precision_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"compositor_precision\")", "items(compositor_precision_items)", "label(\"Compositor Precision\")", "description(\"The precision of compositor intermediate result\")", "update(NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "compositor_denoise_device", kind: "enum", subtype: "", array_dims: "", label: "Compositor Denoise Node Device", description: "The device to use to process the denoise nodes in the compositor", sdna: "compositor_denoise_device", sdna_flag: "", struct_type: "", items: "compositor_denoise_device_items", range: (None, None), soft_range: (None, None), default_value: "SCE_COMPOSITOR_DENOISE_DEVICE_AUTO", step: None, precision: None, funcs: &[], updates: &["NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"compositor_denoise_device\")", "items(compositor_denoise_device_items)", "default_value(SCE_COMPOSITOR_DENOISE_DEVICE_AUTO)", "label(\"Compositor Denoise Node Device\")", "description(\"The device to use to process the denoise nodes in the compositor\")", "update(NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "compositor_denoise_preview_quality", kind: "enum", subtype: "", array_dims: "", label: "Compositor Preview Denoise Quality", description: "The quality used by denoise nodes during viewport and interactive compositing if the nodes' quality option is set to Follow Scene", sdna: "compositor_denoise_preview_quality", sdna_flag: "", struct_type: "", items: "compositor_denoise_quality_items", range: (None, None), soft_range: (None, None), default_value: "SCE_COMPOSITOR_DENOISE_BALANCED", step: None, precision: None, funcs: &[], updates: &["NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"compositor_denoise_preview_quality\")", "items(compositor_denoise_quality_items)", "default_value(SCE_COMPOSITOR_DENOISE_BALANCED)", "label(\"Compositor Preview Denoise Quality\")", "description(\"The quality used by denoise nodes during viewport and interactive \"\n          \"compositing if the nodes' quality option is set to Follow Scene\")", "update(NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "compositor_denoise_final_quality", kind: "enum", subtype: "", array_dims: "", label: "Compositor Final Denoise Quality", description: "The quality used by denoise nodes during the compositing of final renders if the nodes' quality option is set to Follow Scene", sdna: "compositor_denoise_final_quality", sdna_flag: "", struct_type: "", items: "compositor_denoise_quality_items", range: (None, None), soft_range: (None, None), default_value: "SCE_COMPOSITOR_DENOISE_HIGH", step: None, precision: None, funcs: &[], updates: &["NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"compositor_denoise_final_quality\")", "items(compositor_denoise_quality_items)", "default_value(SCE_COMPOSITOR_DENOISE_HIGH)", "label(\"Compositor Final Denoise Quality\")", "description(\"The quality used by denoise nodes during the compositing of final \"\n          \"renders if the nodes' quality option is set to Follow Scene\")", "update(NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "compositor_proxy_use_preview_scale", kind: "bool", subtype: "", array_dims: "", label: "Compositor Proxy Use Preview Scale", description: "Scale down input media and pixel-unit values by the proxy preview scale during interactive compositor preview for better performance", sdna: "compositor_proxy_flags", sdna_flag: "int(CompositorProxyFlags::UsePreviewScale)", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"compositor_proxy_flags\", int(CompositorProxyFlags::UsePreviewScale))", "label(\"Compositor Proxy Use Preview Scale\")", "description(\"Scale down input media and pixel-unit values by the proxy preview \"\n          \"scale during interactive compositor preview for better performance\")", "update(NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "compositor_proxy_preview_scale", kind: "int", subtype: "PROP_PERCENTAGE", array_dims: "", label: "Compositor Proxy Preview Scale", description: "The percentage of the render size which input media and pixel-unit values will be scaled down to during interactive compositor preview for better performance, if proxy preview scale is enabled", sdna: "compositor_proxy_preview_scale", sdna_flag: "", struct_type: "", items: "", range: (Some(5.0_f64), Some(100.0_f64)), soft_range: (None, None), default_value: "50", step: None, precision: None, funcs: &[], updates: &["NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"compositor_proxy_preview_scale\")", "default_value(50)", "range(5, 100)", "label(\"Compositor Proxy Preview Scale\")", "description(\"The percentage of the render size which input media and pixel-unit values will be \"\n          \"scaled \"\n          \"down to during interactive compositor preview for better performance, if proxy preview \"\n          \"scale is enabled\")", "update(NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "compositor_proxy_adapt_to_render_scale", kind: "bool", subtype: "", array_dims: "", label: "Compositor Proxy Adapt To Render Scale", description: "Scale input media and pixel-unit values by the render resolution scale or viewport zoom, such that results match across resolution scales and viewport zoom levels", sdna: "compositor_proxy_flags", sdna_flag: "int(CompositorProxyFlags::AdaptToRenderScale)", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"compositor_proxy_flags\", int(CompositorProxyFlags::AdaptToRenderScale))", "label(\"Compositor Proxy Adapt To Render Scale\")", "description(\"Scale input media and pixel-unit values by the render resolution scale or viewport \"\n          \"zoom, \"\n          \"such that results match across resolution scales and viewport zoom levels\")", "update(NC_NODE | ND_DISPLAY, \"rna_Scene_compositor_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SceneObjects", base: "", label: "Scene Objects", description: "All of the scene objects", sdna: "Scene", path_func: "",
        modifiers: &["sdna(\"Scene\")", "label(\"Scene Objects\")", "description(\"All of the scene objects\")"],
        properties: &[
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "TimelineMarkers", base: "", label: "Timeline Markers", description: "Collection of timeline markers", sdna: "Scene", path_func: "",
        modifiers: &["sdna(\"Scene\")", "label(\"Timeline Markers\")", "description(\"Collection of timeline markers\")"],
        properties: &[
        ],
        functions: &[
            FunctionDef {
                identifier: "new", callback: "rna_TimeLine_add", description: "Add a timeline marker", modifiers: &["description(\"Add a timeline marker\")"],
                params: &[
                    PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "", description: "New name for the marker (not unique)", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "\"Marker\"", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"\")", "description(\"New name for the marker (not unique)\")", "default_value(\"Marker\")", "required()"] },
                    PropertyDef { identifier: "frame", kind: "int", subtype: "", array_dims: "", label: "", description: "The frame for the new marker", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(-1048574.0_f64), Some(1048574.0_f64)), soft_range: (None, None), default_value: "1", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"\")", "description(\"The frame for the new marker\")", "default_value(1)", "range(-MAXFRAME, MAXFRAME)"] },
                    PropertyDef { identifier: "marker", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Newly created timeline marker", sdna: "", sdna_flag: "", struct_type: "TimelineMarker", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"TimelineMarker\")", "label(\"\")", "description(\"Newly created timeline marker\")", "never_null()", "function_return()"] },
                ],
            },
            FunctionDef {
                identifier: "remove", callback: "rna_TimeLine_remove", description: "Remove a timeline marker", modifiers: &["description(\"Remove a timeline marker\")", "use_reports()"],
                params: &[
                    PropertyDef { identifier: "marker", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Timeline marker to remove", sdna: "", sdna_flag: "", struct_type: "TimelineMarker", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"TimelineMarker\")", "label(\"\")", "description(\"Timeline marker to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ],
            },
            FunctionDef {
                identifier: "clear", callback: "rna_TimeLine_clear", description: "Remove all timeline markers", modifiers: &["description(\"Remove all timeline markers\")"],
                params: &[
                ],
            },
        ],
    },
    StructDef {
        name: "KeyingSets", base: "", label: "Keying Sets", description: "Scene keying sets", sdna: "Scene", path_func: "",
        modifiers: &["sdna(\"Scene\")", "label(\"Keying Sets\")", "description(\"Scene keying sets\")"],
        properties: &[
            PropertyDef { identifier: "active", kind: "pointer", subtype: "", array_dims: "", label: "Active Keying Set", description: "Active Keying Set used to insert/delete keyframes", sdna: "", sdna_flag: "", struct_type: "KeyingSet", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_active_keying_set_get", "rna_Scene_active_keying_set_set"], updates: &["NC_SCENE | ND_KEYINGSET"], modifiers: &["struct_type(\"KeyingSet\")", "editable()", "funcs(\"rna_Scene_active_keying_set_get\", \"rna_Scene_active_keying_set_set\")", "label(\"Active Keying Set\")", "description(\"Active Keying Set used to insert/delete keyframes\")", "update(NC_SCENE | ND_KEYINGSET)"] },
            PropertyDef { identifier: "active_index", kind: "int", subtype: "", array_dims: "", label: "Active Keying Set Index", description: "Current Keying Set index (negative for 'builtin' and positive for 'absolute')", sdna: "active_keyingset", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_active_keying_set_index_get", "rna_Scene_active_keying_set_index_set"], updates: &["NC_SCENE | ND_KEYINGSET"], modifiers: &["sdna(\"active_keyingset\")", "funcs(\"rna_Scene_active_keying_set_index_get\", \"rna_Scene_active_keying_set_index_set\")", "label(\"Active Keying Set Index\")", "description(\"Current Keying Set index (negative for 'builtin' and positive for 'absolute')\")", "update(NC_SCENE | ND_KEYINGSET)"] },
        ],
        functions: &[
            FunctionDef {
                identifier: "new", callback: "rna_Scene_keying_set_new", description: "Add a new Keying Set to Scene", modifiers: &["description(\"Add a new Keying Set to Scene\")", "use_reports()"],
                params: &[
                    PropertyDef { identifier: "idname", kind: "string", subtype: "", array_dims: "", label: "IDName", description: "Internal identifier of Keying Set", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "\"KeyingSet\"", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"IDName\")", "description(\"Internal identifier of Keying Set\")", "maxlength(MAX_NAME)", "default_value(\"KeyingSet\")"] },
                    PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "Name", description: "User visible name of Keying Set", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "\"KeyingSet\"", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"Name\")", "description(\"User visible name of Keying Set\")", "maxlength(MAX_NAME)", "default_value(\"KeyingSet\")"] },
                    PropertyDef { identifier: "keyingset", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Newly created Keying Set", sdna: "", sdna_flag: "", struct_type: "KeyingSet", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"KeyingSet\")", "label(\"\")", "description(\"Newly created Keying Set\")", "never_null()", "function_return()"] },
                ],
            },
        ],
    },
    StructDef {
        name: "KeyingSetsAll", base: "", label: "Keying Sets All", description: "All available keying sets", sdna: "Scene", path_func: "rna_Scene_KeyingSetsAll_path",
        modifiers: &["sdna(\"Scene\")", "path_func(\"rna_Scene_KeyingSetsAll_path\")", "label(\"Keying Sets All\")", "description(\"All available keying sets\")"],
        properties: &[
            PropertyDef { identifier: "active", kind: "pointer", subtype: "", array_dims: "", label: "Active Keying Set", description: "Active Keying Set used to insert/delete keyframes", sdna: "", sdna_flag: "", struct_type: "KeyingSet", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_active_keying_set_get", "rna_Scene_active_keying_set_set"], updates: &["NC_SCENE | ND_KEYINGSET"], modifiers: &["struct_type(\"KeyingSet\")", "editable()", "funcs(\"rna_Scene_active_keying_set_get\", \"rna_Scene_active_keying_set_set\")", "label(\"Active Keying Set\")", "description(\"Active Keying Set used to insert/delete keyframes\")", "update(NC_SCENE | ND_KEYINGSET)"] },
            PropertyDef { identifier: "active_index", kind: "int", subtype: "", array_dims: "", label: "Active Keying Set Index", description: "Current Keying Set index (negative for 'builtin' and positive for 'absolute')", sdna: "active_keyingset", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_active_keying_set_index_get", "rna_Scene_active_keying_set_index_set"], updates: &["NC_SCENE | ND_KEYINGSET"], modifiers: &["sdna(\"active_keyingset\")", "funcs(\"rna_Scene_active_keying_set_index_get\", \"rna_Scene_active_keying_set_index_set\")", "label(\"Active Keying Set Index\")", "description(\"Current Keying Set index (negative for 'builtin' and positive for 'absolute')\")", "update(NC_SCENE | ND_KEYINGSET)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SelectedUvElement", base: "PropertyGroup", label: "Selected UV Element", description: "", sdna: "", path_func: "",
        modifiers: &["label(\"Selected UV Element\")"],
        properties: &[
            PropertyDef { identifier: "element_index", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Element Index", description: "", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["idproperty()", "label(\"Element Index\")"] },
            PropertyDef { identifier: "face_index", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Face Index", description: "", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["idproperty()", "label(\"Face Index\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "DisplaySafeAreas", base: "", label: "Safe Areas", description: "Safe areas used in 3D view and the sequencer", sdna: "DisplaySafeAreas", path_func: "",
        modifiers: &["label(\"Safe Areas\")", "description(\"Safe areas used in 3D view and the sequencer\")", "sdna(\"DisplaySafeAreas\")"],
        properties: &[
            PropertyDef { identifier: "title", kind: "float_array", subtype: "PROP_XYZ", array_dims: "2", label: "Title Safe Margins", description: "Safe area for text and graphics", sdna: "title", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_DRAW_RENDER_VIEWPORT"], modifiers: &["sdna(\"title\")", "range(0.0f, 1.0f)", "label(\"Title Safe Margins\")", "description(\"Safe area for text and graphics\")", "update(NC_SCENE | ND_DRAW_RENDER_VIEWPORT)"] },
            PropertyDef { identifier: "action", kind: "float_array", subtype: "PROP_XYZ", array_dims: "2", label: "Action Safe Margins", description: "Safe area for general elements", sdna: "action", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_DRAW_RENDER_VIEWPORT"], modifiers: &["sdna(\"action\")", "range(0.0f, 1.0f)", "label(\"Action Safe Margins\")", "description(\"Safe area for general elements\")", "update(NC_SCENE | ND_DRAW_RENDER_VIEWPORT)"] },
            PropertyDef { identifier: "title_center", kind: "float_array", subtype: "PROP_XYZ", array_dims: "2", label: "Center Title Safe Margins", description: "Safe area for text and graphics in a different aspect ratio", sdna: "title_center", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_DRAW_RENDER_VIEWPORT"], modifiers: &["sdna(\"title_center\")", "range(0.0f, 1.0f)", "label(\"Center Title Safe Margins\")", "description(\"Safe area for text and graphics in a different aspect ratio\")", "update(NC_SCENE | ND_DRAW_RENDER_VIEWPORT)"] },
            PropertyDef { identifier: "action_center", kind: "float_array", subtype: "PROP_XYZ", array_dims: "2", label: "Center Action Safe Margins", description: "Safe area for general elements in a different aspect ratio", sdna: "action_center", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_DRAW_RENDER_VIEWPORT"], modifiers: &["sdna(\"action_center\")", "range(0.0f, 1.0f)", "label(\"Center Action Safe Margins\")", "description(\"Safe area for general elements in a different aspect ratio\")", "update(NC_SCENE | ND_DRAW_RENDER_VIEWPORT)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SceneDisplay", base: "", label: "Scene Display", description: "Scene display settings for 3D viewport", sdna: "SceneDisplay", path_func: "",
        modifiers: &["label(\"Scene Display\")", "description(\"Scene display settings for 3D viewport\")", "sdna(\"SceneDisplay\")"],
        properties: &[
            PropertyDef { identifier: "light_direction", kind: "float_array", subtype: "PROP_DIRECTION", array_dims: "3", label: "Light Direction", description: "Direction of the light for shadows and highlights", sdna: "light_direction", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | NA_EDITED, \"rna_Scene_set_update\""], modifiers: &["sdna(\"light_direction\")", "animatable(false)", "label(\"Light Direction\")", "description(\"Direction of the light for shadows and highlights\")", "update(NC_SCENE | NA_EDITED, \"rna_Scene_set_update\")"] },
            PropertyDef { identifier: "shadow_shift", kind: "float", subtype: "PROP_ANGLE", array_dims: "", label: "Shadow Shift", description: "Shadow termination angle", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | NA_EDITED, \"rna_Scene_set_update\""], modifiers: &["label(\"Shadow Shift\")", "description(\"Shadow termination angle\")", "range(0.0f, 1.0f)", "step(1)", "precision(2)", "animatable(false)", "update(NC_SCENE | NA_EDITED, \"rna_Scene_set_update\")"] },
            PropertyDef { identifier: "shadow_focus", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Shadow Focus", description: "Shadow factor hardness", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "0.0", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | NA_EDITED, \"rna_Scene_set_update\""], modifiers: &["default_value(0.0)", "label(\"Shadow Focus\")", "description(\"Shadow factor hardness\")", "range(0.0f, 1.0f)", "step(1)", "precision(2)", "animatable(false)", "update(NC_SCENE | NA_EDITED, \"rna_Scene_set_update\")"] },
            PropertyDef { identifier: "matcap_ssao_distance", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Distance", description: "Distance of object that contribute to the cavity/edge effect", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100000.0_f64)), soft_range: (Some(0.0_f64), Some(100.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &[], modifiers: &["label(\"Distance\")", "description(\"Distance of object that contribute to the cavity/edge effect\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 100.0f)", "step(1)"] },
            PropertyDef { identifier: "matcap_ssao_attenuation", kind: "float", subtype: "", array_dims: "", label: "Attenuation", description: "Attenuation constant", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100000.0_f64)), soft_range: (Some(0.0_f64), Some(100.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &[], modifiers: &["label(\"Attenuation\")", "description(\"Attenuation constant\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 100.0f)", "step(1)"] },
            PropertyDef { identifier: "matcap_ssao_samples", kind: "int", subtype: "", array_dims: "", label: "Samples", description: "Number of samples", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(500.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"Samples\")", "description(\"Number of samples\")", "range(1, 500)"] },
            PropertyDef { identifier: "render_aa", kind: "enum", subtype: "", array_dims: "", label: "Render Anti-Aliasing", description: "Method of anti-aliasing when rendering final image", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_scene_display_aa_methods", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["items(rna_enum_scene_display_aa_methods)", "label(\"Render Anti-Aliasing\")", "description(\"Method of anti-aliasing when rendering final image\")", "animatable(false)"] },
            PropertyDef { identifier: "viewport_aa", kind: "enum", subtype: "", array_dims: "", label: "Viewport Anti-Aliasing", description: "Method of anti-aliasing when rendering 3d viewport", sdna: "", sdna_flag: "", struct_type: "", items: "rna_enum_scene_display_aa_methods", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["items(rna_enum_scene_display_aa_methods)", "label(\"Viewport Anti-Aliasing\")", "description(\"Method of anti-aliasing when rendering 3d viewport\")", "animatable(false)"] },
            PropertyDef { identifier: "shading", kind: "pointer", subtype: "", array_dims: "", label: "Shading Settings", description: "Shading settings for OpenGL render engine", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "label(\"Shading Settings\")", "description(\"Shading settings for OpenGL render engine\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "RaytraceEEVEE", base: "", label: "EEVEE Raytrace Options", description: "Quality options for the raytracing pipeline", sdna: "", path_func: "rna_RaytraceEEVEE_path",
        modifiers: &["path_func(\"rna_RaytraceEEVEE_path\")", "label(\"EEVEE Raytrace Options\")", "description(\"Quality options for the raytracing pipeline\")"],
        properties: &[
            PropertyDef { identifier: "resolution_scale", kind: "enum", subtype: "", array_dims: "", label: "Resolution", description: "Determines the number of rays per pixel. Higher resolution uses more memory.", sdna: "", sdna_flag: "", struct_type: "", items: "eevee_resolution_scale_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(eevee_resolution_scale_items)", "label(\"Resolution\")", "description(\"Determines the number of rays per pixel. \"\n          \"Higher resolution uses more memory.\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_backface_hit", kind: "bool", subtype: "", array_dims: "", label: "Hit Backfaces", description: "Consider rays hitting backfaces as valid", sdna: "flag", sdna_flag: "RAYTRACE_EEVEE_USE_BACKFACE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", RAYTRACE_EEVEE_USE_BACKFACE)", "label(\"Hit Backfaces\")", "description(\"Consider rays hitting backfaces as valid\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "backface_radiance_scale", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Backface Radiance Scale", description: "Amount of the front face lighting to reuse for backface lighting approximation", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Backface Radiance Scale\")", "description(\"Amount of the front face lighting to reuse for backface \"\n          \"lighting approximation\")", "range(0.0f, 1.0f)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_denoise", kind: "bool", subtype: "", array_dims: "", label: "Denoise", description: "Enable noise reduction techniques for raytraced effects", sdna: "flag", sdna_flag: "RAYTRACE_EEVEE_USE_DENOISE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", RAYTRACE_EEVEE_USE_DENOISE)", "label(\"Denoise\")", "description(\"Enable noise reduction techniques for raytraced effects\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "denoise_spatial", kind: "bool", subtype: "", array_dims: "", label: "Spatial Reuse", description: "Reuse neighbor pixels' rays", sdna: "denoise_stages", sdna_flag: "RAYTRACE_EEVEE_DENOISE_SPATIAL", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"denoise_stages\", RAYTRACE_EEVEE_DENOISE_SPATIAL)", "label(\"Spatial Reuse\")", "description(\"Reuse neighbor pixels' rays\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "denoise_temporal", kind: "bool", subtype: "", array_dims: "", label: "Temporal Accumulation", description: "Accumulate samples by reprojecting last tracing results", sdna: "denoise_stages", sdna_flag: "RAYTRACE_EEVEE_DENOISE_TEMPORAL", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"denoise_stages\", RAYTRACE_EEVEE_DENOISE_TEMPORAL)", "label(\"Temporal Accumulation\")", "description(\"Accumulate samples by reprojecting last tracing results\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "denoise_bilateral", kind: "bool", subtype: "", array_dims: "", label: "Bilateral Filter", description: "Blur the resolved radiance using a bilateral filter", sdna: "denoise_stages", sdna_flag: "RAYTRACE_EEVEE_DENOISE_BILATERAL", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"denoise_stages\", RAYTRACE_EEVEE_DENOISE_BILATERAL)", "label(\"Bilateral Filter\")", "description(\"Blur the resolved radiance using a bilateral filter\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "screen_trace_thickness", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Screen-Trace Thickness", description: "Surface thickness used to detect intersection when using screen-tracing", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1e-06_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.001_f64), Some(3.4028235e+38_f64)), default_value: "", step: Some(5.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Screen-Trace Thickness\")", "description(\"Surface thickness used to detect intersection when using screen-tracing\")", "range(1e-6f, FLT_MAX)", "soft_range(0.001f, FLT_MAX)", "step(5)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "trace_max_roughness", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Raytrace Max Roughness", description: "Maximum roughness to use the tracing pipeline for. Higher roughness surfaces will use fast GI approximation. A value of 1 will disable fast GI approximation.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Raytrace Max Roughness\")", "description(\"Maximum roughness to use the tracing pipeline for. Higher \"\n          \"roughness surfaces will use fast GI approximation. A value of 1 will \"\n          \"disable fast GI approximation.\")", "range(0.0f, 1.0f)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "screen_trace_quality", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Screen-Trace Precision", description: "Precision of the screen space ray-tracing", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Screen-Trace Precision\")", "description(\"Precision of the screen space ray-tracing\")", "range(0.0f, 1.0f)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SceneEEVEE", base: "", label: "Scene Display", description: "Scene display settings for 3D viewport", sdna: "", path_func: "rna_SceneEEVEE_path",
        modifiers: &["path_func(\"rna_SceneEEVEE_path\")", "label(\"Scene Display\")", "description(\"Scene display settings for 3D viewport\")"],
        properties: &[
            PropertyDef { identifier: "gi_diffuse_bounces", kind: "int", subtype: "", array_dims: "", label: "Diffuse Bounces", description: "Number of times the light is reinjected inside light grids, 0 disable indirect diffuse light", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(2147483647.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"Diffuse Bounces\")", "description(\"Number of times the light is reinjected inside light grids, \"\n          \"0 disable indirect diffuse light\")", "range(0, INT_MAX)", "overridable_library()"] },
            PropertyDef { identifier: "gi_cubemap_resolution", kind: "enum", subtype: "", array_dims: "", label: "Cubemap Size", description: "Size of every cubemaps", sdna: "", sdna_flag: "", struct_type: "", items: "eevee_shadow_size_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_SceneEEVEE_gi_cubemap_resolution_update\""], modifiers: &["items(eevee_shadow_size_items)", "label(\"Cubemap Size\")", "description(\"Size of every cubemaps\")", "overridable_library()", "update(\"rna_SceneEEVEE_gi_cubemap_resolution_update\")"] },
            PropertyDef { identifier: "gi_visibility_resolution", kind: "enum", subtype: "", array_dims: "", label: "Irradiance Visibility Size", description: "Size of the shadow map applied to each irradiance sample", sdna: "", sdna_flag: "", struct_type: "", items: "eevee_gi_visibility_size_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["items(eevee_gi_visibility_size_items)", "label(\"Irradiance Visibility Size\")", "description(\"Size of the shadow map applied to each irradiance sample\")", "overridable_library()"] },
            PropertyDef { identifier: "gi_glossy_clamp", kind: "float", subtype: "", array_dims: "", label: "Clamp Glossy", description: "Clamp pixel intensity to reduce noise inside glossy reflections from reflection cubemaps (0 to disable)", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"Clamp Glossy\")", "description(\"Clamp pixel intensity to reduce noise inside glossy reflections \"\n          \"from reflection cubemaps (0 to disable)\")", "range(0.0f, FLT_MAX)", "overridable_library()"] },
            PropertyDef { identifier: "gi_irradiance_pool_size", kind: "enum", subtype: "", array_dims: "", label: "Irradiance Pool Size", description: "Size of the irradiance pool, a bigger pool size allows for more irradiance grid in the scene but might not fit into GPU memory and decrease performance", sdna: "", sdna_flag: "", struct_type: "", items: "eevee_pool_size_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(eevee_pool_size_items)", "label(\"Irradiance Pool Size\")", "description(\"Size of the irradiance pool, \"\n          \"a bigger pool size allows for more irradiance grid in the scene \"\n          \"but might not fit into GPU memory and decrease performance\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "taa_samples", kind: "int", subtype: "", array_dims: "", label: "Viewport Samples", description: "Number of samples, unlimited if 0", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(2147483647.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Viewport Samples\")", "description(\"Number of samples, unlimited if 0\")", "range(0, INT_MAX)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)", "animatable()"] },
            PropertyDef { identifier: "taa_render_samples", kind: "int", subtype: "", array_dims: "", label: "Render Samples", description: "Number of samples per pixel for rendering", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(2147483647.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Render Samples\")", "description(\"Number of samples per pixel for rendering\")", "range(1, INT_MAX)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)", "animatable()"] },
            PropertyDef { identifier: "use_taa_reprojection", kind: "bool", subtype: "", array_dims: "", label: "Viewport Denoising", description: "Denoise image using temporal reprojection (can leave some ghosting)", sdna: "flag", sdna_flag: "SCE_EEVEE_TAA_REPROJECTION", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", SCE_EEVEE_TAA_REPROJECTION)", "label(\"Viewport Denoising\")", "description(\"Denoise image using temporal reprojection \"\n          \"(can leave some ghosting)\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)", "animatable()"] },
            PropertyDef { identifier: "ray_tracing_method", kind: "enum", subtype: "", array_dims: "", label: "Tracing Method", description: "Select the tracing method used to find scene-ray intersections", sdna: "", sdna_flag: "", struct_type: "", items: "ray_tracing_method_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(ray_tracing_method_items)", "label(\"Tracing Method\")", "description(\"Select the tracing method used to find scene-ray intersections\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_shadow_jitter_viewport", kind: "bool", subtype: "", array_dims: "", label: "Jittered Shadows (Viewport)", description: "Enable jittered shadows on the viewport. (Jittered shadows are always enabled for final renders).", sdna: "flag", sdna_flag: "SCE_EEVEE_SHADOW_JITTERED_VIEWPORT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", SCE_EEVEE_SHADOW_JITTERED_VIEWPORT)", "label(\"Jittered Shadows (Viewport)\")", "description(\"Enable jittered shadows on the viewport. (Jittered shadows are always \"\n          \"enabled for final renders).\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "time_limit", kind: "float", subtype: "PROP_TIME_ABSOLUTE", array_dims: "", label: "Time Limit", description: "Limit the render time. Zero disables the limit.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Time Limit\")", "description(\"Limit the render time. Zero disables the limit.\")", "range(0.0f, FLT_MAX)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "clamp_surface_direct", kind: "float", subtype: "", array_dims: "", label: "Clamp Surface Direct", description: "If non-zero, the maximum value for lights contribution on a surface. Higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy. Used by light objects.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Clamp Surface Direct\")", "description(\"If non-zero, the maximum value for lights contribution on a surface. \"\n          \"Higher values will be scaled down to avoid too \"\n          \"much noise and slow convergence at the cost of accuracy. \"\n          \"Used by light objects.\")", "range(0.0f, FLT_MAX)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "clamp_surface_indirect", kind: "float", subtype: "", array_dims: "", label: "Clamp Surface Indirect", description: "If non-zero, the maximum value for indirect lighting on surface. Higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy. Used by ray-tracing and light-probes.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneEEVEE_clamp_surface_indirect_update\""], modifiers: &["label(\"Clamp Surface Indirect\")", "description(\"If non-zero, the maximum value for indirect lighting on surface. \"\n          \"Higher values will be scaled down to avoid too \"\n          \"much noise and slow convergence at the cost of accuracy. \"\n          \"Used by ray-tracing and light-probes.\")", "range(0.0f, FLT_MAX)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS, \"rna_SceneEEVEE_clamp_surface_indirect_update\")"] },
            PropertyDef { identifier: "clamp_volume_direct", kind: "float", subtype: "", array_dims: "", label: "Clamp Volume Direct", description: "If non-zero, the maximum value for lights contribution in volumes. Higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy. Used by light objects.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Clamp Volume Direct\")", "description(\"If non-zero, the maximum value for lights contribution in volumes. \"\n          \"Higher values will be scaled down to avoid too \"\n          \"much noise and slow convergence at the cost of accuracy. \"\n          \"Used by light objects.\")", "range(0.0f, FLT_MAX)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "clamp_volume_indirect", kind: "float", subtype: "", array_dims: "", label: "Clamp Volume Indirect", description: "If non-zero, the maximum value for indirect lighting in volumes. Higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy. Used by light-probes.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Clamp Volume Indirect\")", "description(\"If non-zero, the maximum value for indirect lighting in volumes. \"\n          \"Higher values will be scaled down to avoid too \"\n          \"much noise and slow convergence at the cost of accuracy. \"\n          \"Used by light-probes.\")", "range(0.0f, FLT_MAX)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "direct_light_intensity", kind: "float", subtype: "", array_dims: "", label: "Direct Light Strength", description: "Scale the contribution of direct lighting", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.0_f64), Some(3.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Direct Light Strength\")", "description(\"Scale the contribution of direct lighting\")", "range(0, FLT_MAX)", "soft_range(0.0f, 3.0f)", "step(1)", "animatable()", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "indirect_light_intensity", kind: "float", subtype: "", array_dims: "", label: "Indirect Light Strength", description: "Scale the contribution of indirect lighting", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.0_f64), Some(3.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Indirect Light Strength\")", "description(\"Scale the contribution of indirect lighting\")", "range(0, FLT_MAX)", "soft_range(0.0f, 3.0f)", "step(1)", "animatable()", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "volumetric_start", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Start", description: "Start distance of the volumetric effect", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1e-06_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.001_f64), Some(3.4028235e+38_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Start\")", "description(\"Start distance of the volumetric effect\")", "range(1e-6f, FLT_MAX)", "soft_range(0.001f, FLT_MAX)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "volumetric_end", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "End", description: "End distance of the volumetric effect", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1e-06_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.001_f64), Some(3.4028235e+38_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"End\")", "description(\"End distance of the volumetric effect\")", "range(1e-6f, FLT_MAX)", "soft_range(0.001f, FLT_MAX)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "volumetric_tile_size", kind: "enum", subtype: "", array_dims: "", label: "Resolution", description: "Control the quality of the volumetric effects. Higher resolution uses more memory.", sdna: "", sdna_flag: "", struct_type: "", items: "eevee_resolution_scale_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(eevee_resolution_scale_items)", "label(\"Resolution\")", "description(\"Control the quality of the volumetric effects. \"\n          \"Higher resolution uses more memory.\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "volumetric_samples", kind: "int", subtype: "", array_dims: "", label: "Steps", description: "Number of steps to compute volumetric effects. Higher step count increase VRAM usage and quality.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(256.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Steps\")", "description(\"Number of steps to compute volumetric effects. \"\n          \"Higher step count increase VRAM usage and quality.\")", "range(1, 256)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "volumetric_sample_distribution", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Exponential Sampling", description: "Distribute more samples closer to the camera", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Exponential Sampling\")", "description(\"Distribute more samples closer to the camera\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "volumetric_ray_depth", kind: "int", subtype: "", array_dims: "", label: "Volume Max Ray Depth", description: "Maximum surface intersection count used by the accurate volume intersection method. Will create artifact if it is exceeded. Higher count increases VRAM usage.", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(16.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Volume Max Ray Depth\")", "description(\"Maximum surface intersection count used by the accurate volume \"\n          \"intersection method. Will create artifact if it is exceeded. \"\n          \"Higher count increases VRAM usage.\")", "range(1, 16)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "volumetric_light_clamp", kind: "float", subtype: "", array_dims: "", label: "Clamp", description: "Maximum light contribution, reducing noise", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(0.0f, FLT_MAX)", "label(\"Clamp\")", "description(\"Maximum light contribution, reducing noise\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_volumetric_shadows", kind: "bool", subtype: "", array_dims: "", label: "Volumetric Shadows", description: "Cast shadows from volumetric materials onto volumetric materials (Very expensive)", sdna: "flag", sdna_flag: "SCE_EEVEE_VOLUMETRIC_SHADOWS", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", SCE_EEVEE_VOLUMETRIC_SHADOWS)", "label(\"Volumetric Shadows\")", "description(\"Cast shadows from volumetric materials onto volumetric materials (Very expensive)\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "volumetric_shadow_samples", kind: "int", subtype: "", array_dims: "", label: "Volumetric Shadow Samples", description: "Number of samples to compute volumetric shadowing", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(128.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(1, 128)", "label(\"Volumetric Shadow Samples\")", "description(\"Number of samples to compute volumetric shadowing\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_volume_custom_range", kind: "bool", subtype: "", array_dims: "", label: "Volume Custom Range", description: "Enable custom start and end clip distances for volume computation", sdna: "flag", sdna_flag: "SCE_EEVEE_VOLUME_CUSTOM_RANGE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", SCE_EEVEE_VOLUME_CUSTOM_RANGE)", "label(\"Volume Custom Range\")", "description(\"Enable custom start and end clip distances for volume computation\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_fast_gi", kind: "bool", subtype: "", array_dims: "", label: "Fast GI Approximation", description: "Use faster global illumination technique for high roughness surfaces", sdna: "flag", sdna_flag: "SCE_EEVEE_FAST_GI_ENABLED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", SCE_EEVEE_FAST_GI_ENABLED)", "label(\"Fast GI Approximation\")", "description(\"Use faster global illumination technique for high roughness surfaces\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "fast_gi_thickness_near", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Thickness", description: "Geometric thickness of the surfaces when computing fast GI and ambient occlusion. Reduces light leaking and missing contact occlusion.", sdna: "fast_gi_thickness_near", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100000.0_f64)), soft_range: (Some(0.0_f64), Some(100.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"fast_gi_thickness_near\")", "label(\"Thickness\")", "description(\"Geometric thickness of the surfaces when computing fast GI and ambient occlusion. \"\n          \"Reduces light leaking and missing contact occlusion.\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 100.0f)", "step(1.0f)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "fast_gi_quality", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Trace Precision", description: "Precision of the fast GI ray marching", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Trace Precision\")", "description(\"Precision of the fast GI ray marching\")", "range(0.0f, 1.0f)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "fast_gi_step_count", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Step Count", description: "Amount of screen sample per GI ray", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(64.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(1, 64)", "label(\"Step Count\")", "description(\"Amount of screen sample per GI ray\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "fast_gi_ray_count", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Ray Count", description: "Amount of GI ray to trace for each pixel", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(16.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(1, 16)", "label(\"Ray Count\")", "description(\"Amount of GI ray to trace for each pixel\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "fast_gi_method", kind: "enum", subtype: "", array_dims: "", label: "Method", description: "Fast GI approximation method", sdna: "", sdna_flag: "", struct_type: "", items: "fast_gi_method_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(fast_gi_method_items)", "label(\"Method\")", "description(\"Fast GI approximation method\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "fast_gi_distance", kind: "float", subtype: "PROP_DISTANCE", array_dims: "", label: "Distance", description: "If non-zero, the maximum distance at which other surfaces will contribute to the fast GI approximation", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100000.0_f64)), soft_range: (Some(0.0_f64), Some(100.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(0.0f, 100000.0f)", "soft_range(0.0f, 100.0f)", "step(1)", "label(\"Distance\")", "description(\"If non-zero, the maximum distance at which other surfaces will \"\n          \"contribute to the fast GI approximation\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "fast_gi_bias", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Bias", description: "Bias the shading normal to reduce self intersection artifacts", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (Some(0.0_f64), Some(0.5_f64)), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Bias\")", "description(\"Bias the shading normal to reduce self intersection artifacts\")", "range(0.0f, 1.0f)", "soft_range(0.0f, 0.5f)", "step(1.0f)", "precision(2)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "fast_gi_resolution", kind: "enum", subtype: "", array_dims: "", label: "Resolution", description: "Control the quality of the fast GI lighting. Higher resolution uses more memory.", sdna: "", sdna_flag: "", struct_type: "", items: "eevee_resolution_scale_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(eevee_resolution_scale_items)", "label(\"Resolution\")", "description(\"Control the quality of the fast GI lighting. \"\n          \"Higher resolution uses more memory.\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "bokeh_max_size", kind: "float", subtype: "PROP_PIXEL", array_dims: "", label: "Max Size", description: "Max size of the bokeh shape for the depth of field (lower is faster)", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(2000.0_f64)), soft_range: (Some(0.0_f64), Some(200.0_f64)), default_value: "", step: Some(100.0_f64), precision: Some(1_i32), funcs: &[], updates: &[], modifiers: &["label(\"Max Size\")", "description(\"Max size of the bokeh shape for the depth of field (lower is faster)\")", "range(0.0f, 2000.0f)", "soft_range(0.0f, 200.0f)", "step(100.0f)", "precision(1)", "overridable_library()"] },
            PropertyDef { identifier: "bokeh_threshold", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Sprite Threshold", description: "Brightness threshold for using sprite base depth of field", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100000.0_f64)), soft_range: (Some(0.0_f64), Some(10.0_f64)), default_value: "", step: None, precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Sprite Threshold\")", "description(\"Brightness threshold for using sprite base depth of field\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 10.0f)", "precision(2)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "bokeh_neighbor_max", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Neighbor Rejection", description: "Maximum brightness to consider when rejecting bokeh sprites based on neighborhood (lower is faster)", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100000.0_f64)), soft_range: (Some(0.0_f64), Some(40.0_f64)), default_value: "", step: None, precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Neighbor Rejection\")", "description(\"Maximum brightness to consider when rejecting bokeh sprites \"\n          \"based on neighborhood (lower is faster)\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 40.0f)", "precision(2)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_bokeh_jittered", kind: "bool", subtype: "", array_dims: "", label: "Jitter Camera", description: "Jitter camera position to create accurate blurring using render samples (only for final render)", sdna: "flag", sdna_flag: "SCE_EEVEE_DOF_JITTER", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", SCE_EEVEE_DOF_JITTER)", "label(\"Jitter Camera\")", "description(\"Jitter camera position to create accurate blurring \"\n          \"using render samples (only for final render)\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "bokeh_overblur", kind: "float", subtype: "PROP_PERCENTAGE", array_dims: "", label: "Over-blur", description: "Apply blur to each jittered sample to reduce under-sampling artifacts", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100.0_f64)), soft_range: (Some(0.0_f64), Some(20.0_f64)), default_value: "", step: Some(1.0_f64), precision: Some(1_i32), funcs: &[], updates: &[], modifiers: &["label(\"Over-blur\")", "description(\"Apply blur to each jittered sample to reduce \"\n          \"under-sampling artifacts\")", "range(0, 100)", "soft_range(0.0f, 20.0f)", "step(1)", "precision(1)", "overridable_library()"] },
            PropertyDef { identifier: "motion_blur_depth_scale", kind: "float", subtype: "", array_dims: "", label: "Bleeding Bias", description: "Lower values will reduce background bleeding onto foreground elements", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.01_f64), Some(1000.0_f64)), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Bleeding Bias\")", "description(\"Lower values will reduce background\"\n          \" bleeding onto foreground elements\")", "range(0.0f, FLT_MAX)", "soft_range(0.01f, 1000.0f)", "step(1)", "precision(2)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "motion_blur_max", kind: "int", subtype: "PROP_PIXEL", array_dims: "", label: "Max Blur", description: "Maximum blur distance a pixel can spread over", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(2048.0_f64)), soft_range: (Some(0.0_f64), Some(512.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Max Blur\")", "description(\"Maximum blur distance a pixel can spread over\")", "range(0, 2048)", "soft_range(0, 512)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "motion_blur_steps", kind: "int", subtype: "", array_dims: "", label: "Motion steps", description: "Controls accuracy of motion blur, more steps means longer render time", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(2147483647.0_f64)), soft_range: (Some(1.0_f64), Some(64.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Motion steps\")", "description(\"Controls accuracy of motion blur, \"\n          \"more steps means longer render time\")", "range(1, INT_MAX)", "soft_range(1, 64)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_shadows", kind: "bool", subtype: "", array_dims: "", label: "Shadows", description: "Enable shadow casting from lights", sdna: "flag", sdna_flag: "SCE_EEVEE_SHADOW_ENABLED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", SCE_EEVEE_SHADOW_ENABLED)", "label(\"Shadows\")", "description(\"Enable shadow casting from lights\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "shadow_pool_size", kind: "enum", subtype: "", array_dims: "", label: "Shadow Pool Size", description: "Size of the shadow pool, a bigger pool size allows for more shadows in the scene but might not fit into GPU memory", sdna: "", sdna_flag: "", struct_type: "", items: "eevee_shadow_pool_size_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(eevee_shadow_pool_size_items)", "label(\"Shadow Pool Size\")", "description(\"Size of the shadow pool, \"\n          \"a bigger pool size allows for more shadows in the scene \"\n          \"but might not fit into GPU memory\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "shadow_ray_count", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Shadow Ray Count", description: "Amount of shadow ray to trace for each light", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(4.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(1, 4)", "label(\"Shadow Ray Count\")", "description(\"Amount of shadow ray to trace for each light\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "shadow_step_count", kind: "int", subtype: "PROP_UNSIGNED", array_dims: "", label: "Shadow Step Count", description: "Amount of shadow map sample per shadow ray", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(16.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["range(1, 16)", "label(\"Shadow Step Count\")", "description(\"Amount of shadow map sample per shadow ray\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "light_threshold", kind: "float", subtype: "PROP_UNSIGNED", array_dims: "", label: "Light Threshold", description: "Minimum light intensity for a light to contribute to the lighting", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.0_f64), Some(1.0_f64)), default_value: "", step: Some(0.1_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Light Threshold\")", "description(\"Minimum light intensity for a light to contribute to the lighting\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 1.0f)", "step(0.1)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "use_overscan", kind: "bool", subtype: "", array_dims: "", label: "Overscan", description: "Internally render past the image border to avoid screen-space effects disappearing", sdna: "flag", sdna_flag: "SCE_EEVEE_OVERSCAN", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"flag\", SCE_EEVEE_OVERSCAN)", "label(\"Overscan\")", "description(\"Internally render past the image border to avoid \"\n          \"screen-space effects disappearing\")", "overridable_library()"] },
            PropertyDef { identifier: "overscan_size", kind: "float", subtype: "PROP_PERCENTAGE", array_dims: "", label: "Overscan Size", description: "Percentage of render size to add as overscan to the internal render buffers", sdna: "overscan", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(50.0_f64)), soft_range: (Some(0.0_f64), Some(10.0_f64)), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &[], modifiers: &["sdna(\"overscan\")", "label(\"Overscan Size\")", "description(\"Percentage of render size to add as overscan to the \"\n          \"internal render buffers\")", "range(0.0f, 50.0f)", "soft_range(0.0f, 10.0f)", "step(1)", "precision(2)", "overridable_library()"] },
            PropertyDef { identifier: "ray_tracing_options", kind: "pointer", subtype: "", array_dims: "", label: "Reflection Trace Options", description: "EEVEE settings for tracing reflections", sdna: "", sdna_flag: "", struct_type: "RaytraceEEVEE", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"RaytraceEEVEE\")", "label(\"Reflection Trace Options\")", "description(\"EEVEE settings for tracing reflections\")"] },
            PropertyDef { identifier: "use_raytracing", kind: "bool", subtype: "", array_dims: "", label: "Use Ray-Tracing", description: "Enable the ray-tracing module", sdna: "flag", sdna_flag: "SCE_EEVEE_SSR_ENABLED", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"flag\", SCE_EEVEE_SSR_ENABLED)", "label(\"Use Ray-Tracing\")", "description(\"Enable the ray-tracing module\")", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "shadow_resolution_scale", kind: "float", subtype: "PROP_FACTOR", array_dims: "", label: "Shadows Resolution Scale", description: "Resolution percentage of shadow maps", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_SceneEEVEE_shadow_resolution_update\""], modifiers: &["range(0.0f, 1.0f)", "label(\"Shadows Resolution Scale\")", "description(\"Resolution percentage of shadow maps\")", "overridable_library()", "update(\"rna_SceneEEVEE_shadow_resolution_update\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SceneGpencil", base: "", label: "Grease Pencil Render", description: "Render settings", sdna: "", path_func: "rna_SceneGpencil_path",
        modifiers: &["path_func(\"rna_SceneGpencil_path\")", "label(\"Grease Pencil Render\")", "description(\"Render settings\")"],
        properties: &[
            PropertyDef { identifier: "antialias_threshold", kind: "float", subtype: "", array_dims: "", label: "SMAA Threshold Viewport", description: "Threshold for edge detection algorithm (higher values might over-blur some part of the image)", sdna: "smaa_threshold", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.0_f64), Some(2.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"smaa_threshold\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 2.0f)", "step(1)", "label(\"SMAA Threshold Viewport\")", "description(\"Threshold for edge detection algorithm (higher values might over-blur \"\n          \"some part of the image)\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "antialias_threshold_render", kind: "float", subtype: "", array_dims: "", label: "SMAA Threshold Render", description: "Threshold for edge detection algorithm (higher values might over-blur some part of the image). Only applies to final render", sdna: "smaa_threshold_render", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (Some(0.0_f64), Some(2.0_f64)), default_value: "", step: Some(1.0_f64), precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"smaa_threshold_render\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 2.0f)", "step(1)", "label(\"SMAA Threshold Render\")", "description(\"Threshold for edge detection algorithm (higher values might over-blur \"\n          \"some part of the image). Only applies to final render\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "aa_samples", kind: "int", subtype: "", array_dims: "", label: "Anti-Aliasing Samples", description: "Number of supersampling anti-aliasing samples per pixel for final render", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(1.0_f64), Some(2147483647.0_f64)), soft_range: (Some(1.0_f64), Some(256.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Anti-Aliasing Samples\")", "description(\"Number of supersampling anti-aliasing samples per pixel for final render\")", "range(1, INT_MAX)", "soft_range(1, 256)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)", "animatable()"] },
            PropertyDef { identifier: "motion_blur_steps", kind: "int", subtype: "", array_dims: "", label: "Motion Blur Steps", description: "Controls accuracy of motion blur, more steps result in longer render time. Only used when Motion Blur is enabled. Set to 0 to disable motion blur for Grease Pencil", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(2147483647.0_f64)), soft_range: (Some(0.0_f64), Some(64.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS", "NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["label(\"Motion Blur Steps\")", "description(\"Controls accuracy of motion blur, more steps result in longer render \"\n          \"time. Only used when Motion Blur is enabled. Set to 0 to disable \"\n          \"motion blur for Grease Pencil\")", "range(0, INT_MAX)", "soft_range(0, 64)", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)", "animatable()", "overridable_library()", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SceneCompositorEffectProperties", base: "", label: "Scene Effect Properties", description: "", sdna: "", path_func: "rna_SceneCompositorEffectProperties_path",
        modifiers: &["label(\"Scene Effect Properties\")", "refine_func(\"rna_SceneCompositorEffectProperties_refine\")", "system_idprops_func(\"rna_SceneCompositorEffect_idprops\")", "path_func(\"rna_SceneCompositorEffectProperties_path\")"],
        properties: &[
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SceneCompositorEffectPropertiesEmpty", base: "", label: "Scene Effect Empty Properties", description: "", sdna: "", path_func: "rna_SceneCompositorEffectProperties_path",
        modifiers: &["label(\"Scene Effect Empty Properties\")", "system_idprops_func(\"rna_SceneCompositorEffect_idprops\")", "path_func(\"rna_SceneCompositorEffectProperties_path\")"],
        properties: &[
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SceneCompositorEffect", base: "", label: "Scene Effect", description: "Compositor effect for scene", sdna: "SceneCompositorEffect", path_func: "rna_SceneCompositorEffect_path",
        modifiers: &["sdna(\"SceneCompositorEffect\")", "label(\"Scene Effect\")", "description(\"Compositor effect for scene\")", "icon(ICON_NODE_COMPOSITING)", "path_func(\"rna_SceneCompositorEffect_path\")"],
        properties: &[
            PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "Name", description: "", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "rna_SceneCompositorEffect_name_set"], updates: &["NC_NODE | ND_DISPLAY"], modifiers: &["funcs(nullptr, nullptr, \"rna_SceneCompositorEffect_name_set\")", "label(\"Name\")", "name_property()", "update(NC_NODE | ND_DISPLAY)"] },
            PropertyDef { identifier: "enable_for_render", kind: "bool", subtype: "", array_dims: "", label: "Render", description: "Use effect during render", sdna: "flags", sdna_flag: "uint8_t(SceneCompositorEffectFlags::EnableForRender)", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_COMPO_RESULT, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"flags\", uint8_t(SceneCompositorEffectFlags::EnableForRender))", "label(\"Render\")", "description(\"Use effect during render\")", "icon(ICON_RESTRICT_RENDER_ON, 1)", "overridable_library()", "update(NC_SCENE | ND_COMPO_RESULT, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "enable_for_preview", kind: "bool", subtype: "", array_dims: "", label: "Preview", description: "Use effect during preview", sdna: "flags", sdna_flag: "uint8_t(SceneCompositorEffectFlags::EnableForPreview)", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_COMPO_RESULT, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"flags\", uint8_t(SceneCompositorEffectFlags::EnableForPreview))", "label(\"Preview\")", "description(\"Use effect during preview\")", "icon(ICON_RESTRICT_VIEW_ON, 1)", "overridable_library()", "update(NC_SCENE | ND_COMPO_RESULT, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "is_active", kind: "bool", subtype: "", array_dims: "", label: "Is Active", description: "This effect is active", sdna: "flags", sdna_flag: "uint8_t(SceneCompositorEffectFlags::IsActive)", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_SceneCompositorEffect_is_active_set"], updates: &["NC_SCENE | ND_COMPO_RESULT, \"rna_Scene_compositor_update\""], modifiers: &["sdna(\"flags\", uint8_t(SceneCompositorEffectFlags::IsActive))", "funcs(nullptr, \"rna_SceneCompositorEffect_is_active_set\")", "animatable(false)", "label(\"Is Active\")", "description(\"This effect is active\")", "overridable_library()", "update(NC_SCENE | ND_COMPO_RESULT, \"rna_Scene_compositor_update\")"] },
            PropertyDef { identifier: "show_expanded", kind: "bool", subtype: "", array_dims: "", label: "Expanded", description: "Show effect expanded", sdna: "ui_panel_data_expansion", sdna_flag: "UI_PANEL_DATA_EXPAND_ROOT", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_PROPERTIES"], modifiers: &["no_deg_update()", "sdna(\"ui_panel_data_expansion\", UI_PANEL_DATA_EXPAND_ROOT)", "label(\"Expanded\")", "description(\"Show effect expanded\")", "overridable_library()", "update(NC_SPACE | ND_SPACE_PROPERTIES)"] },
            PropertyDef { identifier: "show_node_group_selector", kind: "bool", subtype: "", array_dims: "", label: "Show Node Group Selector", description: "", sdna: "flags", sdna_flag: "uint8_t(SceneCompositorEffectFlags::ShowNodeGroupSelector)", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_PROPERTIES"], modifiers: &["sdna(\"flags\", uint8_t(SceneCompositorEffectFlags::ShowNodeGroupSelector))", "label(\"Show Node Group Selector\")", "no_deg_update()", "update(NC_SPACE | ND_SPACE_PROPERTIES)"] },
            PropertyDef { identifier: "node_group", kind: "pointer", subtype: "", array_dims: "", label: "Node Group", description: "Node group that controls what this effect does", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "nullptr", "rna_SceneCompositorEffect_node_group_poll"], updates: &["NC_SCENE | ND_SEQUENCER, \"rna_SceneCompositorEffect_node_group_update\""], modifiers: &["label(\"Node Group\")", "description(\"Node group that controls what this effect does\")", "funcs(nullptr, nullptr, nullptr, \"rna_SceneCompositorEffect_node_group_poll\")", "editable()", "update(NC_SCENE | ND_SEQUENCER, \"rna_SceneCompositorEffect_node_group_update\")"] },
            PropertyDef { identifier: "properties", kind: "pointer", subtype: "", array_dims: "", label: "Properties", description: "", sdna: "", sdna_flag: "", struct_type: "SceneCompositorEffectProperties", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_SceneCompositorEffectProperties_get"], updates: &[], modifiers: &["struct_type(\"SceneCompositorEffectProperties\")", "label(\"Properties\")", "funcs(\"rna_SceneCompositorEffectProperties_get\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SceneCompositorEffects", base: "", label: "Scene Effects", description: "Collection of scene effects", sdna: "Scene", path_func: "",
        modifiers: &["sdna(\"Scene\")", "label(\"Scene Effects\")", "description(\"Collection of scene effects\")"],
        properties: &[
            PropertyDef { identifier: "active", kind: "pointer", subtype: "", array_dims: "", label: "Active Effect", description: "The active strip effect in the list", sdna: "", sdna_flag: "", struct_type: "SceneCompositorEffect", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_SceneCompositorEffects_active_get", "rna_SceneCompositorEffects_active_set"], updates: &["NC_SCENE | ND_COMPO_RESULT, \"rna_Scene_compositor_update\""], modifiers: &["struct_type(\"SceneCompositorEffect\")", "funcs(\"rna_SceneCompositorEffects_active_get\", \"rna_SceneCompositorEffects_active_set\")", "editable()", "never_null()", "label(\"Active Effect\")", "description(\"The active strip effect in the list\")", "update(NC_SCENE | ND_COMPO_RESULT, \"rna_Scene_compositor_update\")"] },
        ],
        functions: &[
            FunctionDef {
                identifier: "new", callback: "rna_SceneCompositorEffects_new", description: "Add a new effect", modifiers: &["use_self_id()", "no_self()", "description(\"Add a new effect\")"],
                params: &[
                    PropertyDef { identifier: "name", kind: "string", subtype: "", array_dims: "", label: "", description: "New name for the effect", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "\"Name\"", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"\")", "description(\"New name for the effect\")", "default_value(\"Name\")", "required()"] },
                    PropertyDef { identifier: "effect", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Newly created effect", sdna: "", sdna_flag: "", struct_type: "SceneCompositorEffect", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"SceneCompositorEffect\")", "label(\"\")", "description(\"Newly created effect\")", "never_null()", "function_return()"] },
                ],
            },
            FunctionDef {
                identifier: "remove", callback: "rna_SceneCompositorEffects_remove", description: "Remove an existing effect from the scene", modifiers: &["use_self_id()", "use_main()", "use_reports()", "no_self()", "description(\"Remove an existing effect from the scene\")"],
                params: &[
                    PropertyDef { identifier: "effect", kind: "pointer", subtype: "", array_dims: "", label: "", description: "Effect to remove", sdna: "", sdna_flag: "", struct_type: "SceneCompositorEffect", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"SceneCompositorEffect\")", "label(\"\")", "description(\"Effect to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ],
            },
            FunctionDef {
                identifier: "clear", callback: "rna_SceneCompositorEffects_clear", description: "Remove all effects from the strip", modifiers: &["use_self_id()", "use_main()", "no_self()", "description(\"Remove all effects from the strip\")"],
                params: &[
                ],
            },
        ],
    },
    StructDef {
        name: "SceneHydra", base: "", label: "Scene Hydra", description: "Scene Hydra render engine settings", sdna: "", path_func: "rna_SceneHydra_path",
        modifiers: &["path_func(\"rna_SceneHydra_path\")", "label(\"Scene Hydra\")", "description(\"Scene Hydra render engine settings\")"],
        properties: &[
            PropertyDef { identifier: "export_method", kind: "enum", subtype: "", array_dims: "", label: "Export Method", description: "How to export the Blender scene to the Hydra render engine", sdna: "", sdna_flag: "", struct_type: "", items: "hydra_export_method_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["items(hydra_export_method_items)", "label(\"Export Method\")", "description(\"How to export the Blender scene to the Hydra render engine\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Scene", base: "ID", label: "Scene", description: "Scene data-block, consisting in objects and defining time and render related settings", sdna: "", path_func: "",
        modifiers: &["label(\"Scene\")", "description(\"Scene data-block, consisting in objects and \"\n          \"defining time and render related settings\")", "icon(ICON_SCENE_DATA)", "id_refcount(false)", "external_def(\"rna_def_animdata_common(\")"],
        properties: &[
            PropertyDef { identifier: "camera", kind: "pointer", subtype: "", array_dims: "", label: "Camera", description: "Active camera, used for rendering the scene", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "nullptr", "rna_Camera_object_poll"], updates: &["NC_SCENE | NA_EDITED, \"rna_Scene_camera_update\""], modifiers: &["editable()", "overridable_library()", "funcs(nullptr, nullptr, nullptr, \"rna_Camera_object_poll\")", "label(\"Camera\")", "description(\"Active camera, used for rendering the scene\")", "update(NC_SCENE | NA_EDITED, \"rna_Scene_camera_update\")"] },
            PropertyDef { identifier: "background_set", kind: "pointer", subtype: "", array_dims: "", label: "Background Scene", description: "Background set scene", sdna: "set", sdna_flag: "", struct_type: "Scene", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_Scene_set_set"], updates: &["NC_SCENE | NA_EDITED, \"rna_Scene_set_update\""], modifiers: &["sdna(\"set\")", "struct_type(\"Scene\")", "editable()", "id_self_check()", "overridable_library()", "funcs(nullptr, \"rna_Scene_set_set\")", "label(\"Background Scene\")", "description(\"Background set scene\")", "update(NC_SCENE | NA_EDITED, \"rna_Scene_set_update\")"] },
            PropertyDef { identifier: "world", kind: "pointer", subtype: "", array_dims: "", label: "World", description: "World used for rendering the scene", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_WORLD, \"rna_Scene_world_update\""], modifiers: &["editable()", "overridable_library()", "label(\"World\")", "description(\"World used for rendering the scene\")", "translation_context(BLT_I18NCONTEXT_ID_WORLD)", "update(NC_SCENE | ND_WORLD, \"rna_Scene_world_update\")"] },
            PropertyDef { identifier: "objects", kind: "collection", subtype: "", array_dims: "", label: "Objects", description: "", sdna: "", sdna_flag: "", struct_type: "Object", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_objects_begin", "rna_Scene_objects_next", "rna_Scene_objects_end", "rna_Scene_objects_get"], updates: &[], modifiers: &["struct_type(\"Object\")", "label(\"Objects\")", "funcs(\"rna_Scene_objects_begin\",\n      \"rna_Scene_objects_next\",\n      \"rna_Scene_objects_end\",\n      \"rna_Scene_objects_get\")"] },
            PropertyDef { identifier: "dynamic_override", kind: "pointer", subtype: "", array_dims: "", label: "Dynamic Override", description: "Active dynamic override, used for evaluating the scene and all of its data", sdna: "", sdna_flag: "", struct_type: "DynamicOverride", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | NA_EDITED, \"rna_Scene_dynamic_override_update\""], modifiers: &["struct_type(\"DynamicOverride\")", "editable()", "label(\"Dynamic Override\")", "description(\"Active dynamic override, used for evaluating the scene and all of its data\")", "update(NC_SCENE | NA_EDITED, \"rna_Scene_dynamic_override_update\")"] },
            PropertyDef { identifier: "frame_current", kind: "int", subtype: "PROP_TIME", array_dims: "", label: "Current Frame", description: "Current frame, to update animation data from Python frame_set() instead", sdna: "r.cfra", sdna_flag: "", struct_type: "", items: "", range: (Some(-1048574.0_f64), Some(1048574.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_Scene_frame_current_set"], updates: &["NC_SCENE | ND_FRAME, \"rna_Scene_frame_update_context\""], modifiers: &["no_deg_update()", "animatable(false)", "sdna(\"r.cfra\")", "range(MINAFRAME, MAXFRAME)", "funcs(nullptr, \"rna_Scene_frame_current_set\")", "label(\"Current Frame\")", "description(\"Current frame, to update animation data from Python frame_set() instead\")", "context_update()", "update(NC_SCENE | ND_FRAME, \"rna_Scene_frame_update_context\")"] },
            PropertyDef { identifier: "frame_subframe", kind: "float", subtype: "PROP_TIME", array_dims: "", label: "Current Subframe", description: "", sdna: "r.subframe", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1.0_f64)), soft_range: (None, None), default_value: "", step: Some(0.01_f64), precision: Some(2_i32), funcs: &[], updates: &["NC_SCENE | ND_FRAME, \"rna_Scene_frame_update\""], modifiers: &["no_deg_update()", "sdna(\"r.subframe\")", "label(\"Current Subframe\")", "animatable(false)", "range(0.0f, 1.0f)", "step(0.01)", "precision(2)", "update(NC_SCENE | ND_FRAME, \"rna_Scene_frame_update\")"] },
            PropertyDef { identifier: "frame_float", kind: "float", subtype: "PROP_TIME", array_dims: "", label: "Current Subframe", description: "", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(-1048574.0_f64), Some(1048574.0_f64)), soft_range: (None, None), default_value: "", step: Some(0.1_f64), precision: Some(2_i32), funcs: &["rna_Scene_frame_float_get", "rna_Scene_frame_float_set"], updates: &["NC_SCENE | ND_FRAME, \"rna_Scene_frame_update\""], modifiers: &["no_deg_update()", "label(\"Current Subframe\")", "animatable(false)", "range(MINAFRAME, MAXFRAME)", "step(0.1)", "precision(2)", "funcs(\"rna_Scene_frame_float_get\", \"rna_Scene_frame_float_set\")", "update(NC_SCENE | ND_FRAME, \"rna_Scene_frame_update\")"] },
            PropertyDef { identifier: "frame_start", kind: "int", subtype: "PROP_TIME", array_dims: "", label: "Start Frame", description: "First frame of the playback/rendering range", sdna: "r.sfra", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1048574.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_Scene_start_frame_set"], updates: &["NC_SCENE | ND_FRAME_RANGE, \"rna_Scene_frame_range_update\""], modifiers: &["animatable(false)", "sdna(\"r.sfra\")", "funcs(nullptr, \"rna_Scene_start_frame_set\")", "range(MINFRAME, MAXFRAME)", "label(\"Start Frame\")", "description(\"First frame of the playback/rendering range\")", "update(NC_SCENE | ND_FRAME_RANGE, \"rna_Scene_frame_range_update\")"] },
            PropertyDef { identifier: "frame_end", kind: "int", subtype: "PROP_TIME", array_dims: "", label: "End Frame", description: "Final frame of the playback/rendering range", sdna: "r.efra", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1048574.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_Scene_end_frame_set"], updates: &["NC_SCENE | ND_FRAME_RANGE, \"rna_Scene_frame_range_update\""], modifiers: &["animatable(false)", "sdna(\"r.efra\")", "funcs(nullptr, \"rna_Scene_end_frame_set\")", "range(MINFRAME, MAXFRAME)", "label(\"End Frame\")", "description(\"Final frame of the playback/rendering range\")", "update(NC_SCENE | ND_FRAME_RANGE, \"rna_Scene_frame_range_update\")"] },
            PropertyDef { identifier: "frame_step", kind: "int", subtype: "PROP_TIME", array_dims: "", label: "Frame Step", description: "Number of frames to skip forward while rendering/playing back each frame", sdna: "r.frame_step", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(1048574.0_f64)), soft_range: (Some(1.0_f64), Some(100.0_f64)), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME"], modifiers: &["animatable(false)", "sdna(\"r.frame_step\")", "range(0, MAXFRAME)", "soft_range(1, 100)", "label(\"Frame Step\")", "description(\"Number of frames to skip forward while rendering/playing back each frame\")", "update(NC_SCENE | ND_FRAME)"] },
            PropertyDef { identifier: "time_jump_unit", kind: "enum", subtype: "", array_dims: "", label: "Time Jump Unit", description: "Which unit to use for time jumps in the timeline", sdna: "r.time_jump_unit", sdna_flag: "bitflag", struct_type: "", items: "time_jump_unit_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME_RANGE"], modifiers: &["sdna_bitflag(\"r.time_jump_unit\")", "animatable(false)", "items(time_jump_unit_items)", "label(\"Time Jump Unit\")", "description(\"Which unit to use for time jumps in the timeline\")", "translation_context(BLT_I18NCONTEXT_UNIT)", "update(NC_SCENE | ND_FRAME_RANGE)"] },
            PropertyDef { identifier: "time_jump_delta", kind: "float", subtype: "PROP_TIME", array_dims: "", label: "Time Jump Delta", description: "Number of frames or seconds to jump forward or backward", sdna: "r.time_jump_delta", sdna_flag: "", struct_type: "", items: "", range: (Some(0.1_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME_RANGE"], modifiers: &["animatable(false)", "sdna(\"r.time_jump_delta\")", "range(0.1f, FLT_MAX)", "label(\"Time Jump Delta\")", "description(\"Number of frames or seconds to jump forward or backward\")", "update(NC_SCENE | ND_FRAME_RANGE)"] },
            PropertyDef { identifier: "frame_current_final", kind: "float", subtype: "PROP_TIME", array_dims: "", label: "Current Frame Final", description: "Current frame with subframe and time remapping applied", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (Some(-1048574.0_f64), Some(1048574.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_frame_current_final_get"], updates: &[], modifiers: &["animatable(false)", "editable(false)", "range(MINAFRAME, MAXFRAME)", "funcs(\"rna_Scene_frame_current_final_get\")", "label(\"Current Frame Final\")", "description(\"Current frame with subframe and time remapping applied\")"] },
            PropertyDef { identifier: "lock_frame_selection_to_range", kind: "bool", subtype: "", array_dims: "", label: "Lock Frame Selection", description: "Don't allow frame to be selected with mouse outside of frame range", sdna: "r.flag", sdna_flag: "SCER_LOCK_FRAME_SELECTION", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME"], modifiers: &["animatable(false)", "sdna(\"r.flag\", SCER_LOCK_FRAME_SELECTION)", "label(\"Lock Frame Selection\")", "description(\"Don't allow frame to be selected with mouse outside of frame range\")", "update(NC_SCENE | ND_FRAME)"] },
            PropertyDef { identifier: "allow_preroll", kind: "bool", subtype: "", array_dims: "", label: "Allow Preroll", description: "Allows playing back frames before the playback start frame", sdna: "r.flag", sdna_flag: "SCER_ALLOW_PREROLL", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME"], modifiers: &["animatable(false)", "sdna(\"r.flag\", SCER_ALLOW_PREROLL)", "label(\"Allow Preroll\")", "description(\"Allows playing back frames before the playback start frame\")", "update(NC_SCENE | ND_FRAME)"] },
            PropertyDef { identifier: "use_preview_range", kind: "bool", subtype: "", array_dims: "", label: "Use Preview Range", description: "Use an alternative start/end frame range for animation playback and view renders", sdna: "r.flag", sdna_flag: "SCER_PRV_RANGE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_Scene_use_preview_range_set"], updates: &["NC_SCENE | ND_FRAME"], modifiers: &["animatable(false)", "sdna(\"r.flag\", SCER_PRV_RANGE)", "funcs(nullptr, \"rna_Scene_use_preview_range_set\")", "label(\"Use Preview Range\")", "description(\"Use an alternative start/end frame range for animation playback and view renders\")", "update(NC_SCENE | ND_FRAME)", "icon(ICON_PREVIEW_RANGE)"] },
            PropertyDef { identifier: "frame_preview_start", kind: "int", subtype: "PROP_TIME", array_dims: "", label: "Preview Range Start Frame", description: "Alternative start frame for UI playback", sdna: "r.psfra", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_Scene_preview_range_start_frame_set"], updates: &["NC_SCENE | ND_FRAME"], modifiers: &["animatable(false)", "sdna(\"r.psfra\")", "funcs(nullptr, \"rna_Scene_preview_range_start_frame_set\")", "label(\"Preview Range Start Frame\")", "description(\"Alternative start frame for UI playback\")", "update(NC_SCENE | ND_FRAME)"] },
            PropertyDef { identifier: "frame_preview_end", kind: "int", subtype: "PROP_TIME", array_dims: "", label: "Preview Range End Frame", description: "Alternative end frame for UI playback", sdna: "r.pefra", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "rna_Scene_preview_range_end_frame_set"], updates: &["NC_SCENE | ND_FRAME"], modifiers: &["animatable(false)", "sdna(\"r.pefra\")", "funcs(nullptr, \"rna_Scene_preview_range_end_frame_set\")", "label(\"Preview Range End Frame\")", "description(\"Alternative end frame for UI playback\")", "update(NC_SCENE | ND_FRAME)"] },
            PropertyDef { identifier: "show_subframe", kind: "bool", subtype: "", array_dims: "", label: "Show Subframe", description: "Display and allow setting fractional frame values for the current frame", sdna: "r.flag", sdna_flag: "SCER_SHOW_SUBFRAME", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME, \"rna_Scene_show_subframe_update\""], modifiers: &["animatable(false)", "sdna(\"r.flag\", SCER_SHOW_SUBFRAME)", "label(\"Show Subframe\")", "description(\"Display and allow setting fractional frame values for the current frame\")", "update(NC_SCENE | ND_FRAME, \"rna_Scene_show_subframe_update\")"] },
            PropertyDef { identifier: "show_keys_from_selected_only", kind: "bool", subtype: "", array_dims: "", label: "Only Show Selected", description: "Only include channels relating to selected objects and data", sdna: "flag", sdna_flag: "negative:SCE_KEYS_NO_SELONLY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME"], modifiers: &["sdna_negative(\"flag\", SCE_KEYS_NO_SELONLY)", "label(\"Only Show Selected\")", "description(\"Only include channels relating to selected objects and data\")", "update(NC_SCENE | ND_FRAME)"] },
            PropertyDef { identifier: "wrap_timeline_navigation", kind: "bool", subtype: "", array_dims: "", label: "Wrap Timeline", description: "Wrap the playhead around the playback range when navigating the timeline", sdna: "r.flag", sdna_flag: "SCER_WRAP_TIMELINE_NAVIGATION", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_FRAME"], modifiers: &["animatable(false)", "sdna(\"r.flag\", SCER_WRAP_TIMELINE_NAVIGATION)", "label(\"Wrap Timeline\")", "description(\"Wrap the playhead around the playback range when navigating the timeline\")", "update(NC_SCENE | ND_FRAME)"] },
            PropertyDef { identifier: "use_stamp_note", kind: "string", subtype: "", array_dims: "", label: "Stamp Note", description: "User defined note for the render stamping", sdna: "r.stamp_udata", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_RENDER_OPTIONS"], modifiers: &["sdna(\"r.stamp_udata\")", "label(\"Stamp Note\")", "description(\"User defined note for the render stamping\")", "update(NC_SCENE | ND_RENDER_OPTIONS)"] },
            PropertyDef { identifier: "is_nla_tweakmode", kind: "bool", subtype: "", array_dims: "", label: "NLA Tweak Mode", description: "Whether there is any action referenced by NLA being edited (strictly read-only)", sdna: "flag", sdna_flag: "SCE_NLA_EDIT_ON", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SPACE | ND_SPACE_GRAPH"], modifiers: &["sdna(\"flag\", SCE_NLA_EDIT_ON)", "editable(false)", "label(\"NLA Tweak Mode\")", "description(\"Whether there is any action referenced by NLA being edited (strictly read-only)\")", "update(NC_SPACE | ND_SPACE_GRAPH)"] },
            PropertyDef { identifier: "use_custom_simulation_range", kind: "bool", subtype: "", array_dims: "", label: "Custom Simulation Range", description: "Use a simulation range that is different from the scene range for simulation nodes that don't override the frame range themselves", sdna: "flag", sdna_flag: "SCE_CUSTOM_SIMULATION_RANGE", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE, \"rna_Scene_set_update\""], modifiers: &["sdna(\"flag\", SCE_CUSTOM_SIMULATION_RANGE)", "label(\"Custom Simulation Range\")", "description(\"Use a simulation range that is different from the scene range for \"\n          \"simulation nodes that don't override the frame range themselves\")", "animatable(false)", "update(NC_SCENE, \"rna_Scene_set_update\")"] },
            PropertyDef { identifier: "simulation_frame_start", kind: "int", subtype: "", array_dims: "", label: "Simulation Frame Start", description: "Frame at which simulations start", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE, \"rna_Scene_set_update\""], modifiers: &["label(\"Simulation Frame Start\")", "description(\"Frame at which simulations start\")", "animatable(false)", "update(NC_SCENE, \"rna_Scene_set_update\")"] },
            PropertyDef { identifier: "simulation_frame_end", kind: "int", subtype: "", array_dims: "", label: "Simulation Frame End", description: "Frame at which simulations end", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE, \"rna_Scene_set_update\""], modifiers: &["label(\"Simulation Frame End\")", "description(\"Frame at which simulations end\")", "animatable(false)", "update(NC_SCENE, \"rna_Scene_set_update\")"] },
            PropertyDef { identifier: "sync_mode", kind: "enum", subtype: "", array_dims: "", label: "Sync Mode", description: "How to sync playback", sdna: "", sdna_flag: "", struct_type: "", items: "sync_mode_items", range: (None, None), soft_range: (None, None), default_value: "AUDIO_SYNC", step: None, precision: None, funcs: &["rna_Scene_sync_mode_get", "rna_Scene_sync_mode_set"], updates: &["NC_SCENE"], modifiers: &["funcs(\"rna_Scene_sync_mode_get\", \"rna_Scene_sync_mode_set\")", "items(sync_mode_items)", "default_value(AUDIO_SYNC)", "label(\"Sync Mode\")", "description(\"How to sync playback\")", "update(NC_SCENE)"] },
            PropertyDef { identifier: "playback_loop_mode", kind: "enum", subtype: "", array_dims: "", label: "Loop Mode", description: "What to do when playback reaches the last frame", sdna: "", sdna_flag: "", struct_type: "", items: "playback_loop_mode_items", range: (None, None), soft_range: (None, None), default_value: "SCE_LOOP_MODE_INFINITE", step: None, precision: None, funcs: &[], updates: &["NC_SCENE"], modifiers: &["items(playback_loop_mode_items)", "default_value(SCE_LOOP_MODE_INFINITE)", "label(\"Loop Mode\")", "description(\"What to do when playback reaches the last frame\")", "update(NC_SCENE)"] },
            PropertyDef { identifier: "compositor_effects", kind: "collection", subtype: "", array_dims: "", label: "Scene Effects", description: "Compositor effects for this scene", sdna: "", sdna_flag: "", struct_type: "SceneCompositorEffect", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"SceneCompositorEffect\")", "label(\"Scene Effects\")", "description(\"Compositor effects for this scene\")"] },
            PropertyDef { identifier: "compositing_node_group", kind: "pointer", subtype: "", array_dims: "", label: "Node Tree", description: "Returns and sets the node group of the active scene compositor effect. Creates a new effect if none exists", sdna: "", sdna_flag: "", struct_type: "NodeTree", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_compositing_node_group_get", "rna_Scene_compositing_node_group_set", "nullptr", "rna_Scene_compositing_node_group_poll"], updates: &["\"rna_Scene_compositing_node_group_update\""], modifiers: &["struct_type(\"NodeTree\")", "editable()", "id_refcount()", "overridable_library()", "label(\"Node Tree\")", "description(\"Returns and sets the node group of the active scene compositor \"\n          \"effect. Creates a new effect if none exists\")", "update(\"rna_Scene_compositing_node_group_update\")", "funcs(\"rna_Scene_compositing_node_group_get\",\n             \"rna_Scene_compositing_node_group_set\",\n             nullptr,\n             \"rna_Scene_compositing_node_group_poll\")", "deprecated(\"Use compositor_effects instead.\", 500, 600)"] },
            PropertyDef { identifier: "use_nodes", kind: "bool", subtype: "", array_dims: "", label: "Use Nodes", description: "Enable the compositing node group.", sdna: "use_nodes", sdna_flag: "1", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_use_nodes_get", "rna_Scene_use_nodes_set"], updates: &[], modifiers: &["sdna(\"use_nodes\", 1)", "context_update()", "label(\"Use Nodes\")", "description(\"Enable the compositing node group.\")", "funcs(\"rna_Scene_use_nodes_get\", \"rna_Scene_use_nodes_set\")", "deprecated(\"Unused but kept for compatibility reasons. Setting the property \"\n          \"has no effect, and getting it always returns True. Use #scene.render.use_compositing \"\n          \"to \"\n          \"turn compositing to enable or disable compositing.\",\n          500,\n          600)"] },
            PropertyDef { identifier: "sequence_editor", kind: "pointer", subtype: "", array_dims: "", label: "Sequence Editor", description: "", sdna: "ed", sdna_flag: "", struct_type: "SequenceEditor", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"ed\")", "struct_type(\"SequenceEditor\")", "label(\"Sequence Editor\")"] },
            PropertyDef { identifier: "keying_sets", kind: "collection", subtype: "", array_dims: "", label: "Absolute Keying Sets", description: "Absolute Keying Sets for this Scene", sdna: "keyingsets", sdna_flag: "", struct_type: "KeyingSet", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_KEYINGSET"], modifiers: &["sdna(\"keyingsets\")", "struct_type(\"KeyingSet\")", "label(\"Absolute Keying Sets\")", "description(\"Absolute Keying Sets for this Scene\")", "update(NC_SCENE | ND_KEYINGSET)"] },
            PropertyDef { identifier: "keying_sets_all", kind: "collection", subtype: "", array_dims: "", label: "All Keying Sets", description: "All Keying Sets available for use (Builtins and Absolute Keying Sets for this Scene)", sdna: "", sdna_flag: "", struct_type: "KeyingSet", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_all_keyingsets_begin", "rna_Scene_all_keyingsets_next", "rna_iterator_listbase_end", "rna_iterator_listbase_get"], updates: &["NC_SCENE | ND_KEYINGSET"], modifiers: &["funcs(\"rna_Scene_all_keyingsets_begin\",\n                    \"rna_Scene_all_keyingsets_next\",\n                    \"rna_iterator_listbase_end\",\n                    \"rna_iterator_listbase_get\")", "struct_type(\"KeyingSet\")", "label(\"All Keying Sets\")", "description(\"All Keying Sets available for use (Builtins and Absolute Keying Sets for this \"\n                 \"Scene)\")", "update(NC_SCENE | ND_KEYINGSET)"] },
            PropertyDef { identifier: "rigidbody_world", kind: "pointer", subtype: "", array_dims: "", label: "Rigid Body World", description: "", sdna: "rigidbody_world", sdna_flag: "", struct_type: "RigidBodyWorld", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE, \"rna_Physics_relations_update\""], modifiers: &["sdna(\"rigidbody_world\")", "struct_type(\"RigidBodyWorld\")", "label(\"Rigid Body World\")", "update(NC_SCENE, \"rna_Physics_relations_update\")"] },
            PropertyDef { identifier: "tool_settings", kind: "pointer", subtype: "", array_dims: "", label: "Tool Settings", description: "", sdna: "toolsettings", sdna_flag: "", struct_type: "ToolSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "override_no_comparison()", "sdna(\"toolsettings\")", "struct_type(\"ToolSettings\")", "label(\"Tool Settings\")"] },
            PropertyDef { identifier: "unit_settings", kind: "pointer", subtype: "", array_dims: "", label: "Unit Settings", description: "Unit editing settings", sdna: "unit", sdna_flag: "", struct_type: "UnitSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"unit\")", "struct_type(\"UnitSettings\")", "label(\"Unit Settings\")", "description(\"Unit editing settings\")"] },
            PropertyDef { identifier: "gravity", kind: "float_array", subtype: "PROP_ACCELERATION", array_dims: "3", label: "Gravity", description: "Constant acceleration in a given direction", sdna: "physics_settings.gravity", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (Some(-200.0_f64), Some(200.0_f64)), default_value: "", step: Some(1.0_f64), precision: Some(2_i32), funcs: &[], updates: &["\"rna_Physics_update\""], modifiers: &["sdna(\"physics_settings.gravity\")", "soft_range(-200.0f, 200.0f)", "step(1)", "precision(2)", "label(\"Gravity\")", "description(\"Constant acceleration in a given direction\")", "update(\"rna_Physics_update\")"] },
            PropertyDef { identifier: "use_gravity", kind: "bool", subtype: "", array_dims: "", label: "Global Gravity", description: "Use global gravity for all dynamics", sdna: "physics_settings.flag", sdna_flag: "PHYS_GLOBAL_GRAVITY", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["\"rna_Physics_update\""], modifiers: &["sdna(\"physics_settings.flag\", PHYS_GLOBAL_GRAVITY)", "label(\"Global Gravity\")", "description(\"Use global gravity for all dynamics\")", "update(\"rna_Physics_update\")"] },
            PropertyDef { identifier: "render", kind: "pointer", subtype: "", array_dims: "", label: "Render Data", description: "", sdna: "r", sdna_flag: "", struct_type: "RenderSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"r\")", "struct_type(\"RenderSettings\")", "label(\"Render Data\")"] },
            PropertyDef { identifier: "safe_areas", kind: "pointer", subtype: "", array_dims: "", label: "Safe Areas", description: "", sdna: "safe_areas", sdna_flag: "", struct_type: "DisplaySafeAreas", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"safe_areas\")", "never_null()", "struct_type(\"DisplaySafeAreas\")", "label(\"Safe Areas\")"] },
            PropertyDef { identifier: "timeline_markers", kind: "collection", subtype: "", array_dims: "", label: "Timeline Markers", description: "Markers used in all timelines for the current scene", sdna: "markers", sdna_flag: "", struct_type: "TimelineMarker", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"markers\")", "struct_type(\"TimelineMarker\")", "label(\"Timeline Markers\")", "description(\"Markers used in all timelines for the current scene\")"] },
            PropertyDef { identifier: "transform_orientation_slots", kind: "collection", subtype: "", array_dims: "", label: "Transform Orientation Slots", description: "", sdna: "", sdna_flag: "", struct_type: "TransformOrientationSlot", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_transform_orientation_slots_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get", "rna_Scene_transform_orientation_slots_length"], updates: &[], modifiers: &["funcs(\"rna_Scene_transform_orientation_slots_begin\",\n             \"rna_iterator_array_next\",\n             \"rna_iterator_array_end\",\n             \"rna_iterator_array_get\",\n             \"rna_Scene_transform_orientation_slots_length\")", "struct_type(\"TransformOrientationSlot\")", "label(\"Transform Orientation Slots\")"] },
            PropertyDef { identifier: "cursor", kind: "pointer", subtype: "", array_dims: "", label: "3D Cursor", description: "", sdna: "cursor", sdna_flag: "", struct_type: "View3DCursor", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"cursor\")", "struct_type(\"View3DCursor\")", "label(\"3D Cursor\")"] },
            PropertyDef { identifier: "use_audio", kind: "bool", subtype: "", array_dims: "", label: "Play Audio", description: "Play back of audio from Sequence Editor, otherwise mute audio", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["rna_Scene_use_audio_get", "rna_Scene_use_audio_set"], updates: &["NC_SCENE, \"rna_Scene_use_audio_update\""], modifiers: &["funcs(\"rna_Scene_use_audio_get\", \"rna_Scene_use_audio_set\")", "label(\"Play Audio\")", "description(\"Play back of audio from Sequence Editor, otherwise mute audio\")", "update(NC_SCENE, \"rna_Scene_use_audio_update\")"] },
            PropertyDef { identifier: "use_audio_scrub", kind: "bool", subtype: "", array_dims: "", label: "Audio Scrubbing", description: "Play audio from Sequence Editor while scrubbing", sdna: "audio.flag", sdna_flag: "AUDIO_SCRUB", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE"], modifiers: &["sdna(\"audio.flag\", AUDIO_SCRUB)", "label(\"Audio Scrubbing\")", "description(\"Play audio from Sequence Editor while scrubbing\")", "update(NC_SCENE)"] },
            PropertyDef { identifier: "audio_doppler_speed", kind: "float", subtype: "", array_dims: "", label: "Speed of Sound", description: "Speed of sound for Doppler effect calculation", sdna: "audio.speed_of_sound", sdna_flag: "", struct_type: "", items: "", range: (Some(0.01_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE, \"rna_Scene_listener_update\""], modifiers: &["sdna(\"audio.speed_of_sound\")", "animatable(false)", "range(0.01f, FLT_MAX)", "label(\"Speed of Sound\")", "description(\"Speed of sound for Doppler effect calculation\")", "update(NC_SCENE, \"rna_Scene_listener_update\")"] },
            PropertyDef { identifier: "audio_doppler_factor", kind: "float", subtype: "", array_dims: "", label: "Doppler Factor", description: "Pitch factor for Doppler effect calculation", sdna: "audio.doppler_factor", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(3.4028235e+38_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE, \"rna_Scene_listener_update\""], modifiers: &["sdna(\"audio.doppler_factor\")", "animatable(false)", "range(0.0, FLT_MAX)", "label(\"Doppler Factor\")", "description(\"Pitch factor for Doppler effect calculation\")", "update(NC_SCENE, \"rna_Scene_listener_update\")"] },
            PropertyDef { identifier: "audio_distance_model", kind: "enum", subtype: "", array_dims: "", label: "Distance Model", description: "Distance model for distance attenuation calculation", sdna: "audio.distance_model", sdna_flag: "bitflag", struct_type: "", items: "audio_distance_model_items", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE, \"rna_Scene_listener_update\""], modifiers: &["sdna_bitflag(\"audio.distance_model\")", "animatable(false)", "items(audio_distance_model_items)", "label(\"Distance Model\")", "description(\"Distance model for distance attenuation calculation\")", "update(NC_SCENE, \"rna_Scene_listener_update\")"] },
            PropertyDef { identifier: "audio_volume", kind: "float", subtype: "", array_dims: "", label: "Volume", description: "Audio volume", sdna: "audio.volume", sdna_flag: "", struct_type: "", items: "", range: (Some(0.0_f64), Some(100.0_f64)), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE", "NC_SCENE, \"rna_Scene_volume_update\""], modifiers: &["sdna(\"audio.volume\")", "range(0.0f, 100.0f)", "label(\"Volume\")", "description(\"Audio volume\")", "translation_context(BLT_I18NCONTEXT_ID_SOUND)", "update(NC_SCENE)", "update(NC_SCENE, \"rna_Scene_volume_update\")"] },
            PropertyDef { identifier: "annotation", kind: "pointer", subtype: "", array_dims: "", label: "Annotations", description: "Data-block used for annotations in the 3D view", sdna: "gpd", sdna_flag: "", struct_type: "Annotation", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &["nullptr", "nullptr", "nullptr", "rna_GPencil_datablocks_annotations_poll"], updates: &["NC_GPENCIL | ND_DATA | NA_EDITED"], modifiers: &["sdna(\"gpd\")", "struct_type(\"Annotation\")", "funcs(nullptr, nullptr, nullptr, \"rna_GPencil_datablocks_annotations_poll\")", "editable()", "id_refcount()", "overridable_library()", "label(\"Annotations\")", "description(\"Data-block used for annotations in the 3D view\")", "update(NC_GPENCIL | ND_DATA | NA_EDITED)"] },
            PropertyDef { identifier: "active_clip", kind: "pointer", subtype: "", array_dims: "", label: "Active Movie Clip", description: "Active Movie Clip that can be used by motion tracking constraints or as a camera's background image", sdna: "clip", sdna_flag: "", struct_type: "MovieClip", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &["NC_SCENE | ND_DRAW_RENDER_VIEWPORT"], modifiers: &["sdna(\"clip\")", "editable()", "struct_type(\"MovieClip\")", "label(\"Active Movie Clip\")", "description(\"Active Movie Clip that can be used by motion tracking constraints \"\n          \"or as a camera's background image\")", "update(NC_SCENE | ND_DRAW_RENDER_VIEWPORT)"] },
            PropertyDef { identifier: "view_settings", kind: "pointer", subtype: "", array_dims: "", label: "View Settings", description: "Color management settings applied on image before saving", sdna: "view_settings", sdna_flag: "", struct_type: "ColorManagedViewSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"view_settings\")", "struct_type(\"ColorManagedViewSettings\")", "label(\"View Settings\")", "description(\"Color management settings applied on image before saving\")"] },
            PropertyDef { identifier: "display_settings", kind: "pointer", subtype: "", array_dims: "", label: "Display Settings", description: "Settings of device saved image would be displayed on", sdna: "display_settings", sdna_flag: "", struct_type: "ColorManagedDisplaySettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"display_settings\")", "struct_type(\"ColorManagedDisplaySettings\")", "label(\"Display Settings\")", "description(\"Settings of device saved image would be displayed on\")"] },
            PropertyDef { identifier: "sequencer_colorspace_settings", kind: "pointer", subtype: "", array_dims: "", label: "Sequencer Color Space Settings", description: "Settings of color space sequencer is working in", sdna: "sequencer_colorspace_settings", sdna_flag: "", struct_type: "ColorManagedSequencerColorspaceSettings", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"sequencer_colorspace_settings\")", "struct_type(\"ColorManagedSequencerColorspaceSettings\")", "label(\"Sequencer Color Space Settings\")", "description(\"Settings of color space sequencer is working in\")"] },
            PropertyDef { identifier: "view_layers", kind: "collection", subtype: "", array_dims: "", label: "View Layers", description: "", sdna: "view_layers", sdna_flag: "", struct_type: "ViewLayer", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["sdna(\"view_layers\")", "struct_type(\"ViewLayer\")", "label(\"View Layers\")"] },
            PropertyDef { identifier: "collection", kind: "pointer", subtype: "", array_dims: "", label: "Collection", description: "Scene root collection that owns all the objects and other collections instantiated in the scene", sdna: "master_collection", sdna_flag: "", struct_type: "Collection", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"master_collection\")", "struct_type(\"Collection\")", "no_ownership(false)", "overridable_library()", "label(\"Collection\")", "description(\"Scene root collection that owns all the objects and other collections \"\n          \"instantiated in the scene\")"] },
            PropertyDef { identifier: "display", kind: "pointer", subtype: "", array_dims: "", label: "Scene Display", description: "Scene display settings for 3D viewport", sdna: "display", sdna_flag: "", struct_type: "SceneDisplay", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "sdna(\"display\")", "struct_type(\"SceneDisplay\")", "label(\"Scene Display\")", "description(\"Scene display settings for 3D viewport\")"] },
            PropertyDef { identifier: "eevee", kind: "pointer", subtype: "", array_dims: "", label: "EEVEE", description: "EEVEE settings for the scene", sdna: "", sdna_flag: "", struct_type: "SceneEEVEE", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"SceneEEVEE\")", "label(\"EEVEE\")", "description(\"EEVEE settings for the scene\")"] },
            PropertyDef { identifier: "grease_pencil_settings", kind: "pointer", subtype: "", array_dims: "", label: "Grease Pencil", description: "Grease Pencil settings for the scene", sdna: "", sdna_flag: "", struct_type: "SceneGpencil", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"SceneGpencil\")", "label(\"Grease Pencil\")", "description(\"Grease Pencil settings for the scene\")"] },
            PropertyDef { identifier: "hydra", kind: "pointer", subtype: "", array_dims: "", label: "Hydra", description: "Hydra settings for the scene", sdna: "", sdna_flag: "", struct_type: "SceneHydra", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["never_null()", "struct_type(\"SceneHydra\")", "label(\"Hydra\")", "description(\"Hydra settings for the scene\")"] },
        ],
        functions: &[
            FunctionDef {
                identifier: "update_render_engine", callback: "rna_Scene_update_render_engine", description: "Trigger a render engine update", modifiers: &["use_main()", "no_self()", "description(\"Trigger a render engine update\")"],
                params: &[
                ],
            },
            FunctionDef {
                identifier: "statistics", callback: "rna_Scene_statistics_string_get", description: "", modifiers: &["use_main()", "use_reports()"],
                params: &[
                    PropertyDef { identifier: "view_layer", kind: "pointer", subtype: "", array_dims: "", label: "View Layer", description: "", sdna: "", sdna_flag: "", struct_type: "ViewLayer", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["struct_type(\"ViewLayer\")", "label(\"View Layer\")", "never_null()", "required()"] },
                    PropertyDef { identifier: "statistics", kind: "string", subtype: "", array_dims: "", label: "Statistics", description: "", sdna: "", sdna_flag: "", struct_type: "", items: "", range: (None, None), soft_range: (None, None), default_value: "", step: None, precision: None, funcs: &[], updates: &[], modifiers: &["label(\"Statistics\")", "function_return()"] },
                ],
            },
        ],
    },
];

// ---- Definition lookup ----

pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Resolve an enum table by the name used in `.items(...)`, following the
/// span aliases. Tables owned by other files return `None`.
/// `rna_enum_snap_element_individual_items` is the last two entries of
/// the snap-element table, as in the original.
pub fn enum_table(name: &str) -> Option<&'static [EnumItem]> {
    if let Some((_, items)) = ENUM_TABLES.iter().find(|(n, _)| *n == name) {
        return Some(items);
    }
    let alias = ENUM_ALIASES.iter().find(|(n, _)| *n == name)?.1;
    if let Some(base) = alias.strip_suffix("[last2]") {
        let items = enum_table(base)?;
        return Some(&items[items.len().saturating_sub(2)..]);
    }
    enum_table(alias)
}

pub fn enum_item_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items
        .iter()
        .find(|i| !i.is_separator() && i.identifier == identifier)
}

pub fn enum_item_by_value<'a>(items: &'a [EnumItem], value: i64) -> Option<&'a EnumItem> {
    items.iter().find(|i| !i.is_separator() && i.value == value)
}

/// Whether `value` is a legal setting for an enum property: exact match
/// for plain enums, any combination of known bits for flag enums.
pub fn enum_value_is_valid(items: &[EnumItem], value: i64, is_flag: bool) -> bool {
    if is_flag {
        let known: i64 = items.iter().filter(|i| !i.is_separator()).fold(0, |a, i| a | i.value);
        value & !known == 0
    } else {
        enum_item_by_value(items, value).is_some()
    }
}

// ---- DNA constants used by the runtime accessors (verified in headers) ----

pub const MAXFRAME: i32 = 1_048_574;
pub const MINFRAME: i32 = 0;
pub const MINAFRAME: i32 = -1_048_574;
pub const SCER_PRV_RANGE: i32 = 1 << 0;
pub const SCE_FRAME_DROP: i32 = 1 << 3;
pub const AUDIO_MUTE: i32 = 1 << 0;
pub const AUDIO_SYNC: i32 = 1 << 1;
pub const FFMPEG_LOSSLESS_OUTPUT: i32 = 1 << 2;
pub const SCE_VIEWS_FORMAT_STEREO_3D: i32 = 0;
pub const SCE_VIEWS_FORMAT_MULTIVIEW: i32 = 1;
pub const NTREE_COMPOSIT: i32 = 1;
pub const SELECT: i32 = 1;
pub const V3D_ORIENT_CUSTOM: i32 = 1024;
pub const SCE_ORIENT_DEFAULT: usize = 0;
pub const ORIENTATION_SLOT_COUNT: usize = 4;
pub const STEREO_LEFT_NAME: &str = "left";
pub const STEREO_RIGHT_NAME: &str = "right";

pub const GP_SCULPT_MASK_POINT: i32 = 1 << 0;
pub const GP_SCULPT_MASK_STROKE: i32 = 1 << 1;
pub const GP_SCULPT_MASK_SEGMENT: i32 = 1 << 2;
pub const GP_VERTEX_MASK_POINT: i32 = 1 << 0;
pub const GP_VERTEX_MASK_STROKE: i32 = 1 << 1;
pub const GP_VERTEX_MASK_SEGMENT: i32 = 1 << 2;

/// Escape a name for embedding in an RNA path string, as `BLI_str_escape`
/// does for quotes and backslashes.
pub fn escape_rna_path_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

// ---- Local stand-in DNA models ----

#[derive(Clone, Debug, Default)]
pub struct ToolSettingsModel {
    pub snap_mode: i32,
    pub snap_uv_mode: i32,
    pub gpencil_selectmode_sculpt: i32,
    pub gpencil_selectmode_vertex: i32,
    pub selectmode: i32,
    pub events: Vec<String>,
}

impl ToolSettingsModel {
    /// Snap mode setters ignore a zero value (the "no snap" sentinel is
    /// not stored).
    pub fn snap_mode_get(&self) -> i32 {
        self.snap_mode
    }
    pub fn snap_mode_set(&mut self, value: i32) {
        if value != 0 {
            self.snap_mode = value;
        }
    }
    pub fn snap_uv_mode_set(&mut self, value: i32) {
        if value != 0 {
            self.snap_uv_mode = value;
        }
    }
    /// Each grease-pencil mask-mode update clears the other two modes so
    /// exactly the chosen one can remain, then re-syncs the selection
    /// domain when the active object is a grease pencil.
    pub fn gpencil_mask_update(&mut self, mode: MaskMode, active_is_grease_pencil: bool) {
        let (field, keep) = match mode {
            MaskMode::SculptPoint => (&mut self.gpencil_selectmode_sculpt, GP_SCULPT_MASK_POINT),
            MaskMode::SculptStroke => (&mut self.gpencil_selectmode_sculpt, GP_SCULPT_MASK_STROKE),
            MaskMode::SculptSegment => {
                (&mut self.gpencil_selectmode_sculpt, GP_SCULPT_MASK_SEGMENT)
            }
            MaskMode::VertexPoint => (&mut self.gpencil_selectmode_vertex, GP_VERTEX_MASK_POINT),
            MaskMode::VertexStroke => (&mut self.gpencil_selectmode_vertex, GP_VERTEX_MASK_STROKE),
            MaskMode::VertexSegment => {
                (&mut self.gpencil_selectmode_vertex, GP_VERTEX_MASK_SEGMENT)
            }
        };
        let all = GP_SCULPT_MASK_POINT | GP_SCULPT_MASK_STROKE | GP_SCULPT_MASK_SEGMENT;
        *field &= !(all & !keep);
        if active_is_grease_pencil {
            self.events.push("ensure_selection_domain".to_string());
        }
    }
    /// Edit-mesh select mode: an all-off triple is rejected; otherwise
    /// the combined bitmask replaces the stored mode. Returns whether
    /// the mode changed hands (the original then syncs workspaces).
    pub fn editmesh_select_mode_set(&mut self, value: [bool; 3], vert: i32, edge: i32, face: i32) -> bool {
        let mode = (if value[0] { vert } else { 0 })
            | (if value[1] { edge } else { 0 })
            | (if value[2] { face } else { 0 });
        if mode != 0 {
            self.selectmode = mode;
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskMode {
    SculptPoint,
    SculptStroke,
    SculptSegment,
    VertexPoint,
    VertexStroke,
    VertexSegment,
}

#[derive(Clone, Debug)]
pub struct TimeMarker {
    pub name: String,
    pub frame: i32,
    pub flag: i32,
    pub camera: Option<String>,
}

#[derive(Clone, Debug)]
pub struct RenderView {
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct CompositorEffect {
    pub name: String,
    pub node_group: Option<String>,
    pub is_active: bool,
    pub enabled_preview: bool,
}

#[derive(Clone, Debug, Default)]
pub struct OrientationSlot {
    pub flag: i32,
    /// Stored orientation type for built-in orientations.
    pub slot_type: i32,
    /// Index into the scene's custom orientations, when custom.
    pub index_custom: i32,
}

/// Stand-in for the parts of `Scene`/`RenderData`/`ImageFormatData` the
/// runtime accessors in this file touch.
#[derive(Clone, Debug)]
pub struct SceneModel {
    pub name: String,
    pub cfra: i32,
    pub subframe: f32,
    pub sfra: i32,
    pub efra: i32,
    pub psfra: i32,
    pub pefra: i32,
    pub render_flag: i32,
    pub framapto: i32,
    pub images: i32,
    pub framelen: f32,
    /// Time-remapping ratio used by `frame_current_final`.
    pub framapto_ratio: f32,
    pub flag: i32,
    pub audio_flag: i32,
    pub background_set: Option<String>,
    pub markers: Vec<TimeMarker>,
    pub keyingsets: Vec<String>,
    pub active_keyingset: i32,
    pub views: Vec<RenderView>,
    pub actview: i32,
    pub views_format: i32,
    pub engine: String,
    pub ffmpeg_flags: i32,
    pub view_layers: Vec<String>,
    pub compositor_effects: Vec<CompositorEffect>,
    pub orientation_slots: [OrientationSlot; ORIENTATION_SLOT_COUNT],
    pub custom_orientations: Vec<String>,
    pub events: Vec<String>,
}

impl Default for SceneModel {
    fn default() -> Self {
        SceneModel {
            name: String::new(),
            cfra: 1,
            subframe: 0.0,
            sfra: 1,
            efra: 250,
            psfra: 0,
            pefra: 0,
            render_flag: 0,
            framapto: 100,
            images: 100,
            framelen: 1.0,
            framapto_ratio: 1.0,
            flag: 0,
            audio_flag: AUDIO_SYNC,
            background_set: None,
            markers: Vec::new(),
            keyingsets: Vec::new(),
            active_keyingset: 0,
            views: Vec::new(),
            actview: 0,
            views_format: SCE_VIEWS_FORMAT_STEREO_3D,
            engine: String::new(),
            ffmpeg_flags: 0,
            view_layers: Vec::new(),
            compositor_effects: Vec::new(),
            orientation_slots: Default::default(),
            custom_orientations: Vec::new(),
            events: Vec::new(),
        }
    }
}

fn clamp_frame(value: i32, lo: i32) -> i32 {
    value.clamp(lo, MAXFRAME)
}

impl SceneModel {
    fn tag(&mut self, event: &str) {
        self.events.push(event.to_string());
    }

    // -- frame accessors --
    pub fn frame_current_set(&mut self, value: i32) {
        self.cfra = clamp_frame(value, MINAFRAME);
    }
    pub fn frame_float_get(&self) -> f32 {
        self.cfra as f32 + self.subframe
    }
    pub fn frame_float_set(&mut self, value: f32) {
        let value = value.clamp(MINAFRAME as f32, MAXFRAME as f32);
        self.cfra = value as i32;
        self.subframe = value - self.cfra as f32;
    }
    /// Current frame with time remapping applied.
    pub fn frame_current_final_get(&self) -> f32 {
        self.cfra as f32 * self.framapto_ratio
    }
    pub fn start_frame_set(&mut self, value: i32) {
        let value = clamp_frame(value, MINFRAME);
        self.sfra = value;
        if value > self.efra {
            self.efra = value.min(MAXFRAME);
        }
    }
    pub fn end_frame_set(&mut self, value: i32) {
        let value = clamp_frame(value, MINFRAME);
        self.efra = value;
        if self.sfra > value {
            self.sfra = value.max(MINFRAME);
        }
    }
    pub fn use_preview_range_set(&mut self, value: bool) {
        if value {
            if self.psfra == self.pefra && self.psfra == 0 {
                self.psfra = self.sfra;
                self.pefra = self.efra;
            }
            self.render_flag |= SCER_PRV_RANGE;
        } else {
            self.render_flag &= !SCER_PRV_RANGE;
        }
    }
    pub fn preview_range_start_frame_set(&mut self, value: i32) {
        if self.render_flag & SCER_PRV_RANGE == 0 {
            self.pefra = self.efra;
        }
        let value = clamp_frame(value, MINAFRAME);
        self.psfra = value;
        if value > self.pefra {
            self.pefra = value.min(MAXFRAME);
        }
    }
    pub fn preview_range_end_frame_set(&mut self, value: i32) {
        if self.render_flag & SCER_PRV_RANGE == 0 {
            self.psfra = self.sfra;
        }
        let value = clamp_frame(value, MINAFRAME);
        self.pefra = value;
        if self.psfra > value {
            self.psfra = value.max(MINAFRAME);
        }
    }
    pub fn show_subframe_update(&mut self) {
        self.subframe = 0.0;
    }
    pub fn framelen_update(&mut self) {
        self.framelen = self.framapto as f32 / self.images as f32;
        self.tag("ID_RECALC_AUDIO_VOLUME|ID_RECALC_SEQUENCER_STRIPS");
    }
    pub fn frame_update(&mut self) {
        self.tag("ID_RECALC_FRAME_CHANGE");
        self.tag("NC_SCENE|ND_FRAME");
    }
    pub fn fps_update(&mut self) {
        self.tag("ID_RECALC_AUDIO_FPS|ID_RECALC_SEQUENCER_STRIPS");
        self.tag("seq::sound_update_length");
        self.tag("scene_simulation_states_reset");
    }

    // -- background set: refuse cycles --
    /// `chain` maps scene name to its background-set name. The set is
    /// rejected when following it would loop back to this scene or form
    /// a two-scene cycle, matching the original walk.
    pub fn background_set_set(
        &mut self,
        set: Option<&str>,
        chain: &dyn Fn(&str) -> Option<String>,
    ) -> bool {
        let mut nested = set.map(|s| s.to_string());
        while let Some(current) = nested.clone() {
            if current == self.name {
                return false;
            }
            let next = chain(&current);
            if next.as_deref() == set {
                return false;
            }
            nested = next;
        }
        self.background_set = set.map(|s| s.to_string());
        true
    }
    pub fn background_set_update(&mut self) {
        self.tag("DEG_relations_tag_update");
        self.tag("ID_RECALC_BASE_FLAGS");
        if self.background_set.is_some() {
            self.tag("ID_RECALC_BASE_FLAGS(set)");
        }
    }

    // -- audio / sync --
    pub fn use_audio_get(&self) -> bool {
        self.audio_flag & AUDIO_MUTE == 0
    }
    pub fn use_audio_set(&mut self, value: bool) {
        if value {
            self.audio_flag &= !AUDIO_MUTE;
        } else {
            self.audio_flag |= AUDIO_MUTE;
        }
    }
    pub fn sync_mode_get(&self) -> i32 {
        if self.audio_flag & AUDIO_SYNC != 0 {
            AUDIO_SYNC
        } else {
            self.flag & SCE_FRAME_DROP
        }
    }
    pub fn sync_mode_set(&mut self, value: i32) {
        if value == AUDIO_SYNC {
            self.audio_flag |= AUDIO_SYNC;
        } else if value == SCE_FRAME_DROP {
            self.audio_flag &= !AUDIO_SYNC;
            self.flag |= SCE_FRAME_DROP;
        } else {
            self.audio_flag &= !AUDIO_SYNC;
            self.flag &= !SCE_FRAME_DROP;
        }
    }
    /// Deprecated `use_nodes`: always reads true, writes are ignored.
    pub fn use_nodes_get(&self) -> bool {
        true
    }
    pub fn use_nodes_set(&mut self, _value: bool) {}

    // -- keying sets --
    /// UI index is offset by one because zero means "none".
    pub fn active_keying_set_index_get(&self) -> i32 {
        self.active_keyingset - 1
    }
    pub fn active_keying_set_index_set(&mut self, value: i32) {
        self.active_keyingset = value + 1;
    }
    /// Add a keying set and make it active; duplicate ids fail.
    pub fn keying_set_new(&mut self, idname: &str) -> Result<usize, String> {
        if self.keyingsets.iter().any(|k| k == idname) {
            return Err("Keying set could not be added".to_string());
        }
        self.keyingsets.push(idname.to_string());
        self.active_keyingset = self.keyingsets.len() as i32;
        Ok(self.keyingsets.len() - 1)
    }
    /// `keying_sets_all` iteration: scene sets first, then builtins.
    pub fn all_keyingsets<'a>(&'a self, builtins: &'a [String]) -> Vec<&'a str> {
        self.keyingsets
            .iter()
            .chain(builtins.iter())
            .map(|s| s.as_str())
            .collect()
    }

    // -- timeline markers --
    pub fn timeline_add(&mut self, name: &str, frame: i32) -> usize {
        self.markers.push(TimeMarker {
            name: name.to_string(),
            frame,
            flag: SELECT,
            camera: None,
        });
        self.tag("NC_SCENE|ND_MARKERS");
        self.tag("NC_ANIMATION|ND_MARKERS");
        self.markers.len() - 1
    }
    pub fn timeline_remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.markers.len() {
            return Err(format!(
                "Timeline marker not found in scene '{}'",
                self.name
            ));
        }
        let marker = self.markers.remove(index);
        if marker.camera.is_some() {
            self.tag("ID_RECALC_AUDIO_LISTENER");
        }
        self.tag("NC_SCENE|ND_MARKERS");
        self.tag("NC_ANIMATION|ND_MARKERS");
        Ok(())
    }
    pub fn timeline_clear(&mut self) {
        let had_camera = self.markers.iter().any(|m| m.camera.is_some());
        self.markers.clear();
        if had_camera {
            self.tag("ID_RECALC_AUDIO_LISTENER");
        }
        self.tag("NC_SCENE|ND_MARKERS");
        self.tag("NC_ANIMATION|ND_MARKERS");
    }

    // -- render views --
    pub fn render_view_new(&mut self, name: &str) -> usize {
        self.views.push(RenderView {
            name: unique_name(&self.views.iter().map(|v| v.name.clone()).collect::<Vec<_>>(), name),
        });
        self.tag("NC_SCENE|ND_RENDER_OPTIONS");
        self.views.len() - 1
    }
    pub fn render_view_remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.views.len() {
            return Err(format!(
                "Render view could not be removed from scene '{}'",
                self.name
            ));
        }
        self.views.remove(index);
        self.tag("NC_SCENE|ND_RENDER_OPTIONS");
        Ok(())
    }
    pub fn active_view_index_get(&self) -> i32 {
        self.actview
    }
    pub fn active_view_index_set(&mut self, value: i32) {
        self.actview = value;
    }
    pub fn active_view_index_range(&self) -> (i32, i32) {
        (0, (self.views.len() as i32 - 1).max(0))
    }
    pub fn active_view_get(&self) -> Option<&RenderView> {
        self.views.get(self.actview as usize)
    }
    pub fn active_view_set(&mut self, index: usize) {
        if index < self.views.len() {
            self.actview = index as i32;
        }
    }
    /// Switching from multi-view to stereo 3D clamps the active view to
    /// the stereo pair.
    pub fn views_format_set(&mut self, value: i32) {
        if self.views_format == SCE_VIEWS_FORMAT_MULTIVIEW
            && value == SCE_VIEWS_FORMAT_STEREO_3D
            && self.actview > 1
        {
            self.actview = 1;
        }
        self.views_format = value;
    }
    pub fn render_view_name_set(&mut self, index: usize, name: &str) {
        if index >= self.views.len() {
            return;
        }
        let others: Vec<String> = self
            .views
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, v)| v.name.clone())
            .collect();
        self.views[index].name = unique_name(&others, name);
    }
    pub fn render_view_path(&self, index: usize) -> Option<String> {
        self.views
            .get(index)
            .map(|v| format!("render.views[\"{}\"]", escape_rna_path_name(&v.name)))
    }

    // -- render engine (registry supplied by the caller) --
    pub fn engine_get(&self, registry: &[(&str, &str)]) -> i32 {
        registry
            .iter()
            .position(|(idname, _)| *idname == self.engine)
            .map(|i| i as i32)
            .unwrap_or(0)
    }
    pub fn engine_set(&mut self, registry: &[(&str, &str)], value: i32) {
        if let Some((idname, _)) = registry.get(value as usize) {
            self.engine = idname.to_string();
            self.tag("ID_RECALC_SYNC_TO_EVAL");
        }
    }
    pub fn multiple_engines_get(registry: &[(&str, &str)]) -> bool {
        registry.len() > 1
    }

    pub fn lossless_output_set(&mut self, value: bool) {
        if value {
            self.ffmpeg_flags |= FFMPEG_LOSSLESS_OUTPUT;
        } else {
            self.ffmpeg_flags &= !FFMPEG_LOSSLESS_OUTPUT;
        }
    }

    /// Statistics function: the view layer must belong to the scene.
    pub fn statistics(&self, view_layer: &str, body: &str) -> Result<String, String> {
        if !self.view_layers.iter().any(|v| v == view_layer) {
            return Err(format!(
                "View Layer '{}' not found in scene '{}'",
                view_layer, self.name
            ));
        }
        Ok(body.to_string())
    }

    // -- transform orientation slots --
    /// Non-default slots report the fake `DEFAULT` value (-1) while
    /// their use flag is off.
    pub fn orientation_slot_type_get(&self, slot: usize) -> i32 {
        let s = &self.orientation_slots[slot];
        if slot != SCE_ORIENT_DEFAULT && s.flag & SELECT == 0 {
            return -1;
        }
        if s.slot_type >= V3D_ORIENT_CUSTOM {
            V3D_ORIENT_CUSTOM + s.index_custom
        } else {
            s.slot_type
        }
    }
    pub fn orientation_slot_type_set(&mut self, slot: usize, value: i32) {
        if slot != SCE_ORIENT_DEFAULT {
            if value == -1 {
                self.orientation_slots[slot].flag &= !SELECT;
                return;
            }
            self.orientation_slots[slot].flag |= SELECT;
        }
        if value >= V3D_ORIENT_CUSTOM {
            self.orientation_slots[slot].slot_type = V3D_ORIENT_CUSTOM;
            self.orientation_slots[slot].index_custom = value - V3D_ORIENT_CUSTOM;
        } else {
            self.orientation_slots[slot].slot_type = value;
        }
    }
    /// Custom orientation bound to a slot, if it is in custom range.
    pub fn orientation_slot_custom(&self, slot: usize) -> Option<&str> {
        let s = &self.orientation_slots[slot];
        if s.slot_type < V3D_ORIENT_CUSTOM {
            None
        } else {
            self.custom_orientations
                .get(s.index_custom as usize)
                .map(|n| n.as_str())
        }
    }
    pub fn orientation_slot_path(slot: usize) -> String {
        format!("transform_orientation_slots[{slot}]")
    }
    /// Item list for the orientation enum: optional DEFAULT entry,
    /// built-ins, then custom orientations numbered from
    /// `V3D_ORIENT_CUSTOM`.
    pub fn orientation_items(&self, include_default: bool) -> Vec<EnumItem> {
        let mut items = Vec::new();
        if include_default {
            items.push(EnumItem {
                value: -1,
                value_expr: "V3D_ORIENT_DEFAULT",
                identifier: "DEFAULT",
                icon: "ICON_OBJECT_ORIGIN",
                name: "Default",
                description: "Use the scene orientation",
            });
            items.push(EnumItem {
                value: 0,
                value_expr: "RNA_ENUM_ITEM_SEPR",
                identifier: "",
                icon: "",
                name: "",
                description: "",
            });
        }
        if let Some(builtins) = enum_table("rna_enum_transform_orientation_items") {
            items.extend_from_slice(builtins);
        }
        if !self.custom_orientations.is_empty() {
            items.push(EnumItem {
                value: 0,
                value_expr: "RNA_ENUM_ITEM_SEPR",
                identifier: "",
                icon: "",
                name: "",
                description: "",
            });
            for (i, name) in self.custom_orientations.iter().enumerate() {
                // Identifier/name borrow from the model, so leak-free
                // storage is impossible in EnumItem; encode the index
                // in the value and leave text to the caller via
                // `custom_orientations`. The original points at the
                // DNA name directly.
                let _ = name;
                items.push(EnumItem {
                    value: (V3D_ORIENT_CUSTOM + i as i32) as i64,
                    value_expr: "custom",
                    identifier: "",
                    icon: "",
                    name: "",
                    description: "",
                });
            }
        }
        items
    }

    // -- compositor effects --
    pub fn compositor_effect_new(&mut self, name: &str) -> usize {
        let unique = unique_name(
            &self
                .compositor_effects
                .iter()
                .map(|e| e.name.clone())
                .collect::<Vec<_>>(),
            name,
        );
        let was_empty = self.compositor_effects.is_empty();
        self.compositor_effects.push(CompositorEffect {
            name: unique,
            node_group: None,
            is_active: was_empty,
            enabled_preview: true,
        });
        self.tag("NC_SCENE|ND_COMPO_RESULT");
        self.compositor_effects.len() - 1
    }
    pub fn compositor_effect_remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.compositor_effects.len() {
            return Err("Effect was not found in the stack".to_string());
        }
        let was_active = self.compositor_effects[index].is_active;
        self.compositor_effects.remove(index);
        if was_active {
            if let Some(first) = self.compositor_effects.first_mut() {
                first.is_active = true;
            }
        }
        self.tag("DEG_relations_tag_update");
        self.tag("ID_RECALC_COMPOSITOR");
        self.tag("NC_SCENE|ND_COMPO_RESULT");
        Ok(())
    }
    pub fn compositor_effects_clear(&mut self) {
        self.compositor_effects.clear();
        self.tag("DEG_relations_tag_update");
        self.tag("ID_RECALC_COMPOSITOR");
        self.tag("NC_SCENE|ND_COMPO_RESULT");
    }
    pub fn compositor_effect_active(&self) -> Option<usize> {
        self.compositor_effects.iter().position(|e| e.is_active)
    }
    pub fn compositor_effect_set_active(&mut self, index: usize) {
        for (i, e) in self.compositor_effects.iter_mut().enumerate() {
            e.is_active = i == index;
        }
        if self
            .compositor_effects
            .get(index)
            .map(|e| e.enabled_preview)
            .unwrap_or(false)
        {
            self.tag("ID_RECALC_COMPOSITOR");
            self.tag("NC_SCENE|ND_COMPO_RESULT");
        }
    }
    /// Setting an effect inactive is a no-op: one effect is always
    /// active.
    pub fn compositor_effect_is_active_set(&mut self, index: usize, is_active: bool) {
        if is_active {
            self.compositor_effect_set_active(index);
        }
    }
    pub fn compositor_effect_name_set(&mut self, index: usize, name: &str) {
        if index >= self.compositor_effects.len() {
            return;
        }
        let others: Vec<String> = self
            .compositor_effects
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, e)| e.name.clone())
            .collect();
        self.compositor_effects[index].name = unique_name(&others, name);
        self.tag("NC_SCENE|ND_COMPO_RESULT");
    }
    pub fn compositor_effect_path(&self, index: usize) -> Option<String> {
        self.compositor_effects
            .get(index)
            .map(|e| format!("compositor_effects[\"{}\"]", escape_rna_path_name(&e.name)))
    }
    /// Deprecated scene-level node group: reads/writes the active
    /// effect's group, creating an effect when none exists. Non-
    /// compositing trees are rejected.
    pub fn compositing_node_group_get(&self) -> Option<&str> {
        let idx = self.compositor_effect_active()?;
        self.compositor_effects[idx].node_group.as_deref()
    }
    pub fn compositing_node_group_set(
        &mut self,
        group: Option<(&str, i32)>,
    ) -> Result<(), String> {
        if let Some((name, tree_type)) = group {
            if tree_type != NTREE_COMPOSIT {
                return Err(format!("Node tree '{name}' is not a compositing node group."));
            }
        }
        let idx = match self.compositor_effect_active() {
            Some(i) => i,
            None => self.compositor_effect_new("Scene Effect"),
        };
        self.compositor_effects[idx].node_group = group.map(|(n, _)| n.to_string());
        Ok(())
    }
}

/// `BLI_uniquename` behaviour: append `.001`, `.002`, ... until free.
pub fn unique_name(existing: &[String], name: &str) -> String {
    if !existing.iter().any(|n| n == name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !existing.iter().any(|n| n == &candidate) {
            return candidate;
        }
    }
    name.to_string()
}

/// Poll for assigning a node tree as a compositor effect group: must be
/// a compositing tree, and asset traits (when present) must mark it as
/// a scene effect.
pub fn compositor_effect_node_group_poll(tree_type: i32, asset_flag: Option<i32>, scene_effect_flag: i32) -> bool {
    if tree_type != NTREE_COMPOSIT {
        return false;
    }
    match asset_flag {
        Some(flag) => flag & scene_effect_flag != 0,
        None => true,
    }
}

// ---- Image format settings ----

#[derive(Clone, Debug, Default)]
pub struct ImageFormatModel {
    pub media_type: i32,
    pub imtype: i32,
    pub depth: i32,
    pub color_management: i32,
    pub events: Vec<String>,
}

pub const MEDIA_TYPE_IMAGE: i32 = 0;
pub const MEDIA_TYPE_MULTI_LAYER_IMAGE: i32 = 1;
pub const MEDIA_TYPE_VIDEO: i32 = 2;

/// Media types offered depend on whether the owner is a scene (video
/// allowed) or another data-block.
pub fn media_type_items(owner_is_scene: bool) -> &'static [EnumItem] {
    if owner_is_scene {
        enum_table("rna_enum_media_type_all_items").unwrap_or(&[])
    } else {
        enum_table("rna_enum_media_type_image_items").unwrap_or(&[])
    }
}

/// File formats offered for the current media type. Values are the
/// `R_IMF_IMTYPE_*` codes from the tables.
pub fn file_format_items(media_type: i32, with_ffmpeg: bool) -> &'static [EnumItem] {
    match media_type {
        MEDIA_TYPE_IMAGE => enum_table("image_type_items").unwrap_or(&[]),
        MEDIA_TYPE_MULTI_LAYER_IMAGE => {
            enum_table("multi_layer_image_type_items").unwrap_or(&[])
        }
        MEDIA_TYPE_VIDEO => {
            if with_ffmpeg {
                enum_table("video_image_type_items").unwrap_or(&[])
            } else {
                &[]
            }
        }
        _ => enum_table("rna_enum_image_type_all_items").unwrap_or(&[]),
    }
}

/// Color-mode items filtered by the channel flags the format supports;
/// render output always also offers BW. Flag bits are the
/// `IMA_CHAN_FLAG_*` values passed in by the caller.
pub fn color_mode_items(chan_flag: i32, bw: i32, bw_a: i32, rgb: i32, rgba: i32) -> Vec<EnumItem> {
    let all = enum_table("rna_enum_image_color_mode_items").unwrap_or(&[]);
    if chan_flag == (bw | bw_a | rgb | rgba) {
        return all.to_vec();
    }
    let mut out = Vec::new();
    // Table order is BW, BW_A, RGB, RGBA.
    for (flag, idx) in [(bw, 0), (bw_a, 1), (rgb, 2), (rgba, 3)] {
        if chan_flag & flag != 0 {
            if let Some(item) = all.get(idx) {
                out.push(*item);
            }
        }
    }
    out
}

/// Color-depth items filtered by valid depth bits, relabelled as float
/// depths for float formats (EXR/HDR family).
pub fn color_depth_items(
    depth_ok: i32,
    depth_bits: [i32; 5],
    is_float_format: bool,
    is_exr: bool,
) -> Vec<EnumItem> {
    let all = enum_table("rna_enum_image_color_depth_items").unwrap_or(&[]);
    let mut out = Vec::new();
    for (i, bit) in depth_bits.iter().enumerate() {
        if depth_ok & bit == 0 {
            continue;
        }
        let Some(item) = all.get(i) else { continue };
        let mut item = *item;
        if is_float_format && i == 3 {
            item.name = "Float (Half)";
            if is_exr {
                item.description =
                    "16-bit color channels. Data passes like Depth will still be saved using full 32-bit precision.";
            }
        }
        if is_float_format && i == 4 {
            item.name = "Float (Full)";
        }
        out.push(item);
    }
    out
}

/// Views-format items depend on the image type (EXR variants get the
/// restricted lists).
pub fn views_format_items(imtype: i32, openexr: i32, multilayer: i32) -> &'static [EnumItem] {
    if imtype == openexr {
        enum_table("rna_enum_views_format_multiview_items").unwrap_or(&[])
    } else if imtype == multilayer {
        enum_table("rna_enum_views_format_multilayer_items").unwrap_or(&[])
    } else {
        enum_table("rna_enum_views_format_items").unwrap_or(&[])
    }
}

/// EXR codecs: B44/B44A are only defined for 16-bit half float.
pub fn exr_codec_items(depth: i32, b44: i64, b44a: i64) -> Vec<EnumItem> {
    let all = enum_table("rna_enum_exr_codec_items").unwrap_or(&[]);
    if depth == 16 {
        return all.to_vec();
    }
    all.iter()
        .filter(|i| i.value != b44 && i.value != b44a)
        .copied()
        .collect()
}

impl ImageFormatModel {
    /// Switching to per-format color-management override copies the
    /// scene settings in (recorded as an event here).
    pub fn color_management_set(&mut self, value: i32, override_value: i32, owner_is_scene: bool) {
        if self.color_management != value {
            self.color_management = value;
            if value == override_value && owner_is_scene {
                self.events
                    .push("copy_color_management_from_scene".to_string());
            }
        }
    }
}

/// FFmpeg codec update: codecs without CRF support fall back to
/// constant-bitrate mode, and an invalid color depth is reset to the
/// first valid one. Returns the corrected depth when it changed.
pub fn ffmpeg_codec_update(
    constant_rate_factor: &mut i32,
    codec_supports_crf: bool,
    crf_none: i32,
    depth: i32,
    valid_depths: i32,
    first_valid_depth: i32,
) -> Option<i32> {
    if !codec_supports_crf {
        *constant_rate_factor = crf_none;
    }
    if depth & valid_depths == 0 {
        Some(first_valid_depth)
    } else {
        None
    }
}

/// Unit-system update: no system means adaptive length/mass units,
/// otherwise the base unit of each type for the chosen system.
pub fn unit_system_update(
    system_is_none: bool,
    adaptive: i32,
    base_length: i32,
    base_mass: i32,
) -> (i32, i32) {
    if system_is_none {
        (adaptive, adaptive)
    } else {
        (base_length, base_mass)
    }
}

// ---- View layer AOV / lightgroup / freestyle collections ----

/// Generic active-index accessors shared by AOVs, lightgroups and
/// freestyle linesets: range is `0..=count-1` (clamped at zero), get
/// finds the active entry, set selects by index (out of range clears).
pub fn active_index_range(count: usize) -> (i32, i32) {
    (0, (count as i32 - 1).max(0))
}
pub fn active_index_get(active: Option<usize>) -> i32 {
    active.map(|i| i as i32).unwrap_or(-1)
}
pub fn active_index_set(count: usize, value: i32) -> Option<usize> {
    if value >= 0 && (value as usize) < count {
        Some(value as usize)
    } else {
        None
    }
}

/// Move a view layer within the scene list; same-index is a no-op and
/// out-of-range indices are an error.
pub fn view_layer_move(layers: &mut Vec<String>, from: usize, to: usize) -> Result<(), String> {
    if from == to {
        return Ok(());
    }
    if from >= layers.len() || to >= layers.len() {
        return Err(format!(
            "Could not move layer from index '{from}' to '{to}'"
        ));
    }
    let layer = layers.remove(from);
    layers.insert(to, layer);
    Ok(())
}

// ---- 3D cursor ----

#[derive(Clone, Debug)]
pub struct View3DCursorModel {
    pub location: [f32; 3],
    pub rotation_quaternion: [f32; 4],
    pub rotation_euler: [f32; 3],
    pub rotation_axis: [f32; 3],
    pub rotation_angle: f32,
    pub rotation_mode: i32,
}

impl Default for View3DCursorModel {
    fn default() -> Self {
        View3DCursorModel {
            location: [0.0; 3],
            rotation_quaternion: [1.0, 0.0, 0.0, 0.0],
            rotation_euler: [0.0; 3],
            rotation_axis: [0.0, 0.0, 1.0],
            rotation_angle: 0.0,
            rotation_mode: 0,
        }
    }
}

fn quat_normalize(q: [f32; 4]) -> [f32; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    }
}

fn quat_to_axis_angle(q: [f32; 4]) -> (f32, [f32; 3]) {
    let q = quat_normalize(q);
    let angle = 2.0 * q[0].clamp(-1.0, 1.0).acos();
    let s = (1.0 - q[0] * q[0]).sqrt();
    if s < 1e-6 {
        (angle, [0.0, 0.0, 1.0])
    } else {
        (angle, [q[1] / s, q[2] / s, q[3] / s])
    }
}

fn axis_angle_to_quat(angle: f32, axis: [f32; 3]) -> [f32; 4] {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let half = angle * 0.5;
    let s = half.sin() / len;
    [half.cos(), axis[0] * s, axis[1] * s, axis[2] * s]
}

fn euler_xyz_to_quat(e: [f32; 3]) -> [f32; 4] {
    let (cx, sx) = ((e[0] * 0.5).cos(), (e[0] * 0.5).sin());
    let (cy, sy) = ((e[1] * 0.5).cos(), (e[1] * 0.5).sin());
    let (cz, sz) = ((e[2] * 0.5).cos(), (e[2] * 0.5).sin());
    [
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ]
}

fn quat_to_euler_xyz(q: [f32; 4]) -> [f32; 3] {
    let [w, x, y, z] = quat_normalize(q);
    let sinr = 2.0 * (w * x + y * z);
    let cosr = 1.0 - 2.0 * (x * x + y * y);
    let roll = sinr.atan2(cosr);
    let sinp = 2.0 * (w * y - z * x);
    let pitch = if sinp.abs() >= 1.0 {
        std::f32::consts::FRAC_PI_2.copysign(sinp)
    } else {
        sinp.asin()
    };
    let siny = 2.0 * (w * z + x * y);
    let cosy = 1.0 - 2.0 * (y * y + z * z);
    [roll, pitch, siny.atan2(cosy)]
}

/// Rotation modes as in `eRotationModes`: quaternion, axis-angle, and
/// the euler orders (XYZ handled exactly; other orders share the XYZ
/// conversion in this stand-in).
pub const ROT_MODE_QUAT: i32 = 0;
pub const ROT_MODE_AXIS_ANGLE: i32 = 1;
pub const ROT_MODE_EULER_XYZ: i32 = 6;

impl View3DCursorModel {
    fn current_quat(&self) -> [f32; 4] {
        match self.rotation_mode {
            ROT_MODE_AXIS_ANGLE => axis_angle_to_quat(self.rotation_angle, self.rotation_axis),
            ROT_MODE_QUAT => quat_normalize(self.rotation_quaternion),
            _ => euler_xyz_to_quat(self.rotation_euler),
        }
    }
    /// Changing rotation mode converts the stored rotation so the
    /// cursor orientation itself does not move.
    pub fn rotation_mode_set(&mut self, value: i32) {
        let q = self.current_quat();
        match value {
            ROT_MODE_AXIS_ANGLE => {
                let (angle, axis) = quat_to_axis_angle(q);
                self.rotation_angle = angle;
                self.rotation_axis = axis;
            }
            ROT_MODE_QUAT => self.rotation_quaternion = q,
            _ => self.rotation_euler = quat_to_euler_xyz(q),
        }
        self.rotation_mode = value;
    }
    pub fn rotation_axis_angle_get(&self) -> [f32; 4] {
        [
            self.rotation_angle,
            self.rotation_axis[0],
            self.rotation_axis[1],
            self.rotation_axis[2],
        ]
    }
    pub fn rotation_axis_angle_set(&mut self, value: [f32; 4]) {
        self.rotation_angle = value[0];
        self.rotation_axis = [value[1], value[2], value[3]];
    }
    /// Column-major 4x4 matrix combining location and rotation.
    pub fn matrix_get(&self) -> [f32; 16] {
        let [w, x, y, z] = self.current_quat();
        let mut m = [0.0f32; 16];
        m[0] = 1.0 - 2.0 * (y * y + z * z);
        m[1] = 2.0 * (x * y + z * w);
        m[2] = 2.0 * (x * z - y * w);
        m[4] = 2.0 * (x * y - z * w);
        m[5] = 1.0 - 2.0 * (x * x + z * z);
        m[6] = 2.0 * (y * z + x * w);
        m[8] = 2.0 * (x * z + y * w);
        m[9] = 2.0 * (y * z - x * w);
        m[10] = 1.0 - 2.0 * (x * x + y * y);
        m[12] = self.location[0];
        m[13] = self.location[1];
        m[14] = self.location[2];
        m[15] = 1.0;
        m
    }
    /// Setting the matrix normalizes the basis first, then decomposes
    /// into location plus the current rotation representation.
    pub fn matrix_set(&mut self, values: [f32; 16]) {
        let mut m = values;
        for col in 0..3 {
            let base = col * 4;
            let len = (m[base] * m[base] + m[base + 1] * m[base + 1] + m[base + 2] * m[base + 2])
                .sqrt();
            if len != 0.0 {
                m[base] /= len;
                m[base + 1] /= len;
                m[base + 2] /= len;
            }
        }
        self.location = [m[12], m[13], m[14]];
        // Rotation matrix to quaternion (trace method).
        let trace = m[0] + m[5] + m[10];
        let q = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            [
                0.25 * s,
                (m[6] - m[9]) / s,
                (m[8] - m[2]) / s,
                (m[1] - m[4]) / s,
            ]
        } else if m[0] > m[5] && m[0] > m[10] {
            let s = (1.0 + m[0] - m[5] - m[10]).sqrt() * 2.0;
            [
                (m[6] - m[9]) / s,
                0.25 * s,
                (m[4] + m[1]) / s,
                (m[8] + m[2]) / s,
            ]
        } else if m[5] > m[10] {
            let s = (1.0 + m[5] - m[0] - m[10]).sqrt() * 2.0;
            [
                (m[8] - m[2]) / s,
                (m[4] + m[1]) / s,
                0.25 * s,
                (m[9] + m[6]) / s,
            ]
        } else {
            let s = (1.0 + m[10] - m[0] - m[5]).sqrt() * 2.0;
            [
                (m[1] - m[4]) / s,
                (m[8] + m[2]) / s,
                (m[9] + m[6]) / s,
                0.25 * s,
            ]
        };
        let mode = self.rotation_mode;
        self.rotation_quaternion = quat_normalize(q);
        self.rotation_mode = ROT_MODE_QUAT;
        self.rotation_mode_set(mode);
    }
}

// ---- Update tagging over scene objects ----

#[derive(Clone, Debug, Default)]
pub struct ObjectModel {
    pub name: String,
    /// `OB_*` type code supplied by the caller.
    pub object_type: i32,
    pub modifier_types: Vec<i32>,
    pub particle_system_count: usize,
    pub has_volume_geometry: bool,
    pub is_geometry: bool,
}

/// Which objects a simplify-related update tags for geometry recalc,
/// following the original walk: subsurf/multires/particle modifiers,
/// geometry-nodes modifiers producing volumes, volume objects, lamps
/// (shading, reported separately), and — when simplify-normals is on —
/// all geometry objects.
pub fn simplify_tagged_objects(
    objects: &[ObjectModel],
    type_volume: i32,
    type_lamp: i32,
    mod_nodes: i32,
    mod_subsurf: i32,
    mod_multires: i32,
    mod_particles: i32,
    simplify_normals: bool,
    has_depsgraph: bool,
) -> (Vec<String>, Vec<String>) {
    let mut geometry = Vec::new();
    let mut shading = Vec::new();
    for ob in objects {
        let mut tag_geometry = false;
        for md in &ob.modifier_types {
            if *md == mod_nodes {
                if has_depsgraph && ob.has_volume_geometry {
                    tag_geometry = true;
                }
                continue;
            }
            if *md == mod_subsurf || *md == mod_multires || *md == mod_particles {
                tag_geometry = true;
            }
        }
        if ob.object_type == type_volume {
            tag_geometry = true;
        }
        if simplify_normals && ob.is_geometry {
            tag_geometry = true;
        }
        if tag_geometry {
            geometry.push(ob.name.clone());
        }
        if ob.object_type == type_lamp {
            shading.push(ob.name.clone());
        }
    }
    (geometry, shading)
}

/// Objects tagged by the mesh-quality update (mesh/curves/volume/
/// metaball types supplied by the caller).
pub fn mesh_quality_tagged(objects: &[ObjectModel], types: [i32; 4]) -> Vec<String> {
    objects
        .iter()
        .filter(|ob| types.contains(&ob.object_type))
        .map(|ob| ob.name.clone())
        .collect()
}

/// Light probes tagged by the EEVEE GI/clamp updates; the clamp variant
/// also tags the world for shading.
pub fn light_probes_tagged(objects: &[ObjectModel], type_lightprobe: i32) -> Vec<String> {
    objects
        .iter()
        .filter(|ob| ob.object_type == type_lightprobe)
        .map(|ob| ob.name.clone())
        .collect()
}

// ---- RNA paths ----

pub fn scene_eevee_path() -> &'static str {
    "eevee"
}
pub fn raytrace_eevee_path() -> &'static str {
    "eevee.ray_tracing_options"
}
pub fn scene_gpencil_path() -> &'static str {
    "grease_pencil_settings"
}
pub fn scene_hydra_path() -> &'static str {
    "hydra"
}
pub fn render_settings_path() -> &'static str {
    "render"
}
pub fn bake_settings_path() -> &'static str {
    "render.bake"
}
pub fn tool_settings_path() -> &'static str {
    "tool_settings"
}
pub fn curve_paint_settings_path() -> &'static str {
    "tool_settings.curve_paint_settings"
}
pub fn sequencer_tool_settings_path() -> &'static str {
    "tool_settings.sequencer_tool_settings"
}
pub fn mesh_stat_vis_path() -> &'static str {
    "tool_settings.statvis"
}
pub fn unit_settings_path() -> &'static str {
    "unit_settings"
}
pub fn ffmpeg_settings_path() -> &'static str {
    "render.ffmpeg"
}
pub fn view3d_cursor_path() -> &'static str {
    "cursor"
}
pub fn keying_sets_all_path() -> &'static str {
    "keying_sets_all"
}
pub fn view_layer_eevee_path(view_layer_name: &str) -> String {
    format!("view_layers[\"{}\"].eevee", escape_rna_path_name(view_layer_name))
}

/// Where an image-format block lives, for path resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormatLocation {
    SceneRender,
    SceneBake,
    NodeFileOutput,
    NodeFileOutputItem,
    Unknown,
}

pub fn image_format_path(
    location: ImageFormatLocation,
    node_name: &str,
    item_identifier: &str,
) -> Option<String> {
    match location {
        ImageFormatLocation::SceneRender => Some("render.image_settings".to_string()),
        ImageFormatLocation::SceneBake => Some("render.bake.image_settings".to_string()),
        ImageFormatLocation::NodeFileOutput => Some(format!(
            "nodes[\"{}\"].format",
            escape_rna_path_name(node_name)
        )),
        ImageFormatLocation::NodeFileOutputItem => Some(format!(
            "nodes[\"{}\"].file_output_items[\"{}\"].format",
            escape_rna_path_name(node_name),
            escape_rna_path_name(item_identifier)
        )),
        ImageFormatLocation::Unknown => None,
    }
}

/// Stereo view iteration skips everything except the left/right pair.
pub fn stereo_view_is_skipped(name: &str) -> bool {
    name != STEREO_LEFT_NAME && name != STEREO_RIGHT_NAME
}

/// Render thread count mode: a system override forces fixed mode.
pub fn threads_mode_get(system_override: i32, mode_flag: i32, fixed_threads_flag: i32) -> i32 {
    if system_override > 0 {
        fixed_threads_flag
    } else {
        mode_flag & fixed_threads_flag
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_cover_the_file() {
        assert_eq!(STRUCTS.len(), 44);
        let props: usize = STRUCTS.iter().map(|s| s.properties.len()).sum();
        let funcs: usize = STRUCTS.iter().map(|s| s.functions.len()).sum();
        assert_eq!(props, 669);
        assert_eq!(funcs, 22);
        assert_eq!(ENUM_TABLES.len(), 103);
        let scene = struct_def("Scene").unwrap();
        assert_eq!(scene.base, "ID");
        let frame = scene.property("frame_current").unwrap();
        assert_eq!(frame.sdna, "r.cfra");
        assert_eq!(frame.range, (Some(MINAFRAME as f64), Some(MAXFRAME as f64)));
        assert!(scene.function("statistics").is_some());
        let tool = struct_def("ToolSettings").unwrap();
        assert!(tool.properties.len() > 100);
        assert!(struct_def("Nope").is_none());
    }

    #[test]
    fn enum_tables_resolve() {
        let snap = enum_table("rna_enum_snap_element_items").unwrap();
        assert!(enum_item_by_identifier(snap, "VERTEX").is_some());
        let individual = enum_table("rna_enum_snap_element_individual_items").unwrap();
        assert_eq!(individual.len(), 2);
        assert_eq!(individual[0].identifier, "FACE_PROJECT");
        let exr = enum_table("rna_enum_exr_codec_items").unwrap();
        assert_eq!(exr.len(), 11);
        assert!(enum_value_is_valid(snap, snap[0].value, false));
        assert!(!enum_value_is_valid(snap, 1 << 30, false));
        assert!(enum_value_is_valid(snap, snap[0].value | snap[1].value, true));
        assert!(enum_table("rna_enum_object_rotation_mode_items").is_none());
    }

    #[test]
    fn frame_accessors() {
        let mut s = SceneModel::default();
        s.frame_current_set(-5);
        assert_eq!(s.cfra, -5);
        s.frame_float_set(10.25);
        assert_eq!(s.cfra, 10);
        assert!((s.frame_float_get() - 10.25).abs() < 1e-6);
        s.start_frame_set(300);
        assert_eq!((s.sfra, s.efra), (300, 300));
        s.end_frame_set(10);
        assert_eq!((s.sfra, s.efra), (10, 10));
        s.use_preview_range_set(true);
        assert_eq!((s.psfra, s.pefra), (10, 10));
        s.preview_range_start_frame_set(50);
        assert_eq!((s.psfra, s.pefra), (50, 50));
        s.framapto = 50;
        s.images = 100;
        s.framelen_update();
        assert!((s.framelen - 0.5).abs() < 1e-6);
    }

    #[test]
    fn sync_and_audio() {
        let mut s = SceneModel::default();
        assert_eq!(s.sync_mode_get(), AUDIO_SYNC);
        s.sync_mode_set(SCE_FRAME_DROP);
        assert_eq!(s.sync_mode_get(), SCE_FRAME_DROP);
        s.sync_mode_set(0);
        assert_eq!(s.sync_mode_get(), 0);
        assert!(s.use_audio_get());
        s.use_audio_set(false);
        assert!(!s.use_audio_get());
        assert!(s.use_nodes_get());
    }

    #[test]
    fn background_set_cycles_rejected() {
        let mut s = SceneModel {
            name: "Main".to_string(),
            ..Default::default()
        };
        let chain = |n: &str| match n {
            "A" => Some("Main".to_string()),
            "B" => Some("C".to_string()),
            "C" => Some("B".to_string()),
            _ => None,
        };
        assert!(!s.background_set_set(Some("A"), &chain));
        assert!(!s.background_set_set(Some("B"), &chain));
        assert!(s.background_set_set(Some("D"), &chain));
        assert_eq!(s.background_set.as_deref(), Some("D"));
    }

    #[test]
    fn markers_and_keying_sets() {
        let mut s = SceneModel::default();
        s.timeline_add("Marker", 12);
        s.markers[0].camera = Some("Cam".to_string());
        s.timeline_clear();
        assert!(s.markers.is_empty());
        assert!(s.events.iter().any(|e| e == "ID_RECALC_AUDIO_LISTENER"));
        assert!(s.timeline_remove(0).is_err());
        s.keying_set_new("Loc").unwrap();
        assert_eq!(s.active_keying_set_index_get(), 0);
        s.active_keying_set_index_set(-2);
        assert_eq!(s.active_keyingset, -1);
        assert!(s.keying_set_new("Loc").is_err());
    }

    #[test]
    fn render_views_and_engine() {
        let mut s = SceneModel::default();
        s.render_view_new("left");
        s.render_view_new("right");
        s.render_view_new("left");
        assert_eq!(s.views[2].name, "left.001");
        s.views_format = SCE_VIEWS_FORMAT_MULTIVIEW;
        s.actview = 2;
        s.views_format_set(SCE_VIEWS_FORMAT_STEREO_3D);
        assert_eq!(s.actview, 1);
        assert_eq!(s.active_view_index_range(), (0, 2));
        assert!(stereo_view_is_skipped("center"));
        assert!(!stereo_view_is_skipped("left"));
        let registry = [("CYCLES", "Cycles"), ("BLENDER_EEVEE", "EEVEE")];
        s.engine_set(&registry, 1);
        assert_eq!(s.engine_get(&registry), 1);
        assert!(SceneModel::multiple_engines_get(&registry));
        s.lossless_output_set(true);
        assert_ne!(s.ffmpeg_flags & FFMPEG_LOSSLESS_OUTPUT, 0);
    }

    #[test]
    fn orientation_slots() {
        let mut s = SceneModel::default();
        s.custom_orientations.push("Mine".to_string());
        assert_eq!(s.orientation_slot_type_get(1), -1);
        s.orientation_slot_type_set(1, V3D_ORIENT_CUSTOM);
        assert_eq!(s.orientation_slot_type_get(1), V3D_ORIENT_CUSTOM);
        assert_eq!(s.orientation_slot_custom(1), Some("Mine"));
        s.orientation_slot_type_set(1, -1);
        assert_eq!(s.orientation_slot_type_get(1), -1);
        let items = s.orientation_items(true);
        assert_eq!(items[0].identifier, "DEFAULT");
        assert_eq!(items.last().unwrap().value, V3D_ORIENT_CUSTOM as i64);
    }

    #[test]
    fn compositor_effects() {
        let mut s = SceneModel::default();
        assert!(s.compositing_node_group_get().is_none());
        s.compositing_node_group_set(Some(("Comp", NTREE_COMPOSIT)))
            .unwrap();
        assert_eq!(s.compositing_node_group_get(), Some("Comp"));
        assert!(s
            .compositing_node_group_set(Some(("Shader", 0)))
            .is_err());
        let second = s.compositor_effect_new("Scene Effect");
        assert_eq!(s.compositor_effects[second].name, "Scene Effect.001");
        s.compositor_effect_is_active_set(second, false);
        assert_eq!(s.compositor_effect_active(), Some(0));
        s.compositor_effect_is_active_set(second, true);
        assert_eq!(s.compositor_effect_active(), Some(second));
        assert!(compositor_effect_node_group_poll(NTREE_COMPOSIT, Some(0), 1) == false);
        assert!(compositor_effect_node_group_poll(NTREE_COMPOSIT, None, 1));
    }

    #[test]
    fn tool_settings_accessors() {
        let mut ts = ToolSettingsModel::default();
        ts.snap_mode_set(0);
        assert_eq!(ts.snap_mode_get(), 0);
        ts.snap_mode_set(4);
        assert_eq!(ts.snap_mode_get(), 4);
        ts.gpencil_selectmode_sculpt =
            GP_SCULPT_MASK_POINT | GP_SCULPT_MASK_STROKE | GP_SCULPT_MASK_SEGMENT;
        ts.gpencil_mask_update(MaskMode::SculptStroke, true);
        assert_eq!(ts.gpencil_selectmode_sculpt, GP_SCULPT_MASK_STROKE);
        assert_eq!(ts.events.len(), 1);
        assert!(!ts.editmesh_select_mode_set([false; 3], 1, 2, 4));
        assert!(ts.editmesh_select_mode_set([true, false, true], 1, 2, 4));
        assert_eq!(ts.selectmode, 5);
    }

    #[test]
    fn image_format_item_filters() {
        assert_eq!(media_type_items(true).len(), 3);
        assert_eq!(media_type_items(false).len(), 2);
        assert!(!file_format_items(MEDIA_TYPE_IMAGE, true).is_empty());
        assert!(file_format_items(MEDIA_TYPE_VIDEO, false).is_empty());
        let modes = color_mode_items(1 | 4, 1, 2, 4, 8);
        assert_eq!(modes.len(), 2);
        let depths = color_depth_items(0b11000, [1, 2, 4, 8, 16], true, true);
        assert_eq!(depths[0].name, "Float (Half)");
        assert_eq!(depths[1].name, "Float (Full)");
        let codecs = exr_codec_items(32, 6, 7);
        assert!(codecs.iter().all(|i| i.value != 6 && i.value != 7));
        assert_eq!(exr_codec_items(16, 6, 7).len(), 11);
    }

    #[test]
    fn cursor_rotation_round_trip() {
        let mut c = View3DCursorModel::default();
        c.rotation_mode = ROT_MODE_EULER_XYZ;
        c.rotation_euler = [0.3, -0.2, 0.9];
        c.location = [1.0, 2.0, 3.0];
        let m = c.matrix_get();
        let mut d = View3DCursorModel::default();
        d.rotation_mode = ROT_MODE_EULER_XYZ;
        d.matrix_set(m);
        for i in 0..3 {
            assert!((d.location[i] - c.location[i]).abs() < 1e-5);
            assert!((d.rotation_euler[i] - c.rotation_euler[i]).abs() < 1e-4);
        }
        c.rotation_mode_set(ROT_MODE_AXIS_ANGLE);
        let aa = c.rotation_axis_angle_get();
        assert!(aa[0] > 0.0);
        c.rotation_mode_set(ROT_MODE_EULER_XYZ);
        assert!((c.rotation_euler[2] - 0.9).abs() < 1e-4);
    }

    #[test]
    fn paths_and_misc() {
        assert_eq!(scene_eevee_path(), "eevee");
        assert_eq!(
            image_format_path(ImageFormatLocation::NodeFileOutput, "Out\"x", ""),
            Some("nodes[\"Out\\\"x\"].format".to_string())
        );
        assert_eq!(threads_mode_get(2, 0, 8), 8);
        assert_eq!(threads_mode_get(0, 8, 8), 8);
        assert_eq!(active_index_range(0), (0, 0));
        assert_eq!(active_index_set(3, 5), None);
        let mut layers = vec!["A".to_string(), "B".to_string(), "C".to_string()];
        view_layer_move(&mut layers, 0, 2).unwrap();
        assert_eq!(layers, vec!["B", "C", "A"]);
        assert!(view_layer_move(&mut layers, 0, 9).is_err());
        let mut crf = 5;
        // Depths are `eImageFormatDepth` flag bits, not bit counts:
        // 8-bit = 1<<1, 10-bit = 1<<2, 12-bit = 1<<3. A 10-bit depth
        // with only 8-bit valid resets to the first valid depth,
        // matching upstream `(depth & valid_depths) == 0`.
        assert_eq!(
            ffmpeg_codec_update(&mut crf, false, 0, 1 << 2, 1 << 1, 1 << 1),
            Some(1 << 1)
        );
        assert_eq!(crf, 0);
        // A depth already in the valid set is left alone.
        assert_eq!(
            ffmpeg_codec_update(&mut crf, true, 0, 1 << 1, 1 << 1, 1 << 1),
            None
        );
        assert_eq!(unit_system_update(true, -1, 0, 0), (-1, -1));
    }

    #[test]
    fn simplify_tagging() {
        let objects = vec![
            ObjectModel {
                name: "Mesh".to_string(),
                object_type: 1,
                modifier_types: vec![10],
                is_geometry: true,
                ..Default::default()
            },
            ObjectModel {
                name: "Lamp".to_string(),
                object_type: 2,
                ..Default::default()
            },
            ObjectModel {
                name: "Plain".to_string(),
                object_type: 1,
                is_geometry: true,
                ..Default::default()
            },
        ];
        let (geo, shade) = simplify_tagged_objects(&objects, 3, 2, 9, 10, 11, 12, false, true);
        assert_eq!(geo, vec!["Mesh".to_string()]);
        assert_eq!(shade, vec!["Lamp".to_string()]);
        let (geo2, _) = simplify_tagged_objects(&objects, 3, 2, 9, 10, 11, 12, true, true);
        assert_eq!(geo2.len(), 2);
    }
}

