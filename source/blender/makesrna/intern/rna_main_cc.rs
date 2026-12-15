//! RNA definition of `BlendData` (`bpy.data`) and `BlendFileColorspace`.
//!
//! Ports the struct/property metadata (including the full table of
//! data-block collections), the OCIO config-source enum with verified
//! values, and the accessor logic over a local `Main` stand-in:
//! autopack flag, saved/dirty state, filepath, file version triple,
//! colorspace queries and the `all_ids` iterator. Live-kernel pieces
//! (real OpenColorIO config lookup, window-manager saved flag, project
//! callback, per-collection `RNA_def_main_*` function registration from
//! rna_main_api) are modelled as fields / named references.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_main.cc";
pub const ORIGINAL_LINES: u32 = 740;
pub const STATUS: &str = "written-partial: BlendData/BlendFileColorspace metadata, all 40 collection definitions, OCIO source enum and accessors ported over a local Main model; omitted live-kernel effects: real IMB/OpenColorIO config path/source/working-space lookup (modelled as fields), wmWindowManager file_saved lookup (modelled as a field), BlenderProject write-callback creation, per-collection RNA_def_main_* function bodies (defined in rna_main_api), MainAllIDsIterator traversal over real ID listbases (modelled over stored ID names), translation contexts recorded but not applied";

/// `FILE_MAX` from BLI_path_utils.hh.
pub const FILE_MAX: usize = 1024;
/// `G_FILE_AUTOPACK` from BKE_global.hh.
pub const G_FILE_AUTOPACK: i32 = 1 << 0;

// ---------------------------------------------------------------------------
// Metadata types (local stand-ins for the RNA builder surface)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    IntArray,
    String,
    Enum,
    Pointer,
    Collection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: &'static str,
    pub description: &'static str,
}

const fn enum_item(value: i32, identifier: &'static str, name: &'static str, desc: &'static str) -> EnumItem {
    EnumItem { value, identifier, icon: 0, name, description: desc }
}

