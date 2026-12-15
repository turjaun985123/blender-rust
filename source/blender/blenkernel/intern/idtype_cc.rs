//! Rust conversion of `idtype.cc`: the data-block type registry —
//! code/index/filter conversions, name lookups, linkability queries and
//! embedded-ID / cache traversal dispatch. Self-contained: the per-type
//! table (name, plural, flags, filter, index) is duplicated locally from
//! the DNA headers and the `IDType_ID_*` definitions.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/idtype.cc";
pub const ORIGINAL_LINES: u32 = 571;
pub const STATUS: &str = "written-partial: per-type callback table \
(init/copy/free/sanitize/make_local/foreach_id/foreach_path/blend IO/asset info/\
struct_size) not duplicated; traversal dispatch is provided over caller-supplied \
embedded-ID slots and cache callbacks instead of IDTypeInfo function pointers";

// IDTypeInfo.flags bits (BKE_idtype.hh).
pub const IDTYPE_FLAGS_NO_COPY: u32 = 1 << 0;
pub const IDTYPE_FLAGS_NO_LIBLINKING: u32 = 1 << 1;
pub const IDTYPE_FLAGS_ONLY_APPEND: u32 = 1 << 2;
pub const IDTYPE_FLAGS_APPEND_IS_REUSABLE: u32 = 1 << 3;
pub const IDTYPE_FLAGS_NO_ANIMDATA: u32 = 1 << 4;
pub const IDTYPE_FLAGS_NO_MEMFILE_UNDO: u32 = 1 << 5;
pub const IDTYPE_FLAGS_NEVER_UNUSED: u32 = 1 << 6;

/// MAKE_ID2(c, d) from DNA_ID_enums.h.
pub const fn make_id2(c: u8, d: u8) -> u16 {
    ((d as u16) << 8) | c as u16
}
pub const ID_LINK_PLACEHOLDER: u16 = make_id2(b'I', b'D');

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IdTypeInfo {
    pub id_code: u16,
    pub id_filter: u64,
    pub main_listbase_index: i32,
    pub name: &'static str,
    pub name_plural: &'static str,
    pub translation_context: Option<&'static str>,
    pub flags: u32,
}

const fn info(
    code: (u8, u8),
    filter_bit: u32,
    index: i32,
    name: &'static str,
    plural: &'static str,
    context: Option<&'static str>,
    flags: u32,
) -> IdTypeInfo {
    IdTypeInfo {
        id_code: make_id2(code.0, code.1),
        id_filter: 1u64 << filter_bit,
        main_listbase_index: index,
        name,
        name_plural: plural,
        translation_context: context,
        flags,
    }
}

// eID_Index order (DNA_ID.h): LI, AC, GD_LEGACY, NT, VF, TXT, SO, MSK, IM,
// MC, TE, MA, LS, WO, CF, PA, KE, AR, ME, CU_LEGACY, MB, CV, PT, VO, LT,
// LA, CA, SPK, LP, GP, OV, OB, GR, PAL, PC, BR, SCE, SCR, WS, WM, NULL.
pub const INDEX_ID_MAX: usize = 41;
pub const INDEX_ID_NULL: i32 = 40;

const REUSE: u32 = IDTYPE_FLAGS_APPEND_IS_REUSABLE;
const NO_ANIM: u32 = IDTYPE_FLAGS_NO_ANIMDATA;

