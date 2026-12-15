//! RNA API for `BlendData` collections (`bpy.data.<collection>.new/
//! remove/tag/load/...`) and `BlendData.pack_linked_ids_hierarchy`.
//!
//! Ports all 39 collection struct definitions and their 114 function
//! definitions (parameters, defaults, ranges, enum item sources,
//! report/context flags) plus the runtime behaviour over a local
//! `Main` model: name validation and uniquification, ID creation for
//! every collection (with the per-type side effects upstream performs,
//! such as default shader node trees, image generation parameters and
//! fake-user handling), ID removal rules (outside-main and embedded
//! rejection, volume light-probe bake guard, unlink vs zero-user
//! paths), scene removal replacement rules, object creation from
//! data-blocks, mesh-from-object type gating, load functions with
//! check-existing reuse and error reports, tag functions, linked-ID
//! packing and dynamic-override rename path fixing. Actual BKE
//! data-block construction, file loading, depsgraph evaluation and
//! WM notifications are modelled or recorded.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_main_api.cc";
pub const ORIGINAL_LINES: u32 = 2833;
pub const STATUS: &str = "written-partial: all 39 BlendData collection structs and 114 function definitions plus creation/removal/tag/load logic ported over a local Main/ID model; omitted live-kernel effects: real BKE data-block construction and default node-tree creation (recorded as flags), file-format loading for images/fonts/sounds/texts/movieclips (existence modelled by a caller predicate, errno text approximated), evaluated mesh extraction from depsgraph, library pack hierarchy copying beyond newid mapping, dynamic-override RNA path rewriting beyond recorded rename entries, ID unlink/user-remap walks, WM notifiers and DEG relation tagging beyond counters, node-tree type enum items from the live node registry (item source recorded)";

pub const MAX_ID_NAME: usize = 258; // DNA_ID.h
pub const FILE_MAX: usize = 1024; // BLI_path_utils.hh
pub const ID_TAG_NO_MAIN: i32 = 1 << 21;
pub const ID_TAG_DOIT: i32 = i32::MIN; // 1u << 31
pub const ID_FLAG_EMBEDDED_DATA: i32 = 1 << 10;
pub const OB_EMPTY: i32 = 0;
pub const OB_MESH: i32 = 1;
pub const OB_CURVES_LEGACY: i32 = 2;
pub const OB_SURF: i32 = 3;
pub const OB_FONT: i32 = 4;
pub const OB_MBALL: i32 = 5;
pub const OB_LAMP: i32 = 10;
pub const OB_CAMERA: i32 = 11;
pub const OB_SPEAKER: i32 = 12;
pub const OB_LIGHTPROBE: i32 = 13;
pub const OB_LATTICE: i32 = 22;
pub const OB_ARMATURE: i32 = 25;
pub const OB_GPENCIL_LEGACY: i32 = 26;
pub const OB_CURVES: i32 = 27;
pub const OB_POINTCLOUD: i32 = 28;
pub const OB_VOLUME: i32 = 29;
pub const OB_GREASE_PENCIL: i32 = 30;
pub const OB_MODE_TEXTURE_PAINT: i32 = 1 << 4; // DNA_object_enums.h
pub const LIGHTPROBE_TYPE_VOLUME: i32 = 2;

/// `MAKE_ID2(c, d) = (d << 8) | c` for a two-letter ID code.
pub const fn make_id2(code: &[u8; 2]) -> i32 {
    ((code[1] as i32) << 8) | (code[0] as i32)
}

// Metadata types ---------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    Bool,
    Int,
    Float,
    String,
    Enum,
    Pointer,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParamDef {
    pub identifier: &'static str,
    pub kind: ParamKind,
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub struct_type: &'static str,
    pub enum_items: &'static str,
    pub default_string: &'static str,
    pub default_int: i64,
    pub default_bool: bool,
    pub has_default: bool,
    pub range: (i64, i64),
    pub maxlength: usize,
    pub required: bool,
    pub never_null: bool,
    pub is_return: bool,
}

const fn param(identifier: &'static str, kind: ParamKind) -> ParamDef {
    ParamDef {
        identifier, kind, subtype: "", label: "", description: "",
        struct_type: "", enum_items: "", default_string: "",
        default_int: 0, default_bool: false, has_default: false,
        range: (i64::MIN, i64::MAX), maxlength: 0,
        required: false, never_null: false, is_return: false,
    }
}

