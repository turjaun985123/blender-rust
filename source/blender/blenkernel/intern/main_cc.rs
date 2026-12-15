// Rust port of `main.cc`: the Main database — per-type ID lists,
// merging one Main into another, ID relations graph, library weak
// references, thumbnails, and the all-IDs iterator.
//
// IDs are owned values in per-type lists, identified by handles.
// Library identity is by absolute filepath, packed IDs by deep hash,
// exactly the matching rules the merge uses upstream. Blend-path
// rebasing is implemented for library filepaths (the only paths this
// model carries); depsgraph/ID-remap side effects beyond reference
// rewriting are named in [`STATUS`].

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/main.cc";
pub const ORIGINAL_LINES: usize = 1296;
pub const STATUS: &str = "written-partial: blend-path rebasing covers library filepaths only (other ID paths not modelled), archive-library creation on packed-ID merge is simplified, colour-management working-space init and split-mains handling omitted; merge matching/remapping, relations, weak references, thumbnails and iteration are implemented";

pub type IdHandle = u64;

pub const fn make_id2(c: u8, d: u8) -> u16 {
    ((d as u16) << 8) | (c as u16)
}

/// ID type codes (`DNA_ID_enums.h`).
pub mod id_type {
    use super::make_id2;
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
}

/// `eID_Index` order: dependency-first. Libraries first, UI last.
pub const ID_INDEX_ORDER: [u16; 40] = [
    id_type::ID_LI,
    id_type::ID_AC,
    id_type::ID_GD_LEGACY,
    id_type::ID_NT,
    id_type::ID_VF,
    id_type::ID_TXT,
    id_type::ID_SO,
    id_type::ID_MSK,
    id_type::ID_IM,
    id_type::ID_MC,
    id_type::ID_TE,
    id_type::ID_MA,
    id_type::ID_LS,
    id_type::ID_WO,
    id_type::ID_CF,
    id_type::ID_PA,
    id_type::ID_KE,
    id_type::ID_AR,
    id_type::ID_ME,
    id_type::ID_CU_LEGACY,
    id_type::ID_MB,
    id_type::ID_CV,
    id_type::ID_PT,
    id_type::ID_VO,
    id_type::ID_LT,
    id_type::ID_LA,
    id_type::ID_CA,
    id_type::ID_SPK,
    id_type::ID_LP,
    id_type::ID_GP,
    id_type::ID_OV,
    id_type::ID_OB,
    id_type::ID_GR,
    id_type::ID_PAL,
    id_type::ID_PC,
    id_type::ID_BR,
    id_type::ID_SCE,
    id_type::ID_SCR,
    id_type::ID_WS,
    id_type::ID_WM,
];

pub const INDEX_ID_NULL: usize = 40;
pub const INDEX_ID_MAX: usize = INDEX_ID_NULL + 1;

pub fn id_type_to_index(id_type_code: u16) -> Option<usize> {
    ID_INDEX_ORDER.iter().position(|&t| t == id_type_code)
}

/// Two-letter prefix of an ID type code, as stored in `ID.name`.
pub fn id_type_prefix(id_type_code: u16) -> [u8; 2] {
    [(id_type_code & 0xff) as u8, (id_type_code >> 8) as u8]
}

pub mod id_flag {
    pub const ID_FLAG_FAKEUSER: i16 = 1 << 9;
    pub const ID_FLAG_EMBEDDED_DATA: i16 = 1 << 10;
    pub const ID_FLAG_LINKED_AND_PACKED: i16 = (1u16 << 15) as i16;
}

pub mod library_flag {
    pub const LIBRARY_FLAG_IS_ARCHIVE: i32 = 1 << 0;
    pub const LIBRARY_FLAG_IS_EXTERNAL: i32 = 1 << 1;
}

pub const MAIN_ID_SESSION_UID_UNSET: u32 = 0;
pub const BLEN_THUMB_SIZE: i32 = 128;

/// Library weak reference stored on a local ID (append-and-reuse).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryWeakReference {
    pub library_filepath: String,
    /// Full ID name including type prefix.
    pub library_id_name: String,
}

/// One data-block in a Main.
#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub handle: IdHandle,
    pub id_type: u16,
    /// Name without type prefix.
    pub name: String,
    /// Owning library handle when linked/packed, else local.
    pub library: Option<IdHandle>,
    pub flag: i16,
    pub session_uid: u32,
    pub deep_hash: u64,
    pub library_weak_reference: Option<LibraryWeakReference>,
    /// Outgoing ID references (what foreach-ID-link would walk), with
    /// usage flags. Rewritten by merge remapping.
    pub references: Vec<(IdHandle, u32)>,
    /// Flags of embedded IDs, for archive-merge tagging.
    pub embedded_flags: Vec<i16>,
    // Library-only fields (meaningful when id_type == ID_LI).
    pub filepath: String,
    pub filepath_abs: String,
    pub library_flags: i32,
    pub archive_parent_library: Option<IdHandle>,
}

impl Id {
    pub fn new(handle: IdHandle, id_type_code: u16, name: &str) -> Self {
        Id {
            handle,
            id_type: id_type_code,
            name: name.to_string(),
            library: None,
            flag: 0,
            session_uid: MAIN_ID_SESSION_UID_UNSET,
            deep_hash: 0,
            library_weak_reference: None,
            references: Vec::new(),
            embedded_flags: Vec::new(),
            filepath: String::new(),
            filepath_abs: String::new(),
            library_flags: 0,
            archive_parent_library: None,
        }
    }

    pub fn library(handle: IdHandle, filepath: &str, filepath_abs: &str) -> Self {
        let mut id = Self::new(handle, id_type::ID_LI, filepath);
        id.filepath = filepath.to_string();
        id.filepath_abs = filepath_abs.to_string();
        id
    }

    /// Full `ID.name` including the two-letter prefix.
    pub fn full_name(&self) -> String {
        let prefix = id_type_prefix(self.id_type);
        format!("{}{}", String::from_utf8_lossy(&prefix), self.name)
    }