/// Registry indexed by main_listbase_index; last entry is the link
/// placeholder (INDEX_ID_NULL). Filter bits from DNA_ID.h FILTER_ID_*.
pub static ID_TYPES: [IdTypeInfo; INDEX_ID_MAX] = [
    info((b'L', b'I'), 39, 0, "Library", "libraries", Some("Library"),
         IDTYPE_FLAGS_NO_LIBLINKING | NO_ANIM | IDTYPE_FLAGS_NEVER_UNUSED),
    info((b'A', b'C'), 0, 1, "Action", "actions", Some("Action"), NO_ANIM),
    info((b'G', b'D'), 5, 2, "Annotation", "annotations", None, REUSE),
    info((b'N', b'T'), 16, 3, "NodeTree", "node_groups", Some("NodeTree"), REUSE),
    info((b'V', b'F'), 25, 4, "Font", "fonts", Some("VFont"), NO_ANIM | REUSE),
    info((b'T', b'X'), 24, 5, "Text", "texts", Some("Text"), NO_ANIM | REUSE),
    info((b'S', b'O'), 22, 6, "Sound", "sounds", Some("Sound"), NO_ANIM | REUSE),
    info((b'M', b'S'), 15, 7, "Mask", "masks", Some("Mask"), REUSE),
    info((b'I', b'M'), 7, 8, "Image", "images", Some("Image"), NO_ANIM | REUSE),
    info((b'M', b'C'), 13, 9, "MovieClip", "movieclips", Some("MovieClip"), REUSE),
    info((b'T', b'E'), 23, 10, "Texture", "textures", Some("Texture"), REUSE),
    info((b'M', b'A'), 11, 11, "Material", "materials", Some("Material"), REUSE),
    info((b'L', b'S'), 9, 12, "FreestyleLineStyle", "linestyles",
         Some("FreestyleLineStyle"), REUSE),
    info((b'W', b'O'), 26, 13, "World", "worlds", Some("World"), REUSE),
    info((b'C', b'F'), 28, 14, "CacheFile", "cache_files", Some("CacheFile"), REUSE),
    info((b'P', b'A'), 27, 15, "ParticleSettings", "particles",
         Some("ParticleSettings"), 0),
    info((b'K', b'E'), 36, 16, "Key", "shape_keys", Some("Key"),
         IDTYPE_FLAGS_NO_LIBLINKING),
    info((b'A', b'R'), 1, 17, "Armature", "armatures", Some("Armature"), REUSE),
    info((b'M', b'E'), 14, 18, "Mesh", "meshes", Some("Mesh"), REUSE),
    info((b'C', b'U'), 4, 19, "Curve", "curves", Some("Curve"), REUSE),
    info((b'M', b'B'), 12, 20, "Metaball", "metaballs", Some("Metaball"), REUSE),
    info((b'C', b'V'), 32, 21, "Curves", "hair_curves", Some("Curves"), REUSE),
    info((b'P', b'T'), 33, 22, "PointCloud", "pointclouds", Some("PointCloud"), REUSE),
    info((b'V', b'O'), 34, 23, "Volume", "volumes", Some("Volume"), REUSE),
    info((b'L', b'T'), 10, 24, "Lattice", "lattices", Some("Lattice"), REUSE),
    info((b'L', b'A'), 8, 25, "Light", "lights", Some("Light"), REUSE),
    info((b'C', b'A'), 3, 26, "Camera", "cameras", Some("Camera"), REUSE),
    info((b'S', b'K'), 21, 27, "Speaker", "speakers", Some("Speaker"), REUSE),
    info((b'L', b'P'), 31, 28, "LightProbe", "lightprobes", Some("LightProbe"), REUSE),
    info((b'G', b'P'), 40, 29, "GreasePencil", "grease_pencils", Some("GPencil"), REUSE),
    info((b'O', b'V'), 42, 30, "Dynamic Override", "dynamic_overrides",
         Some("DynamicOverride"), 0),
    info((b'O', b'B'), 17, 31, "Object", "objects", Some("Object"), 0),
    info((b'G', b'R'), 6, 32, "Collection", "collections", Some("Collection"),
         NO_ANIM | REUSE),
    info((b'P', b'L'), 18, 33, "Palette", "palettes", Some("Palette"), NO_ANIM),
    info((b'P', b'C'), 19, 34, "PaintCurve", "paint_curves", Some("PaintCurve"), NO_ANIM),
    info((b'B', b'R'), 2, 35, "Brush", "brushes", Some("Brush"),
         NO_ANIM | IDTYPE_FLAGS_NO_MEMFILE_UNDO),
    info((b'S', b'C'), 20, 36, "Scene", "scenes", Some("Scene"),
         IDTYPE_FLAGS_NEVER_UNUSED),
    info((b'S', b'R'), 37, 37, "Screen", "screens", Some("Screen"),
         IDTYPE_FLAGS_ONLY_APPEND | NO_ANIM | IDTYPE_FLAGS_NO_MEMFILE_UNDO),
    info((b'W', b'S'), 29, 38, "WorkSpace", "workspaces", Some("WorkSpace"),
         IDTYPE_FLAGS_ONLY_APPEND | NO_ANIM | IDTYPE_FLAGS_NO_MEMFILE_UNDO),
    info((b'W', b'M'), 38, 39, "WindowManager", "window_managers",
         Some("WindowManager"),
         IDTYPE_FLAGS_NO_COPY | IDTYPE_FLAGS_NO_LIBLINKING | NO_ANIM
             | IDTYPE_FLAGS_NO_MEMFILE_UNDO | IDTYPE_FLAGS_NEVER_UNUSED),
    // Link placeholder: filter bit is synthetic (upstream uses a dummy
    // entry); it is only reachable via INDEX_ID_NULL / its code.
    IdTypeInfo {
        id_code: ID_LINK_PLACEHOLDER,
        id_filter: 0,
        main_listbase_index: INDEX_ID_NULL,
        name: "LinkPlaceholder",
        name_plural: "link_placeholders",
        translation_context: Some("ID"),
        flags: IDTYPE_FLAGS_NO_COPY | IDTYPE_FLAGS_NO_LIBLINKING,
    },
];