impl ParamDef {
    const fn subtype(mut self, v: &'static str) -> Self { self.subtype = v; self }
    const fn label(mut self, v: &'static str) -> Self { self.label = v; self }
    const fn desc(mut self, v: &'static str) -> Self { self.description = v; self }
    const fn struct_type(mut self, v: &'static str) -> Self { self.struct_type = v; self }
    const fn items(mut self, v: &'static str) -> Self { self.enum_items = v; self }
    const fn default_string(mut self, v: &'static str) -> Self {
        self.default_string = v; self.has_default = true; self
    }
    const fn default_int(mut self, v: i64) -> Self {
        self.default_int = v; self.has_default = true; self
    }
    const fn default_bool(mut self, v: bool) -> Self {
        self.default_bool = v; self.has_default = true; self
    }
    const fn range(mut self, lo: i64, hi: i64) -> Self { self.range = (lo, hi); self }
    const fn maxlength(mut self, v: usize) -> Self { self.maxlength = v; self }
    const fn required(mut self) -> Self { self.required = true; self }
    const fn never_null(mut self) -> Self { self.never_null = true; self }
    const fn function_return(mut self) -> Self { self.is_return = true; self }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub impl_name: &'static str,
    pub description: &'static str,
    pub use_reports: bool,
    pub use_context: bool,
    pub use_main: bool,
    pub no_self: bool,
    pub params: &'static [ParamDef],
}

const fn func(struct_name: &'static str, identifier: &'static str, impl_name: &'static str) -> FunctionDef {
    FunctionDef {
        struct_name, identifier, impl_name, description: "",
        use_reports: false, use_context: false, use_main: false,
        no_self: false, params: &[],
    }
}

impl FunctionDef {
    const fn desc(mut self, v: &'static str) -> Self { self.description = v; self }
    const fn reports(mut self) -> Self { self.use_reports = true; self }
    const fn context(mut self) -> Self { self.use_context = true; self }
    const fn main(mut self) -> Self { self.use_main = true; self }
    const fn no_self(mut self) -> Self { self.no_self = true; self }
    const fn params(mut self, v: &'static [ParamDef]) -> Self { self.params = v; self }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
}

const fn sdef(identifier: &'static str, label: &'static str, description: &'static str) -> StructDef {
    StructDef { identifier, sdna: "Main", label, description }
}

/// The 39 collection structs, in definition order.
pub const STRUCTS: &[StructDef] = &[
    sdef("BlendDataCameras", "Main Cameras", "Collection of cameras"),
    sdef("BlendDataScenes", "Main Scenes", "Collection of scenes"),
    sdef("BlendDataObjects", "Main Objects", "Collection of objects"),
    sdef("BlendDataMaterials", "Main Materials", "Collection of materials"),
    sdef("BlendDataNodeTrees", "Main Node Trees", "Collection of node trees"),
    sdef("BlendDataMeshes", "Main Meshes", "Collection of meshes"),
    sdef("BlendDataLights", "Main Lights", "Collection of lights"),
    sdef("BlendDataLibraries", "Main Libraries", "Collection of libraries"),
    sdef("BlendDataScreens", "Main Screens", "Collection of screens"),
    sdef("BlendDataWindowManagers", "Main Window Managers", "Collection of window managers"),
    sdef("BlendDataImages", "Main Images", "Collection of images"),
    sdef("BlendDataLattices", "Main Lattices", "Collection of lattices"),
    sdef("BlendDataCurves", "Main Curves", "Collection of curves"),
    sdef("BlendDataMetaBalls", "Main Metaballs", "Collection of metaballs"),
    sdef("BlendDataFonts", "Main Fonts", "Collection of fonts"),
    sdef("BlendDataTextures", "Main Textures", "Collection of textures"),
    sdef("BlendDataBrushes", "Main Brushes", "Collection of brushes"),
    sdef("BlendDataWorlds", "Main Worlds", "Collection of worlds"),
    sdef("BlendDataCollections", "Main Collections", "Collection of collections"),
    sdef("BlendDataSpeakers", "Main Speakers", "Collection of speakers"),
    sdef("BlendDataTexts", "Main Texts", "Collection of texts"),
    sdef("BlendDataSounds", "Main Sounds", "Collection of sounds"),
    sdef("BlendDataArmatures", "Main Armatures", "Collection of armatures"),
    sdef("BlendDataActions", "Main Actions", "Collection of actions"),
    sdef("BlendDataParticles", "Main Particle Settings", "Collection of particle settings"),
    sdef("BlendDataPalettes", "Main Palettes", "Collection of palettes"),
    sdef("BlendDataCacheFiles", "Main Cache Files", "Collection of cache files"),
    sdef("BlendDataPaintCurves", "Main Paint Curves", "Collection of paint curves"),
    sdef("BlendDataAnnotations", "Main Annotations", "Collection of annotations"),
    sdef("BlendDataGreasePencilsV3", "Main Grease Pencils", "Collection of Grease Pencils"),
    sdef("BlendDataMovieClips", "Main Movie Clips", "Collection of movie clips"),
    sdef("BlendDataMasks", "Main Masks", "Collection of masks"),
    sdef("BlendDataLineStyles", "Main Line Styles", "Collection of line styles"),
    sdef("BlendDataWorkSpaces", "Main Workspaces", "Collection of workspaces"),
    sdef("BlendDataProbes", "Main Light Probes", "Collection of light probes"),
    sdef("BlendDataHairCurves", "Main Hair Curves", "Collection of hair curves"),
    sdef("BlendDataPointClouds", "Main Point Clouds", "Collection of point clouds"),
    sdef("BlendDataVolumes", "Main Volumes", "Collection of volumes"),
    sdef("BlendDataDynamicOverrides", "Main Dynamic Overrides", "Collection of dynamic overrides"),
];

const PARAMS_0: &[ParamDef] = &[
    param("root_id", ParamKind::Pointer).desc("Root linked ID to pack").struct_type("ID").required(),
    param("packed_id", ParamKind::Pointer).desc("The packed ID matching the given root ID").struct_type("ID").function_return(),
];
const PARAMS_1: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Camera").required(),
    param("camera", ParamKind::Pointer).desc("New camera data-block").struct_type("Camera").never_null().function_return(),
];
const PARAMS_2: &[ParamDef] = &[
    param("camera", ParamKind::Pointer).desc("Camera to remove").struct_type("Camera").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this camera before deleting it (WARNING: will also delete objects instancing that camera data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this camera").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this camera").default_bool(true),
];
const PARAMS_3: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_4: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Scene").required(),
    param("scene", ParamKind::Pointer).desc("New scene data-block").struct_type("Scene").never_null().function_return(),
];
const PARAMS_5: &[ParamDef] = &[
    param("scene", ParamKind::Pointer).desc("Scene to remove").struct_type("Scene").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this scene before deleting it").default_bool(true),
];
const PARAMS_6: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_7: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Object").required(),
    param("object_data", ParamKind::Pointer).desc("Object data or None for an empty object").struct_type("ID").required(),
    param("object", ParamKind::Pointer).desc("New object data-block").struct_type("Object").never_null().function_return(),
];
const PARAMS_8: &[ParamDef] = &[
    param("object", ParamKind::Pointer).desc("Object to remove").struct_type("Object").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this object before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this object").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this object").default_bool(true),
];
const PARAMS_9: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_10: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Material").required(),
    param("material", ParamKind::Pointer).desc("New material data-block").struct_type("Material").never_null().function_return(),
];
const PARAMS_11: &[ParamDef] = &[
    param("material", ParamKind::Pointer).desc("Material").struct_type("Material").required().never_null(),
];
const PARAMS_12: &[ParamDef] = &[
    param("material", ParamKind::Pointer).desc("Material").struct_type("Material").required().never_null(),
];
const PARAMS_13: &[ParamDef] = &[
    param("material", ParamKind::Pointer).desc("Material to remove").struct_type("Material").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this material before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this material").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this material").default_bool(true),
];
const PARAMS_14: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_15: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("NodeGroup").required(),
    param("type", ParamKind::Enum).label("Type").desc("The type of node_group to add").items("rna_enum_dummy_DEFAULT_items").required(),
    param("tree", ParamKind::Pointer).desc("New node tree data-block").struct_type("NodeTree").function_return(),
];
const PARAMS_16: &[ParamDef] = &[
    param("tree", ParamKind::Pointer).desc("Node tree to remove").struct_type("NodeTree").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this node tree before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this node tree").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this node tree").default_bool(true),
];
const PARAMS_17: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_18: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Mesh").required(),
    param("mesh", ParamKind::Pointer).desc("New mesh data-block").struct_type("Mesh").never_null().function_return(),
];
const PARAMS_19: &[ParamDef] = &[
    param("object", ParamKind::Pointer).desc("Object to create mesh from").struct_type("Object").required().never_null(),
    param("preserve_all_data_layers", ParamKind::Bool).desc("Preserve all data layers in the mesh, like UV maps and vertex groups. By default Blender only computes the subset of data layers needed for viewport display and rendering, for better performance."),
    param("depsgraph", ParamKind::Pointer).label("Dependency Graph").desc("Evaluated dependency graph which is required when preserve_all_data_layers is true").struct_type("Depsgraph"),
    param("mesh", ParamKind::Pointer).desc("Mesh created from object, remove it if it is only used for export").struct_type("Mesh").never_null().function_return(),
];
const PARAMS_20: &[ParamDef] = &[
    param("mesh", ParamKind::Pointer).desc("Mesh to remove").struct_type("Mesh").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this mesh before deleting it (WARNING: will also delete objects instancing that mesh data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this mesh data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this mesh data").default_bool(true),
];
const PARAMS_21: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_22: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Light").required(),
    param("type", ParamKind::Enum).label("Type").desc("The type of light to add").items("rna_enum_light_type_items").required(),
    param("light", ParamKind::Pointer).desc("New light data-block").struct_type("Light").never_null().function_return(),
];
const PARAMS_23: &[ParamDef] = &[
    param("light", ParamKind::Pointer).desc("Light to remove").struct_type("Light").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this light before deleting it (WARNING: will also delete objects instancing that light data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this light data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this light data").default_bool(true),
];
const PARAMS_24: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_25: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_26: &[ParamDef] = &[
    param("library", ParamKind::Pointer).desc("Library to remove").struct_type("Library").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this library before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this library").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this library").default_bool(true),
];
const PARAMS_27: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_28: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_29: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Image").required(),
    param("width", ParamKind::Int).desc("Width of the image").default_int(1024).range(1, i32::MAX as i64).required(),
    param("height", ParamKind::Int).desc("Height of the image").default_int(1024).range(1, i32::MAX as i64).required(),
    param("alpha", ParamKind::Bool).label("Alpha").desc("Use alpha channel"),
    param("float_buffer", ParamKind::Bool).label("Float Buffer").desc("Create an image with floating-point color"),
    param("stereo3d", ParamKind::Bool).label("Stereo 3D").desc("Create left and right views"),
    param("is_data", ParamKind::Bool).label("Is Data").desc("Create image with non-color data color space"),
    param("tiled", ParamKind::Bool).label("Tiled").desc("Create a tiled image"),
    param("image", ParamKind::Pointer).desc("New image data-block").struct_type("Image").never_null().function_return(),
];
const PARAMS_30: &[ParamDef] = &[
    param("filepath", ParamKind::String).subtype("PROP_FILEPATH").desc("Path of the file to load").default_string("File Path").required(),
    param("check_existing", ParamKind::Bool).desc("Using existing data-block if this file is already loaded"),
    param("image", ParamKind::Pointer).desc("New image data-block").struct_type("Image").never_null().function_return(),
];
const PARAMS_31: &[ParamDef] = &[
    param("image", ParamKind::Pointer).desc("Image to remove").struct_type("Image").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this image before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this image").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this image").default_bool(true),
];
const PARAMS_32: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_33: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Lattice").required(),
    param("lattice", ParamKind::Pointer).desc("New lattice data-block").struct_type("Lattice").never_null().function_return(),
];
const PARAMS_34: &[ParamDef] = &[
    param("lattice", ParamKind::Pointer).desc("Lattice to remove").struct_type("Lattice").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this lattice before deleting it (WARNING: will also delete objects instancing that lattice data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this lattice data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this lattice data").default_bool(true),
];
const PARAMS_35: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_36: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Curve").required(),
    param("type", ParamKind::Enum).label("Type").desc("The type of curve to add").items("rna_enum_object_type_curve_items").required(),
    param("curve", ParamKind::Pointer).desc("New curve data-block").struct_type("Curve").never_null().function_return(),
];
const PARAMS_37: &[ParamDef] = &[
    param("curve", ParamKind::Pointer).desc("Curve to remove").struct_type("Curve").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this curve before deleting it (WARNING: will also delete objects instancing that curve data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this curve data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this curve data").default_bool(true),
];
const PARAMS_38: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_39: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("MetaBall").required(),
    param("metaball", ParamKind::Pointer).desc("New metaball data-block").struct_type("MetaBall").never_null().function_return(),
];
const PARAMS_40: &[ParamDef] = &[
    param("metaball", ParamKind::Pointer).desc("Metaball to remove").struct_type("MetaBall").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this metaball before deleting it (WARNING: will also delete objects instancing that metaball data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this metaball data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this metaball data").default_bool(true),
];
const PARAMS_41: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_42: &[ParamDef] = &[
    param("filepath", ParamKind::String).subtype("PROP_FILEPATH").desc("path of the font to load").default_string("File Path").required(),
    param("check_existing", ParamKind::Bool).desc("Using existing data-block if this file is already loaded"),
    param("vfont", ParamKind::Pointer).desc("New font data-block").struct_type("VectorFont").never_null().function_return(),
];
const PARAMS_43: &[ParamDef] = &[
    param("vfont", ParamKind::Pointer).desc("Font to remove").struct_type("VectorFont").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this font before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this font").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this font").default_bool(true),
];
const PARAMS_44: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_45: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Texture").required(),
    param("type", ParamKind::Enum).label("Type").desc("The type of texture to add").items("rna_enum_texture_type_items").required(),
    param("texture", ParamKind::Pointer).desc("New texture data-block").struct_type("Texture").never_null().function_return(),
];
const PARAMS_46: &[ParamDef] = &[
    param("texture", ParamKind::Pointer).desc("Texture to remove").struct_type("Texture").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this texture before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this texture").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this texture").default_bool(true),
];
const PARAMS_47: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_48: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Brush").required(),
    param("mode", ParamKind::Enum).desc("Paint Mode for the new brush").items("rna_enum_object_mode_items").default_int(OB_MODE_TEXTURE_PAINT as i64),
    param("brush", ParamKind::Pointer).desc("New brush data-block").struct_type("Brush").never_null().function_return(),
];
const PARAMS_49: &[ParamDef] = &[
    param("brush", ParamKind::Pointer).desc("Brush to remove").struct_type("Brush").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this brush before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this brush").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this brush").default_bool(true),
];
const PARAMS_50: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_51: &[ParamDef] = &[
    param("brush", ParamKind::Pointer).desc("Brush").struct_type("Brush").required().never_null(),
];
const PARAMS_52: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("World").required(),
    param("world", ParamKind::Pointer).desc("New world data-block").struct_type("World").never_null().function_return(),
];
const PARAMS_53: &[ParamDef] = &[
    param("world", ParamKind::Pointer).desc("World to remove").struct_type("World").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this world before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this world").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this world").default_bool(true),
];
const PARAMS_54: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_55: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Collection").required(),
    param("collection", ParamKind::Pointer).desc("New collection data-block").struct_type("Collection").never_null().function_return(),
];
const PARAMS_56: &[ParamDef] = &[
    param("collection", ParamKind::Pointer).desc("Collection to remove").struct_type("Collection").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this collection before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this collection").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this collection").default_bool(true),
];
const PARAMS_57: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_58: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Speaker").required(),
    param("speaker", ParamKind::Pointer).desc("New speaker data-block").struct_type("Speaker").never_null().function_return(),
];
const PARAMS_59: &[ParamDef] = &[
    param("speaker", ParamKind::Pointer).desc("Speaker to remove").struct_type("Speaker").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this speaker before deleting it (WARNING: will also delete objects instancing that speaker data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this speaker data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this speaker data").default_bool(true),
];
const PARAMS_60: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_61: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Text").required(),
    param("text", ParamKind::Pointer).desc("New text data-block").struct_type("Text").never_null().function_return(),
];
const PARAMS_62: &[ParamDef] = &[
    param("text", ParamKind::Pointer).desc("Text to remove").struct_type("Text").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this text before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this text").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this text").default_bool(true),
];
const PARAMS_63: &[ParamDef] = &[
    param("filepath", ParamKind::String).subtype("PROP_FILEPATH").desc("path for the data-block").default_string("Path").maxlength(FILE_MAX).required(),
    param("internal", ParamKind::Bool).label("Make internal").desc("Make text file internal after loading"),
    param("text", ParamKind::Pointer).desc("New text data-block").struct_type("Text").never_null().function_return(),
];
const PARAMS_64: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_65: &[ParamDef] = &[
    param("filepath", ParamKind::String).subtype("PROP_FILEPATH").desc("path for the data-block").default_string("Path").maxlength(FILE_MAX).required(),
    param("check_existing", ParamKind::Bool).desc("Using existing data-block if this file is already loaded"),
    param("sound", ParamKind::Pointer).desc("New text data-block").struct_type("Sound").never_null().function_return(),
];
const PARAMS_66: &[ParamDef] = &[
    param("sound", ParamKind::Pointer).desc("Sound to remove").struct_type("Sound").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this sound before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this sound").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this sound").default_bool(true),
];
const PARAMS_67: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_68: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Armature").required(),
    param("armature", ParamKind::Pointer).desc("New armature data-block").struct_type("Armature").never_null().function_return(),
];
const PARAMS_69: &[ParamDef] = &[
    param("armature", ParamKind::Pointer).desc("Armature to remove").struct_type("Armature").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this armature before deleting it (WARNING: will also delete objects instancing that armature data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this armature data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this armature data").default_bool(true),
];
const PARAMS_70: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_71: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Action").required(),
    param("action", ParamKind::Pointer).desc("New action data-block").struct_type("Action").never_null().function_return(),
];
const PARAMS_72: &[ParamDef] = &[
    param("action", ParamKind::Pointer).desc("Action to remove").struct_type("Action").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this action before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this action").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this action").default_bool(true),
];
const PARAMS_73: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_74: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("ParticleSettings").required(),
    param("particle", ParamKind::Pointer).desc("New particle settings data-block").struct_type("ParticleSettings").never_null().function_return(),
];
const PARAMS_75: &[ParamDef] = &[
    param("particle", ParamKind::Pointer).desc("Particle Settings to remove").struct_type("ParticleSettings").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of those particle settings before deleting them").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this particle settings").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this particle settings").default_bool(true),
];
const PARAMS_76: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_77: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Palette").required(),
    param("palette", ParamKind::Pointer).desc("New palette data-block").struct_type("Palette").never_null().function_return(),
];
const PARAMS_78: &[ParamDef] = &[
    param("palette", ParamKind::Pointer).desc("Palette to remove").struct_type("Palette").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this palette before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this palette").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this palette").default_bool(true),
];
const PARAMS_79: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_80: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_81: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_82: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_83: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Annotation").required(),
    param("annotation", ParamKind::Pointer).desc("New annotation data-block").struct_type("Annotation").never_null().function_return(),
];
const PARAMS_84: &[ParamDef] = &[
    param("annotation", ParamKind::Pointer).desc("Grease Pencil to remove").struct_type("Annotation").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this annotation before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this annotation").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this annotation").default_bool(true),
];
const PARAMS_85: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_86: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("GreasePencil").required(),
    param("grease_pencil", ParamKind::Pointer).desc("New Grease Pencil data-block").struct_type("GreasePencil").never_null().function_return(),
];
const PARAMS_87: &[ParamDef] = &[
    param("grease_pencil", ParamKind::Pointer).desc("Grease Pencil to remove").struct_type("GreasePencil").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this Grease Pencil before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this Grease Pencil").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this Grease Pencil").default_bool(true),
];
const PARAMS_88: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_89: &[ParamDef] = &[
    param("clip", ParamKind::Pointer).desc("Movie clip to remove").struct_type("MovieClip").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this movie clip before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this movie clip").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this movie clip").default_bool(true),
];
const PARAMS_90: &[ParamDef] = &[
    param("filepath", ParamKind::String).subtype("PROP_FILEPATH").desc("path for the data-block").default_string("Path").maxlength(FILE_MAX).required(),
    param("check_existing", ParamKind::Bool).desc("Using existing data-block if this file is already loaded"),
    param("clip", ParamKind::Pointer).desc("New movie clip data-block").struct_type("MovieClip").never_null().function_return(),
];
const PARAMS_91: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_92: &[ParamDef] = &[
    param("name", ParamKind::String).label("Mask").desc("Name of new mask data-block").required(),
    param("mask", ParamKind::Pointer).desc("New mask data-block").struct_type("Mask").never_null().function_return(),
];
const PARAMS_93: &[ParamDef] = &[
    param("mask", ParamKind::Pointer).desc("Mask to remove").struct_type("Mask").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this mask before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this mask").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this mask").default_bool(true),
];
const PARAMS_94: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_95: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("FreestyleLineStyle").required(),
    param("linestyle", ParamKind::Pointer).desc("New line style data-block").struct_type("FreestyleLineStyle").never_null().function_return(),
];
const PARAMS_96: &[ParamDef] = &[
    param("linestyle", ParamKind::Pointer).desc("Line style to remove").struct_type("FreestyleLineStyle").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this line style before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this line style").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this line style").default_bool(true),
];
const PARAMS_97: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_98: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Probe").required(),
    param("type", ParamKind::Enum).label("Type").desc("The type of light probe to add").items("rna_enum_lightprobes_type_items").required(),
    param("lightprobe", ParamKind::Pointer).desc("New light probe data-block").struct_type("LightProbe").never_null().function_return(),
];
const PARAMS_99: &[ParamDef] = &[
    param("lightprobe", ParamKind::Pointer).desc("Light probe to remove").struct_type("LightProbe").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this light probe before deleting it (WARNING: will also delete objects instancing that light probe data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this light probe").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this light probe").default_bool(true),
];
const PARAMS_100: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_101: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Curves").required(),
    param("curves", ParamKind::Pointer).desc("New curves data-block").struct_type("Curves").never_null().function_return(),
];
const PARAMS_102: &[ParamDef] = &[
    param("curves", ParamKind::Pointer).desc("Curves data-block to remove").struct_type("Curves").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this curves before deleting it (WARNING: will also delete objects instancing that curves data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this curves data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this curves data").default_bool(true),
];
const PARAMS_103: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_104: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("PointCloud").required(),
    param("pointcloud", ParamKind::Pointer).desc("New point cloud data-block").struct_type("PointCloud").never_null().function_return(),
];
const PARAMS_105: &[ParamDef] = &[
    param("pointcloud", ParamKind::Pointer).desc("Point cloud to remove").struct_type("PointCloud").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this point cloud before deleting it (WARNING: will also delete objects instancing that point cloud data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this point cloud data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this point cloud data").default_bool(true),
];
const PARAMS_106: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_107: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Volume").required(),
    param("volume", ParamKind::Pointer).desc("New volume data-block").struct_type("Volume").never_null().function_return(),
];
const PARAMS_108: &[ParamDef] = &[
    param("volume", ParamKind::Pointer).desc("Volume to remove").struct_type("Volume").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this volume before deleting it (WARNING: will also delete objects instancing that volume data)").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this volume data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this volume data").default_bool(true),
];
const PARAMS_109: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_110: &[ParamDef] = &[
    param("name", ParamKind::String).desc("New name for the data-block").default_string("Dynamic Override").required(),
    param("dynamic_override", ParamKind::Pointer).desc("New dynamic override data-block").struct_type("DynamicOverride").function_return(),
];
const PARAMS_111: &[ParamDef] = &[
    param("dynamic_override", ParamKind::Pointer).desc("Dynamic override to remove").struct_type("DynamicOverride").required().never_null(),
    param("do_unlink", ParamKind::Bool).desc("Unlink all usages of this dynamic override before deleting it").default_bool(true),
    param("do_id_user", ParamKind::Bool).desc("Decrement user counter of all data-blocks used by this dynamic override data").default_bool(true),
    param("do_ui_user", ParamKind::Bool).desc("Make sure interface does not reference this dynamic override data").default_bool(true),
];
const PARAMS_112: &[ParamDef] = &[
    param("value", ParamKind::Bool).label("Value").required(),
];
const PARAMS_113: &[ParamDef] = &[
    param("target_id", ParamKind::Pointer).label("Target ID").desc("ID owning the renamed data").struct_type("ID").required().never_null(),
    param("prefix", ParamKind::String).label("Prefix").desc("RNA path prefix to the collection property or IDProperty containing the data that got renamed").maxlength(MAX_ID_NAME).required(),
    param("old_name", ParamKind::String).label("Old Name").desc("Old name of the data that got renamed").maxlength(MAX_ID_NAME).required(),
    param("new_name", ParamKind::String).label("New Name").desc("New name of the data that got renamed").maxlength(MAX_ID_NAME).required(),
    param("verify_path", ParamKind::Bool).label("Verify Path").desc("Check if the path generated with the given new name is valid, i.e. can be resolved to a valid RNA property. If the test fails, no rename will happen").default_bool(true),
];

