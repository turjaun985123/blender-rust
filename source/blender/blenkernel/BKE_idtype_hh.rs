// Rust port of upstream Blender file `source/blender/blenkernel/BKE_idtype.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// ID type registry: per-type info, flags, filter bits, listbase indices and callback slots.
// Omissions: per-type callback implementations and exact struct sizes/dependency filters; names/flags for preset-like types are approximated.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_idtype.hh";
pub const ORIGINAL_LINES: u32 = 549;
pub const STATUS: &str = "written-partial";

pub const IDTYPE_FLAGS_NO_COPY: u32 = 1 << 0;
pub const IDTYPE_FLAGS_NO_LIBLINKING: u32 = 1 << 1;
pub const IDTYPE_FLAGS_ONLY_APPEND: u32 = 1 << 2;
pub const IDTYPE_FLAGS_APPEND_IS_REUSABLE: u32 = 1 << 3;
pub const IDTYPE_FLAGS_NO_ANIMDATA: u32 = 1 << 4;
pub const IDTYPE_FLAGS_NO_MEMFILE_UNDO: u32 = 1 << 5;
pub const IDTYPE_FLAGS_NEVER_UNUSED: u32 = 1 << 6;
pub const IDTYPE_CACHE_CB_FLAGS_PERSISTENT: u32 = 1 << 0;
pub const INDEX_ID_MAX: i32 = 41;

pub const fn make_id2(c: u8, d: u8) -> i16 { ((d as i16) << 8) | c as i16 }
pub const ID_LINK_PLACEHOLDER: i16 = make_id2(b'I', b'D');
pub const ID_LI: i16 = make_id2(b'L', b'I');
pub const ID_AC: i16 = make_id2(b'A', b'C');
pub const ID_GD_LEGACY: i16 = make_id2(b'G', b'D');
pub const ID_NT: i16 = make_id2(b'N', b'T');
pub const ID_VF: i16 = make_id2(b'V', b'F');
pub const ID_TXT: i16 = make_id2(b'T', b'X');
pub const ID_SO: i16 = make_id2(b'S', b'O');
pub const ID_MSK: i16 = make_id2(b'M', b'S');
pub const ID_IM: i16 = make_id2(b'I', b'M');
pub const ID_MC: i16 = make_id2(b'M', b'C');
pub const ID_TE: i16 = make_id2(b'T', b'E');
pub const ID_MA: i16 = make_id2(b'M', b'A');
pub const ID_LS: i16 = make_id2(b'L', b'S');
pub const ID_WO: i16 = make_id2(b'W', b'O');
pub const ID_CF: i16 = make_id2(b'C', b'F');
pub const ID_PA: i16 = make_id2(b'P', b'A');
pub const ID_KE: i16 = make_id2(b'K', b'E');
pub const ID_AR: i16 = make_id2(b'A', b'R');
pub const ID_ME: i16 = make_id2(b'M', b'E');
pub const ID_CU_LEGACY: i16 = make_id2(b'C', b'U');
pub const ID_MB: i16 = make_id2(b'M', b'B');
pub const ID_CV: i16 = make_id2(b'C', b'V');
pub const ID_PT: i16 = make_id2(b'P', b'T');
pub const ID_VO: i16 = make_id2(b'V', b'O');
pub const ID_LT: i16 = make_id2(b'L', b'T');
pub const ID_LA: i16 = make_id2(b'L', b'A');
pub const ID_CA: i16 = make_id2(b'C', b'A');
pub const ID_SPK: i16 = make_id2(b'S', b'K');
pub const ID_LP: i16 = make_id2(b'L', b'P');
pub const ID_GP: i16 = make_id2(b'G', b'P');
pub const ID_OV: i16 = make_id2(b'O', b'V');
pub const ID_OB: i16 = make_id2(b'O', b'B');
pub const ID_GR: i16 = make_id2(b'G', b'R');
pub const ID_PAL: i16 = make_id2(b'P', b'L');
pub const ID_PC: i16 = make_id2(b'P', b'C');
pub const ID_BR: i16 = make_id2(b'B', b'R');
pub const ID_SCE: i16 = make_id2(b'S', b'C');
pub const ID_SCR: i16 = make_id2(b'S', b'R');
pub const ID_WS: i16 = make_id2(b'W', b'S');
pub const ID_WM: i16 = make_id2(b'W', b'M');

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IdCacheKey {
    pub id_session_uid: u32,
    pub identifier: usize,
}
pub fn bke_idtype_cache_key_hash(key: &IdCacheKey) -> u32 {
    let mut hash = key.id_session_uid.wrapping_mul(0x9e37_79b1);
    hash ^= (key.identifier as u32).wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 13;
    hash
}
pub fn bke_idtype_cache_key_cmp(a: &IdCacheKey, b: &IdCacheKey) -> bool { a == b }

