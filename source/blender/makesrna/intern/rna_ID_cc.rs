//! Rust port of Blender's RNA definitions for ID data-blocks, libraries,
//! library overrides, previews and ID-property groups.
//!
//! The upstream file has two halves: enum tables that are always compiled,
//! and (under `RNA_RUNTIME`) accessor callbacks plus the `RNA_def_ID`
//! registration routine. This port keeps both halves over local stand-in
//! types: exact enum/flag values, the full struct/property/function
//! metadata surface, and real get/set/update logic for name handling,
//! editability, fake/extra users, override bookkeeping, material slots,
//! preview pixels and library version/archive queries. Operations that
//! need the live kernel (depsgraph, asset system, liboverride resync,
//! Python) are modelled as guarded state transitions and named in
//! [`STATUS`].

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_ID.cc";
pub const ORIGINAL_LINES: u32 = 2866;
pub const STATUS: &str = "written-partial: enum tables, struct/property/function metadata and accessor logic ported over local stand-ins; omitted live-kernel effects: BKE rename invariant maintenance beyond name uniqueness, depsgraph evaluated/original lookup and update tagging, asset mark/clear/preview generation, liboverride create/resync/reset/destroy hierarchy walks, ID copy/user-remap pointer rewriting, animation-data creation, preview icon generation/reload from disk, library reload, PropertyGroup Python registration, WM notifiers and translation";

// ---------------------------------------------------------------------------
// ID type codes (DNA_ID_enums.h): two ASCII bytes packed little-endian.
// ---------------------------------------------------------------------------

pub const fn make_id2(c: u8, d: u8) -> u16 {
    ((d as u16) << 8) | c as u16
}

pub const ID_SCE: u16 = make_id2(b'S', b'C');
pub const ID_LI: u16 = make_id2(b'L', b'I');
pub const ID_OB: u16 = make_id2(b'O', b'B');
pub const ID_ME: u16 = make_id2(b'M', b'E');
pub const ID_CU_LEGACY: u16 = make_id2(b'C', b'U');
pub const ID_MB: u16 = make_id2(b'M', b'B');
pub const ID_MA: u16 = make_id2(b'M', b'A');
pub const ID_TE: u16 = make_id2(b'T', b'E');
pub const ID_IM: u16 = make_id2(b'I', b'M');
pub const ID_LT: u16 = make_id2(b'L', b'T');
pub const ID_LA: u16 = make_id2(b'L', b'A');
pub const ID_CA: u16 = make_id2(b'C', b'A');
pub const ID_KE: u16 = make_id2(b'K', b'E');
pub const ID_WO: u16 = make_id2(b'W', b'O');
pub const ID_SCR: u16 = make_id2(b'S', b'R');
pub const ID_VF: u16 = make_id2(b'V', b'F');
pub const ID_TXT: u16 = make_id2(b'T', b'X');
pub const ID_SPK: u16 = make_id2(b'S', b'K');
pub const ID_SO: u16 = make_id2(b'S', b'O');
pub const ID_GR: u16 = make_id2(b'G', b'R');
pub const ID_AR: u16 = make_id2(b'A', b'R');
pub const ID_AC: u16 = make_id2(b'A', b'C');
pub const ID_NT: u16 = make_id2(b'N', b'T');
pub const ID_BR: u16 = make_id2(b'B', b'R');
pub const ID_PA: u16 = make_id2(b'P', b'A');
pub const ID_GD_LEGACY: u16 = make_id2(b'G', b'D');
pub const ID_WM: u16 = make_id2(b'W', b'M');
pub const ID_MC: u16 = make_id2(b'M', b'C');
pub const ID_MSK: u16 = make_id2(b'M', b'S');
pub const ID_LS: u16 = make_id2(b'L', b'S');
pub const ID_PAL: u16 = make_id2(b'P', b'L');
pub const ID_PC: u16 = make_id2(b'P', b'C');
pub const ID_CF: u16 = make_id2(b'C', b'F');
pub const ID_WS: u16 = make_id2(b'W', b'S');
pub const ID_LP: u16 = make_id2(b'L', b'P');
pub const ID_CV: u16 = make_id2(b'C', b'V');
pub const ID_PT: u16 = make_id2(b'P', b'T');
pub const ID_VO: u16 = make_id2(b'V', b'O');
pub const ID_GP: u16 = make_id2(b'G', b'P');
pub const ID_OV: u16 = make_id2(b'O', b'V');

/// Maximum stored ID name length including the two type bytes and NUL.
pub const MAX_ID_NAME: usize = 258;
/// Material slot ceiling (`MAXMAT` in DNA_material_types.h).
pub const MAXMAT: i32 = 32767 - 1;

// ID flag bits (DNA_ID.h `IDFlag`).
pub const ID_FLAG_LIB_OVERRIDE_REAL: i16 = 1 << 8;
pub const ID_FLAG_FAKEUSER: i16 = 1 << 9;
pub const ID_FLAG_EMBEDDED_DATA: i16 = 1 << 10;
pub const ID_FLAG_INDIRECT_WEAK_LINK: i16 = 1 << 11;
pub const ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE: i16 = 1 << 12;
pub const ID_FLAG_LIB_OVERRIDE_RESYNC_LEFTOVER: i16 = 1 << 13;
pub const ID_FLAG_CLIPBOARD_MARK: i16 = 1 << 14;
pub const ID_FLAG_LINKED_AND_PACKED: i16 = (1u16 << 15) as i16;

// ID tag bits (DNA_ID.h `IDTag`, runtime only).
pub const ID_TAG_LOCAL: i32 = 0;
pub const ID_TAG_EXTERN: i32 = 1 << 0;
pub const ID_TAG_INDIRECT: i32 = 1 << 1;
pub const ID_TAG_RUNTIME: i32 = 1 << 2;
pub const ID_TAG_MISSING: i32 = 1 << 3;
pub const ID_TAG_EXTRAUSER: i32 = 1 << 4;
pub const ID_TAG_EXTRAUSER_SET: i32 = 1 << 5;
pub const ID_TAG_LIBOVERRIDE_REFOK: i32 = 1 << 6;
pub const ID_TAG_LIBOVERRIDE_AUTOREFRESH: i32 = 1 << 7;
pub const ID_TAG_LIBOVERRIDE_NEED_RESYNC: i32 = 1 << 8;
pub const ID_TAG_NEW: i32 = 1 << 12;
pub const ID_TAG_TEMP_MAIN: i32 = 1 << 20;
pub const ID_TAG_NO_MAIN: i32 = 1 << 21;
pub const ID_TAG_LOCALIZED: i32 = 1 << 22;
pub const ID_TAG_COPIED_ON_EVAL: i32 = 1 << 23;
pub const ID_TAG_DOIT: i32 = (1u32 << 31) as i32;

/// Tags marking data that does not live in the blend-file database.
pub const ID_TAG_NON_MAIN: i32 =
    ID_TAG_NO_MAIN | ID_TAG_TEMP_MAIN | ID_TAG_LOCALIZED | ID_TAG_COPIED_ON_EVAL;

// Recalc flags used by `ID.update_tag` (DNA_ID.h `IDRecalcFlag`).
pub const ID_RECALC_TRANSFORM: i32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: i32 = 1 << 1;
pub const ID_RECALC_ANIMATION: i32 = 1 << 2;
pub const ID_RECALC_ALL: i32 = -1; // 0xffffffff as signed

// Library-override operation codes (DNA_ID.h).
pub const LIBOVERRIDE_OP_NOOP: i32 = 0;
pub const LIBOVERRIDE_OP_REPLACE: i32 = 1;
pub const LIBOVERRIDE_OP_ADD: i32 = 101;
pub const LIBOVERRIDE_OP_SUBTRACT: i32 = 102;
pub const LIBOVERRIDE_OP_MULTIPLY: i32 = 103;
pub const LIBOVERRIDE_OP_INSERT_AFTER: i32 = 201;
pub const LIBOVERRIDE_OP_INSERT_BEFORE: i32 = 202;
pub const LIBOVERRIDE_OP_CUSTOM: i32 = 255;

pub const LIBOVERRIDE_OP_FLAG_MANDATORY: i32 = 1 << 0;
pub const LIBOVERRIDE_OP_FLAG_LOCKED: i32 = 1 << 1;
pub const LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE: i32 = 1 << 8;
pub const LIBOVERRIDE_OP_FLAG_IDPOINTER_ITEM_USE_ID: i32 = 1 << 9;

pub const LIBOVERRIDE_FLAG_NO_HIERARCHY: i32 = 1 << 0;
pub const LIBOVERRIDE_FLAG_SYSTEM_DEFINED: i32 = 1 << 1;

// Preview image flags / sizes (DNA_ID.h, DNA_ID_enums.h).
pub const PRV_CHANGED: i32 = 1 << 0;
pub const PRV_USER_EDITED: i32 = 1 << 1;
pub const ICON_SIZE_ICON: usize = 0;
pub const ICON_SIZE_PREVIEW: usize = 1;
pub const NUM_ICON_SIZES: usize = 2;

// Library flags.
pub const LIBRARY_FLAG_IS_ARCHIVE: u16 = 1 << 0;
pub const LIBRARY_FLAG_IS_EXTERNAL: u16 = 1 << 1;

// Filter bits for ID-type filter enums (DNA_ID.h, 64-bit).
pub const FILTER_ID_AC: u64 = 1 << 0;
pub const FILTER_ID_AR: u64 = 1 << 1;
pub const FILTER_ID_BR: u64 = 1 << 2;
pub const FILTER_ID_CA: u64 = 1 << 3;
pub const FILTER_ID_CU_LEGACY: u64 = 1 << 4;
pub const FILTER_ID_GD_LEGACY: u64 = 1 << 5;
pub const FILTER_ID_GR: u64 = 1 << 6;
pub const FILTER_ID_IM: u64 = 1 << 7;
pub const FILTER_ID_LA: u64 = 1 << 8;
pub const FILTER_ID_LS: u64 = 1 << 9;
pub const FILTER_ID_LT: u64 = 1 << 10;
pub const FILTER_ID_MA: u64 = 1 << 11;
pub const FILTER_ID_MB: u64 = 1 << 12;
pub const FILTER_ID_MC: u64 = 1 << 13;
pub const FILTER_ID_ME: u64 = 1 << 14;
pub const FILTER_ID_MSK: u64 = 1 << 15;
pub const FILTER_ID_NT: u64 = 1 << 16;
pub const FILTER_ID_OB: u64 = 1 << 17;
pub const FILTER_ID_PAL: u64 = 1 << 18;
pub const FILTER_ID_PC: u64 = 1 << 19;
pub const FILTER_ID_SCE: u64 = 1 << 20;
pub const FILTER_ID_SPK: u64 = 1 << 21;
pub const FILTER_ID_SO: u64 = 1 << 22;
pub const FILTER_ID_TE: u64 = 1 << 23;
pub const FILTER_ID_TXT: u64 = 1 << 24;
pub const FILTER_ID_VF: u64 = 1 << 25;
pub const FILTER_ID_WO: u64 = 1 << 26;
pub const FILTER_ID_PA: u64 = 1 << 27;
pub const FILTER_ID_CF: u64 = 1 << 28;
pub const FILTER_ID_WS: u64 = 1 << 29;
pub const FILTER_ID_LP: u64 = 1 << 31;
pub const FILTER_ID_CV: u64 = 1 << 32;
pub const FILTER_ID_PT: u64 = 1 << 33;
pub const FILTER_ID_VO: u64 = 1 << 34;
pub const FILTER_ID_SIM: u64 = 1 << 35;
pub const FILTER_ID_KE: u64 = 1 << 36;
pub const FILTER_ID_SCR: u64 = 1 << 37;
pub const FILTER_ID_WM: u64 = 1 << 38;
pub const FILTER_ID_LI: u64 = 1 << 39;
pub const FILTER_ID_GP: u64 = 1 << 40;
pub const FILTER_ID_IP: u64 = 1 << 41;
pub const FILTER_ID_OV: u64 = 1 << 42;