/// All 114 collection functions, in definition order.
pub const FUNCTIONS: &[FunctionDef] = &[
    func("BlendData", "pack_linked_ids_hierarchy", "rna_Main_pack_linked_ids_hierarchy").desc("Pack the given linked ID and its dependencies into current blendfile").reports().params(PARAMS_0),
    func("BlendDataCameras", "new", "rna_Main_cameras_new").desc("Add a new camera to the main database").params(PARAMS_1),
    func("BlendDataCameras", "remove", "rna_Main_ID_remove").desc("Remove a camera from the current blendfile").reports().params(PARAMS_2),
    func("BlendDataCameras", "tag", "rna_Main_cameras_tag").params(PARAMS_3),
    func("BlendDataScenes", "new", "rna_Main_scenes_new").desc("Add a new scene to the main database").params(PARAMS_4),
    func("BlendDataScenes", "remove", "rna_Main_scenes_remove").desc("Remove a scene from the current blendfile").reports().context().params(PARAMS_5),
    func("BlendDataScenes", "tag", "rna_Main_scenes_tag").params(PARAMS_6),
    func("BlendDataObjects", "new", "rna_Main_objects_new").desc("Add a new object to the main database").reports().params(PARAMS_7),
    func("BlendDataObjects", "remove", "rna_Main_ID_remove").desc("Remove an object from the current blendfile").reports().params(PARAMS_8),
    func("BlendDataObjects", "tag", "rna_Main_objects_tag").params(PARAMS_9),
    func("BlendDataMaterials", "new", "rna_Main_materials_new").desc("Add a new material to the main database").params(PARAMS_10),
    func("BlendDataMaterials", "create_gpencil_data", "rna_Main_materials_gpencil_data").desc("Add Grease Pencil material settings").params(PARAMS_11),
    func("BlendDataMaterials", "remove_gpencil_data", "rna_Main_materials_gpencil_remove").desc("Remove Grease Pencil material settings").params(PARAMS_12),
    func("BlendDataMaterials", "remove", "rna_Main_ID_remove").desc("Remove a material from the current blendfile").reports().params(PARAMS_13),
    func("BlendDataMaterials", "tag", "rna_Main_materials_tag").params(PARAMS_14),
    func("BlendDataNodeTrees", "new", "rna_Main_nodetree_new").desc("Add a new node tree to the main database").params(PARAMS_15),
    func("BlendDataNodeTrees", "remove", "rna_Main_ID_remove").desc("Remove a node tree from the current blendfile").reports().params(PARAMS_16),
    func("BlendDataNodeTrees", "tag", "rna_Main_node_groups_tag").params(PARAMS_17),
    func("BlendDataMeshes", "new", "rna_Main_meshes_new").desc("Add a new mesh to the main database").params(PARAMS_18),
    func("BlendDataMeshes", "new_from_object", "rna_Main_meshes_new_from_object").desc("Add a new mesh created from given object (undeformed geometry if object is original, and final evaluated geometry, with all modifiers etc., if object is evaluated)").reports().params(PARAMS_19),
    func("BlendDataMeshes", "remove", "rna_Main_ID_remove").desc("Remove a mesh from the current blendfile").reports().params(PARAMS_20),
    func("BlendDataMeshes", "tag", "rna_Main_meshes_tag").params(PARAMS_21),
    func("BlendDataLights", "new", "rna_Main_lights_new").desc("Add a new light to the main database").params(PARAMS_22),
    func("BlendDataLights", "remove", "rna_Main_ID_remove").desc("Remove a light from the current blendfile").reports().params(PARAMS_23),
    func("BlendDataLights", "tag", "rna_Main_lights_tag").params(PARAMS_24),
    func("BlendDataLibraries", "tag", "rna_Main_libraries_tag").params(PARAMS_25),
    func("BlendDataLibraries", "remove", "rna_Main_ID_remove").desc("Remove a library from the current blendfile").reports().params(PARAMS_26),
    func("BlendDataScreens", "tag", "rna_Main_screens_tag").params(PARAMS_27),
    func("BlendDataWindowManagers", "tag", "rna_Main_window_managers_tag").params(PARAMS_28),
    func("BlendDataImages", "new", "rna_Main_images_new").desc("Add a new image to the main database").params(PARAMS_29),
    func("BlendDataImages", "load", "rna_Main_images_load").desc("Load a new image into the main database").reports().params(PARAMS_30),
    func("BlendDataImages", "remove", "rna_Main_ID_remove").desc("Remove an image from the current blendfile").reports().params(PARAMS_31),
    func("BlendDataImages", "tag", "rna_Main_images_tag").params(PARAMS_32),
    func("BlendDataLattices", "new", "rna_Main_lattices_new").desc("Add a new lattice to the main database").params(PARAMS_33),
    func("BlendDataLattices", "remove", "rna_Main_ID_remove").desc("Remove a lattice from the current blendfile").reports().params(PARAMS_34),
    func("BlendDataLattices", "tag", "rna_Main_lattices_tag").params(PARAMS_35),
    func("BlendDataCurves", "new", "rna_Main_curves_new").desc("Add a new curve to the main database").params(PARAMS_36),
    func("BlendDataCurves", "remove", "rna_Main_ID_remove").desc("Remove a curve from the current blendfile").reports().params(PARAMS_37),
    func("BlendDataCurves", "tag", "rna_Main_curves_tag").params(PARAMS_38),
    func("BlendDataMetaBalls", "new", "rna_Main_metaballs_new").desc("Add a new metaball to the main database").params(PARAMS_39),
    func("BlendDataMetaBalls", "remove", "rna_Main_ID_remove").desc("Remove a metaball from the current blendfile").reports().params(PARAMS_40),
    func("BlendDataMetaBalls", "tag", "rna_Main_metaballs_tag").params(PARAMS_41),
    func("BlendDataFonts", "load", "rna_Main_fonts_load").desc("Load a new font into the main database").reports().params(PARAMS_42),
    func("BlendDataFonts", "remove", "rna_Main_ID_remove").desc("Remove a font from the current blendfile").reports().params(PARAMS_43),
    func("BlendDataFonts", "tag", "rna_Main_fonts_tag").params(PARAMS_44),
    func("BlendDataTextures", "new", "rna_Main_textures_new").desc("Add a new texture to the main database").params(PARAMS_45),
    func("BlendDataTextures", "remove", "rna_Main_ID_remove").desc("Remove a texture from the current blendfile").reports().params(PARAMS_46),
    func("BlendDataTextures", "tag", "rna_Main_textures_tag").params(PARAMS_47),
    func("BlendDataBrushes", "new", "rna_Main_brushes_new").desc("Add a new brush to the main database").params(PARAMS_48),
    func("BlendDataBrushes", "remove", "rna_Main_ID_remove").desc("Remove a brush from the current blendfile").reports().params(PARAMS_49),
    func("BlendDataBrushes", "tag", "rna_Main_brushes_tag").params(PARAMS_50),
    func("BlendDataBrushes", "create_gpencil_data", "rna_Main_brush_gpencil_data").desc("Add Grease Pencil brush settings").params(PARAMS_51),
    func("BlendDataWorlds", "new", "rna_Main_worlds_new").desc("Add a new world to the main database").params(PARAMS_52),
    func("BlendDataWorlds", "remove", "rna_Main_ID_remove").desc("Remove a world from the current blendfile").reports().params(PARAMS_53),
    func("BlendDataWorlds", "tag", "rna_Main_worlds_tag").params(PARAMS_54),
    func("BlendDataCollections", "new", "rna_Main_collections_new").desc("Add a new collection to the main database").params(PARAMS_55),
    func("BlendDataCollections", "remove", "rna_Main_ID_remove").desc("Remove a collection from the current blendfile").reports().params(PARAMS_56),
    func("BlendDataCollections", "tag", "rna_Main_collections_tag").params(PARAMS_57),
    func("BlendDataSpeakers", "new", "rna_Main_speakers_new").desc("Add a new speaker to the main database").params(PARAMS_58),
    func("BlendDataSpeakers", "remove", "rna_Main_ID_remove").desc("Remove a speaker from the current blendfile").reports().params(PARAMS_59),
    func("BlendDataSpeakers", "tag", "rna_Main_speakers_tag").params(PARAMS_60),
    func("BlendDataTexts", "new", "rna_Main_texts_new").desc("Add a new text to the main database").params(PARAMS_61),
    func("BlendDataTexts", "remove", "rna_Main_ID_remove").desc("Remove a text from the current blendfile").reports().params(PARAMS_62),
    func("BlendDataTexts", "load", "rna_Main_texts_load").desc("Add a new text to the main database from a file").reports().params(PARAMS_63),
    func("BlendDataTexts", "tag", "rna_Main_texts_tag").params(PARAMS_64),
    func("BlendDataSounds", "load", "rna_Main_sounds_load").desc("Add a new sound to the main database from a file").params(PARAMS_65),
    func("BlendDataSounds", "remove", "rna_Main_ID_remove").desc("Remove a sound from the current blendfile").reports().params(PARAMS_66),
    func("BlendDataSounds", "tag", "rna_Main_sounds_tag").params(PARAMS_67),
    func("BlendDataArmatures", "new", "rna_Main_armatures_new").desc("Add a new armature to the main database").params(PARAMS_68),
    func("BlendDataArmatures", "remove", "rna_Main_ID_remove").desc("Remove an armature from the current blendfile").reports().params(PARAMS_69),
    func("BlendDataArmatures", "tag", "rna_Main_armatures_tag").params(PARAMS_70),
    func("BlendDataActions", "new", "rna_Main_actions_new").desc("Add a new action to the main database").params(PARAMS_71),
    func("BlendDataActions", "remove", "rna_Main_ID_remove").desc("Remove an action from the current blendfile").reports().params(PARAMS_72),
    func("BlendDataActions", "tag", "rna_Main_actions_tag").params(PARAMS_73),
    func("BlendDataParticles", "new", "rna_Main_particles_new").desc("Add a new particle settings instance to the main database").params(PARAMS_74),
    func("BlendDataParticles", "remove", "rna_Main_ID_remove").desc("Remove a particle settings instance from the current blendfile").reports().params(PARAMS_75),
    func("BlendDataParticles", "tag", "rna_Main_particles_tag").params(PARAMS_76),
    func("BlendDataPalettes", "new", "rna_Main_palettes_new").desc("Add a new palette to the main database").params(PARAMS_77),
    func("BlendDataPalettes", "remove", "rna_Main_ID_remove").desc("Remove a palette from the current blendfile").reports().params(PARAMS_78),
    func("BlendDataPalettes", "tag", "rna_Main_palettes_tag").params(PARAMS_79),
    func("BlendDataCacheFiles", "tag", "rna_Main_cachefiles_tag").params(PARAMS_80),
    func("BlendDataPaintCurves", "tag", "rna_Main_paintcurves_tag").params(PARAMS_81),
    func("BlendDataAnnotations", "tag", "rna_Main_gpencils_tag").params(PARAMS_82),
    func("BlendDataAnnotations", "new", "rna_Main_annotations_new").desc("Add a new annotation data-block to the main database").params(PARAMS_83),
    func("BlendDataAnnotations", "remove", "rna_Main_ID_remove").desc("Remove annotation instance from the current blendfile").reports().params(PARAMS_84),
    func("BlendDataGreasePencilsV3", "tag", "rna_Main_grease_pencils_tag").params(PARAMS_85),
    func("BlendDataGreasePencilsV3", "new", "rna_Main_grease_pencils_new").desc("Add a new Grease Pencil data-block to the main database").params(PARAMS_86),
    func("BlendDataGreasePencilsV3", "remove", "rna_Main_ID_remove").desc("Remove a Grease Pencil instance from the current blendfile").reports().params(PARAMS_87),
    func("BlendDataMovieClips", "tag", "rna_Main_movieclips_tag").params(PARAMS_88),
    func("BlendDataMovieClips", "remove", "rna_Main_ID_remove").desc("Remove a movie clip from the current blendfile.").reports().params(PARAMS_89),
    func("BlendDataMovieClips", "load", "rna_Main_movieclip_load").desc("Add a new movie clip to the main database from a file (while ``check_existing`` is disabled for consistency with other load functions, behavior with multiple movie-clips using the same file may incorrectly generate proxies)").reports().params(PARAMS_90),
    func("BlendDataMasks", "tag", "rna_Main_masks_tag").params(PARAMS_91),
    func("BlendDataMasks", "new", "rna_Main_mask_new").desc("Add a new mask with a given name to the main database").params(PARAMS_92),
    func("BlendDataMasks", "remove", "rna_Main_ID_remove").desc("Remove a mask from the current blendfile").reports().params(PARAMS_93),
    func("BlendDataLineStyles", "tag", "rna_Main_linestyle_tag").params(PARAMS_94),
    func("BlendDataLineStyles", "new", "rna_Main_linestyles_new").desc("Add a new line style instance to the main database").params(PARAMS_95),
    func("BlendDataLineStyles", "remove", "rna_Main_ID_remove").desc("Remove a line style instance from the current blendfile").reports().params(PARAMS_96),
    func("BlendDataWorkSpaces", "tag", "rna_Main_workspaces_tag").params(PARAMS_97),
    func("BlendDataProbes", "new", "rna_Main_lightprobe_new").desc("Add a new light probe to the main database").params(PARAMS_98),
    func("BlendDataProbes", "remove", "rna_Main_ID_remove").desc("Remove a light probe from the current blendfile").reports().params(PARAMS_99),
    func("BlendDataProbes", "tag", "rna_Main_lightprobes_tag").params(PARAMS_100),
    func("BlendDataHairCurves", "new", "rna_Main_hair_curves_new").desc("Add a new hair to the main database").params(PARAMS_101),
    func("BlendDataHairCurves", "remove", "rna_Main_ID_remove").desc("Remove a curves data-block from the current blendfile").reports().params(PARAMS_102),
    func("BlendDataHairCurves", "tag", "rna_Main_hair_curves_tag").params(PARAMS_103),
    func("BlendDataPointClouds", "new", "rna_Main_pointclouds_new").desc("Add a new point cloud to the main database").params(PARAMS_104),
    func("BlendDataPointClouds", "remove", "rna_Main_ID_remove").desc("Remove a point cloud from the current blendfile").reports().params(PARAMS_105),
    func("BlendDataPointClouds", "tag", "rna_Main_pointclouds_tag").params(PARAMS_106),
    func("BlendDataVolumes", "new", "rna_Main_volumes_new").desc("Add a new volume to the main database").params(PARAMS_107),
    func("BlendDataVolumes", "remove", "rna_Main_ID_remove").desc("Remove a volume from the current blendfile").reports().params(PARAMS_108),
    func("BlendDataVolumes", "tag", "rna_Main_volumes_tag").params(PARAMS_109),
    func("BlendDataDynamicOverrides", "new", "rna_Main_dynamic_overrides_new").desc("Add a new dynamic override to the main database").params(PARAMS_110),
    func("BlendDataDynamicOverrides", "remove", "rna_Main_ID_remove").desc("Remove a dynamic override from the current blendfile").reports().params(PARAMS_111),
    func("BlendDataDynamicOverrides", "tag", "rna_Main_dynamic_overrides_tag").params(PARAMS_112),
    func("BlendDataDynamicOverrides", "fix_paths_rename_all", "rna_Main_ID_DynamicOverride_fix_paths_rename_all").desc("Rename the property paths in all dynamic override data. Since properties are overridden via string paths, it's needed to keep their dynamic overrides valid after they have been renamed").main().no_self().params(PARAMS_113),
];