    pub fn is_linked(&self) -> bool {
        self.library.is_some()
    }
    pub fn is_packed(&self) -> bool {
        self.flag & id_flag::ID_FLAG_LINKED_AND_PACKED != 0
    }
    pub fn is_archive_library(&self) -> bool {
        self.id_type == id_type::ID_LI
            && self.library_flags & library_flag::LIBRARY_FLAG_IS_ARCHIVE != 0
    }
}

/// `BlendThumbnail`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendThumbnail {
    pub width: i32,
    pub height: i32,
    /// RGBA bytes, `width * height * 4`.
    pub rect: Vec<u8>,
}

/// One relations-graph entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RelationsEntry {
    pub session_uid: u32,
    /// (target handle, target session uid, usage flag)
    pub to_ids: Vec<(IdHandle, u32, u32)>,
    /// (source handle, source session uid, usage flag)
    pub from_ids: Vec<(IdHandle, u32, u32)>,
    pub tags: i32,
}

pub mod relations_tag {
    pub const MAINIDRELATIONS_ENTRY_TAGS_DOIT: i32 = 1 << 0;
    pub const MAINIDRELATIONS_ENTRY_TAGS_PROCESSED_TO: i32 = 1 << 4;
    pub const MAINIDRELATIONS_ENTRY_TAGS_PROCESSED_FROM: i32 = 1 << 5;
    pub const MAINIDRELATIONS_ENTRY_TAGS_INPROGRESS_TO: i32 = 1 << 8;
    pub const MAINIDRELATIONS_ENTRY_TAGS_INPROGRESS_FROM: i32 = 1 << 9;
}

pub const MAINIDRELATIONS_INCLUDE_UI: i16 = 1 << 0;

/// `MainIDRelations`.
#[derive(Clone, Debug, Default)]
pub struct MainIdRelations {
    pub entries: HashMap<IdHandle, RelationsEntry>,
    pub flag: i16,
}

/// The Main database.
pub struct Main {
    /// Per-type ID lists, indexed by `eID_Index`.
    lists: Vec<Vec<Id>>,
    pub filepath: String,
    pub has_forward_compatibility_issues: bool,
    pub is_asset_edit_file: bool,
    pub is_missing_opencolorio_config: bool,
    pub blen_thumb: Option<BlendThumbnail>,
    pub relations: Option<MainIdRelations>,
    pub is_action_slot_to_id_map_dirty: bool,
    lock: Mutex<()>,
}

/// Process-wide handle allocator. Upstream IDs are identified by pointer,
/// which is unique across every Main; per-Main counters would collide when
/// `merge` moves IDs from one Main into another (both starting at 1), making
/// `find` return an unrelated pre-existing ID.
static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);

impl Default for Main {
    fn default() -> Self {
        Self::new()
    }
}

impl Main {
    /// `BKE_main_new`.
    pub fn new() -> Self {
        Main {
            lists: (0..INDEX_ID_MAX).map(|_| Vec::new()).collect(),
            filepath: String::new(),
            has_forward_compatibility_issues: false,
            is_asset_edit_file: false,
            is_missing_opencolorio_config: false,
            blen_thumb: None,
            relations: None,
            is_action_slot_to_id_map_dirty: true,
            lock: Mutex::new(()),
        }
    }

    /// `BKE_main_init_from_reference`.
    pub fn init_from_reference(&mut self, reference: &Main) {
        self.filepath = reference.filepath.clone();
        self.is_missing_opencolorio_config = reference.is_missing_opencolorio_config;
    }

    /// `BKE_main_lock` / `BKE_main_unlock` as an RAII guard.
    pub fn lock(&self) -> MutexGuard<'_, ()> {
        self.lock.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn alloc_handle(&mut self) -> IdHandle {
        NEXT_HANDLE.fetch_add(1, Ordering::Relaxed)
    }

    /// `which_libbase`: the list for an ID type.
    pub fn list(&self, id_type_code: u16) -> Option<&Vec<Id>> {
        id_type_to_index(id_type_code).map(|i| &self.lists[i])
    }
    pub fn list_mut(&mut self, id_type_code: u16) -> Option<&mut Vec<Id>> {
        id_type_to_index(id_type_code).map(move |i| &mut self.lists[i])
    }

    pub fn find(&self, handle: IdHandle) -> Option<&Id> {
        self.lists.iter().flatten().find(|id| id.handle == handle)
    }
    pub fn find_mut(&mut self, handle: IdHandle) -> Option<&mut Id> {
        self.lists.iter_mut().flatten().find(|id| id.handle == handle)
    }
    pub fn contains(&self, handle: IdHandle) -> bool {
        self.find(handle).is_some()
    }

    /// Insert an ID keeping its type list sorted: IDs are grouped by
    /// library (local IDs form their own group), sorted by name within
    /// the group, and a new library group is appended at the end — the
    /// `id_sort_by_name` behaviour. Name collisions within the same
    /// scope are renamed with a numeric suffix.
    pub fn add_id(&mut self, mut id: Id) -> IdHandle {
        self.make_name_unique(&mut id);
        let handle = id.handle;
        // Keep future allocations clear of manually supplied handles.
        NEXT_HANDLE.fetch_max(handle + 1, Ordering::Relaxed);
        let index = id_type_to_index(id.id_type).expect("known ID type");
        let list = &self.lists[index];
        let group: Vec<usize> = list
            .iter()
            .enumerate()
            .filter(|(_, existing)| existing.library == id.library)
            .map(|(i, _)| i)
            .collect();
        let pos = if group.is_empty() {
            if id.library.is_some() {
                list.len()
            } else {
                0
            }
        } else {
            let mut pos = group[group.len() - 1] + 1;
            for &i in &group {
                if list[i].name.to_lowercase() > id.name.to_lowercase() {
                    pos = i;
                    break;
                }
            }
            pos
        };
        self.lists[index].insert(pos, id);
        handle
    }