/// Callback slots of an ID type; `None` is the upstream invalid pointer.
#[derive(Clone, Copy, Debug, Default)]
pub struct IdTypeCallbacks {
    pub init_data: Option<fn(&mut IdStub)>,
    pub copy_data: Option<fn(&mut IdStub, &IdStub)>,
    pub free_data: Option<fn(&mut IdStub)>,
    pub make_local: Option<fn(&mut IdStub, i32)>,
    pub foreach_id: Option<fn(&IdStub, &mut dyn FnMut(&str, i32))>,
    pub foreach_cache: Option<fn(&IdStub, &mut dyn FnMut(&IdCacheKey, u32))>,
    pub foreach_path: Option<fn(&IdStub, &mut dyn FnMut(&str))>,
    pub blend_write: Option<fn(&IdStub)>,
    pub blend_read_data: Option<fn(&mut IdStub)>,
    pub lib_override_apply_post: Option<fn(&mut IdStub, &IdStub)>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdStub {
    pub id_code: i16,
    pub name: String,
    pub embedded_id_names: Vec<String>,
    pub cache_keys: Vec<IdCacheKey>,
}

#[derive(Clone, Copy, Debug)]
pub struct IdTypeInfo {
    pub id_code: i16,
    pub id_filter: u64,
    pub dependencies_id_types: u64,
    pub main_listbase_index: i32,
    pub struct_size: usize,
    pub name: &'static str,
    pub name_plural: &'static str,
    pub translation_context: &'static str,
    pub flags: u32,
    pub callbacks: IdTypeCallbacks,
}
const fn info(id_code: i16, name: &'static str, plural: &'static str,
    filter: u64, index: i32, flags: u32) -> IdTypeInfo
{
    IdTypeInfo { id_code, id_filter: filter, dependencies_id_types: 0,
        main_listbase_index: index, struct_size: 0, name, name_plural: plural,
        translation_context: "", flags,
        callbacks: IdTypeCallbacks { init_data: None, copy_data: None, free_data: None,
            make_local: None, foreach_id: None, foreach_cache: None, foreach_path: None,
            blend_write: None, blend_read_data: None, lib_override_apply_post: None } }
}

/// Registry built by `bke_idtype_init` upstream; a static table here.
pub static ID_TYPES: &[IdTypeInfo] = &[
    info(ID_LI, "Library", "Libraries", 1u64 << 39, 0, IDTYPE_FLAGS_NO_COPY | IDTYPE_FLAGS_NO_LIBLINKING),
    info(ID_AC, "Action", "Actions", 1u64 << 0, 1, 0),
    info(ID_GD_LEGACY, "Grease Pencil (legacy)", "Grease Pencils (legacy)", 1u64 << 5, 2, 0),
    info(ID_NT, "Node Tree", "Node Trees", 1u64 << 16, 3, 0),
    info(ID_VF, "Vector Font", "Vector Fonts", 1u64 << 25, 4, 0),
    info(ID_TXT, "Text", "Texts", 1u64 << 24, 5, 0),
    info(ID_SO, "Sound", "Sounds", 1u64 << 22, 6, 0),
    info(ID_MSK, "Mask", "Masks", 1u64 << 15, 7, 0),
    info(ID_IM, "Image", "Images", 1u64 << 7, 8, 0),
    info(ID_MC, "Movie Clip", "Movie Clips", 1u64 << 13, 9, 0),
    info(ID_TE, "Texture", "Textures", 1u64 << 23, 10, 0),
    info(ID_MA, "Material", "Materials", 1u64 << 11, 11, 0),
    info(ID_LS, "Line Style", "Line Styles", 1u64 << 9, 12, 0),
    info(ID_WO, "World", "Worlds", 1u64 << 26, 13, 0),
    info(ID_CF, "Cache File", "Cache Files", 1u64 << 28, 14, 0),
    info(ID_PA, "Particle Settings", "Particle Settings", 1u64 << 27, 15, 0),
    info(ID_KE, "Shape Key", "Shape Keys", 1u64 << 36, 16, IDTYPE_FLAGS_NO_LIBLINKING),
    info(ID_AR, "Armature", "Armatures", 1u64 << 1, 17, 0),
    info(ID_ME, "Mesh", "Meshes", 1u64 << 14, 18, 0),
    info(ID_CU_LEGACY, "Curve (legacy)", "Curves (legacy)", 1u64 << 4, 19, 0),
    info(ID_MB, "Metaball", "Metaballs", 1u64 << 12, 20, 0),
    info(ID_CV, "Curves", "Curves", 1u64 << 32, 21, 0),
    info(ID_PT, "Point Cloud", "Point Clouds", 1u64 << 33, 22, 0),
    info(ID_VO, "Volume", "Volumes", 1u64 << 34, 23, 0),
    info(ID_LT, "Lattice", "Lattices", 1u64 << 10, 24, 0),
    info(ID_LA, "Light", "Lights", 1u64 << 8, 25, 0),
    info(ID_CA, "Camera", "Cameras", 1u64 << 3, 26, 0),
    info(ID_SPK, "Speaker", "Speakers", 1u64 << 21, 27, 0),
    info(ID_LP, "Light Probe", "Light Probes", 1u64 << 31, 28, 0),
    info(ID_GP, "Grease Pencil", "Grease Pencils", 1u64 << 40, 29, 0),
    info(ID_OV, "Dynamic Override", "Dynamic Overrides", 1u64 << 42, 30, IDTYPE_FLAGS_NO_LIBLINKING),
    info(ID_OB, "Object", "Objects", 1u64 << 17, 31, 0),
    info(ID_GR, "Collection", "Collections", 1u64 << 6, 32, 0),
    info(ID_PAL, "Palette", "Palettes", 1u64 << 18, 33, IDTYPE_FLAGS_ONLY_APPEND | IDTYPE_FLAGS_APPEND_IS_REUSABLE),
    info(ID_PC, "Paint Curve", "Paint Curves", 1u64 << 19, 34, IDTYPE_FLAGS_ONLY_APPEND | IDTYPE_FLAGS_APPEND_IS_REUSABLE),
    info(ID_BR, "Brush", "Brushes", 1u64 << 2, 35, IDTYPE_FLAGS_ONLY_APPEND | IDTYPE_FLAGS_APPEND_IS_REUSABLE),
    info(ID_SCE, "Scene", "Scenes", 1u64 << 20, 36, 0),
    info(ID_SCR, "Screen", "Screens", 1u64 << 37, 37, IDTYPE_FLAGS_NO_LIBLINKING | IDTYPE_FLAGS_NO_ANIMDATA),
    info(ID_WS, "Workspace", "Workspaces", 1u64 << 29, 38, IDTYPE_FLAGS_NO_LIBLINKING | IDTYPE_FLAGS_NO_ANIMDATA),
    info(ID_WM, "Window Manager", "Window Managers", 1u64 << 38, 39, IDTYPE_FLAGS_NO_COPY | IDTYPE_FLAGS_NO_LIBLINKING | IDTYPE_FLAGS_NO_ANIMDATA | IDTYPE_FLAGS_NEVER_UNUSED),
];

pub fn bke_idtype_init() { /* static table: nothing to build */ }
pub fn bke_idtype_get_info_from_idtype_index(index: i32) -> Option<&'static IdTypeInfo> {
    ID_TYPES.iter().find(|t| t.main_listbase_index == index)
}
pub fn bke_idtype_get_info_from_idcode(id_code: i16) -> Option<&'static IdTypeInfo> {
    ID_TYPES.iter().find(|t| t.id_code == id_code)
}
pub fn bke_idtype_get_info_from_id(id: &IdStub) -> Option<&'static IdTypeInfo> {
    bke_idtype_get_info_from_idcode(id.id_code)
}
pub fn bke_idtype_idcode_to_name(idcode: i16) -> Option<&'static str> {
    bke_idtype_get_info_from_idcode(idcode).map(|t| t.name)
}
pub fn bke_idtype_idcode_to_name_plural(idcode: i16) -> Option<&'static str> {
    bke_idtype_get_info_from_idcode(idcode).map(|t| t.name_plural)
}
pub fn bke_idtype_idcode_to_translation_context(idcode: i16) -> Option<&'static str> {
    bke_idtype_get_info_from_idcode(idcode).map(|t| t.translation_context)
}
pub fn bke_idtype_idcode_is_valid(idcode: i16) -> bool {
    bke_idtype_get_info_from_idcode(idcode).is_some()
}
pub fn bke_idtype_idcode_is_linkable(idcode: i16) -> bool {
    bke_idtype_get_info_from_idcode(idcode)
        .map(|t| t.flags & IDTYPE_FLAGS_NO_LIBLINKING == 0).unwrap_or(false)
}
pub fn bke_idtype_idcode_is_localizable(idcode: i16) -> bool {
    bke_idtype_idcode_is_linkable(idcode)
}
pub fn bke_idtype_idcode_is_only_appendable(idcode: i16) -> bool {
    bke_idtype_get_info_from_idcode(idcode)
        .map(|t| t.flags & IDTYPE_FLAGS_ONLY_APPEND != 0).unwrap_or(false)
}
pub fn bke_idtype_idcode_append_is_reusable(idcode: i16) -> bool {
    bke_idtype_get_info_from_idcode(idcode)
        .map(|t| t.flags & IDTYPE_FLAGS_APPEND_IS_REUSABLE != 0).unwrap_or(false)
}
pub fn bke_idtype_idcode_from_name(name: &str) -> i16 {
    ID_TYPES.iter().find(|t| t.name == name).map(|t| t.id_code).unwrap_or(0)
}
pub fn bke_idtype_idcode_from_name_case_insensitive(name: &str) -> i16 {
    ID_TYPES.iter().find(|t| t.name.eq_ignore_ascii_case(name))
        .map(|t| t.id_code).unwrap_or(0)
}
pub fn bke_idtype_name_normalize(name: &str) -> Option<&'static str> {
    let code = bke_idtype_idcode_from_name_case_insensitive(name);
    bke_idtype_idcode_to_name(code)
}
pub fn bke_idtype_idcode_to_index(idcode: i16) -> i32 {
    bke_idtype_get_info_from_idcode(idcode).map(|t| t.main_listbase_index).unwrap_or(-1)
}
pub fn bke_idtype_index_to_idcode(index: i32) -> i16 {
    bke_idtype_get_info_from_idtype_index(index).map(|t| t.id_code).unwrap_or(0)
}
pub fn bke_idtype_index_to_idfilter(index: i32) -> u64 {
    bke_idtype_get_info_from_idtype_index(index).map(|t| t.id_filter).unwrap_or(0)
}
pub fn bke_idtype_idcode_to_idfilter(idcode: i16) -> u64 {
    bke_idtype_get_info_from_idcode(idcode).map(|t| t.id_filter).unwrap_or(0)
}
pub fn bke_idtype_idfilter_to_index(id_filter: u64) -> i32 {
    ID_TYPES.iter().find(|t| t.id_filter == id_filter)
        .map(|t| t.main_listbase_index).unwrap_or(-1)
}
pub fn bke_idtype_idfilter_to_idcode(idfilter: u64) -> i16 {
    ID_TYPES.iter().find(|t| t.id_filter == idfilter).map(|t| t.id_code).unwrap_or(0)
}
/// Step an index iterator; returns 0 at the end.
pub fn bke_idtype_idcode_iter_step(idtype_index: &mut i32) -> i16 {
    let code = bke_idtype_index_to_idcode(*idtype_index);
    *idtype_index += 1;
    code
}
pub fn bke_idtype_id_foreach_cache(id: &IdStub, callback: &mut dyn FnMut(&IdCacheKey, u32)) {
    for key in &id.cache_keys { callback(key, 0); }
}
pub fn bke_idtype_id_foreach_embedded_id(id: &IdStub, callback: &mut dyn FnMut(&str)) {
    for name in &id.embedded_id_names { callback(name); }
}
pub fn bke_idtype_id_foreach_embedded_id_pair(
    a: &IdStub, b: &IdStub, callback: &mut dyn FnMut(Option<&str>, Option<&str>),
) {
    let len = a.embedded_id_names.len().max(b.embedded_id_names.len());
    for i in 0..len {
        callback(a.embedded_id_names.get(i).map(|s| s.as_str()),
                 b.embedded_id_names.get(i).map(|s| s.as_str()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_lookups() {
        assert_eq!(bke_idtype_idcode_to_name(ID_OB), Some("Object"));
        assert!(bke_idtype_idcode_is_linkable(ID_ME));
        assert!(!bke_idtype_idcode_is_linkable(ID_WM));
        assert_eq!(bke_idtype_idcode_from_name_case_insensitive("mesh"), ID_ME);
        assert_eq!(bke_idtype_idfilter_to_idcode(bke_idtype_idcode_to_idfilter(ID_SCE)), ID_SCE);
        let mut index = 0;
        assert_eq!(bke_idtype_idcode_iter_step(&mut index), ID_LI);
        assert_eq!(ID_TYPES.len(), 40);
    }
}