pub fn collection_function(struct_name: &str, identifier: &str) -> Option<&'static FunctionDef> {
    FUNCTIONS
        .iter()
        .find(|f| f.struct_name == struct_name && f.identifier == identifier)
}

pub fn functions_for_struct(struct_name: &str) -> Vec<&'static FunctionDef> {
    FUNCTIONS.iter().filter(|f| f.struct_name == struct_name).collect()
}

// Local Main / ID model --------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct Id {
    /// Two-letter ID code value (`MAKE_ID2`).
    pub code: i32,
    pub type_name: &'static str,
    /// Collection identifier this ID lives in ("" when outside Main).
    pub collection: &'static str,
    /// Name without the two-character type prefix.
    pub name: String,
    pub users: i32,
    pub fake_user: bool,
    pub tag: i32,
    pub flag: i32,
    pub linked: bool,
    pub packed: bool,
    pub newid: Option<usize>,
    pub filepath: String,
    /// Object type for objects; subtype value for typed creations.
    pub subtype: i32,
    /// Data-block index for objects.
    pub data: Option<usize>,
    pub has_default_node_tree: bool,
    pub has_gpencil_data: bool,
    pub image_width: i32,
    pub image_height: i32,
    pub image_depth: i32,
    pub image_float_buffer: bool,
    pub image_stereo3d: bool,
    pub image_is_data: bool,
    pub image_tiled: bool,
}