// ---------------------------------------------------------------------------
// Enum item tables. Icon ids are editor-side; the port records the icon
// identifier name instead of a numeric editor constant.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

const fn item(
    value: i32,
    identifier: &'static str,
    icon: &'static str,
    name: &'static str,
    description: &'static str,
) -> EnumItem {
    EnumItem { value, identifier, icon, name, description }
}

/// Items of the `ID.id_type` enum, in upstream order.
pub const RNA_ENUM_ID_TYPE_ITEMS: &[EnumItem] = &[
    item(ID_AC as i32, "ACTION", "ICON_ACTION", "Action", ""),
    item(ID_AR as i32, "ARMATURE", "ICON_ARMATURE_DATA", "Armature", ""),
    item(ID_BR as i32, "BRUSH", "ICON_BRUSH_DATA", "Brush", ""),
    item(ID_CF as i32, "CACHEFILE", "ICON_FILE", "Cache File", ""),
    item(ID_CA as i32, "CAMERA", "ICON_CAMERA_DATA", "Camera", ""),
    item(ID_GR as i32, "COLLECTION", "ICON_OUTLINER_COLLECTION", "Collection", ""),
    item(ID_CU_LEGACY as i32, "CURVE", "ICON_CURVE_DATA", "Curve", ""),
    item(ID_CV as i32, "CURVES", "ICON_CURVES_DATA", "Curves", ""),
    item(ID_VF as i32, "FONT", "ICON_FONT_DATA", "Font", ""),
    item(ID_GD_LEGACY as i32, "GREASEPENCIL", "ICON_GREASEPENCIL", "Grease Pencil", ""),
    item(ID_GP as i32, "GREASEPENCIL_V3", "ICON_GREASEPENCIL", "Grease Pencil v3", ""),
    item(ID_IM as i32, "IMAGE", "ICON_IMAGE_DATA", "Image", ""),
    item(ID_KE as i32, "KEY", "ICON_SHAPEKEY_DATA", "Key", ""),
    item(ID_LT as i32, "LATTICE", "ICON_LATTICE_DATA", "Lattice", ""),
    item(ID_LI as i32, "LIBRARY", "ICON_LIBRARY_DATA_DIRECT", "Library", ""),
    item(ID_LA as i32, "LIGHT", "ICON_LIGHT_DATA", "Light", ""),
    item(ID_LP as i32, "LIGHT_PROBE", "ICON_LIGHTPROBE_SPHERE", "Light Probe", ""),
    item(ID_LS as i32, "LINESTYLE", "ICON_LINE_DATA", "Line Style", ""),
    item(ID_MSK as i32, "MASK", "ICON_MOD_MASK", "Mask", ""),
    item(ID_MA as i32, "MATERIAL", "ICON_MATERIAL_DATA", "Material", ""),
    item(ID_ME as i32, "MESH", "ICON_MESH_DATA", "Mesh", ""),
    item(ID_MB as i32, "META", "ICON_META_DATA", "Metaball", ""),
    item(ID_MC as i32, "MOVIECLIP", "ICON_TRACKER", "Movie Clip", ""),
    item(ID_NT as i32, "NODETREE", "ICON_NODETREE", "Node Tree", ""),
    item(ID_OB as i32, "OBJECT", "ICON_OBJECT_DATA", "Object", ""),
    item(ID_OV as i32, "DYNAMIC_OVERRIDE", "ICON_DYNAMIC_OVERRIDE_DATA", "Dynamic Override", ""),
    item(ID_PC as i32, "PAINTCURVE", "ICON_CURVE_BEZCURVE", "Paint Curve", ""),
    item(ID_PAL as i32, "PALETTE", "ICON_COLOR", "Palette", ""),
    item(ID_PA as i32, "PARTICLE", "ICON_PARTICLE_DATA", "Particle", ""),
    item(ID_PT as i32, "POINTCLOUD", "ICON_POINTCLOUD_DATA", "Point Cloud", ""),
    item(ID_SCE as i32, "SCENE", "ICON_SCENE_DATA", "Scene", ""),
    item(ID_SCR as i32, "SCREEN", "ICON_WORKSPACE", "Screen", ""),
    item(ID_SO as i32, "SOUND", "ICON_SOUND", "Sound", ""),
    item(ID_SPK as i32, "SPEAKER", "ICON_SPEAKER", "Speaker", ""),
    item(ID_TXT as i32, "TEXT", "ICON_TEXT", "Text", ""),
    item(ID_TE as i32, "TEXTURE", "ICON_TEXTURE_DATA", "Texture", ""),
    item(ID_VO as i32, "VOLUME", "ICON_VOLUME_DATA", "Volume", ""),
    item(ID_WM as i32, "WINDOWMANAGER", "ICON_WINDOW", "Window Manager", ""),
    item(ID_WS as i32, "WORKSPACE", "ICON_WORKSPACE", "Workspace", ""),
    item(ID_WO as i32, "WORLD", "ICON_WORLD_DATA", "World", ""),
];

pub const RNA_ENUM_OVERRIDE_LIBRARY_PROPERTY_OPERATION_ITEMS: &[EnumItem] = &[
    item(LIBOVERRIDE_OP_NOOP, "NOOP", "", "No-Op", "Does nothing, prevents adding actual overrides (NOT USED)"),
    item(LIBOVERRIDE_OP_REPLACE, "REPLACE", "", "Replace", "Replace value of reference by overriding one"),
    item(LIBOVERRIDE_OP_ADD, "DIFF_ADD", "", "Differential", "Stores and apply difference between reference and local value (NOT USED)"),
    item(LIBOVERRIDE_OP_SUBTRACT, "DIFF_SUB", "", "Differential", "Stores and apply difference between reference and local value (NOT USED)"),
    item(LIBOVERRIDE_OP_MULTIPLY, "FACT_MULTIPLY", "", "Factor", "Stores and apply multiplication factor between reference and local value (NOT USED)"),
    item(LIBOVERRIDE_OP_INSERT_AFTER, "INSERT_AFTER", "", "Insert After", "Insert a new item into collection after the one referenced in subitem_reference_name/_id or _index"),
    item(LIBOVERRIDE_OP_INSERT_BEFORE, "INSERT_BEFORE", "", "Insert Before", "Insert a new item into collection before the one referenced in subitem_reference_name/_id or _index (NOT USED)"),
    item(LIBOVERRIDE_OP_CUSTOM, "CUSTOM", "", "Custom", "Custom operation, specific to a RNA property, and handled through dedicated callbacks (used in specific cases, e.g. to handle data not actually exposed in RNA)"),
];