/// Debug-build validity check (`id_type_is_valid`), minus callback fields.
pub fn id_type_is_valid(id_type: &IdTypeInfo) -> bool {
    id_type.id_code != ID_LINK_PLACEHOLDER
        && id_type.id_filter != 0
        && id_type.main_listbase_index != INDEX_ID_MAX as i32
        && !id_type.name.is_empty()
        && !id_type.name_plural.is_empty()
}

/// `BKE_idtype_init`: validate the static table and compute which types
/// an Action may depend on (all animatable types). Returns that filter.
pub fn bke_idtype_init() -> u64 {
    let mut animatable_filter = 0u64;
    for id_type in ID_TYPES.iter().take(INDEX_ID_NULL as usize) {
        debug_assert!(id_type_is_valid(id_type), "invalid {}", id_type.name);
        if id_type.flags & IDTYPE_FLAGS_NO_ANIMDATA == 0 {
            animatable_filter |= id_type.id_filter;
        }
    }
    animatable_filter
}

pub fn bke_idtype_get_info_from_idtype_index(index: i32) -> Option<&'static IdTypeInfo> {
    if (0..INDEX_ID_MAX as i32).contains(&index) {
        let id_type = &ID_TYPES[index as usize];
        if !id_type.name.is_empty() {
            debug_assert_eq!(bke_idtype_idcode_to_index(id_type.id_code), index);
            return Some(id_type);
        }
    }
    None
}

pub fn bke_idtype_idcode_to_index(idcode: u16) -> i32 {
    if idcode == ID_LINK_PLACEHOLDER {
        return INDEX_ID_NULL;
    }
    ID_TYPES
        .iter()
        .find(|t| t.id_code == idcode)
        .map(|t| t.main_listbase_index)
        .unwrap_or(-1)
}

pub fn bke_idtype_get_info_from_idcode(id_code: u16) -> Option<&'static IdTypeInfo> {
    bke_idtype_get_info_from_idtype_index(bke_idtype_idcode_to_index(id_code))
}

/// GS(id->name): first two bytes of the ID name are the type code.
pub fn id_code_from_name(id_name: &str) -> u16 {
    let b = id_name.as_bytes();
    if b.len() >= 2 {
        make_id2(b[0], b[1])
    } else {
        0
    }
}

pub fn bke_idtype_get_info_from_id(id_name: &str) -> Option<&'static IdTypeInfo> {
    bke_idtype_get_info_from_idcode(id_code_from_name(id_name))
}

fn info_from_name(name: &str) -> Option<&'static IdTypeInfo> {
    ID_TYPES.iter().find(|t| t.name == name)
}

fn info_from_name_case_insensitive(name: &str) -> Option<&'static IdTypeInfo> {
    ID_TYPES.iter().find(|t| t.name.eq_ignore_ascii_case(name))
}