impl Id {
    pub fn real_users(&self) -> i32 {
        self.users - if self.fake_user { 1 } else { 0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub ids: Vec<Option<Id>>,
    pub notifiers: u32,
    pub relations_tag_updates: u32,
    pub light_bake_running: bool,
    pub has_window_manager: bool,
    pub active_scene: Option<usize>,
    /// Recorded dynamic-override rename path fixes:
    /// (target, prefix, old name, new name, verify path).
    pub dynoverride_renames: Vec<(usize, String, String, String, bool)>,
    pub pack_operations: u32,
}

impl Main {
    pub fn get(&self, index: usize) -> Option<&Id> {
        self.ids.get(index).and_then(|id| id.as_ref())
    }

    pub fn collection_ids(&self, collection: &str) -> Vec<usize> {
        self.ids
            .iter()
            .enumerate()
            .filter(|(_, id)| id.as_ref().is_some_and(|id| id.collection == collection))
            .map(|(index, _)| index)
            .collect()
    }

    fn unique_name(&self, collection: &str, wanted: &str) -> String {
        let taken = |name: &str| {
            self.ids.iter().flatten().any(|id| {
                id.collection == collection && id.name == name
            })
        };
        if !taken(wanted) {
            return wanted.to_string();
        }
        let mut suffix = 1;
        loop {
            let tail = format!(".{suffix:03}");
            let keep = 255usize.saturating_sub(tail.len());
            let candidate = format!(
                "{}{}",
                wanted.chars().take(keep).collect::<String>(),
                tail
            );
            if !taken(&candidate) {
                return candidate;
            }
            suffix += 1;
        }
    }

    fn add_id(
        &mut self,
        collection: &'static str,
        code: &[u8; 2],
        type_name: &'static str,
        name: &str,
        decrement_users: bool,
    ) -> usize {
        let safe = rna_idname_validate(name);
        let unique = self.unique_name(collection, &safe);
        // BKE creation starts at one user; most `new` functions then
        // drop it so the data-block is orphaned until used.
        let users = if decrement_users { 0 } else { 1 };
        self.ids.push(Some(Id {
            code: make_id2(code),
            type_name,
            collection,
            name: unique,
            users,
            ..Id::default()
        }));
        self.notifiers += 1; // NC_ID | NA_ADDED
        self.ids.len() - 1
    }
}

/// Truncate to the ID name buffer and strip characters that cannot
/// appear in a valid UTF-8 ID name.
pub fn rna_idname_validate(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch == '\0' {
            break;
        }
        if out.len() + ch.len_utf8() > MAX_ID_NAME - 3 {
            break;
        }
        out.push(ch);
    }
    out
}

// ID removal -------------------------------------------------------------
/// `rna_Main_ID_remove` shared by every collection `remove` function.
pub fn rna_main_id_remove(
    main: &mut Main,
    id_index: usize,
    do_unlink: bool,
    do_id_user: bool,
    do_ui_user: bool,
) -> Result<(), String> {
    let id = main
        .get(id_index)
        .ok_or_else(|| "ID not found".to_string())?
        .clone();
    if id.tag & ID_TAG_NO_MAIN != 0 || id.flag & ID_FLAG_EMBEDDED_DATA != 0 {
        return Err(format!(
            "{} '{}' is outside of main database and cannot be removed from it",
            id.type_name, id.name
        ));
    }
    // Volume light probes (directly or via their object) cannot be
    // removed while baking runs.
    let mut light_probe_type: Option<i32> = None;
    if id.code == make_id2(b"OB") && id.subtype == OB_LIGHTPROBE {
        if let Some(data) = id.data.and_then(|d| main.get(d)) {
            light_probe_type = Some(data.subtype);
        }
    } else if id.code == make_id2(b"LP") {
        light_probe_type = Some(id.subtype);
    }
    if light_probe_type == Some(LIGHTPROBE_TYPE_VOLUME)
        && main.has_window_manager
        && main.light_bake_running
    {
        return Err(
            "Cannot remove volume light probes while light probe baking is running"
                .to_string(),
        );
    }
    if do_unlink {
        main.ids[id_index] = None;
        // Full redraw notifiers: window, active object, layer content.
        main.notifiers += 3;
        Ok(())
    } else if id.real_users() <= 0 {
        // do_id_user / do_ui_user only affect refcount bookkeeping of
        // referenced blocks; recorded here as notifier-free removal.
        let _ = (do_id_user, do_ui_user);
        main.ids[id_index] = None;
        Ok(())
    } else {
        Err(format!(
            "{} '{}' must have zero users to be removed, found {} (try with do_unlink=True parameter)",
            id.type_name,
            id.name,
            id.real_users()
        ))
    }
}

/// Dynamic-override rename path fixing (recorded).
pub fn rna_main_id_dynamic_override_fix_paths_rename_all(
    main: &mut Main,
    target_id: usize,
    prefix: &str,
    old_name: &str,
    new_name: &str,
    verify_path: bool,
) {
    main.dynoverride_renames.push((
        target_id,
        prefix.to_string(),
        old_name.to_string(),
        new_name.to_string(),
        verify_path,
    ));
}

/// Pack a linked ID hierarchy; returns the packed root index.
pub fn rna_main_pack_linked_ids_hierarchy(
    main: &mut Main,
    root_id: usize,
) -> Result<Option<usize>, String> {
    let root = main
        .get(root_id)
        .ok_or_else(|| "ID not found".to_string())?
        .clone();
    if !root.linked {
        return Err("Only linked IDs can be packed".to_string());
    }
    if root.packed {
        return Ok(Some(root_id));
    }
    main.pack_operations += 1;
    // The packed copy replaces the linked original; `newid` maps the
    // old index to the copy, then the mapping is cleared upstream.
    let mut packed = root.clone();
    packed.linked = false;
    packed.packed = true;
    packed.newid = None;
    main.ids.push(Some(packed));
    let packed_index = main.ids.len() - 1;
    if let Some(original) = &mut main.ids[root_id] {
        original.newid = Some(packed_index);
    }
    let result = main.get(root_id).and_then(|id| id.newid);
    for id in main.ids.iter_mut().flatten() {
        id.newid = None;
    }
    Ok(result)
}

// Creation functions -----------------------------------------------------
pub fn rna_main_cameras_new(main: &mut Main, name: &str) -> usize {
    main.add_id("cameras", b"CA", "Camera", name, true)
}

pub fn rna_main_scenes_new(main: &mut Main, name: &str) -> usize {
    // Scenes keep their initial user (no id_us_min upstream).
    main.add_id("scenes", b"SC", "Scene", name, false)
}

/// Scene removal refuses to delete the last local scene; with unlink
/// a replacement scene must take over as active first.
pub fn rna_main_scenes_remove(
    main: &mut Main,
    scene_index: usize,
    do_unlink: bool,
) -> Result<(), String> {
    let local_scenes: Vec<usize> = main
        .collection_ids("scenes")
        .into_iter()
        .filter(|&i| main.get(i).is_some_and(|id| !id.linked))
        .collect();
    let scene_name = main
        .get(scene_index)
        .map(|id| id.name.clone())
        .unwrap_or_default();
    let can_remove = local_scenes.len() > 1
        || !local_scenes.contains(&scene_index);
    if can_remove {
        if do_unlink {
            let replacement = local_scenes.iter().copied().find(|&i| i != scene_index);
            if let Some(replacement) = replacement {
                if main.active_scene == Some(scene_index) {
                    main.active_scene = Some(replacement);
                }
                return rna_main_id_remove(main, scene_index, do_unlink, true, true);
            }
        } else {
            return rna_main_id_remove(main, scene_index, do_unlink, true, true);
        }
    }
    Err(format!(
        "Scene '{scene_name}' is the last local one, cannot be removed"
    ))
}

/// Object type for a data-block code (`BKE_object_obdata_to_type`),
/// -1 when the ID type cannot be object data.
pub fn object_type_from_id_code(code: i32) -> i32 {
    let table: &[(&[u8; 2], i32)] = &[
        (b"ME", OB_MESH),
        (b"CU", OB_CURVES_LEGACY),
        (b"MB", OB_MBALL),
        (b"LA", OB_LAMP),
        (b"CA", OB_CAMERA),
        (b"LT", OB_LATTICE),
        (b"AR", OB_ARMATURE),
        (b"GD", OB_GPENCIL_LEGACY),
        (b"LP", OB_LIGHTPROBE),
        (b"CV", OB_CURVES),
        (b"PT", OB_POINTCLOUD),
        (b"VO", OB_VOLUME),
        (b"GP", OB_GREASE_PENCIL),
    ];
    // Speaker is ID_SPK = MAKE_ID2('S','K'); font/surface share Curve.
    if code == make_id2(b"SK") {
        return OB_SPEAKER;
    }
    for (letters, object_type) in table {
        if code == make_id2(letters) {
            return *object_type;
        }
    }
    -1
}

pub fn rna_main_objects_new(
    main: &mut Main,
    name: &str,
    data: Option<usize>,
) -> Result<usize, String> {
    let mut object_type = OB_EMPTY;
    if let Some(data_index) = data {
        let data_id = main
            .get(data_index)
            .ok_or_else(|| "ID not found".to_string())?
            .clone();
        if data_id.tag & ID_TAG_NO_MAIN != 0 {
            return Err(
                "Cannot create object in main database with an evaluated data data-block"
                    .to_string(),
            );
        }
        object_type = object_type_from_id_code(data_id.code);
        if object_type == -1 {
            return Err(format!(
                "ID type '{}' is not valid for an object",
                data_id.type_name
            ));
        }
        if let Some(stored) = &mut main.ids[data_index] {
            stored.users += 1;
        }
    }
    let index = main.add_id("objects", b"OB", "Object", name, false);
    if let Some(object) = &mut main.ids[index] {
        object.subtype = object_type;
        object.data = data;
    }
    Ok(index)
}

pub fn rna_main_materials_new(main: &mut Main, name: &str) -> usize {
    let index = main.add_id("materials", b"MA", "Material", name, true);
    if let Some(material) = &mut main.ids[index] {
        material.has_default_node_tree = true;
    }
    index
}

pub fn rna_main_materials_gpencil_data(main: &mut Main, material_index: usize) {
    if let Some(material) = main.ids.get_mut(material_index).and_then(|id| id.as_mut()) {
        material.has_gpencil_data = true;
    }
}

pub fn rna_main_materials_gpencil_remove(main: &mut Main, material_index: usize) {
    if let Some(material) = main.ids.get_mut(material_index).and_then(|id| id.as_mut()) {
        material.has_gpencil_data = false;
    }
}

/// Node-tree type enum items come from the live node registry; the
/// local model lists the standard tree types by identifier.
pub fn rna_main_nodetree_type_itemf() -> Vec<&'static str> {
    vec!["ShaderNodeTree", "CompositorNodeTree", "GeometryNodeTree", "TextureNodeTree"]
}