pub const OVERRIDE_LIBRARY_PROPERTY_FLAG_ITEMS: &[EnumItem] = &[
    item(LIBOVERRIDE_OP_FLAG_MANDATORY, "MANDATORY", "", "Mandatory", "For templates, prevents the user from removing predefined operation (NOT USED)"),
    item(LIBOVERRIDE_OP_FLAG_LOCKED, "LOCKED", "", "Locked", "Prevents the user from modifying that override operation (NOT USED)"),
    item(LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE, "IDPOINTER_MATCH_REFERENCE", "", "Match Reference", "The ID pointer overridden by this operation is expected to match the reference hierarchy"),
    item(LIBOVERRIDE_OP_FLAG_IDPOINTER_ITEM_USE_ID, "IDPOINTER_ITEM_USE_ID", "", "ID Item Use ID Pointer", "RNA collections of IDs only, the reference to the item also uses the ID pointer itself, not only its name"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterItem {
    pub value: u64,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

const fn fitem(
    value: u64,
    identifier: &'static str,
    icon: &'static str,
    name: &'static str,
    description: &'static str,
) -> FilterItem {
    FilterItem { value, identifier, icon, name, description }
}

/// 64-bit filter items (upstream order; note it differs from id_type).
pub const RNA_ENUM_ID_TYPE_FILTER_ITEMS: &[FilterItem] = &[
    fitem(FILTER_ID_AC, "filter_action", "ICON_ACTION", "Actions", "Show Action data-blocks"),
    fitem(FILTER_ID_AR, "filter_armature", "ICON_ARMATURE_DATA", "Armatures", "Show Armature data-blocks"),
    fitem(FILTER_ID_BR, "filter_brush", "ICON_BRUSH_DATA", "Brushes", "Show Brushes data-blocks"),
    fitem(FILTER_ID_CA, "filter_camera", "ICON_CAMERA_DATA", "Cameras", "Show Camera data-blocks"),
    fitem(FILTER_ID_CF, "filter_cachefile", "ICON_FILE", "Cache Files", "Show Cache File data-blocks"),
    fitem(FILTER_ID_CU_LEGACY, "filter_curve", "ICON_CURVE_DATA", "Curves", "Show Curve data-blocks"),
    fitem(FILTER_ID_GD_LEGACY, "filter_annotations", "ICON_OUTLINER_DATA_GREASEPENCIL", "Annotations", "Show Annotation data-blocks"),
    fitem(FILTER_ID_GP, "filter_grease_pencil", "ICON_GREASEPENCIL", "Grease Pencil", "Show Grease Pencil data-blocks"),
    fitem(FILTER_ID_GR, "filter_group", "ICON_GROUP", "Collections", "Show Collection data-blocks"),
    fitem(FILTER_ID_OV, "filter_dynamic_override", "ICON_DYNAMIC_OVERRIDE_DATA", "Dynamic Overrides", "Show Dynamic Override data-blocks"),
    fitem(FILTER_ID_CV, "filter_curves", "ICON_CURVES_DATA", "Hair Curves", "Show/hide Curves data-blocks"),
    fitem(FILTER_ID_IM, "filter_image", "ICON_IMAGE_DATA", "Images", "Show Image data-blocks"),
    fitem(FILTER_ID_LA, "filter_light", "ICON_LIGHT_DATA", "Lights", "Show Light data-blocks"),
    fitem(FILTER_ID_LP, "filter_light_probe", "ICON_OUTLINER_DATA_LIGHTPROBE", "Light Probes", "Show Light Probe data-blocks"),
    fitem(FILTER_ID_LS, "filter_linestyle", "ICON_LINE_DATA", "Freestyle Linestyles", "Show Freestyle's Line Style data-blocks"),
    fitem(FILTER_ID_LT, "filter_lattice", "ICON_LATTICE_DATA", "Lattices", "Show Lattice data-blocks"),
    fitem(FILTER_ID_MA, "filter_material", "ICON_MATERIAL_DATA", "Materials", "Show Material data-blocks"),
    fitem(FILTER_ID_MB, "filter_metaball", "ICON_META_DATA", "Metaballs", "Show Metaball data-blocks"),
    fitem(FILTER_ID_MC, "filter_movie_clip", "ICON_TRACKER", "Movie Clips", "Show Movie Clip data-blocks"),
    fitem(FILTER_ID_ME, "filter_mesh", "ICON_MESH_DATA", "Meshes", "Show Mesh data-blocks"),
    fitem(FILTER_ID_MSK, "filter_mask", "ICON_MOD_MASK", "Masks", "Show Mask data-blocks"),
    fitem(FILTER_ID_NT, "filter_node_tree", "ICON_NODETREE", "Node Trees", "Show Node Tree data-blocks"),
    fitem(FILTER_ID_OB, "filter_object", "ICON_OBJECT_DATA", "Objects", "Show Object data-blocks"),
    fitem(FILTER_ID_PA, "filter_particle_settings", "ICON_PARTICLE_DATA", "Particles Settings", "Show Particle Settings data-blocks"),
    fitem(FILTER_ID_PAL, "filter_palette", "ICON_COLOR", "Palettes", "Show Palette data-blocks"),
    fitem(FILTER_ID_PC, "filter_paint_curve", "ICON_CURVE_BEZCURVE", "Paint Curves", "Show Paint Curve data-blocks"),
    fitem(FILTER_ID_PT, "filter_pointcloud", "ICON_POINTCLOUD_DATA", "Point Clouds", "Show/hide Point Cloud data-blocks"),
    fitem(FILTER_ID_SCE, "filter_scene", "ICON_SCENE_DATA", "Scenes", "Show Scene data-blocks"),
    fitem(FILTER_ID_SPK, "filter_speaker", "ICON_SPEAKER", "Speakers", "Show Speaker data-blocks"),
    fitem(FILTER_ID_SO, "filter_sound", "ICON_SOUND", "Sounds", "Show Sound data-blocks"),
    fitem(FILTER_ID_TE, "filter_texture", "ICON_TEXTURE_DATA", "Textures", "Show Texture data-blocks"),
    fitem(FILTER_ID_TXT, "filter_text", "ICON_TEXT", "Texts", "Show Text data-blocks"),
    fitem(FILTER_ID_VF, "filter_font", "ICON_FONT_DATA", "Fonts", "Show Font data-blocks"),
    fitem(FILTER_ID_VO, "filter_volume", "ICON_VOLUME_DATA", "Volumes", "Show/hide Volume data-blocks"),
    fitem(FILTER_ID_WO, "filter_world", "ICON_WORLD_DATA", "Worlds", "Show World data-blocks"),
    fitem(FILTER_ID_WS, "filter_work_space", "ICON_WORKSPACE", "Workspaces", "Show workspace data-blocks"),
];

/// `ID.update_tag(refresh=...)` flag items.
pub const UPDATE_FLAG_ITEMS: &[EnumItem] = &[
    item(ID_RECALC_TRANSFORM, "OBJECT", "", "Object", ""),
    item(ID_RECALC_GEOMETRY, "DATA", "", "Data", ""),
    item(ID_RECALC_ANIMATION, "TIME", "", "Time", ""),
];

/// Rename collision handling modes (`IDNewNameMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum IdNewNameMode {
    RenameExistingNever = 0,
    RenameExistingAlways = 1,
    RenameExistingSameRoot = 2,
}

pub const RENAME_MODE_ITEMS: &[EnumItem] = &[
    item(0, "NEVER", "", "Never Rename", "Never rename an existing ID whose name would conflict, the currently renamed ID will get a numeric suffix appended to its new name"),
    item(1, "ALWAYS", "", "Always Rename", "Always rename an existing ID whose name would conflict, ensuring that the currently renamed ID will get requested name"),
    item(2, "SAME_ROOT", "", "Rename If Same Root", "Only rename an existing ID whose name would conflict if its name root (everything besides the numerical suffix) is the same as the existing name of the currently renamed ID"),
];

/// Outcome of a rename (`IDNewNameResult::Action`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum IdRenameAction {
    Unchanged = 0,
    UnchangedCollision = 1,
    RenamedNoCollision = 2,
    RenamedCollisionAdjusted = 3,
    RenamedCollisionForced = 4,
}

pub const RENAME_RESULT_ITEMS: &[EnumItem] = &[
    item(0, "UNCHANGED", "", "Unchanged", "The ID was not renamed, e.g. because it is already named as requested"),
    item(1, "UNCHANGED_COLLISION", "", "Unchanged Due to Collision", "The ID was not renamed, because requested name would have collided with another existing ID's name, and the automatically adjusted name was the same as the current ID's name"),
    item(2, "RENAMED_NO_COLLISION", "", "Renamed Without Collision", "The ID was renamed as requested, without creating any name collision"),
    item(3, "RENAMED_COLLISION_ADJUSTED", "", "Renamed With Collision", "The ID was renamed with adjustment of the requested name, to avoid a name collision"),
    item(4, "RENAMED_COLLISION_FORCED", "", "Renamed Enforced With Collision", "The ID was renamed as requested, also renaming another ID to avoid a name collision"),
];

// ---------------------------------------------------------------------------
// Struct / property / function metadata (the RNA_def_ID surface).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    String,
    Enum,
    EnumFlag,
    Pointer,
    Collection,
}

#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub identifier: &'static str,
    pub kind: PropKind,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub struct_type: &'static str,
    pub subtype: &'static str,
    pub editable: bool,
    pub array_len: i32, // 0 = scalar, -1 = dynamic
    pub range: (i64, i64),
    pub default_int: i64,
    pub default_bool: bool,
    pub getter: &'static str,
    pub setter: &'static str,
    pub update: &'static str,
}