    fn make_name_unique(&self, id: &mut Id) {
        let Some(list) = self.list(id.id_type) else {
            return;
        };
        let taken = |name: &str| {
            list.iter()
                .any(|other| other.library == id.library && other.name == name)
        };
        if !taken(&id.name) {
            return;
        }
        let base = strip_number_suffix(&id.name).to_string();
        for n in 1.. {
            let candidate = format!("{base}.{n:03}");
            if !taken(&candidate) {
                id.name = candidate;
                return;
            }
        }
    }

    pub fn remove_id(&mut self, handle: IdHandle) -> Option<Id> {
        for list in &mut self.lists {
            if let Some(pos) = list.iter().position(|id| id.handle == handle) {
                return Some(list.remove(pos));
            }
        }
        None
    }

    /// All IDs, user-first (descending type index) by default, or
    /// dependency-first when `reverse_id_type_order` is set — the
    /// `MainAllIDsIterator` orders. Within a type, list order is kept.
    pub fn all_ids(&self, reverse_id_type_order: bool) -> Vec<&Id> {
        let mut out = Vec::new();
        if reverse_id_type_order {
            for list in &self.lists {
                out.extend(list.iter());
            }
        } else {
            for list in self.lists.iter().rev() {
                out.extend(list.iter());
            }
        }
        out
    }

    pub fn all_id_handles(&self, reverse_id_type_order: bool) -> Vec<IdHandle> {
        self.all_ids(reverse_id_type_order)
            .iter()
            .map(|id| id.handle)
            .collect()
    }

    pub fn id_count(&self) -> usize {
        self.lists.iter().map(|l| l.len()).sum()
    }

    /// `BKE_main_is_empty`.
    pub fn is_empty(&self) -> bool {
        self.lists.iter().all(|l| l.is_empty())
    }

    /// `BKE_main_has_issues` / `BKE_main_needs_overwrite_confirm`
    /// (identical predicates upstream).
    pub fn has_issues(&self) -> bool {
        self.has_forward_compatibility_issues
            || self.is_asset_edit_file
            || self.is_missing_opencolorio_config
    }
    pub fn needs_overwrite_confirm(&self) -> bool {
        self.has_issues()
    }

    /// `BKE_main_clear`: free every ID (user-first order), relations,
    /// thumbnail and name/id maps. Returns freed handles in free order.
    pub fn clear(&mut self) -> Vec<IdHandle> {
        debug_assert!(
            !self.filepath.starts_with("//"),
            "blend-relative filepath must not be used in Main"
        );
        self.blen_thumb = None;
        let mut freed = Vec::new();
        for list in self.lists.iter_mut().rev() {
            for id in list.drain(..) {
                freed.push(id.handle);
            }
        }
        self.relations = None;
        freed
    }

    /// `BKE_main_set_create`: set of all ID handles.
    pub fn set_create(&self, into: Option<HashSet<IdHandle>>) -> HashSet<IdHandle> {
        let mut set = into.unwrap_or_default();
        set.extend(self.all_id_handles(false));
        set
    }

    pub fn blendfile_path(&self) -> &str {
        &self.filepath
    }
}

fn strip_number_suffix(name: &str) -> &str {
    match name.rfind('.') {
        Some(pos)
            if pos + 1 < name.len()
                && name[pos + 1..].bytes().all(|b| b.is_ascii_digit()) =>
        {
            &name[..pos]
        }
        _ => name,
    }
}

/// `MainMergeReport` counters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MainMergeReport {
    pub num_merged_ids: i32,
    pub num_unknown_ids: i32,
    pub num_remapped_ids: i32,
    pub num_remapped_libraries: i32,
    pub message: String,
}

/// Do two same-named IDs from different Mains represent the same data?
/// `are_ids_from_different_mains_matching`. A `None` ID stands for "the
/// Main itself as a library" (its filepath is the key).
fn ids_from_different_mains_matching(
    dst: &Main,
    id_dst: Option<&Id>,
    src: &Main,
    id_src: Option<&Id>,
) -> bool {
    debug_assert!(id_dst.is_some() || id_src.is_some());
    let dst_is_library = id_dst.map(|id| id.id_type == id_type::ID_LI).unwrap_or(false);
    let src_is_library = id_src.map(|id| id.id_type == id_type::ID_LI).unwrap_or(false);
    if (id_dst.is_none() && src_is_library) || dst_is_library {
        // Library matching is by filepath, already ensured by the caller
        // keying on filepath_abs; the asserts upstream only verify the
        // filepath relationships.
        return true;
    }
    let (Some(a), Some(b)) = (id_dst, id_src) else {
        return false;
    };
    debug_assert_eq!(a.full_name(), b.full_name());
    if a.library.is_none() && b.library.is_none() {
        return true;
    }
    if a.is_packed() && b.is_packed() {
        return a.deep_hash == b.deep_hash;
    }
    if a.is_packed() || b.is_packed() {
        return false;
    }
    let lib_abs = |main: &Main, id: &Id| -> Option<String> {
        id.library
            .and_then(|h| main.find(h))
            .map(|lib| lib.filepath_abs.clone())
    };
    match (lib_abs(dst, a), lib_abs(src, b)) {
        (Some(x), Some(y)) => x == y,
        (Some(x), None) => x == src.filepath,
        (None, Some(y)) => y == dst.filepath,
        (None, None) => true,
    }
}

/// Directory part of a path (with trailing separator kept off).
fn path_dir(filepath: &str) -> &str {
    match filepath.rfind('/') {
        Some(pos) => &filepath[..pos],
        None => "",
    }
}