pub fn rna_main_nodetree_new(main: &mut Main, name: &str, type_value: i32) -> Option<usize> {
    if type_value < 0 || type_value as usize >= rna_main_nodetree_type_itemf().len() {
        return None;
    }
    let index = main.add_id("node_groups", b"NT", "NodeTree", name, true);
    if let Some(tree) = &mut main.ids[index] {
        tree.subtype = type_value;
    }
    Some(index)
}

pub fn rna_main_meshes_new(main: &mut Main, name: &str) -> usize {
    main.add_id("meshes", b"ME", "Mesh", name, true)
}

/// Mesh from object: only geometry-bearing object types are accepted.
pub fn rna_main_meshes_new_from_object(
    main: &mut Main,
    object_index: usize,
    preserve_all_data_layers: bool,
    has_depsgraph: bool,
) -> Result<usize, String> {
    let object = main
        .get(object_index)
        .ok_or_else(|| "ID not found".to_string())?
        .clone();
    match object.subtype {
        OB_FONT | OB_CURVES_LEGACY | OB_SURF | OB_MBALL | OB_MESH => {}
        _ => return Err("Object does not have geometry data".to_string()),
    }
    let _ = (preserve_all_data_layers, has_depsgraph);
    let index = main.add_id("meshes", b"ME", "Mesh", &object.name, false);
    Ok(index)
}