const fn prop(identifier: &'static str, kind: PropKind, label: &'static str, description: &'static str) -> PropDef {
    PropDef {
        identifier, kind, label, description,
        sdna: "", struct_type: "", subtype: "", editable: true,
        array_len: 0, range: (i32::MIN as i64, i32::MAX as i64),
        default_int: 0, default_bool: false, getter: "", setter: "", update: "",
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub use_main: bool,
    pub use_reports: bool,
    pub use_context: bool,
    pub use_self_id: bool,
    pub params: &'static [PropDef],
}

const fn func(identifier: &'static str, callback: &'static str, description: &'static str) -> FuncDef {
    FuncDef { identifier, callback, description, use_main: false, use_reports: false, use_context: false, use_self_id: false, params: &[] }
}

#[derive(Clone, Copy, Debug)]
pub struct StructDef {
    pub identifier: &'static str,
    pub base: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub refine_func: &'static str,
    pub idprops_func: &'static str,
    pub system_idprops_func: &'static str,
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

macro_rules! ro {
    ($p:expr) => {{ let mut p = $p; p.editable = false; p }};
}
macro_rules! sdna {
    ($p:expr, $s:expr) => {{ let mut p = $p; p.sdna = $s; p }};
}
macro_rules! stype {
    ($p:expr, $s:expr) => {{ let mut p = $p; p.struct_type = $s; p }};
}
macro_rules! arr {
    ($p:expr, $n:expr) => {{ let mut p = $p; p.array_len = $n; p }};
}

pub const PROPERTY_GROUP_ITEM_PROPS: &[PropDef] = &[
    prop("string", PropKind::String, "", ""),
    prop("int", PropKind::Int, "", ""),
    arr!(prop("int_array", PropKind::Int, "", ""), 1),
    prop("float", PropKind::Float, "", ""),
    arr!(prop("float_array", PropKind::Float, "", ""), 1),
    prop("double", PropKind::Float, "", ""),
    arr!(prop("double_array", PropKind::Float, "", ""), 1),
    prop("bool", PropKind::Bool, "", ""),
    arr!(prop("bool_array", PropKind::Bool, "", ""), 1),
    prop("enum", PropKind::Enum, "", ""),
    stype!(ro!(prop("group", PropKind::Pointer, "", "")), "PropertyGroup"),
    stype!(ro!(prop("curve_mapping", PropKind::Pointer, "", "")), "CurveMapping"),
    stype!(ro!(prop("color_ramp", PropKind::Pointer, "", "")), "ColorRamp"),
    stype!(ro!(prop("curve_profile", PropKind::Pointer, "", "")), "CurveProfile"),
    stype!(prop("collection", PropKind::Collection, "", ""), "PropertyGroup"),
    stype!(prop("idp_array", PropKind::Collection, "", ""), "PropertyGroupItem"),
    ro!(prop("name", PropKind::String, "Name", "Unique name used in the code and scripting")),
    stype!(prop("id", PropKind::Pointer, "", ""), "ID"),
];

pub const PROPERTY_GROUP_PROPS: &[PropDef] = &[
    ro!(prop("name", PropKind::String, "Name", "Unique name used in the code and scripting")),
];

pub const ID_MATERIALS_FUNCS: &[FuncDef] = &[
    FuncDef { use_main: true, params: &[stype!(prop("material", PropKind::Pointer, "", "Material to add"), "Material")], ..func("append", "rna_IDMaterials_append_id", "Add a new material to the data-block") },
    FuncDef { use_main: true, use_reports: true, params: &[
        PropDef { default_int: -1, range: (-(MAXMAT as i64), MAXMAT as i64), ..prop("index", PropKind::Int, "", "Index of material to remove") },
        stype!(prop("material", PropKind::Pointer, "", "Material to remove"), "Material"),
    ], ..func("pop", "rna_IDMaterials_pop_id", "Remove a material from the data-block") },
    FuncDef { use_main: true, ..func("clear", "rna_IDMaterials_clear_id", "Remove all materials from the data-block") },
];

pub const IMAGE_PREVIEW_PROPS: &[PropDef] = &[
    sdna!(prop("is_image_custom", PropKind::Bool, "Custom Image", "True if this preview image has been modified by py script, and should not be automatically regenerated"), "flag[ICON_SIZE_PREVIEW]"),
    arr!(prop("image_size", PropKind::Int, "Image Size", "Width and height in pixels"), 2),
    arr!(prop("image_pixels", PropKind::Int, "Image Pixels", "Image pixels, as bytes (always 32-bit RGBA)"), -1),
    arr!(prop("image_pixels_float", PropKind::Float, "Float Image Pixels", "Image pixels components, as floats (RGBA concatenated values)"), -1),
    sdna!(prop("is_icon_custom", PropKind::Bool, "Custom Icon", "True if this preview icon has been modified by py script, and should not be automatically regenerated"), "flag[ICON_SIZE_ICON]"),
    arr!(prop("icon_size", PropKind::Int, "Icon Size", "Width and height in pixels"), 2),
    arr!(prop("icon_pixels", PropKind::Int, "Icon Pixels", "Icon pixels, as bytes (always 32-bit RGBA)"), -1),
    arr!(prop("icon_pixels_float", PropKind::Float, "Float Icon Pixels", "Icon pixels components, as floats (RGBA concatenated values)"), -1),
    ro!(prop("icon_id", PropKind::Int, "Icon ID", "Unique integer identifying this preview as an icon (zero means invalid)")),
];

pub const IMAGE_PREVIEW_FUNCS: &[FuncDef] = &[
    func("reload", "rna_ImagePreview_icon_reload", "Reload the preview from its source path"),
];

pub const OVERRIDE_OPERATION_PROPS: &[PropDef] = &[
    PropDef { default_int: LIBOVERRIDE_OP_REPLACE as i64, ..ro!(prop("operation", PropKind::Enum, "Operation", "What override operation is performed")) },
    ro!(prop("flag", PropKind::EnumFlag, "Flags", "Status flags")),
    ro!(prop("subitem_reference_name", PropKind::String, "Subitem Reference Name", "Used to handle changes into collection")),
    ro!(prop("subitem_local_name", PropKind::String, "Subitem Local Name", "Used to handle changes into collection")),
    stype!(ro!(prop("subitem_reference_id", PropKind::Pointer, "Subitem Reference ID", "Used to handle changes into collection")), "ID"),
    stype!(ro!(prop("subitem_local_id", PropKind::Pointer, "Subitem Local ID", "Used to handle changes into collection")), "ID"),
    PropDef { default_int: -1, range: (-1, i32::MAX as i64), ..ro!(prop("subitem_reference_index", PropKind::Int, "Subitem Reference Index", "Used to handle changes into collection")) },
    PropDef { default_int: -1, range: (-1, i32::MAX as i64), ..ro!(prop("subitem_local_index", PropKind::Int, "Subitem Local Index", "Used to handle changes into collection")) },
    ro!(prop("label", PropKind::String, "UI Label", "UI label for that operation")),
    ro!(prop("tooltip", PropKind::String, "UI Tooltip", "UI tooltip for that operation")),
];

pub const OVERRIDE_OPERATIONS_FUNCS: &[FuncDef] = &[
    FuncDef { use_reports: true, params: &[
        PropDef { default_int: LIBOVERRIDE_OP_REPLACE as i64, ..prop("operation", PropKind::Enum, "Operation", "What override operation is performed") },
        prop("use_id_pointer", PropKind::Bool, "Use ID Pointer Subitem", "Whether the found or created liboverride operation should use ID pointers or not"),
        prop("subitem_reference_name", PropKind::String, "Subitem Reference Name", "Used to handle insertions or ID replacements into collection"),
        prop("subitem_local_name", PropKind::String, "Subitem Local Name", "Used to handle insertions or ID replacements into collection"),
        stype!(prop("subitem_reference_id", PropKind::Pointer, "Subitem Reference ID", "Used to handle ID replacements into collection"), "ID"),
        stype!(prop("subitem_local_id", PropKind::Pointer, "Subitem Local ID", "Used to handle ID replacements into collection"), "ID"),
        PropDef { default_int: -1, range: (-1, i32::MAX as i64), ..prop("subitem_reference_index", PropKind::Int, "Subitem Reference Index", "Used to handle insertions or ID replacements into collection") },
        PropDef { default_int: -1, range: (-1, i32::MAX as i64), ..prop("subitem_local_index", PropKind::Int, "Subitem Local Index", "Used to handle insertions or ID replacements into collection") },
        stype!(prop("property", PropKind::Pointer, "New Operation", "Created operation"), "IDOverrideLibraryPropertyOperation"),
    ], ..func("add", "rna_ID_override_library_property_operations_add", "Add a new operation") },
    FuncDef { use_reports: true, params: &[
        stype!(prop("operation", PropKind::Pointer, "Operation", "Override operation to be deleted"), "IDOverrideLibraryPropertyOperation"),
    ], ..func("remove", "rna_ID_override_library_property_operations_remove", "Remove and delete an operation") },
];

pub const OVERRIDE_PROPERTY_PROPS: &[PropDef] = &[
    ro!(prop("rna_path", PropKind::String, "RNA Path", "RNA path leading to that property, from owning ID")),
    stype!(prop("operations", PropKind::Collection, "Operations", "List of overriding operations for a property"), "IDOverrideLibraryPropertyOperation"),
];

pub const OVERRIDE_PROPERTIES_FUNCS: &[FuncDef] = &[
    FuncDef { use_reports: true, params: &[
        stype!(prop("property", PropKind::Pointer, "New Property", "Newly created override property or existing one"), "IDOverrideLibraryProperty"),
        prop("rna_path", PropKind::String, "RNA Path", "RNA-Path of the property to add"),
    ], ..func("add", "rna_ID_override_library_properties_add", "Add a property to the override library when it doesn't exist yet") },
    FuncDef { use_reports: true, params: &[
        stype!(prop("property", PropKind::Pointer, "Property", "Override property to be deleted"), "IDOverrideLibraryProperty"),
    ], ..func("remove", "rna_ID_override_library_properties_remove", "Remove and delete a property") },
];

pub const OVERRIDE_LIBRARY_PROPS: &[PropDef] = &[
    stype!(prop("reference", PropKind::Pointer, "Reference ID", "Linked ID used as reference by this override"), "ID"),
    stype!(prop("hierarchy_root", PropKind::Pointer, "Hierarchy Root ID", "Library override ID used as root of the override hierarchy this ID is a member of"), "ID"),
    PropDef { default_bool: true, sdna: "flag (negative LIBOVERRIDE_FLAG_NO_HIERARCHY)", ..prop("is_in_hierarchy", PropKind::Bool, "Is In Hierarchy", "Whether this library override is defined as part of a library hierarchy, or as a single, isolated and autonomous override") },
    sdna!(prop("is_system_override", PropKind::Bool, "Is System Override", "Whether this library override exists only for the override hierarchy, or if it is actually editable by the user"), "flag LIBOVERRIDE_FLAG_SYSTEM_DEFINED"),
    stype!(prop("properties", PropKind::Collection, "Properties", "List of overridden properties"), "IDOverrideLibraryProperty"),
];

pub const OVERRIDE_LIBRARY_FUNCS: &[FuncDef] = &[
    FuncDef { use_main: true, use_self_id: true, use_reports: true, ..func("operations_update", "rna_ID_override_library_operations_update", "Update the library override operations based on the differences between this override ID and its reference") },
    FuncDef { use_main: true, use_self_id: true, use_reports: true, params: &[
        PropDef { default_bool: true, ..prop("do_hierarchy", PropKind::Bool, "", "Also reset all the dependencies of this override to match their reference linked IDs") },
        prop("set_system_override", PropKind::Bool, "", "Reset all user-editable overrides as (non-editable) system overrides"),
    ], ..func("reset", "rna_ID_override_library_reset", "Reset this override to match again its linked reference ID") },
    FuncDef { use_main: true, use_self_id: true, use_reports: true, params: &[
        PropDef { default_bool: true, ..prop("do_hierarchy", PropKind::Bool, "", "Also delete all the dependencies of this override and remap their usages to their reference linked IDs") },
    ], ..func("destroy", "rna_ID_override_library_destroy", "Delete this override ID and remap its usages to its linked reference ID instead") },
    FuncDef { use_main: true, use_self_id: true, use_reports: true, params: &[
        prop("success", PropKind::Bool, "Success", "Whether the resync process was successful or not"),
        stype!(prop("scene", PropKind::Pointer, "", "Scene in which the resync should be performed"), "Scene"),
        stype!(prop("view_layer", PropKind::Pointer, "", "View layer in which the resync should be performed"), "ViewLayer"),
        stype!(prop("residual_storage", PropKind::Pointer, "", "Collection in which to store residual overrides"), "Collection"),
        prop("do_hierarchy_enforce", PropKind::Bool, "", "Enforce hierarchy resync"),
        prop("do_whole_hierarchy", PropKind::Bool, "", "Resync the whole hierarchy"),
    ], ..func("resync", "rna_ID_override_library_resync", "Resync this override hierarchy with its linked reference") },
];

pub const ID_PROPS: &[PropDef] = &[
    prop("name", PropKind::String, "Name", "Unique data-block ID name (within a same type and library)"),
    ro!(prop("name_full", PropKind::String, "Full Name", "Unique data-block ID name, including library one if any")),
    ro!(prop("id_type", PropKind::Enum, "Type", "Type identifier of this data-block")),
    ro!(prop("session_uid", PropKind::Int, "Session UID", "Unique session identifier for this data-block")),
    ro!(sdna!(prop("deep_hash", PropKind::String, "Linked Packed Deep Hash", "Deep hash of the linked packed data"), "deep_hash.data")),
    ro!(prop("is_evaluated", PropKind::Bool, "Is Evaluated", "Whether this data-block is evaluated")),
    stype!(ro!(prop("original", PropKind::Pointer, "Original ID", "Original data-block this evaluated copy comes from")), "ID"),
    ro!(sdna!(prop("users", PropKind::Int, "Users", "Number of times this data-block is referenced"), "us")),
    sdna!(prop("use_fake_user", PropKind::Bool, "Fake User", "Save this data-block even if it has no users"), "flag ID_FLAG_FAKEUSER"),
    sdna!(prop("use_extra_user", PropKind::Bool, "Extra User", "Whether this data-block has an extra user"), "tag ID_TAG_EXTRAUSER"),
    ro!(sdna!(prop("is_embedded_data", PropKind::Bool, "Embedded Data", "Whether this data-block is embedded in another"), "flag ID_FLAG_EMBEDDED_DATA")),
    ro!(sdna!(prop("is_linked_packed", PropKind::Bool, "Linked Packed", "This data-block is linked and packed into the .blend file"), "flag ID_FLAG_LINKED_AND_PACKED")),
    ro!(sdna!(prop("is_missing", PropKind::Bool, "Missing Data", "Whether this data-block is missing"), "tag ID_TAG_MISSING")),
    sdna!(prop("is_runtime_data", PropKind::Bool, "Runtime Data", "Whether this data-block is runtime data"), "tag ID_TAG_RUNTIME"),
    ro!(prop("is_editable", PropKind::Bool, "Editable", "This data-block is editable in the user interface. Linked data-blocks are not editable, except if they were loaded as editable assets.")),
    sdna!(prop("tag", PropKind::Bool, "Tag", "Tag for scripting use"), "tag ID_TAG_DOIT"),
    ro!(sdna!(prop("is_library_indirect", PropKind::Bool, "Is Indirect", "Is this ID block linked indirectly"), "tag ID_TAG_INDIRECT")),
    stype!(ro!(sdna!(prop("library", PropKind::Pointer, "Library", "Library file the data-block is linked from"), "lib")), "Library"),
    stype!(ro!(prop("library_weak_reference", PropKind::Pointer, "Library Weak Reference", "Weak reference to the library this data-block originated from. For re-use of already appended data and linked editable assets")), "LibraryWeakReference"),
    stype!(prop("asset_data", PropKind::Pointer, "Asset Data", "Additional data for an asset data-block"), "AssetMetaData"),
    stype!(ro!(prop("override_library", PropKind::Pointer, "Library Override", "Library override data")), "IDOverrideLibrary"),
    stype!(ro!(prop("preview", PropKind::Pointer, "Preview", "Preview image and icon of this data-block (always None if not supported by this data-block type)")), "ImagePreview"),
];

pub const ID_FUNCS: &[FuncDef] = &[
    FuncDef { use_main: true, params: &[
        prop("name", PropKind::String, "", "New name to rename the ID to, if empty will re-use the current ID name"),
        prop("mode", PropKind::Enum, "", "How to handle name collisions"),
        prop("id_rename_result", PropKind::Enum, "", "How did the renaming of the data-block went on"),
    ], ..func("rename", "rna_ID_rename", "More refined handling in case the new name collides with another ID's name") },
    FuncDef { params: &[
        stype!(prop("depsgraph", PropKind::Pointer, "", "Dependency graph to perform lookup in"), "Depsgraph"),
        stype!(prop("id", PropKind::Pointer, "", "New copy of the ID"), "ID"),
    ], ..func("evaluated_get", "rna_ID_evaluated_get", "Get the evaluated copy of this ID") },
    FuncDef { use_main: true, use_reports: true, params: &[
        stype!(prop("id", PropKind::Pointer, "", "New copy of the ID"), "ID"),
    ], ..func("copy", "rna_ID_copy", "Create a copy of this data-block") },
    func("asset_mark", "rna_ID_asset_mark", "Mark this data-block as an asset"),
    func("asset_clear", "rna_ID_asset_clear", "Clear asset status of this data-block"),
    FuncDef { use_context: true, ..func("asset_generate_preview", "rna_ID_asset_generate_preview", "Generate preview image (might be scheduled in a background thread)") },
    FuncDef { use_main: true, params: &[
        stype!(prop("id", PropKind::Pointer, "", "New overridden local copy of the ID"), "ID"),
        PropDef { default_bool: true, ..prop("remap_local_usages", PropKind::Bool, "", "Remap local usages to the library override of it") },
    ], ..func("override_create", "rna_ID_override_create", "Create a library override of this ID") },
    FuncDef { use_main: true, params: &[
        stype!(prop("id", PropKind::Pointer, "", "New overridden local copy of the root ID"), "ID"),
        stype!(prop("scene", PropKind::Pointer, "", "In which scene the new overrides should be instantiated"), "Scene"),
        stype!(prop("view_layer", PropKind::Pointer, "", "In which view layer the new overrides should be instantiated"), "ViewLayer"),
        stype!(prop("reference", PropKind::Pointer, "", "Reference ID to instantiate the new overrides"), "ID"),
        prop("do_fully_editable", PropKind::Bool, "", "Make all library overrides generated by this call fully editable by the user (none will be 'system overrides')"),
    ], ..func("override_hierarchy_create", "rna_ID_override_hierarchy_create", "Create a library override hierarchy of this ID") },
    func("user_clear", "rna_ID_user_clear", "Clear the user count of this ID"),
    FuncDef { use_main: true, params: &[
        stype!(prop("new_id", PropKind::Pointer, "", "New ID to use"), "ID"),
    ], ..func("user_remap", "rna_ID_user_remap", "Replace all usage in the .blend file of this ID by new given one") },
    FuncDef { use_main: true, params: &[
        PropDef { default_bool: true, ..prop("clear_proxy", PropKind::Bool, "", "Deprecated, has no effect") },
        prop("clear_liboverride", PropKind::Bool, "", "Remove potential library override data from the newly made local data"),
        PropDef { default_bool: true, ..prop("clear_asset_data", PropKind::Bool, "", "Remove asset data from the newly made local data") },
        stype!(prop("id", PropKind::Pointer, "", "This ID, or the new ID if it was copied"), "ID"),
    ], ..func("make_local", "rna_ID_make_local", "Make this ID local") },
    FuncDef { params: &[
        stype!(prop("id", PropKind::Pointer, "", "ID to count usages"), "ID"),
        PropDef { range: (0, i32::MAX as i64), ..prop("count", PropKind::Int, "", "Number of usages/references of given id by current data-block") },
    ], ..func("user_of_id", "BKE_library_ID_use_ID", "Count the number of times that ID uses/references given one") },
    FuncDef { use_main: true, params: &[
        stype!(prop("anim_data", PropKind::Pointer, "", "New animation data or None"), "AnimData"),
    ], ..func("animation_data_create", "rna_ID_animation_data_create", "Create animation data for this ID") },
    FuncDef { use_main: true, ..func("animation_data_clear", "rna_ID_animation_data_free", "Clear animation on this ID") },
    FuncDef { use_main: true, use_reports: true, params: &[
        prop("refresh", PropKind::EnumFlag, "", "Type of updates to perform"),
    ], ..func("update_tag", "rna_ID_update_tag", "Tag the ID to update its display data, e.g. when calling ViewLayer.update") },
    FuncDef { params: &[
        stype!(prop("preview_image", PropKind::Pointer, "", "The existing or created preview"), "ImagePreview"),
    ], ..func("preview_ensure", "BKE_previewimg_id_ensure", "Ensure that this ID has preview data (if ID type supports it)") },
];

pub const LIBRARY_PROPS: &[PropDef] = &[
    sdna!(prop("filepath", PropKind::String, "File Path", "Path to the library .blend file"), "filepath"),
    stype!(prop("parent", PropKind::Pointer, "Parent", ""), "Library"),
    stype!(sdna!(prop("packed_file", PropKind::Pointer, "Packed File", ""), "packedfile"), "PackedFile"),
    arr!(ro!(prop("version", PropKind::Int, "Version", "Version of Blender the library .blend was saved with")), 3),
    ro!(sdna!(prop("needs_liboverride_resync", PropKind::Bool, "Library Overrides Need resync", "True if this library contains library overrides that are linked in"), "runtime->tag LIBRARY_TAG_RESYNC_REQUIRED")),
    ro!(sdna!(prop("is_editable", PropKind::Bool, "Editable", "Data-blocks in this library are editable despite being linked."), "runtime->tag LIBRARY_ASSET_EDITABLE")),
    ro!(sdna!(prop("is_archive", PropKind::Bool, "Is Archive", "The library is an archive that only contains embedded linked data"), "flag LIBRARY_FLAG_IS_ARCHIVE")),
    stype!(ro!(sdna!(prop("archive_parent_library", PropKind::Pointer, "Parent Archive Library", "Source library from which this archive of packed IDs was generated"), "archive_parent_library")), "Library"),
    stype!(prop("archive_libraries", PropKind::Collection, "Archive Libraries", "Archive libraries of this library"), "Library"),
];

pub const LIBRARY_FUNCS: &[FuncDef] = &[
    FuncDef { use_reports: true, use_context: true, ..func("reload", "rna_Library_reload", "Reload the library from disk") },
];

pub const LIBRARY_WEAK_REFERENCE_PROPS: &[PropDef] = &[
    sdna!(prop("filepath", PropKind::String, "File Path", "Path to the library .blend file"), "library_filepath"),
    sdna!(prop("id_name", PropKind::String, "ID name", "Full ID name in the library .blend file (including the two leading 'id type' chars)"), "library_id_name"),
];

const fn struct_def(
    identifier: &'static str, base: &'static str, sdna: &'static str,
    label: &'static str, description: &'static str,
    properties: &'static [PropDef], functions: &'static [FuncDef],
) -> StructDef {
    StructDef { identifier, base, sdna, label, description, refine_func: "", idprops_func: "", system_idprops_func: "", properties, functions }
}

/// Every struct registered by `RNA_def_ID`, in registration order
/// (UnknownType/AnyType first, then the sub-registrars).
pub const ID_STRUCT_DEFS: &[StructDef] = &[
    struct_def("UnknownType", "", "", "Unknown Type", "Stub RNA type used for pointers to unknown or internal data", &[], &[]),
    struct_def("AnyType", "", "", "Any Type", "RNA type used for pointers to any possible data", &[], &[]),
    StructDef { refine_func: "rna_ID_refine", idprops_func: "rna_ID_idprops", system_idprops_func: "rna_ID_system_idprops",
        ..struct_def("ID", "", "ID", "ID", "Base type for data-blocks, defining a unique name, linking from other libraries and garbage collection", ID_PROPS, ID_FUNCS) },
    struct_def("IDOverrideLibrary", "", "IDOverrideLibrary", "ID Library Override", "Struct gathering all data needed by overridden linked IDs", OVERRIDE_LIBRARY_PROPS, OVERRIDE_LIBRARY_FUNCS),
    struct_def("IDOverrideLibraryProperty", "", "IDOverrideLibraryProperty", "ID Library Override Property", "Description of an overridden property", OVERRIDE_PROPERTY_PROPS, &[]),
    struct_def("IDOverrideLibraryProperties", "", "IDOverrideLibrary", "Override Properties", "Collection of override properties", &[], OVERRIDE_PROPERTIES_FUNCS),
    struct_def("IDOverrideLibraryPropertyOperations", "", "IDOverrideLibraryProperty", "Override Operations", "Collection of override operations", &[], OVERRIDE_OPERATIONS_FUNCS),
    struct_def("IDOverrideLibraryPropertyOperation", "", "IDOverrideLibraryPropertyOperation", "ID Library Override Property Operation", "Description of an override operation over an overridden property", OVERRIDE_OPERATION_PROPS, &[]),
    struct_def("ImagePreview", "", "PreviewImage", "Image Preview", "Preview image and icon", IMAGE_PREVIEW_PROPS, IMAGE_PREVIEW_FUNCS),
    struct_def("PropertyGroupItem", "", "IDProperty", "ID Property", "Property that stores arbitrary, user defined properties", PROPERTY_GROUP_ITEM_PROPS, &[]),
    StructDef { refine_func: "rna_PropertyGroup_refine", idprops_func: "rna_PropertyGroup_idprops", system_idprops_func: "rna_PropertyGroup_idprops",
        ..struct_def("PropertyGroup", "", "IDPropertyGroup", "ID Property Group", "Group of ID properties", PROPERTY_GROUP_PROPS, &[]) },
    struct_def("IDMaterials", "", "ID", "ID Materials", "Collection of materials", &[], ID_MATERIALS_FUNCS),
    struct_def("Library", "ID", "Library", "Library", "External .blend file from which data is linked", LIBRARY_PROPS, LIBRARY_FUNCS),
    struct_def("LibraryWeakReference", "", "", "LibraryWeakReference", "Read-only external reference to a linked data-block and its library file", LIBRARY_WEAK_REFERENCE_PROPS, &[]),
    StructDef { idprops_func: "rna_IDPropertyWrapPtr_idprops", system_idprops_func: "rna_IDPropertyWrapPtr_idprops",
        ..struct_def("IDPropertyWrapPtr", "", "", "", "", &[], &[]) },
];

pub fn find_struct_def(identifier: &str) -> Option<&'static StructDef> {
    ID_STRUCT_DEFS.iter().find(|s| s.identifier == identifier)
}

/// RNA struct identifier for an ID type code (`ID_code_to_RNA_type`);
/// unknown codes fall back to the base `ID` struct, as upstream.
pub fn id_code_to_rna_type(idcode: u16) -> &'static str {
    match idcode {
        ID_AC => "Action",
        ID_AR => "Armature",
        ID_BR => "Brush",
        ID_CA => "Camera",
        ID_CF => "CacheFile",
        ID_CU_LEGACY => "Curve",
        ID_GD_LEGACY => "Annotation",
        ID_GP => "GreasePencil",
        ID_GR => "Collection",
        ID_CV => "Curves",
        ID_IM => "Image",
        ID_KE => "Key",
        ID_LA => "Light",
        ID_LI => "Library",
        ID_LS => "FreestyleLineStyle",
        ID_LT => "Lattice",
        ID_MA => "Material",
        ID_MB => "MetaBall",
        ID_MC => "MovieClip",
        ID_ME => "Mesh",
        ID_MSK => "Mask",
        ID_NT => "NodeTree",
        ID_OB => "Object",
        ID_OV => "DynamicOverride",
        ID_PA => "ParticleSettings",
        ID_PAL => "Palette",
        ID_PC => "PaintCurve",
        ID_PT => "PointCloud",
        ID_LP => "LightProbe",
        ID_SCE => "Scene",
        ID_SCR => "Screen",
        ID_SO => "Sound",
        ID_SPK => "Speaker",
        ID_TE => "Texture",
        ID_TXT => "Text",
        ID_VF => "VectorFont",
        ID_VO => "Volume",
        ID_WM => "WindowManager",
        ID_WO => "World",
        ID_WS => "WorkSpace",
        _ => "ID",
    }
}