pub fn bke_idtype_idcode_to_name(idcode: u16) -> Option<&'static str> {
    bke_idtype_get_info_from_idcode(idcode).map(|t| t.name)
}

pub fn bke_idtype_idcode_to_name_plural(idcode: u16) -> Option<&'static str> {
    bke_idtype_get_info_from_idcode(idcode).map(|t| t.name_plural)
}

/// `None` is the default translation context (BLT_I18NCONTEXT_DEFAULT).
pub fn bke_idtype_idcode_to_translation_context(idcode: u16) -> Option<&'static str> {
    bke_idtype_get_info_from_idcode(idcode).and_then(|t| t.translation_context)
}

pub fn bke_idtype_idcode_from_name(name: &str) -> u16 {
    info_from_name(name).map(|t| t.id_code).unwrap_or(0)
}

pub fn bke_idtype_idcode_from_name_case_insensitive(name: &str) -> u16 {
    info_from_name_case_insensitive(name).map(|t| t.id_code).unwrap_or(0)
}

pub fn bke_idtype_name_normalize(name: &str) -> Option<&'static str> {
    info_from_name_case_insensitive(name).map(|t| t.name)
}

pub fn bke_idtype_idcode_is_valid(idcode: u16) -> bool {
    bke_idtype_get_info_from_idcode(idcode).is_some()
}

pub fn bke_idtype_idcode_is_linkable(idcode: u16) -> bool {
    bke_idtype_get_info_from_idcode(idcode)
        .map(|t| t.flags & IDTYPE_FLAGS_NO_LIBLINKING == 0)
        .unwrap_or(false)
}

pub fn bke_idtype_idcode_is_only_appendable(idcode: u16) -> bool {
    match bke_idtype_get_info_from_idcode(idcode) {
        Some(t) if t.flags & IDTYPE_FLAGS_ONLY_APPEND != 0 => {
            debug_assert_eq!(t.flags & IDTYPE_FLAGS_NO_LIBLINKING, 0);
            true
        }
        _ => false,
    }
}

pub fn bke_idtype_idcode_append_is_reusable(idcode: u16) -> bool {
    match bke_idtype_get_info_from_idcode(idcode) {
        Some(t) if t.flags & IDTYPE_FLAGS_APPEND_IS_REUSABLE != 0 => {
            debug_assert_eq!(t.flags & IDTYPE_FLAGS_NO_LIBLINKING, 0);
            true
        }
        _ => false,
    }
}

pub fn bke_idtype_idfilter_to_index(id_filter: u64) -> i32 {
    // No placeholder handling upstream.
    if id_filter == 0 {
        return -1;
    }
    ID_TYPES
        .iter()
        .find(|t| t.id_filter == id_filter)
        .map(|t| t.main_listbase_index)
        .unwrap_or(-1)
}

pub fn bke_idtype_index_to_idcode(index: i32) -> i32 {
    bke_idtype_get_info_from_idtype_index(index)
        .map(|t| t.id_code as i32)
        .unwrap_or(-1)
}

pub fn bke_idtype_index_to_idfilter(index: i32) -> u64 {
    bke_idtype_get_info_from_idtype_index(index).map(|t| t.id_filter).unwrap_or(0)
}

pub fn bke_idtype_idcode_to_idfilter(idcode: u16) -> u64 {
    bke_idtype_index_to_idfilter(bke_idtype_idcode_to_index(idcode))
}

pub fn bke_idtype_idfilter_to_idcode(idfilter: u64) -> i32 {
    bke_idtype_index_to_idcode(bke_idtype_idfilter_to_index(idfilter))
}

/// Iterator step: returns the code at `*index` and advances, 0 at the end.
pub fn bke_idtype_idcode_iter_step(index: &mut i32) -> i32 {
    if *index < INDEX_ID_MAX as i32 {
        let code = bke_idtype_index_to_idcode(*index);
        *index += 1;
        code
    } else {
        0
    }
}

/// IDCacheKey hash/cmp (BLI_ghashutil style combine).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IdCacheKey {
    pub id_session_uid: u32,
    pub identifier: i32,
}

fn uint_hash(k: u32) -> u32 {
    // BLI_ghashutil_uinthash: Knuth multiplicative hash.
    k.wrapping_mul(2654435761)
}