pub fn rna_main_lights_new(main: &mut Main, name: &str, type_value: i32) -> usize {
    let index = main.add_id("lights", b"LA", "Light", name, true);
    if let Some(light) = &mut main.ids[index] {
        light.subtype = type_value;
    }
    index
}

#[allow(clippy::too_many_arguments)]
pub fn rna_main_images_new(
    main: &mut Main,
    name: &str,
    width: i32,
    height: i32,
    alpha: bool,
    float_buffer: bool,
    stereo3d: bool,
    is_data: bool,
    tiled: bool,
) -> usize {
    let index = main.add_id("images", b"IM", "Image", name, true);
    if let Some(image) = &mut main.ids[index] {
        image.image_width = width;
        image.image_height = height;
        image.image_depth = if alpha { 32 } else { 24 };
        image.image_float_buffer = float_buffer;
        image.image_stereo3d = stereo3d;
        image.image_is_data = is_data;
        image.image_tiled = tiled;
    }
    index
}

/// Shared load logic: reuse an existing block for the same filepath
/// when `check_existing`, otherwise create; `loadable` models whether
/// the file could be read (false produces the upstream error report).
#[allow(clippy::too_many_arguments)]
fn load_id(
    main: &mut Main,
    collection: &'static str,
    code: &[u8; 2],
    type_name: &'static str,
    filepath: &str,
    check_existing: bool,
    loadable: bool,
    unsupported_message: &str,
    decrement_users: bool,
) -> Result<Option<usize>, String> {
    if check_existing {
        if let Some(existing) = main.ids.iter().position(|id| {
            id.as_ref().is_some_and(|id| {
                id.collection == collection && id.filepath == filepath
            })
        }) {
            if decrement_users {
                if let Some(id) = &mut main.ids[existing] {
                    id.users -= 1;
                }
            }
            main.notifiers += 1;
            return Ok(Some(existing));
        }
    }
    if !loadable {
        main.notifiers += 1;
        return Err(format!("Cannot read '{filepath}': {unsupported_message}"));
    }
    let base_name = filepath
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(filepath)
        .to_string();
    let index = main.add_id(collection, code, type_name, &base_name, decrement_users);
    if let Some(id) = &mut main.ids[index] {
        id.filepath = filepath.to_string();
    }
    Ok(Some(index))
}

pub fn rna_main_images_load(
    main: &mut Main,
    filepath: &str,
    check_existing: bool,
    loadable: bool,
) -> Result<Option<usize>, String> {
    load_id(main, "images", b"IM", "Image", filepath, check_existing, loadable,
            "unsupported image format", true)
}

pub fn rna_main_lattices_new(main: &mut Main, name: &str) -> usize {
    main.add_id("lattices", b"LT", "Lattice", name, true)
}

pub fn rna_main_curves_new(main: &mut Main, name: &str, type_value: i32) -> usize {
    let index = main.add_id("curves", b"CU", "Curve", name, true);
    if let Some(curve) = &mut main.ids[index] {
        curve.subtype = type_value;
    }
    index
}

pub fn rna_main_metaballs_new(main: &mut Main, name: &str) -> usize {
    main.add_id("metaballs", b"MB", "MetaBall", name, true)
}

pub fn rna_main_fonts_load(
    main: &mut Main,
    filepath: &str,
    check_existing: bool,
    loadable: bool,
) -> Result<Option<usize>, String> {
    // Fonts keep their initial user upstream (no id_us_min).
    load_id(main, "fonts", b"VF", "VectorFont", filepath, check_existing, loadable,
            "unsupported font format", false)
}

pub fn rna_main_textures_new(main: &mut Main, name: &str, type_value: i32) -> usize {
    let index = main.add_id("textures", b"TE", "Texture", name, true);
    if let Some(texture) = &mut main.ids[index] {
        texture.subtype = type_value;
    }
    index
}

pub fn rna_main_brushes_new(main: &mut Main, name: &str, mode: i32) -> usize {
    let index = main.add_id("brushes", b"BR", "Brush", name, true);
    if let Some(brush) = &mut main.ids[index] {
        brush.subtype = mode;
    }
    index
}

pub fn rna_main_brush_gpencil_data(main: &mut Main, brush_index: usize) {
    if let Some(brush) = main.ids.get_mut(brush_index).and_then(|id| id.as_mut()) {
        brush.has_gpencil_data = true;
    }
}

pub fn rna_main_worlds_new(main: &mut Main, name: &str) -> usize {
    let index = main.add_id("worlds", b"WO", "World", name, true);
    if let Some(world) = &mut main.ids[index] {
        world.has_default_node_tree = true;
    }
    index
}

pub fn rna_main_collections_new(main: &mut Main, name: &str) -> usize {
    // Collections keep their initial user upstream.
    main.add_id("collections", b"GR", "Collection", name, false)
}

pub fn rna_main_speakers_new(main: &mut Main, name: &str) -> usize {
    main.add_id("speakers", b"SK", "Speaker", name, true)
}

pub fn rna_main_sounds_load(
    main: &mut Main,
    filepath: &str,
    check_existing: bool,
    loadable: bool,
) -> Result<Option<usize>, String> {
    load_id(main, "sounds", b"SO", "Sound", filepath, check_existing, loadable,
            "unsupported sound format", true)
}

pub fn rna_main_texts_new(main: &mut Main, name: &str) -> usize {
    main.add_id("texts", b"TX", "Text", name, false)
}

pub fn rna_main_texts_load(
    main: &mut Main,
    filepath: &str,
    is_internal: bool,
    loadable: bool,
) -> Result<Option<usize>, String> {
    let _ = is_internal;
    load_id(main, "texts", b"TX", "Text", filepath, false, loadable,
            "unable to load text", false)
}

pub fn rna_main_armatures_new(main: &mut Main, name: &str) -> usize {
    main.add_id("armatures", b"AR", "Armature", name, true)
}

pub fn rna_main_actions_new(main: &mut Main, name: &str) -> usize {
    let index = main.add_id("actions", b"AC", "Action", name, true);
    if let Some(action) = &mut main.ids[index] {
        action.fake_user = false; // id_fake_user_clear
    }
    index
}

pub fn rna_main_particles_new(main: &mut Main, name: &str) -> usize {
    main.add_id("particles", b"PA", "ParticleSettings", name, true)
}

pub fn rna_main_palettes_new(main: &mut Main, name: &str) -> usize {
    main.add_id("palettes", b"PL", "Palette", name, true)
}

pub fn rna_main_movieclip_load(
    main: &mut Main,
    filepath: &str,
    check_existing: bool,
    loadable: bool,
) -> Result<Option<usize>, String> {
    let result = load_id(main, "movieclips", b"MC", "MovieClip", filepath,
                         check_existing, loadable, "unable to load movie clip", true);
    if let Ok(Some(_)) = &result {
        main.relations_tag_updates += 1; // DEG_relations_tag_update
    }
    result
}

pub fn rna_main_mask_new(main: &mut Main, name: &str) -> usize {
    main.add_id("masks", b"MS", "Mask", name, true)
}

pub fn rna_main_linestyles_new(main: &mut Main, name: &str) -> usize {
    main.add_id("linestyles", b"LS", "FreestyleLineStyle", name, true)
}