/// Inverse mapping (`RNA_type_to_ID_code`); `base_of` resolves the
/// immediate child-of-ID ancestor first, mirroring
/// `RNA_struct_base_child_of`. Non-ID types yield 0.
pub fn rna_type_to_id_code(identifier: &str, base_of: &dyn Fn(&str) -> Option<&'static str>) -> u16 {
    // Walk up until the parent is ID (or the type itself is an ID type).
    let mut current = identifier;
    loop {
        let code = match current {
            "Action" => ID_AC, "Armature" => ID_AR, "Brush" => ID_BR,
            "CacheFile" => ID_CF, "Camera" => ID_CA, "Curve" => ID_CU_LEGACY,
            "Annotation" => ID_GD_LEGACY, "GreasePencil" => ID_GP,
            "Collection" => ID_GR, "Image" => ID_IM, "Key" => ID_KE,
            "Light" => ID_LA, "Library" => ID_LI,
            "FreestyleLineStyle" => ID_LS, "Curves" => ID_CV,
            "Lattice" => ID_LT, "Material" => ID_MA, "MetaBall" => ID_MB,
            "MovieClip" => ID_MC, "Mesh" => ID_ME, "Mask" => ID_MSK,
            "NodeTree" => ID_NT, "Object" => ID_OB,
            "ParticleSettings" => ID_PA, "Palette" => ID_PAL,
            "PaintCurve" => ID_PC, "PointCloud" => ID_PT,
            "LightProbe" => ID_LP, "Scene" => ID_SCE, "Screen" => ID_SCR,
            "Sound" => ID_SO, "Speaker" => ID_SPK, "Texture" => ID_TE,
            "Text" => ID_TXT, "VectorFont" => ID_VF, "Volume" => ID_VO,
            "WorkSpace" => ID_WS, "World" => ID_WO,
            "WindowManager" => ID_WM, "DynamicOverride" => ID_OV,
            _ => 0,
        };
        if code != 0 {
            return code;
        }
        match base_of(current) {
            Some(parent) if parent != "ID" && parent != current => current = parent,
            _ => return 0,
        }
    }
}