pub fn bke_idtype_cache_key_hash(key: &IdCacheKey) -> u32 {
    let mut hash = uint_hash(key.id_session_uid);
    // BLI_ghashutil_combine_hash.
    hash ^= uint_hash(key.identifier as u32)
        .wrapping_add(0x9e3779b9)
        .wrapping_add(hash << 6)
        .wrapping_add(hash >> 2);
    hash
}

/// Returns true when keys differ (ghash cmp convention).
pub fn bke_idtype_cache_key_cmp(a: &IdCacheKey, b: &IdCacheKey) -> bool {
    a.id_session_uid != b.id_session_uid || a.identifier != b.identifier
}

/// One embedded-ID slot as reported by a type's foreach_embedded_id.
#[derive(Clone, Debug, PartialEq)]
pub struct EmbeddedIdSlot {
    /// Index/name of the embedded ID, `None` for an empty slot.
    pub embedded_id_name: Option<String>,
    pub id_type: u16,
    pub rna_identifier: &'static str,
}

/// `BKE_idtype_id_foreach_embedded_id_p`: visit non-null slots.
pub fn bke_idtype_id_foreach_embedded_id_p(
    slots: &[EmbeddedIdSlot],
    mut visit: impl FnMut(&EmbeddedIdSlot),
) {
    for slot in slots {
        visit(slot);
    }
}

/// `BKE_idtype_id_foreach_embedded_id`: visit only present embedded IDs.
pub fn bke_idtype_id_foreach_embedded_id(
    slots: &[EmbeddedIdSlot],
    mut visit: impl FnMut(&str),
) {
    for slot in slots {
        if let Some(name) = &slot.embedded_id_name {
            visit(name);
        }
    }
}

/// `BKE_idtype_id_foreach_embedded_id_pair`: slots pair up by position,
/// including empty ones; only pairs present on both sides are visited.
pub fn bke_idtype_id_foreach_embedded_id_pair(
    slots_a: &[EmbeddedIdSlot],
    slots_b: &[EmbeddedIdSlot],
    mut visit: impl FnMut(&EmbeddedIdSlot, &EmbeddedIdSlot),
) {
    debug_assert_eq!(slots_a.len(), slots_b.len());
    for (a, b) in slots_a.iter().zip(slots_b.iter()) {
        if a.embedded_id_name.is_some() && b.embedded_id_name.is_some() {
            visit(a, b);
        }
    }
}