/// Normalise `.` / `..` components of a `/`-separated path.
fn path_normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().map(|p| *p != "..").unwrap_or(false) {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

/// Make a possibly blend-relative (`//`) path absolute against a base
/// directory, like `BLI_path_abs`.
pub fn path_abs(path: &str, base_dir: &str) -> String {
    if let Some(rel) = path.strip_prefix("//") {
        path_normalize(&format!("{base_dir}/{rel}"))
    } else {
        path.to_string()
    }
}

/// Express `abs_path` relative to `base_dir` as a blend-relative path.
fn path_relative(abs_path: &str, base_dir: &str) -> String {
    let abs_parts: Vec<&str> = abs_path.split('/').filter(|p| !p.is_empty()).collect();
    let base_parts: Vec<&str> = base_dir.split('/').filter(|p| !p.is_empty()).collect();
    let mut common = 0;
    while common < abs_parts.len()
        && common < base_parts.len()
        && abs_parts[common] == base_parts[common]
    {
        common += 1;
    }
    let mut rel = String::from("//");
    for _ in common..base_parts.len() {
        rel.push_str("../");
    }
    rel.push_str(&abs_parts[common..].join("/"));
    rel
}

impl Main {
    /// Rebase blend-relative library paths from this Main's directory to
    /// `dst`'s, or absolutise them when `dst` has no filepath.
    fn rebase_library_paths(&mut self, dst: &Main) {
        if self.filepath.is_empty() {
            return;
        }
        let dir_src = path_dir(&self.filepath).to_string();
        let dir_dst = path_dir(&dst.filepath).to_string();
        let libraries: Vec<IdHandle> = self
            .list(id_type::ID_LI)
            .map(|l| l.iter().map(|id| id.handle).collect())
            .unwrap_or_default();
        for handle in libraries {
            if let Some(lib) = self.find_mut(handle) {
                if lib.filepath.starts_with("//") {
                    let abs = path_abs(&lib.filepath, &dir_src);
                    lib.filepath = if dst.filepath.is_empty() {
                        abs.clone()
                    } else {
                        path_relative(&abs, &dir_dst)
                    };
                    lib.filepath_abs = abs;
                }
            }
        }
    }

    /// Find or create an archive library in this Main for a packed ID
    /// whose regular library is `parent`, avoiding name collisions with
    /// IDs already in an archive. Simplified versus upstream, which also
    /// keys archives by deep-hash namespaces.
    fn ensure_archive_library(&mut self, parent: IdHandle, id: &Id) -> IdHandle {
        let existing: Vec<IdHandle> = self
            .list(id_type::ID_LI)
            .map(|l| {
                l.iter()
                    .filter(|lib| {
                        lib.is_archive_library() && lib.archive_parent_library == Some(parent)
                    })
                    .map(|lib| lib.handle)
                    .collect()
            })
            .unwrap_or_default();
        for archive in existing {
            let collision = self
                .list(id.id_type)
                .map(|list| {
                    list.iter()
                        .any(|other| other.library == Some(archive) && other.name == id.name)
                })
                .unwrap_or(false);
            if !collision {
                return archive;
            }
        }
        let (filepath, filepath_abs) = self
            .find(parent)
            .map(|lib| (lib.filepath.clone(), lib.filepath_abs.clone()))
            .unwrap_or_default();
        let handle = self.alloc_handle();
        let mut archive = Id::library(handle, &filepath, &filepath_abs);
        archive.library_flags |= library_flag::LIBRARY_FLAG_IS_ARCHIVE;
        archive.archive_parent_library = Some(parent);
        // Archives bypass name uniquification (they share the parent name).
        let index = id_type_to_index(id_type::ID_LI).unwrap();
        self.lists[index].push(archive);
        handle
    }

    /// `BKE_main_merge`: move IDs from `src` into `self`, remapping ones
    /// that already exist here. `src` is consumed (freed) either way.
    pub fn merge(
        &mut self,
        mut src: Main,
        force_merge_src_ids: Option<&HashSet<IdHandle>>,
        report: &mut MainMergeReport,
    ) {
        // Destination lookup: libraries by absolute filepath (with a
        // sentinel for this Main's own filepath), packed IDs by deep
        // hash, everything else by full name.
        let mut id_map_dst: HashMap<String, Vec<Option<IdHandle>>> = HashMap::new();
        let mut packed_map_dst: HashMap<u64, IdHandle> = HashMap::new();
        for id in self.all_ids(false) {
            if id.id_type == id_type::ID_LI {
                if id.is_archive_library() {
                    continue;
                }
                id_map_dst
                    .entry(id.filepath_abs.clone())
                    .or_default()
                    .push(Some(id.handle));
            } else if id.is_packed() {
                packed_map_dst.insert(id.deep_hash, id.handle);
            } else {
                id_map_dst
                    .entry(id.full_name())
                    .or_default()
                    .push(Some(id.handle));
            }
        }
        id_map_dst.insert(self.filepath.clone(), vec![None]);

        let mut remapper: HashMap<IdHandle, Option<IdHandle>> = HashMap::new();
        let mut remapper_libraries: HashMap<IdHandle, Option<IdHandle>> = HashMap::new();
        let mut ids_to_move: Vec<IdHandle> = Vec::new();

        let src_order = src.all_id_handles(false);
        for handle in src_order {
            let Some(id_src) = src.find(handle).cloned() else {
                continue;
            };
            let is_library = id_src.id_type == id_type::ID_LI;
            let is_packed = id_src.is_packed();
            if is_library && id_src.is_archive_library() {
                continue;
            }

            let mut queue_move = |report: &mut MainMergeReport,
                                  remapper: &mut HashMap<IdHandle, Option<IdHandle>>,
                                  ids_to_move: &mut Vec<IdHandle>| {
                // An ID linked from the destination Main itself cannot be
                // moved back; if it was not found here it is unknown and
                // remaps to null.
                let mut from_dst_main = false;
                if id_src.is_linked() && !is_library {
                    let ref_lib = if is_packed {
                        src.find(id_src.library.unwrap())
                            .and_then(|lib| lib.archive_parent_library)
                    } else {
                        id_src.library
                    };
                    if let Some(ref_lib) = ref_lib {
                        if let Some(lib) = src.find(ref_lib) {
                            if let Some(matches) = id_map_dst.get(&lib.filepath_abs) {
                                from_dst_main =
                                    !matches.is_empty() && matches[0].is_none();
                            }
                        }
                    }
                }
                if from_dst_main {
                    remapper.insert(handle, None);
                    report.num_unknown_ids += 1;
                } else if is_library {
                    // Libraries move first.
                    ids_to_move.insert(0, handle);
                } else {
                    ids_to_move.push(handle);
                }
            };

            if is_packed {
                if let Some(&dst_handle) = packed_map_dst.get(&id_src.deep_hash) {
                    remapper.insert(handle, Some(dst_handle));
                    report.num_remapped_ids += 1;
                } else {
                    queue_move(report, &mut remapper, &mut ids_to_move);
                }
                continue;
            }

            let key = if is_library {
                id_src.filepath_abs.clone()
            } else {
                id_src.full_name()
            };
            let candidates = id_map_dst.get(&key).cloned().unwrap_or_default();
            if candidates.is_empty() {
                queue_move(report, &mut remapper, &mut ids_to_move);
                continue;
            }
            let forced = force_merge_src_ids
                .map(|set| set.contains(&handle))
                .unwrap_or(false);
            let mut has_match = false;
            if !forced {
                for candidate in &candidates {
                    let id_dst = candidate.and_then(|h| self.find(h));
                    if ids_from_different_mains_matching(self, id_dst, &src, Some(&id_src)) {
                        if is_library {
                            remapper_libraries.insert(handle, *candidate);
                            report.num_remapped_libraries += 1;
                        } else {
                            remapper.insert(handle, *candidate);
                            report.num_remapped_ids += 1;
                        }
                        has_match = true;
                        break;
                    }
                }
            }
            if !has_match {
                queue_move(report, &mut remapper, &mut ids_to_move);
            }
        }

        report.num_merged_ids = ids_to_move.len() as i32;

        src.rebase_library_paths(self);

        // Remove moved IDs from src, remapping library pointers first.
        let mut moved: Vec<Id> = Vec::new();
        for handle in &ids_to_move {
            if let Some(mut id) = src.remove_id(*handle) {
                if id.is_packed() {
                    // Back to the regular library; archive selection
                    // happens again on insertion into dst.
                    if let Some(lib_handle) = id.library {
                        if let Some(parent) = src
                            .find(lib_handle)
                            .and_then(|lib| lib.archive_parent_library)
                            .or_else(|| {
                                // Parent may itself be moving; check moved set.
                                moved
                                    .iter()
                                    .find(|m| m.handle == lib_handle)
                                    .and_then(|lib| lib.archive_parent_library)
                            })
                        {
                            id.library = Some(parent);
                        }
                    }
                }
                if let Some(lib) = id.library {
                    if let Some(mapped) = remapper_libraries.get(&lib) {
                        id.library = *mapped;
                    }
                }
                moved.push(id);
            }
        }

        // Insert into dst (separate loop, as upstream, for namemap order).
        for mut id in moved {
            if id.is_packed() {
                if let Some(parent) = id.library {
                    // Parent library may have been remapped to an existing
                    // dst library or moved itself; either way it is in dst
                    // by now because libraries move first.
                    let archive = self.ensure_archive_library(parent, &id);
                    id.library = Some(archive);
                }
            }
            self.add_id(id);
        }

        // Remap references of moved IDs.
        for handle in &ids_to_move {
            if let Some(id) = self.find_mut(*handle) {
                id.references.retain_mut(|(target, _flag)| {
                    if let Some(mapped) = remapper.get(target) {
                        match mapped {
                            Some(new_target) => {
                                *target = *new_target;
                                true
                            }
                            None => false,
                        }
                    } else if let Some(mapped) = remapper_libraries.get(target) {
                        match mapped {
                            Some(new_target) => {
                                *target = *new_target;
                                true
                            }
                            None => false,
                        }
                    } else {
                        true
                    }
                });
            }
        }

        report.message = format!(
            "Merged {} IDs from '{}' Main into '{}' Main; {} IDs and {} Libraries already existed as part of the destination Main, and {} IDs missing from destination Main, were freed together with the source Main",
            report.num_merged_ids,
            src.filepath,
            self.filepath,
            report.num_remapped_ids,
            report.num_remapped_libraries,
            report.num_unknown_ids,
        );
        // Name maps would be cleared here; this model derives names from
        // the lists directly. `src` (with unmoved IDs) is dropped.
        drop(src);
    }

    /// `BKE_main_merge_as_archive_library`: move all non-library IDs from
    /// `src` under an existing external archive library of this Main.
    pub fn merge_as_archive_library(
        &mut self,
        mut src: Main,
        dst_external_library: IdHandle,
        report: &mut MainMergeReport,
    ) {
        debug_assert!(self
            .find(dst_external_library)
            .map(|lib| {
                lib.library_flags & library_flag::LIBRARY_FLAG_IS_ARCHIVE != 0
                    && lib.library_flags & library_flag::LIBRARY_FLAG_IS_EXTERNAL != 0
            })
            .unwrap_or(false));
        let handles: Vec<IdHandle> = src
            .all_ids(false)
            .iter()
            .filter(|id| id.id_type != id_type::ID_LI)
            .map(|id| id.handle)
            .collect();
        report.num_merged_ids = handles.len() as i32;
        let mut moved = Vec::new();
        for handle in handles {
            if let Some(mut id) = src.remove_id(handle) {
                id.library = Some(dst_external_library);
                id.flag |= id_flag::ID_FLAG_LINKED_AND_PACKED;
                for flag in &mut id.embedded_flags {
                    *flag |= id_flag::ID_FLAG_LINKED_AND_PACKED;
                }
                moved.push(id);
            }
        }
        for id in moved {
            self.add_id(id);
        }
        drop(src);
    }

    /// `BKE_main_relations_create`: build the to/from graph from ID
    /// references. Every ID gets an entry, connected or not.
    pub fn relations_create(&mut self, flag: i16) {
        let ids: Vec<(IdHandle, u32, Vec<(IdHandle, u32)>)> = self
            .all_ids(false)
            .iter()
            .map(|id| (id.handle, id.session_uid, id.references.clone()))
            .collect();
        let uid_of: HashMap<IdHandle, u32> =
            ids.iter().map(|(h, uid, _)| (*h, *uid)).collect();
        let mut relations = MainIdRelations { entries: HashMap::new(), flag };
        for (handle, uid, _) in &ids {
            relations.entries.insert(
                *handle,
                RelationsEntry { session_uid: *uid, ..Default::default() },
            );
        }
        for (handle, uid, references) in &ids {
            for (target, usage) in references {
                let target_uid = uid_of
                    .get(target)
                    .copied()
                    .unwrap_or(MAIN_ID_SESSION_UID_UNSET);
                if let Some(entry) = relations.entries.get_mut(handle) {
                    entry.to_ids.push((*target, target_uid, *usage));
                }
                if let Some(entry) = relations.entries.get_mut(target) {
                    entry.from_ids.push((*handle, *uid, *usage));
                }
            }
        }
        self.relations = Some(relations);
    }

    /// `BKE_main_relations_free`.
    pub fn relations_free(&mut self) {
        self.relations = None;
    }

    /// `BKE_main_relations_tag_set`.
    pub fn relations_tag_set(&mut self, tag: i32, value: bool) {
        if let Some(relations) = &mut self.relations {
            for entry in relations.entries.values_mut() {
                if value {
                    entry.tags |= tag;
                } else {
                    entry.tags &= !tag;
                }
            }
        }
    }

    /// `BKE_main_thumbnail_create`: blank 128x128 thumbnail.
    pub fn thumbnail_create(&mut self) {
        self.blen_thumb = Some(BlendThumbnail {
            width: BLEN_THUMB_SIZE,
            height: BLEN_THUMB_SIZE,
            rect: vec![0; (BLEN_THUMB_SIZE * BLEN_THUMB_SIZE * 4) as usize],
        });
    }

    /// `BKE_main_thumbnail_from_buffer`.
    pub fn thumbnail_from_buffer(&mut self, rect: Option<&[u8]>, size: [i32; 2]) {
        self.blen_thumb = rect.map(|bytes| BlendThumbnail {
            width: size[0],
            height: size[1],
            rect: bytes.to_vec(),
        });
    }

    /// `BKE_main_thumbnail_to_imbuf`: (width, height, RGBA bytes).
    pub fn thumbnail_to_imbuf(&self) -> Option<(u32, u32, Vec<u8>)> {
        self.blen_thumb
            .as_ref()
            .map(|thumb| (thumb.width as u32, thumb.height as u32, thumb.rect.clone()))
    }
}

/// Map of library weak references, keyed by (filepath, full ID name).
#[derive(Clone, Debug, Default)]
pub struct MainLibraryWeakReferenceMap {
    map: HashMap<(String, String), IdHandle>,
}

impl MainLibraryWeakReferenceMap {
    /// `BKE_main_library_weak_reference_create`: index local IDs that
    /// carry a weak reference. `append_is_reusable` stands in for the
    /// ID-type trait check.
    pub fn create(main: &Main, append_is_reusable: &dyn Fn(u16) -> bool) -> Self {
        let mut map = HashMap::new();
        for id in main.all_ids(false) {
            if id.is_linked() || !append_is_reusable(id.id_type) {
                continue;
            }
            if let Some(weak) = &id.library_weak_reference {
                map.insert(
                    (weak.library_filepath.clone(), weak.library_id_name.clone()),
                    id.handle,
                );
            }
        }
        MainLibraryWeakReferenceMap { map }
    }

    /// `BKE_main_library_weak_reference_search_item`.
    pub fn search_item(&self, library_filepath: &str, library_id_name: &str) -> Option<IdHandle> {
        self.map
            .get(&(library_filepath.to_string(), library_id_name.to_string()))
            .copied()
    }

    /// `BKE_main_library_weak_reference_add_item`. First added wins for
    /// duplicate keys in effect upstream (plain `Map::add`); here an
    /// existing entry is kept.
    pub fn add_item(
        &mut self,
        main: &mut Main,
        library_filepath: &str,
        library_id_name: &str,
        new_id: IdHandle,
    ) {
        self.map
            .entry((library_filepath.to_string(), library_id_name.to_string()))
            .or_insert(new_id);
        weak_reference_add(main, new_id, library_filepath, library_id_name);
    }

    /// `BKE_main_library_weak_reference_update_item`: move the weak
    /// reference (and map entry) from old ID to new ID.
    pub fn update_item(
        &mut self,
        main: &mut Main,
        library_filepath: &str,
        library_id_name: &str,
        old_id: IdHandle,
        new_id: IdHandle,
    ) {
        self.map.insert(
            (library_filepath.to_string(), library_id_name.to_string()),
            new_id,
        );
        let weak = main
            .find_mut(old_id)
            .and_then(|id| id.library_weak_reference.take());
        if let Some(id) = main.find_mut(new_id) {
            id.library_weak_reference = weak;
        }
    }

    /// `BKE_main_library_weak_reference_remove_item`.
    pub fn remove_item(
        &mut self,
        main: &mut Main,
        library_filepath: &str,
        library_id_name: &str,
        old_id: IdHandle,
    ) {
        self.map
            .remove(&(library_filepath.to_string(), library_id_name.to_string()));
        if let Some(id) = main.find_mut(old_id) {
            id.library_weak_reference = None;
        }
    }
}

/// `BKE_main_library_weak_reference_add`.
pub fn weak_reference_add(
    main: &mut Main,
    local_id: IdHandle,
    library_filepath: &str,
    library_id_name: &str,
) {
    if let Some(id) = main.find_mut(local_id) {
        id.library_weak_reference = Some(LibraryWeakReference {
            library_filepath: library_filepath.to_string(),
            library_id_name: library_id_name.to_string(),
        });
    }
}

/// `BKE_main_library_weak_reference_find`: compare absolute filepaths so
/// relative and absolute spellings match.
pub fn weak_reference_find(
    main: &Main,
    library_filepath: &str,
    library_id_name: &str,
) -> Option<IdHandle> {
    let base_dir = path_dir(&main.filepath);
    let wanted_abs = path_abs(library_filepath, base_dir);
    // ID type from the name prefix.
    let bytes = library_id_name.as_bytes();
    if bytes.len() < 2 {
        return None;
    }
    let id_type_code = make_id2(bytes[0], bytes[1]);
    let list = main.list(id_type_code)?;
    for id in list {
        if id.is_linked() {
            continue;
        }
        let Some(weak) = &id.library_weak_reference else {
            continue;
        };
        if weak.library_id_name != library_id_name {
            continue;
        }
        if path_abs(&weak.library_filepath, base_dir) == wanted_abs {
            return Some(id.handle);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(main: &mut Main, id_type_code: u16, name: &str) -> IdHandle {
        let handle = main.alloc_handle();
        main.add_id(Id::new(handle, id_type_code, name))
    }

    #[test]
    fn iterator_orders_user_and_dependency_first() {
        let mut main = Main::new();
        let lib = {
            let h = main.alloc_handle();
            main.add_id(Id::library(h, "/tmp/lib.blend", "/tmp/lib.blend"))
        };
        let coll = add(&mut main, id_type::ID_GR, "Collection");
        let ob = add(&mut main, id_type::ID_OB, "Object");
        let ob_linked = {
            let h = main.alloc_handle();
            let mut id = Id::new(h, id_type::ID_OB, "Object_linked");
            id.library = Some(lib);
            main.add_id(id)
        };
        assert_eq!(main.all_id_handles(false), vec![coll, ob, ob_linked, lib]);
        assert_eq!(main.all_id_handles(true), vec![lib, ob, ob_linked, coll]);
        assert_eq!(main.id_count(), 4);
        assert!(!main.is_empty());
    }

    #[test]
    fn merge_basics_and_force_merge() {
        let mut dst = Main::new();
        add(&mut dst, id_type::ID_GR, "Coll_dst");
        let mut src = Main::new();
        let coll = add(&mut src, id_type::ID_GR, "Coll_src");
        let ob = add(&mut src, id_type::ID_OB, "Ob_src");
        src.find_mut(coll).unwrap().references.push((ob, 0));
        let mut report = MainMergeReport::default();
        dst.merge(src, None, &mut report);
        assert_eq!(dst.list(id_type::ID_GR).unwrap().len(), 2);
        assert_eq!(dst.list(id_type::ID_OB).unwrap().len(), 1);
        assert_eq!(report.num_merged_ids, 2);
        assert_eq!(report.num_remapped_ids, 0);

        // Same-named object remaps instead of moving; collection moves
        // and its reference is rewritten to the existing object.
        let mut src = Main::new();
        let coll2 = add(&mut src, id_type::ID_GR, "Coll_src_2");
        let ob2 = add(&mut src, id_type::ID_OB, "Ob_src");
        src.find_mut(coll2).unwrap().references.push((ob2, 0));
        let mut report = MainMergeReport::default();
        dst.merge(src, None, &mut report);
        assert_eq!(dst.list(id_type::ID_GR).unwrap().len(), 3);
        assert_eq!(dst.list(id_type::ID_OB).unwrap().len(), 1);
        assert_eq!(report.num_merged_ids, 1);
        assert_eq!(report.num_remapped_ids, 1);
        assert_eq!(dst.find(coll2).unwrap().references, vec![(ob, 0)]);

        // Forced merge moves it anyway, renamed for uniqueness.
        let mut src = Main::new();
        let _coll3 = add(&mut src, id_type::ID_GR, "Coll_src_2");
        let ob3 = add(&mut src, id_type::ID_OB, "Ob_src");
        let force: HashSet<IdHandle> = [ob3].into_iter().collect();
        let mut report = MainMergeReport::default();
        dst.merge(src, Some(&force), &mut report);
        assert_eq!(dst.list(id_type::ID_OB).unwrap().len(), 2);
        assert_eq!(dst.find(ob3).unwrap().name, "Ob_src.001");
        assert_eq!(report.num_merged_ids, 1);
        assert_eq!(report.num_remapped_ids, 1);
    }

    #[test]
    fn merge_linked_data_and_dst_as_library() {
        let mut dst = Main::new();
        dst.filepath = "/tmp/dst/dst.blend".into();
        add(&mut dst, id_type::ID_GR, "Coll_dst");

        let mut src = Main::new();
        src.filepath = "/tmp/src/src.blend".into();
        let coll = add(&mut src, id_type::ID_GR, "Coll_src");
        let lib = {
            let h = src.alloc_handle();
            src.add_id(Id::library(h, "/tmp/lib/lib.blend", "/tmp/lib/lib.blend"))
        };
        let ob = {
            let h = src.alloc_handle();
            let mut id = Id::new(h, id_type::ID_OB, "Ob_src");
            id.library = Some(lib);
            src.add_id(id)
        };
        src.find_mut(coll).unwrap().references.push((ob, 0));
        let mut report = MainMergeReport::default();
        dst.merge(src, None, &mut report);
        assert_eq!(report.num_merged_ids, 3);
        assert_eq!(dst.find(ob).unwrap().library, Some(lib));

        // Same library again: library remaps, new objects move under it.
        let mut src = Main::new();
        src.filepath = "/tmp/src/src.blend".into();
        let lib2 = {
            let h = src.alloc_handle();
            src.add_id(Id::library(h, "/tmp/lib/lib.blend", "/tmp/lib/lib.blend"))
        };
        let ob2 = {
            let h = src.alloc_handle();
            let mut id = Id::new(h, id_type::ID_OB, "Ob_src_2");
            id.library = Some(lib2);
            src.add_id(id)
        };
        let mut report = MainMergeReport::default();
        dst.merge(src, None, &mut report);
        assert_eq!(dst.list(id_type::ID_LI).unwrap().len(), 1);
        assert_eq!(report.num_remapped_libraries, 1);
        assert_eq!(dst.find(ob2).unwrap().library, Some(lib));

        // IDs linked from the destination file itself are not moved back;
        // ones missing there are unknown and dropped.
        let mut src = Main::new();
        src.filepath = "/tmp/src/src.blend".into();
        let lib4 = {
            let h = src.alloc_handle();
            src.add_id(Id::library(h, "/tmp/dst/dst.blend", "/tmp/dst/dst.blend"))
        };
        let coll4 = {
            let h = src.alloc_handle();
            let mut id = Id::new(h, id_type::ID_GR, "Coll_src");
            id.library = Some(lib4);
            src.add_id(id)
        };
        let ob4 = {
            let h = src.alloc_handle();
            let mut id = Id::new(h, id_type::ID_OB, "Ob_src_4");
            id.library = Some(lib4);
            src.add_id(id)
        };
        let _ = (coll4, ob4);
        let objects_before = dst.list(id_type::ID_OB).unwrap().len();
        let mut report = MainMergeReport::default();
        dst.merge(src, None, &mut report);
        assert_eq!(report.num_merged_ids, 0);
        assert_eq!(report.num_unknown_ids, 1);
        assert_eq!(report.num_remapped_ids, 1);
        assert_eq!(report.num_remapped_libraries, 1);
        assert_eq!(dst.list(id_type::ID_OB).unwrap().len(), objects_before);
    }

    #[test]
    fn merge_relative_library_path_rebased() {
        let mut dst = Main::new();
        dst.filepath = "/tmp/dst/dst.blend".into();
        let mut src = Main::new();
        src.filepath = "/tmp/src/src.blend".into();
        let lib = {
            let h = src.alloc_handle();
            src.add_id(Id::library(h, "//lib/lib.blend", "/tmp/src/lib/lib.blend"))
        };
        let mut report = MainMergeReport::default();
        dst.merge(src, None, &mut report);
        let lib = dst.find(lib).unwrap();
        assert_eq!(lib.filepath_abs, "/tmp/src/lib/lib.blend");
        assert_eq!(lib.filepath, "//../src/lib/lib.blend");
    }

    #[test]
    fn relations_graph_and_tags() {
        let mut main = Main::new();
        let ob = add(&mut main, id_type::ID_OB, "Ob");
        let me = add(&mut main, id_type::ID_ME, "Me");
        main.find_mut(ob).unwrap().session_uid = 11;
        main.find_mut(me).unwrap().session_uid = 22;
        main.find_mut(ob).unwrap().references.push((me, 3));
        main.relations_create(MAINIDRELATIONS_INCLUDE_UI);
        let relations = main.relations.as_ref().unwrap();
        assert_eq!(relations.entries[&ob].to_ids, vec![(me, 22, 3)]);
        assert_eq!(relations.entries[&me].from_ids, vec![(ob, 11, 3)]);
        main.relations_tag_set(relations_tag::MAINIDRELATIONS_ENTRY_TAGS_DOIT, true);
        assert!(main
            .relations
            .as_ref()
            .unwrap()
            .entries
            .values()
            .all(|e| e.tags & relations_tag::MAINIDRELATIONS_ENTRY_TAGS_DOIT != 0));
        main.relations_free();
        assert!(main.relations.is_none());
    }

    #[test]
    fn weak_references_round_trip() {
        let mut main = Main::new();
        main.filepath = "/tmp/proj/main.blend".into();
        let ob = add(&mut main, id_type::ID_OB, "Cube");
        weak_reference_add(&mut main, ob, "//lib.blend", "OBCube");
        // Relative and absolute spellings find the same ID.
        assert_eq!(weak_reference_find(&main, "/tmp/proj/lib.blend", "OBCube"), Some(ob));
        assert_eq!(weak_reference_find(&main, "//other.blend", "OBCube"), None);

        let mut map = MainLibraryWeakReferenceMap::create(&main, &|_| true);
        assert_eq!(map.search_item("//lib.blend", "OBCube"), Some(ob));
        let ob2 = add(&mut main, id_type::ID_OB, "Cube.001");
        map.update_item(&mut main, "//lib.blend", "OBCube", ob, ob2);
        assert_eq!(map.search_item("//lib.blend", "OBCube"), Some(ob2));
        assert!(main.find(ob).unwrap().library_weak_reference.is_none());
        map.remove_item(&mut main, "//lib.blend", "OBCube", ob2);
        assert_eq!(map.search_item("//lib.blend", "OBCube"), None);
    }

    #[test]
    fn thumbnail_and_clear_and_issues() {
        let mut main = Main::new();
        main.thumbnail_create();
        let thumb = main.blen_thumb.as_ref().unwrap();
        assert_eq!((thumb.width, thumb.height), (128, 128));
        assert_eq!(thumb.rect.len(), 128 * 128 * 4);
        main.thumbnail_from_buffer(Some(&[255, 0, 0, 255]), [1, 1]);
        assert_eq!(main.thumbnail_to_imbuf(), Some((1, 1, vec![255, 0, 0, 255])));
        assert!(!main.has_issues());
        main.is_asset_edit_file = true;
        assert!(main.has_issues() && main.needs_overwrite_confirm());

        let ob = add(&mut main, id_type::ID_OB, "Ob");
        let coll = add(&mut main, id_type::ID_GR, "Coll");
        // Clear frees user-first: collections before objects.
        assert_eq!(main.clear(), vec![coll, ob]);
        assert!(main.is_empty());
        assert!(main.blen_thumb.is_none());
    }

    #[test]
    fn merge_as_archive_library_tags_packed() {
        let mut dst = Main::new();
        let archive = {
            let h = dst.alloc_handle();
            let mut lib = Id::library(h, "/tmp/ext.blend", "/tmp/ext.blend");
            lib.library_flags = library_flag::LIBRARY_FLAG_IS_ARCHIVE
                | library_flag::LIBRARY_FLAG_IS_EXTERNAL;
            dst.add_id(lib)
        };
        let mut src = Main::new();
        let ob = add(&mut src, id_type::ID_OB, "Ob");
        src.find_mut(ob).unwrap().embedded_flags = vec![0, 0];
        let mut report = MainMergeReport::default();
        dst.merge_as_archive_library(src, archive, &mut report);
        assert_eq!(report.num_merged_ids, 1);
        let id = dst.find(ob).unwrap();
        assert_eq!(id.library, Some(archive));
        assert!(id.is_packed());
        assert!(id
            .embedded_flags
            .iter()
            .all(|f| f & id_flag::ID_FLAG_LINKED_AND_PACKED != 0));
    }
}