// ---------------------------------------------------------------------------
// Local stand-in model + accessor logic.
// ---------------------------------------------------------------------------

/// Stand-in for an `IDProperty` group: ordered name/value pairs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdPropertyGroup {
    pub entries: Vec<(String, String)>,
}

impl IdPropertyGroup {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
    pub fn set(&mut self, name: &str, value: &str) {
        if let Some(slot) = self.entries.iter_mut().find(|(n, _)| n == name) {
            slot.1 = value.to_string();
        } else {
            self.entries.push((name.to_string(), value.to_string()));
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverrideOperation {
    pub operation: i32,
    pub flag: i32,
    pub subitem_reference_name: Option<String>,
    pub subitem_local_name: Option<String>,
    pub subitem_reference_id: Option<String>,
    pub subitem_local_id: Option<String>,
    pub subitem_reference_index: i32,
    pub subitem_local_index: i32,
    pub label: Option<String>,
    pub tooltip: Option<String>,
}

impl OverrideOperation {
    // String getters mirror upstream: NULL reads as "" with length 0.
    pub fn refname_get(&self) -> &str { self.subitem_reference_name.as_deref().unwrap_or("") }
    pub fn refname_length(&self) -> usize { self.refname_get().len() }
    pub fn locname_get(&self) -> &str { self.subitem_local_name.as_deref().unwrap_or("") }
    pub fn locname_length(&self) -> usize { self.locname_get().len() }
    pub fn label_get(&self) -> &str { self.label.as_deref().unwrap_or("") }
    pub fn label_length(&self) -> usize { self.label_get().len() }
    pub fn tooltip_get(&self) -> &str { self.tooltip.as_deref().unwrap_or("") }
    pub fn tooltip_length(&self) -> usize { self.tooltip_get().len() }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverrideProperty {
    pub rna_path: String,
    pub operations: Vec<OverrideOperation>,
}

impl OverrideProperty {
    /// `operations.add`: returns (index, created). An existing operation
    /// with the same identity is returned instead of duplicated.
    #[allow(clippy::too_many_arguments)]
    pub fn operations_add(
        &mut self,
        operation: i32,
        use_id: bool,
        subitem_refname: Option<&str>,
        subitem_locname: Option<&str>,
        subitem_refid: Option<&str>,
        subitem_locid: Option<&str>,
        subitem_refindex: i32,
        subitem_locindex: i32,
    ) -> (usize, bool) {
        let (ref_id, loc_id) = if use_id {
            (subitem_refid.map(str::to_string), subitem_locid.map(str::to_string))
        } else {
            (None, None)
        };
        if let Some(idx) = self.operations.iter().position(|op| {
            op.operation == operation
                && op.subitem_reference_name.as_deref() == subitem_refname
                && op.subitem_local_name.as_deref() == subitem_locname
                && op.subitem_reference_id == ref_id
                && op.subitem_local_id == loc_id
                && op.subitem_reference_index == subitem_refindex
                && op.subitem_local_index == subitem_locindex
        }) {
            return (idx, false);
        }
        let mut op = OverrideOperation {
            operation,
            subitem_reference_name: subitem_refname.map(str::to_string),
            subitem_local_name: subitem_locname.map(str::to_string),
            subitem_reference_id: ref_id,
            subitem_local_id: loc_id,
            subitem_reference_index: subitem_refindex,
            subitem_local_index: subitem_locindex,
            ..Default::default()
        };
        if use_id {
            op.flag |= LIBOVERRIDE_OP_FLAG_IDPOINTER_ITEM_USE_ID;
        }
        self.operations.push(op);
        (self.operations.len() - 1, true)
    }

    /// `operations.remove`: false when the index is not a member.
    pub fn operations_remove(&mut self, index: usize) -> bool {
        if index >= self.operations.len() {
            return false;
        }
        self.operations.remove(index);
        true
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverrideLibrary {
    pub reference_name: Option<String>,
    pub hierarchy_root_name: Option<String>,
    pub flag: i32,
    pub properties: Vec<OverrideProperty>,
}

impl OverrideLibrary {
    pub fn is_in_hierarchy(&self) -> bool {
        self.flag & LIBOVERRIDE_FLAG_NO_HIERARCHY == 0
    }
    pub fn set_is_in_hierarchy(&mut self, value: bool) {
        if value {
            self.flag &= !LIBOVERRIDE_FLAG_NO_HIERARCHY;
        } else {
            self.flag |= LIBOVERRIDE_FLAG_NO_HIERARCHY;
        }
    }
    pub fn is_system_override(&self) -> bool {
        self.flag & LIBOVERRIDE_FLAG_SYSTEM_DEFINED != 0
    }
    pub fn set_is_system_override(&mut self, value: bool) {
        if value {
            self.flag |= LIBOVERRIDE_FLAG_SYSTEM_DEFINED;
        } else {
            self.flag &= !LIBOVERRIDE_FLAG_SYSTEM_DEFINED;
        }
    }

    /// `properties.add`: get-or-create by RNA path.
    pub fn properties_add(&mut self, rna_path: &str) -> (usize, bool) {
        if let Some(idx) = self.properties.iter().position(|p| p.rna_path == rna_path) {
            return (idx, false);
        }
        self.properties.push(OverrideProperty { rna_path: rna_path.to_string(), operations: Vec::new() });
        (self.properties.len() - 1, true)
    }

    pub fn properties_remove(&mut self, index: usize) -> bool {
        if index >= self.properties.len() {
            return false;
        }
        self.properties.remove(index);
        true
    }
}

/// Stand-in `PreviewImage`: two sizes (icon, preview), RGBA u32 rects.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewImage {
    pub flag: [i32; NUM_ICON_SIZES],
    pub w: [i32; NUM_ICON_SIZES],
    pub h: [i32; NUM_ICON_SIZES],
    pub rect: [Vec<u32>; NUM_ICON_SIZES],
    pub icon_id: i32,
}

impl PreviewImage {
    fn clear_single(&mut self, size: usize) {
        self.rect[size].clear();
        self.w[size] = 0;
        self.h[size] = 0;
    }

    pub fn is_custom(&self, size: usize) -> bool {
        self.flag[size] & PRV_USER_EDITED != 0
    }

    /// Mirrors `rna_ImagePreview_is_custom_set`: no-op when already in
    /// the requested state, otherwise flips the flag, marks changed and
    /// clears the rect so it is regenerated.
    pub fn set_is_custom(&mut self, value: bool, size: usize) {
        if value == self.is_custom(size) {
            return;
        }
        if value {
            self.flag[size] |= PRV_USER_EDITED;
        } else {
            self.flag[size] &= !PRV_USER_EDITED;
        }
        self.flag[size] |= PRV_CHANGED;
        self.clear_single(size);
    }

    pub fn size_get(&self, size: usize) -> [i32; 2] {
        [self.w[size], self.h[size]]
    }

    /// Resizing discards old pixels and marks the preview user-edited.
    pub fn size_set(&mut self, values: [i32; 2], size: usize) {
        self.clear_single(size);
        if values[0] != 0 && values[1] != 0 {
            let count = (values[0].max(0) as usize) * (values[1].max(0) as usize);
            self.rect[size] = vec![0; count];
            self.w[size] = values[0];
            self.h[size] = values[1];
        }
        self.flag[size] |= PRV_CHANGED | PRV_USER_EDITED;
    }

    pub fn pixels_length(&self, size: usize) -> usize {
        (self.w[size].max(0) as usize) * (self.h[size].max(0) as usize)
    }

    pub fn pixels_get(&self, size: usize) -> &[u32] {
        &self.rect[size]
    }

    pub fn pixels_set(&mut self, values: &[u32], size: usize) {
        let n = self.pixels_length(size).min(values.len());
        self.rect[size][..n].copy_from_slice(&values[..n]);
        self.flag[size] |= PRV_USER_EDITED;
    }

    pub fn pixels_float_length(&self, size: usize) -> usize {
        self.pixels_length(size) * 4
    }

    /// Byte channels (little-endian RGBA in the u32) scaled to 0..=1.
    pub fn pixels_float_get(&self, size: usize) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.pixels_float_length(size));
        for px in &self.rect[size] {
            for byte in px.to_le_bytes() {
                out.push(byte as f32 * (1.0 / 255.0));
            }
        }
        out
    }

    /// Float channels clamped to 0..=1 and quantized back to bytes.
    pub fn pixels_float_set(&mut self, values: &[f32], size: usize) {
        for (i, px) in self.rect[size].iter_mut().enumerate() {
            let mut bytes = [0u8; 4];
            for (c, byte) in bytes.iter_mut().enumerate() {
                let v = values.get(i * 4 + c).copied().unwrap_or(0.0);
                *byte = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            *px = u32::from_le_bytes(bytes);
        }
        self.flag[size] |= PRV_USER_EDITED;
    }

    /// `reload`: only clears when neither size is user-edited.
    pub fn reload(&mut self) {
        if !self.is_custom(ICON_SIZE_ICON) && !self.is_custom(ICON_SIZE_PREVIEW) {
            self.clear_single(ICON_SIZE_ICON);
            self.clear_single(ICON_SIZE_PREVIEW);
        }
    }
}

/// Stand-in `Library` (the ID header lives in [`Id`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LibraryData {
    pub filepath: String,
    pub parent_filepath: Option<String>,
    pub has_packed_file: bool,
    pub versionfile: i32,
    pub subversionfile: i32,
    pub flag: u16,
    pub needs_liboverride_resync: bool,
    pub is_editable: bool,
    pub archive_parent_filepath: Option<String>,
    pub archive_libraries: Vec<String>,
}

impl LibraryData {
    /// `version` getter: [major, minor, subversion] from packed ints.
    pub fn version_get(&self) -> [i32; 3] {
        [self.versionfile / 100, self.versionfile % 100, self.subversionfile]
    }
    pub fn is_archive(&self) -> bool {
        self.flag & LIBRARY_FLAG_IS_ARCHIVE != 0
    }
    pub fn archive_libraries_length(&self) -> usize {
        self.archive_libraries.len()
    }
    pub fn archive_libraries_lookup(&self, key: i32) -> Option<&str> {
        if key < 0 {
            return None;
        }
        self.archive_libraries.get(key as usize).map(String::as_str)
    }
}

/// Stand-in `ID` header plus the payloads this file touches.
#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    /// Stored name including the two type bytes, e.g. "OBCube".
    pub name: String,
    pub flag: i16,
    pub tag: i32,
    pub users: i32,
    pub session_uid: i32,
    pub deep_hash: Vec<u8>,
    /// Library filepath when linked; `None` for local data.
    pub library: Option<String>,
    pub library_weak_reference: Option<(String, String)>,
    pub has_asset_data: bool,
    pub asset_type_supported: bool,
    pub override_library: Option<OverrideLibrary>,
    pub preview: Option<PreviewImage>,
    pub properties: Option<IdPropertyGroup>,
    pub system_properties: Option<IdPropertyGroup>,
    pub materials: Vec<Option<String>>,
    pub has_anim_data: bool,
    pub in_bmain: bool,
    pub is_builtin_font: bool,
    pub can_have_animdata: bool,
    pub no_copy: bool,
    /// Name of the original ID when this is an evaluated copy.
    pub original_name: Option<String>,
}

impl Default for Id {
    fn default() -> Self {
        Id {
            name: String::new(), flag: 0, tag: 0, users: 0, session_uid: 0,
            deep_hash: Vec::new(), library: None, library_weak_reference: None,
            has_asset_data: false, asset_type_supported: true,
            override_library: None, preview: None, properties: None,
            system_properties: None, materials: Vec::new(),
            has_anim_data: false, in_bmain: true, is_builtin_font: false,
            can_have_animdata: false, no_copy: false, original_name: None,
        }
    }
}

impl Id {
    pub fn new(idcode: u16, name: &str) -> Self {
        let prefix = [(idcode & 0xff) as u8, (idcode >> 8) as u8];
        Id {
            name: format!("{}{}", std::str::from_utf8(&prefix).unwrap_or("ID"), name),
            ..Default::default()
        }
    }

    /// `GS(id->name)`: type code from the first two name bytes.
    pub fn id_type(&self) -> u16 {
        let b = self.name.as_bytes();
        if b.len() < 2 {
            return 0;
        }
        make_id2(b[0], b[1])
    }

    /// `name` getter: stored name without the two type bytes.
    pub fn name_get(&self) -> &str {
        if self.name.len() >= 2 { &self.name[2..] } else { "" }
    }
    pub fn name_length(&self) -> usize {
        self.name_get().len()
    }

    /// `name_full`: name plus library suffix when linked.
    pub fn name_full_get(&self) -> String {
        match &self.library {
            Some(lib) => format!("{} ({})", self.name_get(), lib),
            None => self.name_get().to_string(),
        }
    }
    pub fn name_full_length(&self) -> usize {
        self.name_full_get().len()
    }

    pub fn is_linked(&self) -> bool {
        self.library.is_some()
    }
    pub fn is_packed(&self) -> bool {
        self.is_linked() && self.flag & ID_FLAG_LINKED_AND_PACKED != 0
    }
    /// `ID_IS_EDITABLE`: local, or a real library override, and not
    /// embedded data.
    pub fn is_editable(&self) -> bool {
        if self.flag & ID_FLAG_EMBEDDED_DATA != 0 {
            return false;
        }
        !self.is_linked() || self.flag & ID_FLAG_LIB_OVERRIDE_REAL != 0
    }
    pub fn is_override_library_real(&self) -> bool {
        self.flag & ID_FLAG_LIB_OVERRIDE_REAL != 0 && self.override_library.is_some()
    }
    pub fn is_overridable_library(&self) -> bool {
        self.is_linked() && self.flag & ID_FLAG_EMBEDDED_DATA == 0
    }
    pub fn is_evaluated(&self) -> bool {
        self.original_name.is_some()
    }
    pub fn is_runtime(&self) -> bool {
        if self.tag & ID_TAG_NON_MAIN != 0 {
            return true;
        }
        self.tag & ID_TAG_RUNTIME != 0
    }
    pub fn set_is_runtime(&mut self, value: bool) {
        if value {
            self.tag |= ID_TAG_RUNTIME;
        } else {
            self.tag &= !ID_TAG_RUNTIME;
        }
    }

    pub fn use_fake_user(&self) -> bool {
        self.flag & ID_FLAG_FAKEUSER != 0
    }
    /// Fake user also bumps the user count, as `id_fake_user_set` does.
    pub fn set_use_fake_user(&mut self, value: bool) {
        if value && !self.use_fake_user() {
            self.flag |= ID_FLAG_FAKEUSER;
            self.users += 1;
        } else if !value && self.use_fake_user() {
            self.flag &= !ID_FLAG_FAKEUSER;
            self.users = (self.users - 1).max(0);
        }
    }
    pub fn use_extra_user(&self) -> bool {
        self.tag & ID_TAG_EXTRAUSER != 0
    }
    pub fn set_use_extra_user(&mut self, value: bool) {
        if value {
            if !self.use_extra_user() {
                self.users += 1;
            }
            self.tag |= ID_TAG_EXTRAUSER | ID_TAG_EXTRAUSER_SET;
        } else {
            if self.use_extra_user() {
                self.users = (self.users - 1).max(0);
            }
            self.tag &= !(ID_TAG_EXTRAUSER | ID_TAG_EXTRAUSER_SET);
        }
    }

    /// `user_clear`: drop fake user and zero the count.
    pub fn user_clear(&mut self) {
        self.flag &= !ID_FLAG_FAKEUSER;
        self.users = 0;
    }

    pub fn deephash_get(&self) -> &[u8] {
        &self.deep_hash
    }
    pub fn deephash_len(&self) -> usize {
        self.deep_hash.len()
    }

    /// Name editability with the upstream refusal reasons, in order.
    pub fn name_editable(&self) -> Result<(), &'static str> {
        if !self.is_editable() {
            return Err(if self.is_packed() {
                "Packed data-blocks cannot be renamed"
            } else {
                "Linked data-blocks cannot be renamed"
            });
        }
        if self.id_type() == ID_VF && self.is_builtin_font {
            return Err("Built-in fonts cannot be renamed");
        }
        if self.flag & ID_FLAG_EMBEDDED_DATA != 0 {
            return Err("Embedded data-blocks cannot be renamed");
        }
        if !self.in_bmain {
            return Err("Cannot edit data on non-original data");
        }
        Ok(())
    }

    /// Runtime-flag editability.
    pub fn is_runtime_editable(&self) -> Result<(), &'static str> {
        if self.tag & ID_TAG_NON_MAIN != 0 {
            return Err("Cannot edit 'runtime' status of non-blendfile data-blocks, as they are by definition always runtime");
        }
        Ok(())
    }