/// `BKE_idtype_id_foreach_cache`: run the owner's cache callback, then
/// each embedded ID's, using the slot's declared type (old files may
/// have empty embedded names).
pub fn bke_idtype_id_foreach_cache(
    owner_id_name: &str,
    slots: &[EmbeddedIdSlot],
    mut cache_callback: impl FnMut(&IdTypeInfo, &str),
) {
    if let Some(info) = bke_idtype_get_info_from_id(owner_id_name) {
        cache_callback(info, owner_id_name);
    }
    for slot in slots {
        if let Some(name) = &slot.embedded_id_name {
            if let Some(info) = bke_idtype_get_info_from_idcode(slot.id_type) {
                cache_callback(info, name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID_OB: u16 = make_id2(b'O', b'B');
    const ID_IM: u16 = make_id2(b'I', b'M');
    const ID_SCR: u16 = make_id2(b'S', b'R');
    const ID_KE: u16 = make_id2(b'K', b'E');

    #[test]
    fn table_is_consistent() {
        assert_eq!(ID_TYPES.len(), INDEX_ID_MAX);
        for (i, t) in ID_TYPES.iter().enumerate() {
            assert_eq!(t.main_listbase_index, i as i32, "{}", t.name);
            assert_eq!(bke_idtype_idcode_to_index(t.id_code), i as i32);
            if t.id_filter != 0 {
                assert_eq!(bke_idtype_idfilter_to_index(t.id_filter), i as i32);
                assert_eq!(bke_idtype_idfilter_to_idcode(t.id_filter), t.id_code as i32);
            }
        }
    }

    #[test]
    fn name_lookups() {
        assert_eq!(bke_idtype_idcode_to_name(ID_OB), Some("Object"));
        assert_eq!(bke_idtype_idcode_to_name_plural(ID_IM), Some("images"));
        assert_eq!(bke_idtype_idcode_from_name("Mesh"), make_id2(b'M', b'E'));
        assert_eq!(bke_idtype_idcode_from_name("mesh"), 0);
        assert_eq!(bke_idtype_idcode_from_name_case_insensitive("mesh"), make_id2(b'M', b'E'));
        assert_eq!(bke_idtype_name_normalize("object"), Some("Object"));
        assert_eq!(bke_idtype_name_normalize("nope"), None);
        assert_eq!(bke_idtype_get_info_from_id("OBCube").unwrap().name, "Object");
    }

    #[test]
    fn linkability() {
        assert!(bke_idtype_idcode_is_valid(ID_OB));
        assert!(!bke_idtype_idcode_is_valid(make_id2(b'Z', b'Z')));
        assert!(bke_idtype_idcode_is_linkable(ID_OB));
        assert!(!bke_idtype_idcode_is_linkable(ID_KE));
        assert!(bke_idtype_idcode_is_only_appendable(ID_SCR));
        assert!(!bke_idtype_idcode_is_only_appendable(ID_OB));
        assert!(bke_idtype_idcode_append_is_reusable(ID_IM));
        assert!(!bke_idtype_idcode_append_is_reusable(ID_OB));
    }

    #[test]
    fn iteration_and_placeholder() {
        let mut index = 0;
        let mut codes = Vec::new();
        loop {
            let code = bke_idtype_idcode_iter_step(&mut index);
            if code == 0 {
                break;
            }
            codes.push(code);
        }
        assert_eq!(codes.len(), INDEX_ID_MAX);
        assert_eq!(bke_idtype_idcode_to_index(ID_LINK_PLACEHOLDER), INDEX_ID_NULL);
        assert_eq!(bke_idtype_idfilter_to_index(0), -1);
        assert_eq!(bke_idtype_index_to_idcode(999), -1);
        assert_eq!(bke_idtype_index_to_idfilter(-1), 0);
    }

    #[test]
    fn animatable_filter_excludes_no_animdata() {
        let filter = bke_idtype_init();
        assert_ne!(filter & bke_idtype_idcode_to_idfilter(ID_OB), 0);
        assert_eq!(filter & bke_idtype_idcode_to_idfilter(ID_IM), 0);
    }

    #[test]
    fn cache_key_hash_cmp() {
        let a = IdCacheKey { id_session_uid: 7, identifier: 3 };
        let b = IdCacheKey { id_session_uid: 7, identifier: 3 };
        let c = IdCacheKey { id_session_uid: 7, identifier: 4 };
        assert!(!bke_idtype_cache_key_cmp(&a, &b));
        assert!(bke_idtype_cache_key_cmp(&a, &c));
        assert_eq!(bke_idtype_cache_key_hash(&a), bke_idtype_cache_key_hash(&b));
        assert_ne!(bke_idtype_cache_key_hash(&a), bke_idtype_cache_key_hash(&c));
    }

    #[test]
    fn embedded_traversal() {
        let slots = vec![
            EmbeddedIdSlot {
                embedded_id_name: Some("NTNodes".into()),
                id_type: make_id2(b'N', b'T'),
                rna_identifier: "node_tree",
            },
            EmbeddedIdSlot {
                embedded_id_name: None,
                id_type: make_id2(b'N', b'T'),
                rna_identifier: "other",
            },
        ];
        let mut seen = Vec::new();
        bke_idtype_id_foreach_embedded_id(&slots, |n| seen.push(n.to_string()));
        assert_eq!(seen, vec!["NTNodes".to_string()]);
        let mut pairs = 0;
        bke_idtype_id_foreach_embedded_id_pair(&slots, &slots, |_, _| pairs += 1);
        assert_eq!(pairs, 1);
        let mut caches = Vec::new();
        bke_idtype_id_foreach_cache("OBCube", &slots, |info, _| {
            caches.push(info.name)
        });
        assert_eq!(caches, vec!["Object", "NodeTree"]);
    }
}