pub fn rna_main_lightprobe_new(main: &mut Main, name: &str, type_value: i32) -> usize {
    let index = main.add_id("lightprobes", b"LP", "LightProbe", name, true);
    if let Some(probe) = &mut main.ids[index] {
        probe.subtype = type_value;
    }
    index
}

pub fn rna_main_annotations_new(main: &mut Main, name: &str) -> usize {
    main.add_id("annotations", b"GD", "Annotation", name, true)
}

pub fn rna_main_grease_pencils_new(main: &mut Main, name: &str) -> usize {
    main.add_id("grease_pencils", b"GP", "GreasePencil", name, true)
}

pub fn rna_main_hair_curves_new(main: &mut Main, name: &str) -> usize {
    main.add_id("hair_curves", b"CV", "Curves", name, true)
}

pub fn rna_main_pointclouds_new(main: &mut Main, name: &str) -> usize {
    main.add_id("pointclouds", b"PT", "PointCloud", name, true)
}

pub fn rna_main_volumes_new(main: &mut Main, name: &str) -> usize {
    main.add_id("volumes", b"VO", "Volume", name, true)
}

pub fn rna_main_dynamic_overrides_new(main: &mut Main, name: &str) -> usize {
    main.add_id("dynamic_overrides", b"OV", "DynamicOverride", name, true)
}

// Tag functions ----------------------------------------------------------
/// (collection identifier, listbase name, ID code) for every generated
/// `rna_Main_<name>_tag` function, in upstream macro order. Note the
/// singular `linestyle` function name upstream.
pub const TAG_FUNCTIONS: &[(&str, &str, &[u8; 2])] = &[
    ("cameras", "cameras", b"CA"),
    ("scenes", "scenes", b"SC"),
    ("objects", "objects", b"OB"),
    ("materials", "materials", b"MA"),
    ("node_groups", "nodetrees", b"NT"),
    ("meshes", "meshes", b"ME"),
    ("lights", "lights", b"LA"),
    ("libraries", "libraries", b"LI"),
    ("screens", "screens", b"SR"),
    ("window_managers", "wm", b"WM"),
    ("images", "images", b"IM"),
    ("lattices", "lattices", b"LT"),
    ("curves", "curves", b"CU"),
    ("metaballs", "metaballs", b"MB"),
    ("fonts", "fonts", b"VF"),
    ("textures", "textures", b"TE"),
    ("brushes", "brushes", b"BR"),
    ("worlds", "worlds", b"WO"),
    ("collections", "collections", b"GR"),
    ("texts", "texts", b"TX"),
    ("speakers", "speakers", b"SK"),
    ("sounds", "sounds", b"SO"),
    ("armatures", "armatures", b"AR"),
    ("actions", "actions", b"AC"),
    ("particles", "particles", b"PA"),
    ("palettes", "palettes", b"PL"),
    ("annotations", "gpencils", b"GD"),
    ("grease_pencils", "grease_pencils", b"GP"),
    ("movieclips", "movieclips", b"MC"),
    ("masks", "masks", b"MS"),
    ("linestyles", "linestyles", b"LS"),
    ("cache_files", "cachefiles", b"CF"),
    ("paint_curves", "paintcurves", b"PC"),
    ("workspaces", "workspaces", b"WS"),
    ("lightprobes", "lightprobes", b"LP"),
    ("hair_curves", "hair_curves", b"CV"),
    ("pointclouds", "pointclouds", b"PT"),
    ("volumes", "volumes", b"VO"),
    ("dynamic_overrides", "dynamic_overrides", b"OV"),
];

/// Set or clear `ID_TAG_DOIT` on every ID in a collection.
pub fn rna_main_tag_collection(main: &mut Main, collection: &str, value: bool) {
    for id in main.ids.iter_mut().flatten() {
        if id.collection == collection {
            if value {
                id.tag |= ID_TAG_DOIT;
            } else {
                id.tag &= !ID_TAG_DOIT;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_counts() {
        assert_eq!(STRUCTS.len(), 39);
        assert_eq!(FUNCTIONS.len(), 114);
        assert_eq!(TAG_FUNCTIONS.len(), 39);
        let cameras_new = collection_function("BlendDataCameras", "new").unwrap();
        assert_eq!(cameras_new.params[0].default_string, "Camera");
        assert!(cameras_new.params[0].required);
        let pack = collection_function("BlendData", "pack_linked_ids_hierarchy").unwrap();
        assert!(pack.use_reports);
        let fix = collection_function("BlendDataDynamicOverrides", "fix_paths_rename_all")
            .unwrap();
        assert!(fix.use_main && fix.no_self);
        assert_eq!(fix.params[1].maxlength, MAX_ID_NAME);
    }

    #[test]
    fn creation_uniquifies_and_drops_users() {
        let mut main = Main::default();
        let first = rna_main_cameras_new(&mut main, "Camera");
        let second = rna_main_cameras_new(&mut main, "Camera");
        assert_eq!(main.get(first).unwrap().name, "Camera");
        assert_eq!(main.get(second).unwrap().name, "Camera.001");
        assert_eq!(main.get(first).unwrap().users, 0);
        let scene = rna_main_scenes_new(&mut main, "Scene");
        assert_eq!(main.get(scene).unwrap().users, 1);
        let material = rna_main_materials_new(&mut main, "Material");
        assert!(main.get(material).unwrap().has_default_node_tree);
        rna_main_materials_gpencil_data(&mut main, material);
        assert!(main.get(material).unwrap().has_gpencil_data);
        rna_main_materials_gpencil_remove(&mut main, material);
        assert!(!main.get(material).unwrap().has_gpencil_data);
    }

    #[test]
    fn object_creation_validates_data() {
        let mut main = Main::default();
        let mesh = rna_main_meshes_new(&mut main, "Mesh");
        let object = rna_main_objects_new(&mut main, "Cube", Some(mesh)).unwrap();
        assert_eq!(main.get(object).unwrap().subtype, OB_MESH);
        assert_eq!(main.get(mesh).unwrap().users, 1);
        let empty = rna_main_objects_new(&mut main, "Empty", None).unwrap();
        assert_eq!(main.get(empty).unwrap().subtype, OB_EMPTY);
        let scene = rna_main_scenes_new(&mut main, "Scene");
        assert!(rna_main_objects_new(&mut main, "Bad", Some(scene)).is_err());
        assert!(rna_main_meshes_new_from_object(&mut main, object, false, false).is_ok());
        assert!(rna_main_meshes_new_from_object(&mut main, empty, false, false).is_err());
    }

    #[test]
    fn removal_rules() {
        let mut main = Main::default();
        let mesh = rna_main_meshes_new(&mut main, "Mesh");
        // Zero users: plain removal works.
        rna_main_id_remove(&mut main, mesh, false, true, true).unwrap();
        assert!(main.get(mesh).is_none());
        let mesh = rna_main_meshes_new(&mut main, "Mesh");
        main.ids[mesh].as_mut().unwrap().users = 2;
        let err = rna_main_id_remove(&mut main, mesh, false, true, true).unwrap_err();
        assert!(err.contains("must have zero users"));
        rna_main_id_remove(&mut main, mesh, true, true, true).unwrap();
        // Embedded / outside-main rejection.
        let mesh = rna_main_meshes_new(&mut main, "Mesh");
        main.ids[mesh].as_mut().unwrap().flag |= ID_FLAG_EMBEDDED_DATA;
        assert!(rna_main_id_remove(&mut main, mesh, true, true, true).is_err());
        // Volume probe bake guard.
        let probe = rna_main_lightprobe_new(&mut main, "Probe", LIGHTPROBE_TYPE_VOLUME);
        main.has_window_manager = true;
        main.light_bake_running = true;
        assert!(rna_main_id_remove(&mut main, probe, true, true, true).is_err());
    }

    #[test]
    fn scene_removal_and_loads_and_tags() {
        let mut main = Main::default();
        let scene = rna_main_scenes_new(&mut main, "Scene");
        main.active_scene = Some(scene);
        assert!(rna_main_scenes_remove(&mut main, scene, true).is_err());
        let other = rna_main_scenes_new(&mut main, "Other");
        rna_main_scenes_remove(&mut main, scene, true).unwrap();
        assert_eq!(main.active_scene, Some(other));

        let image = rna_main_images_load(&mut main, "/tmp/a.png", false, true)
            .unwrap()
            .unwrap();
        let again = rna_main_images_load(&mut main, "/tmp/a.png", true, true)
            .unwrap()
            .unwrap();
        assert_eq!(image, again);
        assert!(rna_main_images_load(&mut main, "/tmp/b.xyz", false, false).is_err());

        rna_main_tag_collection(&mut main, "images", true);
        assert_ne!(main.get(image).unwrap().tag & ID_TAG_DOIT, 0);
        rna_main_tag_collection(&mut main, "images", false);
        assert_eq!(main.get(image).unwrap().tag & ID_TAG_DOIT, 0);
    }

    #[test]
    fn pack_linked_hierarchy() {
        let mut main = Main::default();
        let mesh = rna_main_meshes_new(&mut main, "Mesh");
        assert!(rna_main_pack_linked_ids_hierarchy(&mut main, mesh).is_err());
        main.ids[mesh].as_mut().unwrap().linked = true;
        let packed = rna_main_pack_linked_ids_hierarchy(&mut main, mesh)
            .unwrap()
            .unwrap();
        assert!(main.get(packed).unwrap().packed);
        assert!(!main.get(packed).unwrap().linked);
    }
}