    /// `update_tag` validation: object accepts everything, action and
    /// animdata-capable IDs accept animation refresh only.
    pub fn update_tag(&self, flag: i32) -> Result<i32, String> {
        if flag == 0 {
            return Ok(0);
        }
        let allow = match self.id_type() {
            ID_OB => ID_RECALC_ALL,
            ID_AC => ID_RECALC_ANIMATION,
            _ if self.can_have_animdata => ID_RECALC_ANIMATION,
            _ => 0,
        };
        if flag & !allow != 0 {
            let type_name = id_code_to_rna_type(self.id_type());
            return Err(if allow != 0 {
                format!("{type_name} is not compatible with the specified 'refresh' options")
            } else {
                format!("{type_name} is not compatible with any 'refresh' options")
            });
        }
        Ok(flag)
    }

    /// Asset assignment guards from `rna_ID_asset_data_set`.
    pub fn asset_data_set(&mut self, has_value: bool) -> Result<(), String> {
        if !self.has_asset_data {
            return Err("Asset data can only be assigned to assets. Use asset_mark() to mark as an asset.".to_string());
        }
        if !has_value {
            return Err("Asset data cannot be None".to_string());
        }
        if !self.asset_type_supported {
            return Err(format!("'{}' is of a type that cannot be an asset", self.name_get()));
        }
        Ok(())
    }

    pub fn asset_mark(&mut self) -> bool {
        if self.has_asset_data {
            return false;
        }
        self.has_asset_data = true;
        true
    }
    pub fn asset_clear(&mut self) -> bool {
        if !self.has_asset_data {
            return false;
        }
        self.has_asset_data = false;
        true
    }

    /// `copy` guard: types flagged no-copy report an error.
    pub fn copy_check(&self) -> Result<(), String> {
        if self.no_copy {
            return Err(format!("'{}' data-blocks do not support copying", id_code_to_rna_type(self.id_type())));
        }
        Ok(())
    }

    /// `make_local` state transition on the local model.
    pub fn make_local(&mut self, clear_liboverride: bool, clear_asset_data: bool) {
        if self.is_linked() {
            self.library = None;
            if clear_asset_data {
                self.has_asset_data = false;
            }
        } else if self.is_override_library_real() {
            self.override_library = None;
            self.flag &= !ID_FLAG_LIB_OVERRIDE_REAL;
        }
        if clear_liboverride && self.is_override_library_real() {
            self.override_library = None;
            self.flag &= !ID_FLAG_LIB_OVERRIDE_REAL;
        }
    }

    pub fn animation_data_create(&mut self) -> bool {
        let created = !self.has_anim_data;
        self.has_anim_data = true;
        created
    }
    pub fn animation_data_clear(&mut self) {
        self.has_anim_data = false;
    }

    // Material slots (`IDMaterials` collection).
    pub fn materials_assign(&mut self, key: i32, material: Option<String>) -> bool {
        if key < 0 || key as usize >= self.materials.len() {
            return false;
        }
        self.materials[key as usize] = material;
        true
    }
    pub fn materials_append(&mut self, material: Option<String>) {
        self.materials.push(material);
    }
    /// Negative index counts from the end; errors mirror upstream.
    pub fn materials_pop(&mut self, index: i32) -> Result<Option<String>, &'static str> {
        let len = self.materials.len() as i32;
        let idx = if index < 0 { index + len } else { index };
        if idx < 0 || idx >= len {
            return Err("Index out of range");
        }
        Ok(self.materials.remove(idx as usize))
    }
    pub fn materials_clear(&mut self) {
        self.materials.clear();
    }

    /// Preview ensure: creates an empty preview when supported.
    pub fn preview_ensure(&mut self, supported: bool) -> Option<&mut PreviewImage> {
        if self.preview.is_none() && supported {
            self.preview = Some(PreviewImage::default());
        }
        self.preview.as_mut()
    }
}