/// Values verified against `ColorManagedConfigSource` in
/// IMB_colormanagement.hh (EnvBlenderOCIO=0 .. Fallback=4).
pub const OCIO_CONFIG_SOURCE_ITEMS: &[EnumItem] = &[
    enum_item(0, "BLENDER_OCIO", "BLENDER_OCIO environment variable",
              "The BLENDER_OCIO environment variable"),
    enum_item(1, "OCIO", "OCIO environment variable", "The OCIO environment variable"),
    enum_item(2, "PROJECT", "Project",
              "The active project's OpenColorIO configuration setting"),
    enum_item(3, "BLENDER", "Blender",
              "The OpenColorIO configuration bundled with Blender"),
    enum_item(4, "FALLBACK", "Fallback",
              "The built-in fallback configuration, if loading other configurations failed"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub kind: PropKind,
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub editable: bool,
    pub never_null: bool,
    pub array_len: usize,
    pub range: (i64, i64),
    pub maxlength: usize,
    pub struct_type: &'static str,
    pub enum_items: &'static [EnumItem],
    pub getter: &'static str,
    pub setter: &'static str,
    pub length_func: &'static str,
    pub item_func: &'static str,
    pub translation_context: &'static str,
    pub py_copy: bool,
    pub enum_no_context: bool,
    pub override_no_comparison: bool,
}

const fn prop(struct_name: &'static str, identifier: &'static str, kind: PropKind) -> PropDef {
    PropDef {
        struct_name,
        identifier,
        kind,
        subtype: "",
        label: "",
        description: "",
        editable: true,
        never_null: false,
        array_len: 0,
        range: (i64::MIN, i64::MAX),
        maxlength: 0,
        struct_type: "",
        enum_items: &[],
        getter: "",
        setter: "",
        length_func: "",
        item_func: "",
        translation_context: "",
        py_copy: false,
        enum_no_context: false,
        override_no_comparison: true,
    }
}

impl PropDef {
    const fn subtype(mut self, v: &'static str) -> Self { self.subtype = v; self }
    const fn label(mut self, v: &'static str) -> Self { self.label = v; self }
    const fn desc(mut self, v: &'static str) -> Self { self.description = v; self }
    const fn readonly(mut self) -> Self { self.editable = false; self }
    const fn never_null(mut self) -> Self { self.never_null = true; self }
    const fn array_len(mut self, v: usize) -> Self { self.array_len = v; self }
    const fn range(mut self, lo: i64, hi: i64) -> Self { self.range = (lo, hi); self }
    const fn maxlength(mut self, v: usize) -> Self { self.maxlength = v; self }
    const fn struct_type(mut self, v: &'static str) -> Self { self.struct_type = v; self }
    const fn items(mut self, v: &'static [EnumItem]) -> Self { self.enum_items = v; self }
    const fn getter(mut self, v: &'static str) -> Self { self.getter = v; self }
    const fn setter(mut self, v: &'static str) -> Self { self.setter = v; self }
    const fn length_func(mut self, v: &'static str) -> Self { self.length_func = v; self }
    const fn item_func(mut self, v: &'static str) -> Self { self.item_func = v; self }
    const fn context(mut self, v: &'static str) -> Self { self.translation_context = v; self }
    const fn py_copy(mut self) -> Self { self.py_copy = true; self }
    const fn enum_no_context(mut self) -> Self { self.enum_no_context = true; self }
    const fn no_override_compare(mut self) -> Self { self.override_no_comparison = false; self }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
}

pub const STRUCTS: &[StructDef] = &[
    StructDef {
        identifier: "BlendFileColorspace",
        label: "Blend-File Color Space",
        description: "Information about the color space used for data-blocks in a blend file",
        icon: "",
    },
    StructDef {
        identifier: "BlendData",
        label: "Blend-File Data",
        description: "Main data structure representing a .blend file and all its data-blocks",
        icon: "ICON_BLENDER",
    },
];

/// One row of the upstream collection table: the `BlendData` collection
/// property plus the `RNA_def_main_*` hook that adds its functions
/// (`""` where upstream passes `nullptr`, i.e. `shape_keys`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MainCollectionDef {
    pub identifier: &'static str,
    pub type_name: &'static str,
    pub iter_begin: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub def_func: &'static str,
}

const fn coll(
    identifier: &'static str,
    type_name: &'static str,
    iter_begin: &'static str,
    name: &'static str,
    description: &'static str,
    def_func: &'static str,
) -> MainCollectionDef {
    MainCollectionDef { identifier, type_name, iter_begin, name, description, def_func }
}

/// The collection table in upstream order (40 entries).
pub const MAIN_COLLECTIONS: &[MainCollectionDef] = &[
    coll("cameras", "Camera", "rna_Main_cameras_begin", "Cameras", "Camera data-blocks", "RNA_def_main_cameras"),
    coll("scenes", "Scene", "rna_Main_scenes_begin", "Scenes", "Scene data-blocks", "RNA_def_main_scenes"),
    coll("objects", "Object", "rna_Main_objects_begin", "Objects", "Object data-blocks", "RNA_def_main_objects"),
    coll("materials", "Material", "rna_Main_materials_begin", "Materials", "Material data-blocks", "RNA_def_main_materials"),
    coll("node_groups", "NodeTree", "rna_Main_nodetrees_begin", "Node Groups", "Node group data-blocks", "RNA_def_main_node_groups"),
    coll("meshes", "Mesh", "rna_Main_meshes_begin", "Meshes", "Mesh data-blocks", "RNA_def_main_meshes"),
    coll("lights", "Light", "rna_Main_lights_begin", "Lights", "Light data-blocks", "RNA_def_main_lights"),
    coll("libraries", "Library", "rna_Main_libraries_begin", "Libraries", "Library data-blocks", "RNA_def_main_libraries"),
    coll("screens", "Screen", "rna_Main_screens_begin", "Screens", "Screen data-blocks", "RNA_def_main_screens"),
    coll("window_managers", "WindowManager", "rna_Main_wm_begin", "Window Managers", "Window manager data-blocks", "RNA_def_main_window_managers"),
    coll("images", "Image", "rna_Main_images_begin", "Images", "Image data-blocks", "RNA_def_main_images"),
    coll("lattices", "Lattice", "rna_Main_lattices_begin", "Lattices", "Lattice data-blocks", "RNA_def_main_lattices"),
    coll("curves", "Curve", "rna_Main_curves_begin", "Curves", "Curve data-blocks", "RNA_def_main_curves"),
    coll("metaballs", "MetaBall", "rna_Main_metaballs_begin", "Metaballs", "Metaball data-blocks", "RNA_def_main_metaballs"),
    coll("fonts", "VectorFont", "rna_Main_fonts_begin", "Vector Fonts", "Vector font data-blocks", "RNA_def_main_fonts"),
    coll("textures", "Texture", "rna_Main_textures_begin", "Textures", "Texture data-blocks", "RNA_def_main_textures"),
    coll("brushes", "Brush", "rna_Main_brushes_begin", "Brushes", "Brush data-blocks", "RNA_def_main_brushes"),
    coll("worlds", "World", "rna_Main_worlds_begin", "Worlds", "World data-blocks", "RNA_def_main_worlds"),
    coll("collections", "Collection", "rna_Main_collections_begin", "Collections", "Collection data-blocks", "RNA_def_main_collections"),
    coll("shape_keys", "Key", "rna_Main_shapekeys_begin", "Shape Keys", "Shape Key data-blocks", ""),
    coll("texts", "Text", "rna_Main_texts_begin", "Texts", "Text data-blocks", "RNA_def_main_texts"),
    coll("speakers", "Speaker", "rna_Main_speakers_begin", "Speakers", "Speaker data-blocks", "RNA_def_main_speakers"),
    coll("sounds", "Sound", "rna_Main_sounds_begin", "Sounds", "Sound data-blocks", "RNA_def_main_sounds"),
    coll("armatures", "Armature", "rna_Main_armatures_begin", "Armatures", "Armature data-blocks", "RNA_def_main_armatures"),
    coll("actions", "Action", "rna_Main_actions_begin", "Actions", "Action data-blocks", "RNA_def_main_actions"),
    coll("particles", "ParticleSettings", "rna_Main_particles_begin", "Particles", "Particle data-blocks", "RNA_def_main_particles"),
    coll("palettes", "Palette", "rna_Main_palettes_begin", "Palettes", "Palette data-blocks", "RNA_def_main_palettes"),
    coll("annotations", "Annotation", "rna_Main_gpencils_begin", "Annotation", "Annotation data-blocks (legacy Grease Pencil)", "RNA_def_main_annotations"),
    coll("grease_pencils", "GreasePencil", "rna_Main_grease_pencils_begin", "Grease Pencil", "Grease Pencil data-blocks", "RNA_def_main_grease_pencil"),
    coll("movieclips", "MovieClip", "rna_Main_movieclips_begin", "Movie Clips", "Movie Clip data-blocks", "RNA_def_main_movieclips"),
    coll("masks", "Mask", "rna_Main_masks_begin", "Masks", "Masks data-blocks", "RNA_def_main_masks"),
    coll("linestyles", "FreestyleLineStyle", "rna_Main_linestyles_begin", "Line Styles", "Line Style data-blocks", "RNA_def_main_linestyles"),
    coll("cache_files", "CacheFile", "rna_Main_cachefiles_begin", "Cache Files", "Cache Files data-blocks", "RNA_def_main_cachefiles"),
    coll("paint_curves", "PaintCurve", "rna_Main_paintcurves_begin", "Paint Curves", "Paint Curves data-blocks", "RNA_def_main_paintcurves"),
    coll("workspaces", "WorkSpace", "rna_Main_workspaces_begin", "Workspaces", "Workspace data-blocks", "RNA_def_main_workspaces"),
    coll("lightprobes", "LightProbe", "rna_Main_lightprobes_begin", "Light Probes", "Light Probe data-blocks", "RNA_def_main_lightprobes"),
    coll("hair_curves", "Curves", "rna_Main_hair_curves_begin", "Hair Curves", "Hair curve data-blocks", "RNA_def_main_hair_curves"),
    coll("pointclouds", "PointCloud", "rna_Main_pointclouds_begin", "Point Clouds", "Point cloud data-blocks", "RNA_def_main_pointclouds"),
    coll("volumes", "Volume", "rna_Main_volumes_begin", "Volumes", "Volume data-blocks", "RNA_def_main_volumes"),
    coll("dynamic_overrides", "DynamicOverride", "rna_Main_dynamic_overrides_begin", "Dynamic Overrides", "Dynamic Overrides data-blocks", "RNA_def_main_dynamic_overrides"),
];

/// Listbase names that get a generated `rna_Main_<name>_begin` iterator
/// (40, using the DNA spellings `nodetrees`/`wm`/`shapekeys`/`gpencils`).
pub const MAIN_LISTBASES: &[&str] = &[
    "actions", "armatures", "brushes", "cachefiles", "cameras", "collections",
    "curves", "dynamic_overrides", "fonts", "gpencils", "grease_pencils",
    "hair_curves", "images", "lattices", "libraries", "lightprobes", "lights",
    "linestyles", "masks", "materials", "meshes", "metaballs", "movieclips",
    "nodetrees", "objects", "paintcurves", "palettes", "particles",
    "pointclouds", "scenes", "screens", "shapekeys", "sounds", "speakers",
    "texts", "textures", "volumes", "wm", "workspaces", "worlds",
];

/// Non-collection properties of both structs, in definition order.
/// Collection properties are generated from `MAIN_COLLECTIONS` by
/// `blend_data_collection_props` (plus `all_ids`, included here).
pub const PROPERTIES: &[PropDef] = &[
    // BlendFileColorspace (rna_def_main_colorspace)
    prop("BlendFileColorspace", "working_space", PropKind::Enum)
        .enum_no_context().readonly().label("Working Space")
        .desc("Color space used for all scene linear colors in this file, and for compositing, shader and geometry nodes processing")
        .context("BLT_I18NCONTEXT_COLOR_MANAGEMENT")
        .getter("rna_MainColorspace_working_space_get")
        .item_func("rna_MainColorspace_working_space_itemf"),
    prop("BlendFileColorspace", "working_space_interop_id", PropKind::String)
        .readonly().label("Working Space Interop ID")
        .desc("Unique identifier for common color spaces, as defined by the Color Interop Forum. May be empty if there is no interop ID for the working space. Common values are lin_rec709_scene, lin_rec2020_scene and lin_ap1_scene (for ACEScg)")
        .getter("rna_MainColorspace_working_space_interop_id_get")
        .length_func("rna_MainColorspace_working_space_interop_id_length"),
    prop("BlendFileColorspace", "is_missing_opencolorio_config", PropKind::Bool)
        .readonly().getter("rna_MainColorspace_is_missing_opencolorio_config_get")
        .label("Missing OpenColorIO Configuration")
        .desc("A color space, view or display was not found, which likely means the OpenColorIO config used to create this blend file is missing"),
    prop("BlendFileColorspace", "is_failed_opencolorio_config", PropKind::Bool)
        .readonly().getter("rna_MainColorspace_is_failed_opencolorio_config_get")
        .label("Failed OpenColorIO Configuration")
        .desc("The requested OpenColorIO config failed to load"),
    prop("BlendFileColorspace", "ocio_config_path", PropKind::String)
        .subtype("PROP_FILEPATH").maxlength(FILE_MAX).readonly()
        .getter("rna_MainColorspace_ocio_config_path_get")
        .length_func("rna_MainColorspace_ocio_config_path_length")
        .label("OpenColorIO Configuration")
        .desc("File path or URI of the OpenColorIO configuration currently in use"),
    prop("BlendFileColorspace", "ocio_config_source", PropKind::Enum)
        .readonly().items(OCIO_CONFIG_SOURCE_ITEMS)
        .getter("rna_MainColorspace_ocio_config_source_get")
        .label("OpenColorIO Configuration Source")
        .desc("Where the OpenColorIO configuration came from")
        .context("BLT_I18NCONTEXT_EDITOR_PREFERENCES"),
    // BlendData scalars (RNA_def_main)
    prop("BlendData", "filepath", PropKind::String)
        .subtype("PROP_FILEPATH").maxlength(FILE_MAX)
        .getter("rna_Main_filepath_get").length_func("rna_Main_filepath_length")
        .readonly().label("Filename").desc("Path to the .blend file"),
    prop("BlendData", "is_dirty", PropKind::Bool)
        .readonly().getter("rna_Main_is_dirty_get")
        .label("File Has Unsaved Changes").desc("Have recent edits been saved to disk"),
    prop("BlendData", "is_saved", PropKind::Bool)
        .readonly().getter("rna_Main_is_saved_get")
        .label("File is Saved")
        .desc("Has the current session been saved to disk as a .blend file"),
    prop("BlendData", "use_autopack", PropKind::Bool)
        .getter("rna_Main_use_autopack_get").setter("rna_Main_use_autopack_set")
        .label("Use Auto-Pack")
        .desc("Automatically pack all external data into .blend file"),
    prop("BlendData", "version", PropKind::IntArray)
        .array_len(3).subtype("PROP_XYZ").label("Version")
        .desc("File format version the .blend file was saved with")
        .range(0, i32::MAX as i64).getter("rna_Main_version_get").readonly().py_copy(),
    prop("BlendData", "colorspace", PropKind::Pointer)
        .never_null().struct_type("BlendFileColorspace")
        .getter("rna_Main_colorspace_get").label("Color Space")
        .desc("Information about the color space used for data-blocks in a blend file"),
    prop("BlendData", "all_ids", PropKind::Collection)
        .readonly().no_override_compare().struct_type("ID")
        .getter("rna_iterator_BlendData_all_ids_begin")
        .label("All Data-Blocks")
        .desc("Read-only list of all IDs listed in Blender data-base. Warning: Order is not guaranteed and should be considered an internal implementation detail"),
    prop("BlendData", "project", PropKind::Pointer)
        .readonly().struct_type("BlenderProject")
        .getter("rna_Main_blender_project_get").label("Project")
        .desc("The currently active Blender project, if any")
        .context("BLT_I18NCONTEXT_EDITOR_PREFERENCES"),
];

/// The collection properties `RNA_def_main` creates from the table,
/// each wired to the generic listbase iterator functions.
pub fn blend_data_collection_props() -> Vec<PropDef> {
    MAIN_COLLECTIONS
        .iter()
        .map(|c| {
            prop("BlendData", c.identifier, PropKind::Collection)
                .struct_type(c.type_name)
                .getter(c.iter_begin)
                .label(c.name)
                .desc(c.description)
        })
        .collect()
}

pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}

// ---------------------------------------------------------------------------
// Local Main model + accessors
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct MainColorspace {
    pub scene_linear_name: String,
    pub is_missing_opencolorio_config: bool,
    pub is_failed_opencolorio_config: bool,
    // Modelled IMB state.
    pub ocio_config_path: String,
    pub ocio_config_source: i32,
    /// (name, interop_id) pairs the config knows, in item order.
    pub working_spaces: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub filepath: String,
    pub versionfile: i32,
    pub subversionfile: i32,
    pub colorspace: MainColorspace,
    /// `G.fileflags` stand-in (autopack lives here, not on Main).
    pub fileflags: i32,
    /// First window manager's `file_saved`; `None` = no window manager.
    pub wm_file_saved: Option<bool>,
    pub has_project: bool,
    /// ID names per collection identifier, for iteration.
    pub collections: Vec<(String, Vec<String>)>,
}

impl Main {
    pub fn collection(&self, identifier: &str) -> &[String] {
        self.collections
            .iter()
            .find(|(name, _)| name == identifier)
            .map(|(_, ids)| ids.as_slice())
            .unwrap_or(&[])
    }
}

pub fn rna_main_use_autopack_get(main: &Main) -> bool {
    main.fileflags & G_FILE_AUTOPACK != 0
}

pub fn rna_main_use_autopack_set(main: &mut Main, value: bool) {
    if value {
        main.fileflags |= G_FILE_AUTOPACK;
    } else {
        main.fileflags &= !G_FILE_AUTOPACK;
    }
}

pub fn rna_main_is_saved_get(main: &Main) -> bool {
    !main.filepath.is_empty()
}

/// Dirty when the window manager says unsaved; with no window manager
/// upstream conservatively reports dirty.
pub fn rna_main_is_dirty_get(main: &Main) -> bool {
    match main.wm_file_saved {
        Some(saved) => !saved,
        None => true,
    }
}

pub fn rna_main_filepath_get(main: &Main) -> &str {
    &main.filepath
}

pub fn rna_main_filepath_length(main: &Main) -> usize {
    main.filepath.len()
}

/// The setter exists upstream only inside `#if 0`; kept for parity.
pub fn rna_main_filepath_set(main: &mut Main, value: &str) {
    main.filepath = value.chars().take(FILE_MAX - 1).collect();
}

pub fn rna_main_colorspace_get(main: &Main) -> &MainColorspace {
    &main.colorspace
}

pub fn rna_main_colorspace_ocio_config_path_get(cs: &MainColorspace) -> &str {
    &cs.ocio_config_path
}

pub fn rna_main_colorspace_ocio_config_path_length(cs: &MainColorspace) -> usize {
    cs.ocio_config_path.len()
}

pub fn rna_main_colorspace_ocio_config_source_get(cs: &MainColorspace) -> i32 {
    cs.ocio_config_source
}

/// Index of the scene-linear space in the item list, -1 when unknown.
pub fn rna_main_colorspace_working_space_get(cs: &MainColorspace) -> i32 {
    cs.working_spaces
        .iter()
        .position(|(name, _)| *name == cs.scene_linear_name)
        .map(|i| i as i32)
        .unwrap_or(-1)
}

/// Dynamic enum items for `working_space`, built from the config.
pub fn rna_main_colorspace_working_space_itemf(cs: &MainColorspace) -> Vec<EnumItem> {
    // Identifiers/names borrow from the model, so leak-free owned items
    // are represented with static placeholders plus the value; callers
    // needing labels use `working_spaces` directly. Values are indices.
    cs.working_spaces
        .iter()
        .enumerate()
        .map(|(i, _)| EnumItem {
            value: i as i32,
            identifier: "",
            icon: 0,
            name: "",
            description: "",
        })
        .collect()
}

pub fn rna_main_colorspace_working_space_interop_id_get(cs: &MainColorspace) -> &str {
    cs.working_spaces
        .iter()
        .find(|(name, _)| *name == cs.scene_linear_name)
        .map(|(_, interop)| interop.as_str())
        .unwrap_or("")
}

pub fn rna_main_colorspace_working_space_interop_id_length(cs: &MainColorspace) -> usize {
    rna_main_colorspace_working_space_interop_id_get(cs).len()
}

pub fn rna_main_colorspace_is_missing_opencolorio_config_get(cs: &MainColorspace) -> bool {
    cs.is_missing_opencolorio_config
}

pub fn rna_main_colorspace_is_failed_opencolorio_config_get(cs: &MainColorspace) -> bool {
    cs.is_failed_opencolorio_config
}

/// Whether a Blender project pointer would be returned.
pub fn rna_main_blender_project_get(main: &Main) -> bool {
    main.has_project
}

/// `(major, minor, subversion)` split of the packed file version.
pub fn rna_main_version_get(main: &Main) -> [i32; 3] {
    [
        main.versionfile / 100,
        main.versionfile % 100,
        main.subversionfile,
    ]
}

/// `all_ids` iterator over every collection, in table order. Order is
/// explicitly not guaranteed upstream; this is one valid order.
#[derive(Clone, Debug)]
pub struct AllIdsIterator<'a> {
    ids: Vec<&'a str>,
    index: usize,
}

impl<'a> AllIdsIterator<'a> {
    pub fn new(main: &'a Main) -> Self {
        let mut ids = Vec::new();
        for def in MAIN_COLLECTIONS {
            for id in main.collection(def.identifier) {
                ids.push(id.as_str());
            }
        }
        Self { ids, index: 0 }
    }

    pub fn length(&self) -> usize {
        self.ids.len()
    }

    pub fn is_valid(&self) -> bool {
        self.index < self.ids.len()
    }

    pub fn get(&self) -> Option<&'a str> {
        self.ids.get(self.index).copied()
    }

    pub fn next_id(&mut self) {
        self.index += 1;
    }
}

impl<'a> Iterator for AllIdsIterator<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<Self::Item> {
        let item = self.get();
        if item.is_some() {
            self.index += 1;
        }
        item
    }
}

/// Unit-test-only `test` pointer: same data, retyped as `Test`.
pub fn rna_test_test_get(main: &Main) -> (&Main, &'static str) {
    (main, "Test")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_main() -> Main {
        Main {
            filepath: "/tmp/scene.blend".to_string(),
            versionfile: 503,
            subversionfile: 2,
            colorspace: MainColorspace {
                scene_linear_name: "Linear Rec.709".to_string(),
                ocio_config_path: "/ocio/config.ocio".to_string(),
                ocio_config_source: 3,
                working_spaces: vec![
                    ("Linear Rec.709".to_string(), "lin_rec709_scene".to_string()),
                    ("ACEScg".to_string(), "lin_ap1_scene".to_string()),
                ],
                ..MainColorspace::default()
            },
            wm_file_saved: Some(true),
            collections: vec![
                ("objects".to_string(), vec!["Cube".to_string(), "Camera".to_string()]),
                ("meshes".to_string(), vec!["CubeMesh".to_string()]),
            ],
            ..Main::default()
        }
    }

    #[test]
    fn collection_table_shape() {
        assert_eq!(MAIN_COLLECTIONS.len(), 40);
        assert_eq!(MAIN_LISTBASES.len(), 40);
        let shape_keys = MAIN_COLLECTIONS.iter().find(|c| c.identifier == "shape_keys").unwrap();
        assert_eq!(shape_keys.def_func, "");
        assert_eq!(blend_data_collection_props().len(), 40);
        assert_eq!(OCIO_CONFIG_SOURCE_ITEMS[4].identifier, "FALLBACK");
        assert_eq!(OCIO_CONFIG_SOURCE_ITEMS[4].value, 4);
    }

    #[test]
    fn scalar_accessors() {
        let mut main = sample_main();
        assert!(rna_main_is_saved_get(&main));
        assert!(!rna_main_is_dirty_get(&main));
        main.wm_file_saved = None;
        assert!(rna_main_is_dirty_get(&main));
        assert_eq!(rna_main_filepath_length(&main), main.filepath.len());
        assert_eq!(rna_main_version_get(&main), [5, 3, 2]);
        assert!(!rna_main_use_autopack_get(&main));
        rna_main_use_autopack_set(&mut main, true);
        assert!(rna_main_use_autopack_get(&main));
        rna_main_use_autopack_set(&mut main, false);
        assert!(!rna_main_use_autopack_get(&main));
    }

    #[test]
    fn colorspace_accessors() {
        let main = sample_main();
        let cs = rna_main_colorspace_get(&main);
        assert_eq!(rna_main_colorspace_working_space_get(cs), 0);
        assert_eq!(rna_main_colorspace_working_space_interop_id_get(cs), "lin_rec709_scene");
        assert_eq!(rna_main_colorspace_ocio_config_source_get(cs), 3);
        assert_eq!(rna_main_colorspace_working_space_itemf(cs).len(), 2);
        assert!(!rna_main_colorspace_is_missing_opencolorio_config_get(cs));
    }

    #[test]
    fn all_ids_iterator() {
        let main = sample_main();
        let iter = AllIdsIterator::new(&main);
        assert_eq!(iter.length(), 3);
        let names: Vec<&str> = iter.collect();
        // Table order: objects before meshes.
        assert_eq!(names, vec!["Cube", "Camera", "CubeMesh"]);
    }
}