/// Owner editability: an owner outside Main blocks editing.
pub fn owner_editable_if_in_bmain(owner: Option<&Id>) -> Result<(), &'static str> {
    match owner {
        Some(id) if !id.in_bmain => Err("Cannot edit data on non-original data"),
        _ => Ok(()),
    }
}

/// Split "Name.001" into ("Name", Some(1)); plain names have no suffix.
pub fn name_root_and_suffix(name: &str) -> (&str, Option<u32>) {
    if let Some(dot) = name.rfind('.') {
        let suffix = &name[dot + 1..];
        if suffix.len() == 3 && suffix.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(n) = suffix.parse::<u32>() {
                return (&name[..dot], Some(n));
            }
        }
    }
    (name, None)
}

/// First free `root`, `root.001`, ... name not in `taken`.
pub fn unique_name(root: &str, taken: &[String]) -> String {
    if !taken.iter().any(|t| t == root) {
        return root.to_string();
    }
    for i in 1..1000u32 {
        let candidate = format!("{root}.{i:03}");
        if !taken.iter().any(|t| t == &candidate) {
            return candidate;
        }
    }
    format!("{root}.999")
}

/// Rename within a same-type name list, honouring the collision mode.
/// `names` holds every ID name of this type including `index`'s own;
/// returns the action and mutates the list like `BKE_id_rename`.
pub fn rename_in_list(
    names: &mut [String],
    index: usize,
    new_name: &str,
    mode: IdNewNameMode,
) -> IdRenameAction {
    let requested = if new_name.is_empty() { names[index].clone() } else { new_name.to_string() };
    // Stored names are capped so prefix + name + NUL fits MAX_ID_NAME.
    let requested: String = requested.chars().take(MAX_ID_NAME - 3).collect();
    if requested == names[index] {
        return IdRenameAction::Unchanged;
    }
    let collision = names.iter().enumerate().any(|(i, n)| i != index && *n == requested);
    if !collision {
        names[index] = requested;
        return IdRenameAction::RenamedNoCollision;
    }
    let force = match mode {
        IdNewNameMode::RenameExistingNever => false,
        IdNewNameMode::RenameExistingAlways => true,
        IdNewNameMode::RenameExistingSameRoot => {
            name_root_and_suffix(&names[index]).0 == name_root_and_suffix(&requested).0
        }
    };
    if force {
        // The colliding ID moves to the first free suffixed name.
        let other = names.iter().position(|n| *n == requested).unwrap();
        let taken: Vec<String> = names.iter().enumerate()
            .filter(|(i, _)| *i != other && *i != index)
            .map(|(_, n)| n.clone())
            .collect();
        let (root, _) = name_root_and_suffix(&requested);
        names[other] = unique_name(&format!("{root}.001"), &taken);
        // unique_name may return "root.001" itself or a further suffix;
        // ensure it is not the requested name.
        if names[other] == requested {
            names[other] = format!("{root}.002");
        }
        names[index] = requested;
        IdRenameAction::RenamedCollisionForced
    } else {
        let taken: Vec<String> = names.iter().enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, n)| n.clone())
            .collect();
        let (root, _) = name_root_and_suffix(&requested);
        let adjusted = unique_name(root, &taken);
        if adjusted == names[index] {
            return IdRenameAction::UnchangedCollision;
        }
        names[index] = adjusted;
        IdRenameAction::RenamedCollisionAdjusted
    }
}

/// `user_remap` precondition: same type and not the same ID.
pub fn user_remap_allowed(id: &Id, new_id: &Id) -> bool {
    id.id_type() == new_id.id_type() && id.name != new_id.name
}

/// PropertyGroup registration name-length guard.
pub fn property_group_register_check(identifier: &str, max_idprop_name: usize) -> Result<(), String> {
    if identifier.len() >= max_idprop_name {
        return Err(format!(
            "Registering id property class: '{identifier}' is too long, maximum length is {max_idprop_name}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_codes_and_tables() {
        assert_eq!(ID_OB, make_id2(b'O', b'B'));
        assert_eq!(RNA_ENUM_ID_TYPE_ITEMS.len(), 40);
        assert_eq!(RNA_ENUM_ID_TYPE_FILTER_ITEMS.len(), 36);
        assert_eq!(id_code_to_rna_type(ID_ME), "Mesh");
        assert_eq!(id_code_to_rna_type(0), "ID");
        assert_eq!(rna_type_to_id_code("Mesh", &|_| Some("ID")), ID_ME);
        assert_eq!(rna_type_to_id_code("SubMesh", &|n| if n == "SubMesh" { Some("Mesh") } else { Some("ID") }), ID_ME);
        assert_eq!(rna_type_to_id_code("Nope", &|_| None), 0);
        assert_eq!(LIBOVERRIDE_OP_CUSTOM, 255);
        assert_eq!(FILTER_ID_OV, 1 << 42);
    }

    #[test]
    fn name_and_editable() {
        let mut id = Id::new(ID_OB, "Cube");
        assert_eq!(id.name_get(), "Cube");
        assert_eq!(id.id_type(), ID_OB);
        assert!(id.name_editable().is_ok());
        id.library = Some("//lib.blend".to_string());
        assert_eq!(id.name_editable(), Err("Linked data-blocks cannot be renamed"));
        id.flag |= ID_FLAG_LINKED_AND_PACKED;
        assert_eq!(id.name_editable(), Err("Packed data-blocks cannot be renamed"));
        assert!(id.name_full_get().contains("lib.blend"));
    }

    #[test]
    fn rename_modes() {
        let mut names = vec!["Cube".to_string(), "Sphere".to_string()];
        assert_eq!(rename_in_list(&mut names, 0, "Sphere", IdNewNameMode::RenameExistingNever),
                   IdRenameAction::RenamedCollisionAdjusted);
        assert_eq!(names[0], "Sphere.001");
        let mut names = vec!["Cube".to_string(), "Sphere".to_string()];
        assert_eq!(rename_in_list(&mut names, 0, "Sphere", IdNewNameMode::RenameExistingAlways),
                   IdRenameAction::RenamedCollisionForced);
        assert_eq!(names[0], "Sphere");
        assert_ne!(names[1], "Sphere");
        let mut names = vec!["Object.001".to_string(), "Object".to_string()];
        assert_eq!(rename_in_list(&mut names, 0, "Object", IdNewNameMode::RenameExistingSameRoot),
                   IdRenameAction::RenamedCollisionForced);
        let mut names = vec!["Cube".to_string()];
        assert_eq!(rename_in_list(&mut names, 0, "Cube", IdNewNameMode::RenameExistingNever),
                   IdRenameAction::Unchanged);
    }

    #[test]
    fn users_runtime_and_update_tag() {
        let mut id = Id::new(ID_AC, "Walk");
        id.set_use_fake_user(true);
        assert_eq!(id.users, 1);
        id.set_use_fake_user(true);
        assert_eq!(id.users, 1);
        id.user_clear();
        assert_eq!(id.users, 0);
        assert!(!id.use_fake_user());
        id.tag |= ID_TAG_NO_MAIN;
        assert!(id.is_runtime());
        assert!(id.is_runtime_editable().is_err());
        assert_eq!(id.update_tag(ID_RECALC_ANIMATION), Ok(ID_RECALC_ANIMATION));
        assert!(id.update_tag(ID_RECALC_GEOMETRY).is_err());
        let ob = Id::new(ID_OB, "Cube");
        assert_eq!(ob.update_tag(ID_RECALC_GEOMETRY), Ok(ID_RECALC_GEOMETRY));
    }

    #[test]
    fn override_bookkeeping() {
        let mut lib = OverrideLibrary::default();
        assert!(lib.is_in_hierarchy());
        lib.set_is_in_hierarchy(false);
        assert!(!lib.is_in_hierarchy());
        let (idx, created) = lib.properties_add("location");
        assert!(created);
        let (idx2, created2) = lib.properties_add("location");
        assert_eq!((idx, created2), (idx2, false));
        let prop = &mut lib.properties[idx];
        let (_, c1) = prop.operations_add(LIBOVERRIDE_OP_REPLACE, false, None, None, None, None, -1, -1);
        let (_, c2) = prop.operations_add(LIBOVERRIDE_OP_REPLACE, false, None, None, None, None, -1, -1);
        assert!(c1 && !c2);
        assert_eq!(prop.operations[0].refname_get(), "");
        assert!(prop.operations_remove(0));
        assert!(!prop.operations_remove(0));
        assert!(lib.properties_remove(idx));
    }

    #[test]
    fn preview_pixels() {
        let mut prv = PreviewImage::default();
        prv.size_set([2, 1], ICON_SIZE_PREVIEW);
        assert_eq!(prv.pixels_length(ICON_SIZE_PREVIEW), 2);
        prv.pixels_set(&[0xff0000ff, 0x00000000], ICON_SIZE_PREVIEW);
        let floats = prv.pixels_float_get(ICON_SIZE_PREVIEW);
        assert_eq!(floats.len(), 8);
        assert!((floats[0] - 1.0).abs() < 1e-6); // R byte first (LE)
        prv.pixels_float_set(&[0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0], ICON_SIZE_PREVIEW);
        assert_eq!(prv.pixels_get(ICON_SIZE_PREVIEW)[0], 0xff00ff00);
        // User-edited previews survive reload; custom toggle clears.
        prv.reload();
        assert_eq!(prv.size_get(ICON_SIZE_PREVIEW), [2, 1]);
        prv.set_is_custom(false, ICON_SIZE_PREVIEW);
        assert_eq!(prv.size_get(ICON_SIZE_PREVIEW), [0, 0]);
    }

    #[test]
    fn materials_and_library() {
        let mut id = Id::new(ID_ME, "Cube");
        id.materials_append(Some("Mat".to_string()));
        id.materials_append(None);
        assert!(id.materials_assign(1, Some("Mat2".to_string())));
        assert!(!id.materials_assign(5, None));
        assert_eq!(id.materials_pop(-1).unwrap(), Some("Mat2".to_string()));
        assert_eq!(id.materials_pop(9), Err("Index out of range"));
        let lib = LibraryData { versionfile: 402, subversionfile: 1, archive_libraries: vec!["a".into()], ..Default::default() };
        assert_eq!(lib.version_get(), [4, 2, 1]);
        assert_eq!(lib.archive_libraries_lookup(0), Some("a"));
        assert_eq!(lib.archive_libraries_lookup(-1), None);
    }

    #[test]
    fn struct_defs_present() {
        for name in ["ID", "Library", "ImagePreview", "IDOverrideLibrary", "PropertyGroup", "UnknownType"] {
            assert!(find_struct_def(name).is_some(), "{name}");
        }
        let id_def = find_struct_def("ID").unwrap();
        assert!(id_def.properties.iter().any(|p| p.identifier == "use_fake_user"));
        assert!(id_def.functions.iter().any(|f| f.identifier == "rename"));
    }
}
