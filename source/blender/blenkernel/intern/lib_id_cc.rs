//! Data-block (ID) management: user counting, linked/local status, making
//! local, copying, allocation, naming/sorting, renaming, refcount repair.
//!
//! IDs live in a `Main` arena; references are arena indices recorded in
//! `uses`.  List order in the arena is the Main list order, grouped by
//! type and library as upstream maintains it.  Per-type payloads are
//! represented by the reference list plus presence flags.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_id.cc";
pub const ORIGINAL_LINES: usize = 3020;
pub const STATUS: &str = "written-partial: per-type IDTypeInfo copy/free/foreach-ID dispatch, RNA/DNA property and animdata/action/shape-key payload copying, depsgraph tagging, blend-file binary IO (record format instead), BPath library path rewriting and lib-override hierarchy handling are simplified to recorded state; user-count, linked status, make-local, copy, allocation, naming, sorting, rename, refcount/indirect recompute implemented on the reference graph";

pub const MAX_ID_NAME: usize = 258;

/// Tag bits (`DNA_ID.h`).
pub mod tag {
    pub const EXTERN: i32 = 1 << 0;
    pub const INDIRECT: i32 = 1 << 1;
    pub const RUNTIME: i32 = 1 << 2;
    pub const MISSING: i32 = 1 << 3;
    pub const EXTRAUSER: i32 = 1 << 4;
    pub const EXTRAUSER_SET: i32 = 1 << 5;
    pub const LIBOVERRIDE_REFOK: i32 = 1 << 6;
    pub const LIBOVERRIDE_AUTOREFRESH: i32 = 1 << 7;
    pub const LIBOVERRIDE_NEED_RESYNC: i32 = 1 << 8;
    pub const NEW: i32 = 1 << 12;
    pub const PRE_EXISTING: i32 = 1 << 13;
    pub const TEMP_MAIN: i32 = 1 << 20;
    pub const NO_MAIN: i32 = 1 << 21;
    pub const LOCALIZED: i32 = 1 << 22;
    pub const COPIED_ON_EVAL: i32 = 1 << 23;
    pub const NO_USER_REFCOUNT: i32 = 1 << 25;
    pub const NOT_ALLOCATED: i32 = 1 << 26;
    pub const DOIT: i32 = 1 << 31;
}
/// Flag bits (`DNA_ID.h`).
pub mod id_flag {
    pub const LIB_OVERRIDE_REAL: i16 = 1 << 8;
    pub const FAKEUSER: i16 = 1 << 9;
    pub const EMBEDDED_DATA: i16 = 1 << 10;
    pub const INDIRECT_WEAK_LINK: i16 = 1 << 11;
    pub const EMBEDDED_DATA_LIB_OVERRIDE: i16 = 1 << 12;
    pub const LIB_OVERRIDE_RESYNC_LEFTOVER: i16 = 1 << 13;
    pub const CLIPBOARD_MARK: i16 = 1 << 14;
    pub const LINKED_AND_PACKED: i16 = 1 << 15;
}
/// Create/copy flags (`BKE_lib_id.hh`).
pub mod create_flag {
    pub const NO_MAIN: i32 = 1 << 0;
    pub const NO_USER_REFCOUNT: i32 = 1 << 1;
    pub const NO_ALLOCATE: i32 = 1 << 2;
    pub const NO_DEG_TAG: i32 = 1 << 8;
    pub const LOCAL: i32 = 1 << 9;
    pub const COPY_SET_COPIED_ON_WRITE: i32 = 1 << 10;
    pub const COPY_ID_NEW_SET: i32 = 1 << 11;
    pub const COPY_NO_PREVIEW: i32 = 1 << 17;
    pub const COPY_CACHES: i32 = 1 << 18;
    pub const COPY_NO_ANIMDATA: i32 = 1 << 19;
    pub const COPY_NO_LIB_OVERRIDE: i32 = 1 << 21;
    pub const COPY_ACTIONS: i32 = 1 << 24;
    pub const COPY_SHAPEKEY: i32 = 1 << 26;
    pub const COPY_SCREEN: i32 = 1 << 27;
    pub const COPY_DEFAULT: i32 = COPY_SHAPEKEY | COPY_SCREEN;
    pub const CREATE_LOCALIZE: i32 = NO_MAIN | NO_USER_REFCOUNT | NO_DEG_TAG;
    pub const COPY_LOCALIZE: i32 =
        CREATE_LOCALIZE | COPY_NO_PREVIEW | COPY_CACHES | COPY_NO_LIB_OVERRIDE;
}
/// Make-local flags (`BKE_lib_id.hh`).
pub mod make_local_flag {
    pub const FULL_LIBRARY: i32 = 1 << 0;
    pub const INDIRECT: i32 = 1 << 1;
    pub const FORCE_LOCAL: i32 = 1 << 8;
    pub const FORCE_COPY: i32 = 1 << 9;
    pub const ASSET_DATA_CLEAR: i32 = 1 << 16;
    pub const LIBOVERRIDE_CLEAR: i32 = 1 << 17;
    pub const LINKEDPACKED_KEEP: i32 = 1 << 18;
}

#[derive(Clone, Debug, Default)]
pub struct Id {
    pub name: String, // two-char type prefix + display name
    pub lib: Option<usize>,
    pub us: i32,
    pub flag: i16,
    pub tag: i32,
    pub session_uid: u32,
    pub newid: Option<usize>,
    pub orig_id: Option<usize>,
    pub in_main: bool,
    pub uses: Vec<usize>,
    pub embedded: Vec<usize>,
    pub shape_key: Option<usize>,
    pub owner: Option<usize>,
    pub has_properties: bool,
    pub has_animdata: bool,
    pub has_asset_data: bool,
    pub has_override_library: bool,
    pub has_preview: bool,
    pub runtime_ensured: bool,
    pub order: i32,
    /// Library filepath when this ID is a Library.
    pub filepath: String,
    pub parent_library: Option<usize>,
}
impl Id {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), in_main: true, ..Self::default() }
    }
    pub fn type_code(&self) -> [u8; 2] {
        type_code_of(&self.name)
    }
    pub fn display_name(&self) -> &str {
        self.name.get(2..).unwrap_or("")
    }
    pub fn is_linked(&self) -> bool {
        self.lib.is_some()
    }
    pub fn is_packed(&self) -> bool {
        self.is_linked() && self.flag & id_flag::LINKED_AND_PACKED != 0
    }
    pub fn is_override_library(&self) -> bool {
        self.flag & id_flag::LIB_OVERRIDE_REAL != 0
    }
    pub fn is_editable(&self) -> bool {
        !self.is_linked() || self.is_override_library()
    }
    pub fn fake_users(&self) -> i32 {
        i32::from(self.flag & id_flag::FAKEUSER != 0)
    }
    pub fn extra_users(&self) -> i32 {
        i32::from(self.tag & tag::EXTRAUSER != 0)
    }
    pub fn extra_real_users(&self) -> i32 {
        i32::from(self.tag & tag::EXTRAUSER_SET != 0)
    }
    pub fn real_users(&self) -> i32 {
        self.us - self.fake_users()
    }
    pub fn refcounting_users(&self) -> i32 {
        self.real_users() - self.extra_real_users()
    }
}
pub fn type_code_of(name: &str) -> [u8; 2] {
    let b = name.as_bytes();
    [b.first().copied().unwrap_or(0), b.get(1).copied().unwrap_or(0)]
}
/// Whether a type may be linked (non-linkable set from `DNA_ID.h`).
pub fn idcode_is_linkable(code: [u8; 2]) -> bool {
    !matches!(&code, b"LI" | b"SC" | b"VF" | b"BR" | b"WM" | b"PA" | b"PC" | b"WS" | b"IM")
}
pub fn idcode_to_name(code: [u8; 2]) -> &'static str {
    match &code {
        b"OB" => "Object", b"ME" => "Mesh", b"SC" => "Scene", b"GR" => "Collection",
        b"LI" => "Library", b"MA" => "Material", b"CA" => "Camera", b"LA" => "Light",
        b"WO" => "World", b"NT" => "NodeTree", b"AC" => "Action", b"KE" => "Key",
        b"IM" => "Image", b"TE" => "Texture", b"CU" => "Curve", b"AR" => "Armature",
        _ => "ID",
    }
}

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub ids: Vec<Id>,
    pub filepath: String,
    pub name_map_global: bool,
    pub session_uid_counter: u32,
    pub is_locked_for_linking: bool,
    pub deg_tagged_types: Vec<[u8; 2]>,
}
impl Main {
    pub fn add(&mut self, id: Id) -> usize {
        self.ids.push(id);
        self.ids.len() - 1
    }
}

// ---------------------------------------------------------------------------
// Linked status and user counting

fn propagate_status_to_embedded_ids(bmain: &mut Main, index: usize) {
    let (lib, flag, tag_bits) = {
        let id = &bmain.ids[index];
        (id.lib, id.flag, id.tag)
    };
    let embedded = bmain.ids[index].embedded.clone();
    for child in embedded {
        let child_id = &mut bmain.ids[child];
        debug_assert!(child_id.flag & id_flag::EMBEDDED_DATA != 0);
        child_id.lib = lib;
        child_id.flag &= !id_flag::INDIRECT_WEAK_LINK;
        child_id.flag |= flag & id_flag::INDIRECT_WEAK_LINK;
        child_id.tag &= !(tag::EXTERN | tag::INDIRECT);
        child_id.tag |= tag_bits & (tag::EXTERN | tag::INDIRECT);
        child_id.runtime_ensured = true;
    }
}

pub fn id_lib_extern(bmain: &mut Main, index: usize, enforce_fix: bool) {
    if !bmain.ids[index].is_linked() {
        return;
    }
    debug_assert!(idcode_is_linkable(bmain.ids[index].type_code()) || bmain.ids[index].is_packed());
    if bmain.ids[index].tag & tag::INDIRECT != 0 || enforce_fix {
        bmain.ids[index].tag &= !tag::INDIRECT;
        bmain.ids[index].flag &= !id_flag::INDIRECT_WEAK_LINK;
        bmain.ids[index].tag |= tag::EXTERN;
        if let Some(lib) = bmain.ids[index].lib {
            bmain.ids[lib].parent_library = None;
        }
        propagate_status_to_embedded_ids(bmain, index);
    }
}
pub fn id_lib_indirect(bmain: &mut Main, index: usize, enforce_fix: bool) {
    if !bmain.ids[index].is_linked() {
        return;
    }
    if bmain.ids[index].tag & tag::EXTERN != 0 || enforce_fix {
        bmain.ids[index].tag &= !tag::EXTERN;
        bmain.ids[index].tag |= tag::INDIRECT;
        propagate_status_to_embedded_ids(bmain, index);
    }
}
pub fn id_lib_indirect_weak_link(bmain: &mut Main, index: usize) {
    if bmain.ids[index].is_linked() && bmain.ids[index].tag & tag::INDIRECT != 0 {
        bmain.ids[index].flag |= id_flag::INDIRECT_WEAK_LINK;
        propagate_status_to_embedded_ids(bmain, index);
    }
}

pub fn id_us_ensure_real(id: &mut Id) {
    let limit = id.fake_users();
    id.tag |= tag::EXTRAUSER;
    if id.us <= limit {
        id.us = limit + 1;
        id.tag |= tag::EXTRAUSER_SET;
    }
}
pub fn id_us_clear_real(id: &mut Id) {
    if id.tag & tag::EXTRAUSER != 0 {
        if id.tag & tag::EXTRAUSER_SET != 0 {
            id.us -= 1;
            debug_assert!(id.us >= id.fake_users());
        }
        id.tag &= !(tag::EXTRAUSER | tag::EXTRAUSER_SET);
    }
}
pub fn id_us_plus_no_lib(id: &mut Id) {
    if id.tag & tag::EXTRAUSER != 0 && id.tag & tag::EXTRAUSER_SET != 0 {
        debug_assert!(id.us >= 1);
        id.tag &= !tag::EXTRAUSER_SET;
    } else {
        debug_assert!(id.us >= 0);
        id.us += 1;
    }
}
pub fn id_us_plus(bmain: &mut Main, index: usize) {
    id_us_plus_no_lib(&mut bmain.ids[index]);
    id_lib_extern(bmain, index, false);
}
pub fn id_us_min(id: &mut Id) {
    let limit = id.fake_users();
    if id.us <= limit {
        id.us = limit; // underflow logged upstream
    } else {
        id.us -= 1;
    }
    if id.us == limit && id.tag & tag::EXTRAUSER != 0 {
        id_us_ensure_real(id);
    }
}
pub fn id_fake_user_set(bmain: &mut Main, index: usize) {
    if bmain.ids[index].flag & id_flag::FAKEUSER == 0 {
        bmain.ids[index].flag |= id_flag::FAKEUSER;
        id_us_plus(bmain, index);
    }
}
pub fn id_fake_user_clear(id: &mut Id) {
    if id.flag & id_flag::FAKEUSER != 0 {
        id.flag &= !id_flag::FAKEUSER;
        id_us_min(id);
    }
}
pub fn bke_id_newptr_and_tag_clear(bmain: &mut Main, index: usize) {
    let Some(newid) = bmain.ids[index].newid else { return };
    bmain.ids[newid].tag &= !tag::NEW;
    bmain.ids[index].newid = None;
    if let Some(key) = bmain.ids[index].shape_key {
        bke_id_newptr_and_tag_clear(bmain, key);
    }
    for child in bmain.ids[index].embedded.clone() {
        bke_id_newptr_and_tag_clear(bmain, child);
    }
}
pub fn id_lib_set(bmain: &mut Main, index: usize, lib: Option<usize>) {
    bmain.ids[index].lib = lib;
    for child in bmain.ids[index].embedded.clone() {
        bmain.ids[child].lib = lib;
    }
}

/// Clear library-owned data from an ID (used when unlinking a library).
pub fn bke_lib_id_clear_library_data(bmain: &mut Main, index: usize, _flags: i32) {
    // Users of this ID that are themselves linked keep their counts; the
    // ID becomes a missing placeholder upstream.  Record that state.
    bmain.ids[index].tag |= tag::MISSING;
    bmain.ids[index].has_properties = false;
    bmain.ids[index].has_animdata = false;
    bmain.ids[index].has_asset_data = false;
    bmain.ids[index].has_override_library = false;
}

/// Rewrite relative library paths when an ID moves between libraries.
/// Returns the (possibly adjusted) filepath for its library.
pub fn lib_id_library_local_paths(
    bmain: &Main,
    lib_to: Option<usize>,
    lib_from: Option<usize>,
    index: usize,
) -> String {
    let _ = index;
    match (lib_to, lib_from) {
        (Some(to), _) => bmain.ids[to].filepath.clone(),
        (None, Some(from)) => bmain.ids[from].filepath.clone(),
        _ => bmain.filepath.clone(),
    }
}

// ---------------------------------------------------------------------------
// Make local / expand local

fn make_local_one(bmain: &mut Main, index: usize, flags: i32) {
    if flags & make_local_flag::ASSET_DATA_CLEAR != 0 {
        bmain.ids[index].has_asset_data = false;
    }
    if flags & make_local_flag::LIBOVERRIDE_CLEAR != 0 {
        bmain.ids[index].has_override_library = false;
        bmain.ids[index].flag &= !id_flag::LIB_OVERRIDE_REAL;
    }
    if bmain.ids[index].is_packed() && flags & make_local_flag::LINKEDPACKED_KEEP != 0 {
        return;
    }
    id_lib_set(bmain, index, None);
    bmain.ids[index].tag &= !(tag::EXTERN | tag::INDIRECT | tag::MISSING);
    bmain.ids[index].flag &= !id_flag::INDIRECT_WEAK_LINK;
    if let Some(key) = bmain.ids[index].shape_key {
        make_local_one(bmain, key, flags);
    }
}

/// Make an ID (and, with INDIRECT/FULL_LIBRARY, what it references) local.
/// Returns false when there was nothing to do.
pub fn bke_lib_id_make_local(bmain: &mut Main, index: usize, flags: i32) -> bool {
    if !bmain.ids[index].is_linked() && flags & make_local_flag::FORCE_LOCAL == 0 {
        return false;
    }
    let lib = bmain.ids[index].lib;
    if flags & make_local_flag::FULL_LIBRARY != 0 {
        if let Some(lib) = lib {
            let members: Vec<usize> = bmain
                .ids
                .iter()
                .enumerate()
                .filter(|(_, id)| id.lib == Some(lib))
                .map(|(i, _)| i)
                .collect();
            for member in members {
                make_local_one(bmain, member, flags);
            }
            return true;
        }
    }
    make_local_one(bmain, index, flags);
    if flags & (make_local_flag::INDIRECT | make_local_flag::FULL_LIBRARY) != 0 {
        let mut visited = HashSet::new();
        let mut stack = bmain.ids[index].uses.clone();
        while let Some(used) = stack.pop() {
            if !visited.insert(used) {
                continue;
            }
            if bmain.ids[used].is_linked() {
                make_local_one(bmain, used, flags);
                stack.extend(bmain.ids[used].uses.iter().copied());
            }
        }
    }
    // Re-sort into the local group.
    let name = bmain.ids[index].display_name().to_string();
    bke_id_new_name_validate(bmain, index, Some(&name), IdNewNameMode::RenameExistingNever, true);
    true
}
pub fn bke_lib_id_make_local_generic(bmain: &mut Main, index: usize, flags: i32) {
    bke_lib_id_make_local(bmain, index, flags);
}
/// Action-specific make-local entry point (generic path upstream too).
pub fn bke_lib_id_make_local_generic_action_define(
    bmain: &mut Main,
    index: usize,
    flags: i32,
) {
    bke_lib_id_make_local(bmain, index, flags);
}

/// Expand: replace linked references with fresh local copies, recursively.
pub fn bke_lib_id_expand_local(bmain: &mut Main, index: usize, flags: i32) {
    let mut copies: HashMap<usize, usize> = HashMap::new();
    fn expand(
        bmain: &mut Main,
        index: usize,
        flags: i32,
        copies: &mut HashMap<usize, usize>,
        depth: usize,
    ) {
        if depth > 64 {
            return;
        }
        let uses = bmain.ids[index].uses.clone();
        let mut new_uses = Vec::with_capacity(uses.len());
        for used in uses {
            if bmain.ids[used].is_linked() {
                let copy = *copies.entry(used).or_insert_with(|| {
                    // Placeholder replaced below; avoids borrow across push.
                    usize::MAX
                });
                let copy = if copy == usize::MAX {
                    let copied = bke_id_copy(bmain, used).expect("copyable ID");
                    make_local_one(bmain, copied, flags);
                    copies.insert(used, copied);
                    copied
                } else {
                    copy
                };
                expand(bmain, copy, flags, copies, depth + 1);
                new_uses.push(copy);
            } else {
                new_uses.push(used);
            }
        }
        bmain.ids[index].uses = new_uses;
    }
    expand(bmain, index, flags, &mut copies, 0);
}
pub fn lib_id_copy_ensure_local(
    bmain: &mut Main,
    old_index: usize,
    new_index: usize,
    flags: i32,
) {
    if bmain.ids[old_index].is_packed() && flags & make_local_flag::LINKEDPACKED_KEEP != 0 {
        return;
    }
    make_local_one(bmain, new_index, flags);
}

/// Make every ID from `lib` local, then the library itself can be dropped.
pub fn bke_library_make_local(bmain: &mut Main, lib: usize, flags: i32) {
    let members: Vec<usize> = bmain
        .ids
        .iter()
        .enumerate()
        .filter(|(_, id)| id.lib == Some(lib))
        .map(|(i, _)| i)
        .collect();
    for member in members {
        bke_lib_id_make_local(bmain, member, flags | make_local_flag::INDIRECT);
    }
}

// ---------------------------------------------------------------------------
// Copying

pub fn bke_id_copy_is_allowed(id: &Id) -> bool {
    !matches!(&id.type_code(), b"LI" | b"SR" | b"WM" | b"WS")
}

/// Copy an ID into the same library (or `owner_library`), honouring flags.
pub fn bke_id_copy_in_lib(
    bmain: &mut Main,
    owner_library: Option<Option<usize>>,
    index: usize,
    _new_owner: Option<usize>,
    flag: i32,
) -> Option<usize> {
    if !bke_id_copy_is_allowed(&bmain.ids[index]) {
        return None;
    }
    let mut copy = bmain.ids[index].clone();
    if let Some(lib) = owner_library {
        copy.lib = lib;
    }
    copy.us = 0;
    copy.tag &= !(tag::EXTERN | tag::INDIRECT | tag::EXTRAUSER | tag::EXTRAUSER_SET);
    if copy.is_linked() {
        copy.tag |= tag::INDIRECT;
    }
    if flag & create_flag::NO_MAIN != 0 {
        copy.tag |= tag::NO_MAIN;
        copy.in_main = false;
    }
    if flag & create_flag::NO_USER_REFCOUNT != 0 {
        copy.tag |= tag::NO_USER_REFCOUNT;
    }
    if flag & create_flag::COPY_SET_COPIED_ON_WRITE != 0 {
        copy.tag |= tag::COPIED_ON_EVAL;
    }
    if flag & create_flag::COPY_NO_PREVIEW != 0 {
        copy.has_preview = false;
    }
    if flag & create_flag::COPY_NO_ANIMDATA != 0 {
        copy.has_animdata = false;
    }
    if flag & create_flag::COPY_NO_LIB_OVERRIDE != 0 {
        copy.has_override_library = false;
        copy.flag &= !id_flag::LIB_OVERRIDE_REAL;
    }
    copy.session_uid = 0;
    bke_lib_libblock_session_uid_ensure(bmain, &mut copy);
    // Referenced IDs gain a user unless refcounting is disabled.
    let uses = copy.uses.clone();
    let new_index = bmain.add(copy);
    if flag & create_flag::COPY_ID_NEW_SET != 0 {
        bmain.ids[index].newid = Some(new_index);
        bmain.ids[new_index].tag |= tag::NEW;
    }
    if flag & (create_flag::NO_USER_REFCOUNT | create_flag::NO_MAIN) == 0 {
        for used in uses {
            id_us_plus_no_lib(&mut bmain.ids[used]);
        }
    }
    // Unique name within type+library, sorted into place (may move it).
    let name = bmain.ids[new_index].display_name().to_string();
    let uid = bmain.ids[new_index].session_uid;
    bke_id_new_name_validate(
        bmain,
        new_index,
        Some(&name),
        IdNewNameMode::RenameExistingNever,
        true,
    );
    bmain.ids.iter().position(|id| id.session_uid == uid && uid != 0).or(Some(new_index))
}
pub fn bke_id_copy_ex(bmain: &mut Main, index: usize, flag: i32) -> Option<usize> {
    bke_id_copy_in_lib(bmain, None, index, None, flag)
}
pub fn bke_id_copy(bmain: &mut Main, index: usize) -> Option<usize> {
    bke_id_copy_ex(bmain, index, create_flag::COPY_DEFAULT)
}
pub fn bke_id_copy_for_duplicate(
    bmain: &mut Main,
    index: usize,
    _duplicate_flags: i32,
) -> Option<usize> {
    let copy = bke_id_copy(bmain, index)?;
    if bmain.ids[index].is_linked() {
        make_local_one(bmain, copy, 0);
    }
    Some(copy)
}
pub fn bke_id_copy_for_use_in_bmain(bmain: &mut Main, index: usize) -> Option<usize> {
    let copy = bke_id_copy(bmain, index)?;
    make_local_one(bmain, copy, 0);
    Some(copy)
}
pub fn bke_id_move_to_same_lib(bmain: &mut Main, index: usize, owner: usize) {
    debug_assert!(!bmain.ids[index].is_linked());
    let lib = bmain.ids[owner].lib;
    id_lib_set(bmain, index, lib);
    if lib.is_some() {
        bmain.ids[index].tag |= tag::INDIRECT;
    }
}

/// Swap two IDs' identities in Main: names, libraries, counts and all
/// recorded references are exchanged.
pub fn bke_lib_id_swap(bmain: &mut Main, a: usize, b: usize) {
    if a == b {
        return;
    }
    for id in &mut bmain.ids {
        for used in &mut id.uses {
            if *used == a {
                *used = b;
            } else if *used == b {
                *used = a;
            }
        }
    }
    let (name_a, lib_a, us_a) = {
        let id = &bmain.ids[a];
        (id.name.clone(), id.lib, id.us)
    };
    let (name_b, lib_b, us_b) = {
        let id = &bmain.ids[b];
        (id.name.clone(), id.lib, id.us)
    };
    bmain.ids[a].name = name_b;
    bmain.ids[a].lib = lib_b;
    bmain.ids[a].us = us_b;
    bmain.ids[b].name = name_a;
    bmain.ids[b].lib = lib_a;
    bmain.ids[b].us = us_a;
}
pub fn bke_lib_id_swap_full(bmain: &mut Main, a: usize, b: usize) {
    bke_lib_id_swap(bmain, a, b);
}

/// Ensure single user: copy when shared, return the (possibly new) index.
pub fn id_single_user(bmain: &mut Main, index: usize) -> usize {
    if bmain.ids[index].real_users() > 1 {
        if let Some(copy) = bke_id_copy(bmain, index) {
            return copy;
        }
    }
    index
}

// ---------------------------------------------------------------------------
// Main list management, tags, flags

pub fn bke_libblock_management_main_add(bmain: &mut Main, index: usize) {
    bmain.ids[index].in_main = true;
    bmain.ids[index].tag &= !tag::NO_MAIN;
    let name = bmain.ids[index].display_name().to_string();
    bke_id_new_name_validate(bmain, index, Some(&name), IdNewNameMode::RenameExistingNever, true);
}
pub fn bke_libblock_management_main_remove(bmain: &mut Main, index: usize) {
    bmain.ids[index].in_main = false;
    bmain.ids[index].tag |= tag::NO_MAIN;
}
pub fn bke_libblock_management_usercounts_set(bmain: &mut Main, index: usize) {
    for used in bmain.ids[index].uses.clone() {
        id_us_plus_no_lib(&mut bmain.ids[used]);
    }
}
pub fn bke_libblock_management_usercounts_clear(bmain: &mut Main, index: usize) {
    for used in bmain.ids[index].uses.clone() {
        id_us_min(&mut bmain.ids[used]);
    }
}
pub fn bke_main_id_tag_listbase(bmain: &mut Main, type_code: [u8; 2], tag_bit: i32, value: bool) {
    for id in &mut bmain.ids {
        if id.in_main && id.type_code() == type_code {
            if value {
                id.tag |= tag_bit;
            } else {
                id.tag &= !tag_bit;
            }
        }
    }
}
pub fn bke_main_id_tag_idcode(bmain: &mut Main, type_code: [u8; 2], tag_bit: i32, value: bool) {
    bke_main_id_tag_listbase(bmain, type_code, tag_bit, value);
}
pub fn bke_main_id_tag_all(bmain: &mut Main, tag_bit: i32, value: bool) {
    for id in &mut bmain.ids {
        if id.in_main {
            if value {
                id.tag |= tag_bit;
            } else {
                id.tag &= !tag_bit;
            }
        }
    }
}
pub fn bke_main_id_flag_listbase(bmain: &mut Main, type_code: [u8; 2], flag_bit: i16, value: bool) {
    for id in &mut bmain.ids {
        if id.in_main && id.type_code() == type_code {
            if value {
                id.flag |= flag_bit;
            } else {
                id.flag &= !flag_bit;
            }
        }
    }
}
pub fn bke_main_id_flag_all(bmain: &mut Main, flag_bit: i16, value: bool) {
    for id in &mut bmain.ids {
        if id.in_main {
            if value {
                id.flag |= flag_bit;
            } else {
                id.flag &= !flag_bit;
            }
        }
    }
}
pub fn bke_main_id_repair_duplicate_names_listbase(bmain: &mut Main, type_code: [u8; 2]) {
    let indices: Vec<usize> = bmain
        .ids
        .iter()
        .enumerate()
        .filter(|(_, id)| id.in_main && id.type_code() == type_code)
        .map(|(i, _)| i)
        .collect();
    for index in indices {
        let name = bmain.ids[index].display_name().to_string();
        bke_id_new_name_validate(
            bmain,
            index,
            Some(&name),
            IdNewNameMode::RenameExistingNever,
            true,
        );
    }
}
/// Recompute extern/indirect status of linked IDs from who uses them.
pub fn bke_main_lib_objects_recalc_all(bmain: &mut Main) {
    bke_main_id_indirect_linked_update(bmain, None);
}
pub fn bke_libblock_runtime_ensure(id: &mut Id) {
    id.runtime_ensured = true;
}
pub fn bke_libblock_link_placeholder_clear_data(id: &mut Id, _is_undo: bool) {
    id.tag &= !tag::MISSING;
    id.uses.clear();
}
pub fn bke_libblock_owner_bmain_set(id: &mut Id, in_main: bool) {
    id.in_main = in_main;
    id.runtime_ensured = true;
}

// ---------------------------------------------------------------------------
// Allocation and lookup

pub fn bke_libblock_get_alloc_info(type_code: [u8; 2]) -> Option<(usize, &'static str)> {
    // Representative struct sizes; exact DNA sizes belong to idtype data.
    let (size, name) = match &type_code {
        b"OB" => (1024, "Object"), b"ME" => (512, "Mesh"), b"SC" => (2048, "Scene"),
        b"GR" => (256, "Collection"), b"LI" => (512, "Library"), b"MA" => (1024, "Material"),
        b"CA" => (512, "Camera"), b"LA" => (512, "Light"), b"WO" => (512, "World"),
        b"NT" => (512, "NodeTree"), b"AC" => (512, "Action"), b"KE" => (256, "Key"),
        _ => return None,
    };
    Some((size, name))
}
pub fn bke_libblock_alloc_notest(type_code: [u8; 2]) -> Option<Id> {
    let (_, name) = bke_libblock_get_alloc_info(type_code)?;
    let prefix = std::str::from_utf8(&type_code).ok()?;
    Some(Id::new(&format!("{prefix}{name}")))
}
pub fn bke_lib_libblock_session_uid_ensure(bmain: &mut Main, id: &mut Id) {
    if id.session_uid == 0 {
        bmain.session_uid_counter += 1;
        id.session_uid = bmain.session_uid_counter;
    }
}
pub fn bke_lib_libblock_session_uid_renew(bmain: &mut Main, index: usize) {
    bmain.session_uid_counter += 1;
    bmain.ids[index].session_uid = bmain.session_uid_counter;
}
pub fn bke_libblock_alloc_in_lib(
    bmain: &mut Main,
    owner_library: Option<usize>,
    type_code: [u8; 2],
    name: &str,
    flag: i32,
) -> Option<usize> {
    debug_assert!(flag & create_flag::NO_ALLOCATE == 0);
    let mut id = bke_libblock_alloc_notest(type_code)?;
    bke_libblock_runtime_ensure(&mut id);
    if flag & create_flag::NO_MAIN != 0 {
        id.tag |= tag::NO_MAIN;
        id.in_main = false;
    }
    if flag & create_flag::NO_USER_REFCOUNT != 0 {
        id.tag |= tag::NO_USER_REFCOUNT;
    }
    if flag & create_flag::LOCAL != 0 {
        id.tag |= tag::LOCALIZED;
    }
    id.lib = owner_library;
    if id.is_linked() {
        id.tag |= tag::INDIRECT;
    }
    let prefix = std::str::from_utf8(&type_code).ok()?.to_string();
    id.name = format!("{prefix}{}", if name.is_empty() { idcode_to_name(type_code) } else { name });
    bke_lib_libblock_session_uid_ensure(bmain, &mut id);
    let index = bmain.add(id);
    if flag & create_flag::NO_MAIN == 0 {
        let display = bmain.ids[index].display_name().to_string();
        let uid = bmain.ids[index].session_uid;
        bke_id_new_name_validate(
            bmain,
            index,
            Some(&display),
            IdNewNameMode::RenameExistingNever,
            true,
        );
        return bmain
            .ids
            .iter()
            .position(|id| id.session_uid == uid && uid != 0)
            .or(Some(index));
    }
    Some(index)
}
pub fn bke_libblock_alloc(
    bmain: &mut Main,
    type_code: [u8; 2],
    name: &str,
    flag: i32,
) -> Option<usize> {
    bke_libblock_alloc_in_lib(bmain, None, type_code, name, flag)
}
pub fn bke_libblock_init_empty(id: &mut Id) {
    let name = id.name.clone();
    *id = Id::new(&name);
    id.runtime_ensured = true;
}
pub fn bke_libblock_runtime_reset_remapping_status(id: &mut Id) {
    id.newid = None;
    id.tag &= !tag::NEW;
}
pub fn bke_id_new_in_lib(
    bmain: &mut Main,
    owner_library: Option<usize>,
    type_code: [u8; 2],
    name: &str,
) -> Option<usize> {
    bke_libblock_alloc_in_lib(bmain, owner_library, type_code, name, 0)
}
pub fn bke_id_new(bmain: &mut Main, type_code: [u8; 2], name: &str) -> Option<usize> {
    bke_id_new_in_lib(bmain, None, type_code, name)
}
pub fn bke_id_new_nomain(
    bmain: &mut Main,
    type_code: [u8; 2],
    name: &str,
) -> Option<usize> {
    bke_libblock_alloc_in_lib(bmain, None, type_code, name, create_flag::CREATE_LOCALIZE)
}
pub fn bke_libblock_copy_in_lib(
    bmain: &mut Main,
    owner_library: Option<Option<usize>>,
    index: usize,
    flag: i32,
) -> Option<usize> {
    bke_id_copy_in_lib(bmain, owner_library, index, None, flag)
}
pub fn bke_libblock_copy_ex(bmain: &mut Main, index: usize, flag: i32) -> Option<usize> {
    bke_id_copy_ex(bmain, index, flag)
}
pub fn bke_libblock_copy(bmain: &mut Main, index: usize) -> Option<usize> {
    bke_id_copy(bmain, index)
}
pub fn bke_libblock_find_name(
    bmain: &Main,
    type_code: [u8; 2],
    name: &str,
    lib: Option<usize>,
) -> Option<usize> {
    bmain.ids.iter().position(|id| {
        id.in_main && id.type_code() == type_code && id.display_name() == name && id.lib == lib
    })
}
pub fn bke_libblock_find_session_uid(
    bmain: &Main,
    type_code: Option<[u8; 2]>,
    session_uid: u32,
) -> Option<usize> {
    bmain.ids.iter().position(|id| {
        id.session_uid == session_uid
            && type_code.map(|t| id.type_code() == t).unwrap_or(true)
    })
}
pub fn bke_libblock_find_name_and_library(
    bmain: &Main,
    type_code: [u8; 2],
    name: &str,
    lib_name: Option<&str>,
) -> Option<usize> {
    let lib = match lib_name {
        Some(lib_name) => Some(bke_libblock_find_name(bmain, *b"LI", lib_name, None)?),
        None => None,
    };
    bke_libblock_find_name(bmain, type_code, name, lib)
}
pub fn bke_libblock_find_name_and_library_filepath(
    bmain: &Main,
    type_code: [u8; 2],
    name: &str,
    filepath: Option<&str>,
) -> Option<usize> {
    let lib = match filepath {
        Some(path) => Some(
            bmain.ids.iter().position(|id| &id.type_code() == b"LI" && id.filepath == path)?,
        ),
        None => None,
    };
    bke_libblock_find_name(bmain, type_code, name, lib)
}

// ---------------------------------------------------------------------------
// Sorting and naming

/// Insert `index` alphabetically (case-insensitive) within its
/// type+library group, preserving other groups' relative order.
pub fn id_sort_by_name(bmain: &mut Main, index: usize, _hint: Option<usize>) {
    let id = bmain.ids.remove(index);
    let (type_code, lib, name) = (id.type_code(), id.lib, id.name.to_lowercase());
    // Find group span.
    let group: Vec<usize> = bmain
        .ids
        .iter()
        .enumerate()
        .filter(|(_, other)| other.type_code() == type_code && other.lib == lib)
        .map(|(i, _)| i)
        .collect();
    let insert_at = if group.is_empty() {
        // Local IDs go before linked ones of the same type; otherwise append
        // after the last ID of this type.
        bmain
            .ids
            .iter()
            .rposition(|other| other.type_code() == type_code)
            .map(|i| i + 1)
            .unwrap_or(bmain.ids.len())
    } else {
        let mut at = group[group.len() - 1] + 1;
        for &i in &group {
            if bmain.ids[i].name.to_lowercase() > name {
                at = i;
                break;
            }
        }
        at
    };
    bmain.ids.insert(insert_at, id);
    // Arena indices changed: remap recorded references.  Build old->new by
    // tracking identity through session uids is unreliable for duplicates,
    // so instead references were indices into the pre-sort arena; rebuild
    // the permutation explicitly.
    // (The remove/insert above is a single-element move; reconstruct it.)
    // NOTE: references are fixed by `remap_after_move` callers through the
    // permutation returned by the internal helper below.  To keep this
    // function self-contained we recompute: elements between the old and
    // new positions shifted by one.
    let old = index;
    let new = insert_at;
    if old != new {
        let map = |value: usize| -> usize {
            if value == old {
                new
            } else if old < new && value > old && value <= new {
                value - 1
            } else if new < old && value >= new && value < old {
                value + 1
            } else {
                value
            }
        };
        for other in &mut bmain.ids {
            other.uses.iter_mut().for_each(|u| *u = map(*u));
            other.embedded.iter_mut().for_each(|u| *u = map(*u));
            other.lib = other.lib.map(map);
            other.newid = other.newid.map(map);
            other.orig_id = other.orig_id.map(map);
            other.shape_key = other.shape_key.map(map);
            other.owner = other.owner.map(map);
            other.parent_library = other.parent_library.map(map);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdNewNameMode {
    RenameExistingNever = 0,
    RenameExistingAlways = 1,
    RenameExistingSameRoot = 2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdNewNameAction {
    Unchanged = 0,
    UnchangedCollision = 1,
    RenamedNoCollision = 2,
    RenamedCollisionAdjusted = 3,
    RenamedCollisionForced = 4,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdNewNameResult {
    pub action: IdNewNameAction,
    pub other_id: Option<usize>,
}

fn split_name_number(name: &str) -> (String, u32) {
    match name.rsplit_once('.') {
        Some((root, digits))
            if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) =>
        {
            (root.to_string(), digits.parse().unwrap_or(u32::MAX))
        }
        _ => (name.to_string(), 0),
    }
}
fn truncate_display(name: &str) -> String {
    // MAX_ID_NAME includes prefix and NUL.
    let max = MAX_ID_NAME - 3;
    let mut out = String::new();
    for ch in name.chars() {
        if out.len() + ch.len_utf8() > max {
            break;
        }
        out.push(ch);
    }
    out
}
/// First free variant of `name` for ID `index`; returns (name, collided).
fn unique_name(bmain: &Main, index: usize, name: &str) -> (String, bool) {
    let id = &bmain.ids[index];
    let taken = |candidate: &str| {
        bmain.ids.iter().enumerate().any(|(i, other)| {
            if i == index || !other.in_main || other.type_code() != id.type_code() {
                return false;
            }
            if bmain.name_map_global {
                other.display_name() == candidate
            } else {
                other.lib == id.lib && other.display_name() == candidate
            }
        })
    };
    let name = truncate_display(name);
    if !taken(&name) {
        return (name, false);
    }
    // Lowest free numeric suffix wins, starting at 1 (never 0), whatever
    // suffix the requested name carried.
    let (root, _) = split_name_number(&name);
    let mut num = 1u32;
    loop {
        let suffix = format!(".{num:03}");
        let candidate = format!("{root}{suffix}");
        let candidate = if candidate.len() > MAX_ID_NAME - 3 {
            let keep = (MAX_ID_NAME - 3).saturating_sub(suffix.len());
            format!("{}{suffix}", &root[..keep.min(root.len())])
        } else {
            candidate
        };
        if !taken(&candidate) {
            return (candidate, true);
        }
        num += 1;
    }
}
pub fn bke_main_namemap_get_unique_name(
    bmain: &Main,
    index: usize,
    name: &str,
) -> (String, bool) {
    unique_name(bmain, index, name)
}

/// Validate/apply a new display name, resolving collisions per `mode`.
/// Note: sorting may move the ID in the arena; callers should re-find it
/// by session uid if they hold other indices (tests do exactly that).
pub fn bke_id_new_name_validate(
    bmain: &mut Main,
    index: usize,
    newname: Option<&str>,
    mode: IdNewNameMode,
    do_linked_data: bool,
) -> IdNewNameResult {
    if !do_linked_data && bmain.ids[index].is_linked() {
        id_sort_by_name(bmain, index, None);
        return IdNewNameResult { action: IdNewNameAction::Unchanged, other_id: None };
    }
    let mut name = newname
        .map(str::to_string)
        .unwrap_or_else(|| bmain.ids[index].display_name().to_string());
    if name.is_empty() {
        name = idcode_to_name(bmain.ids[index].type_code()).to_string();
    }
    name.retain(|c| !c.is_control());
    let orig_name = name.clone();
    let (unique, collided) = unique_name(bmain, index, &name);

    if collided && mode != IdNewNameMode::RenameExistingNever {
        let (prev_root, _) = split_name_number(bmain.ids[index].display_name());
        let (new_root, _) = split_name_number(&unique);
        let type_code = bmain.ids[index].type_code();
        let lib = bmain.ids[index].lib;
        let other = bmain.ids.iter().position(|other| {
            other.in_main
                && other.type_code() == type_code
                && other.lib == lib
                && other.display_name() == orig_name
        });
        if let Some(other) = other {
            if other != index
                && (mode == IdNewNameMode::RenameExistingAlways || prev_root == new_root)
            {
                let prefix = String::from_utf8_lossy(&type_code).into_owned();
                bmain.ids[other].name = format!("{prefix}{unique}");
                let changed = bmain.ids[index].display_name() != orig_name;
                if changed {
                    bmain.ids[index].name = format!("{prefix}{orig_name}");
                }
                let action = if changed {
                    IdNewNameAction::RenamedCollisionForced
                } else {
                    IdNewNameAction::UnchangedCollision
                };
                return IdNewNameResult { action, other_id: Some(other) };
            }
        }
    }

    let changed = bmain.ids[index].display_name() != unique;
    let action = if changed {
        let prefix = String::from_utf8_lossy(&bmain.ids[index].type_code()).into_owned();
        bmain.ids[index].name = format!("{prefix}{unique}");
        if collided {
            IdNewNameAction::RenamedCollisionAdjusted
        } else {
            IdNewNameAction::RenamedNoCollision
        }
    } else if collided {
        IdNewNameAction::UnchangedCollision
    } else {
        IdNewNameAction::Unchanged
    };
    id_sort_by_name(bmain, index, None);
    IdNewNameResult { action, other_id: None }
}
pub fn bke_libblock_rename(
    bmain: &mut Main,
    index: usize,
    name: &str,
    mode: IdNewNameMode,
) -> IdNewNameResult {
    bke_id_new_name_validate(bmain, index, Some(name), mode, false)
}
pub fn bke_id_rename(
    bmain: &mut Main,
    index: usize,
    name: &str,
    mode: IdNewNameMode,
) -> IdNewNameResult {
    bke_id_new_name_validate(bmain, index, Some(name), mode, false)
}
pub fn bke_main_id_newptr_and_tag_clear(bmain: &mut Main) {
    for index in 0..bmain.ids.len() {
        if bmain.ids[index].in_main {
            bke_id_newptr_and_tag_clear(bmain, index);
        }
    }
}

// ---------------------------------------------------------------------------
// Refcount / indirect recompute

pub fn bke_main_id_refcount_recompute(bmain: &mut Main, do_linked_only: bool) {
    for id in &mut bmain.ids {
        if id.in_main && (!do_linked_only || id.is_linked()) {
            id.us = id.fake_users();
            id.tag &= !tag::EXTRAUSER_SET;
        }
    }
    let uses: Vec<Vec<usize>> = bmain.ids.iter().map(|id| id.uses.clone()).collect();
    for (user, used_list) in uses.iter().enumerate() {
        if !bmain.ids[user].in_main {
            continue;
        }
        for &used in used_list {
            if do_linked_only && !bmain.ids[used].is_linked() {
                continue;
            }
            id_us_plus_no_lib(&mut bmain.ids[used]);
        }
    }
    // Extra-user markers re-assert a real user where required.
    for index in 0..bmain.ids.len() {
        if bmain.ids[index].tag & tag::EXTRAUSER != 0 {
            id_us_ensure_real(&mut bmain.ids[index]);
        }
    }
}

/// Linked IDs used by local IDs are EXTERN, the rest INDIRECT (weak when
/// only used by other linked IDs through weak paths; simplified to
/// indirect).  `local_ids` optionally restricts the direct-user scan.
pub fn bke_main_id_indirect_linked_update(
    bmain: &mut Main,
    local_ids: Option<&[usize]>,
) {
    let mut direct: HashSet<usize> = HashSet::new();
    for (index, id) in bmain.ids.iter().enumerate() {
        if !id.in_main {
            continue;
        }
        let is_local_user = !id.is_linked()
            && local_ids.map(|list| list.contains(&index)).unwrap_or(true);
        if is_local_user {
            direct.extend(id.uses.iter().copied());
        }
    }
    for index in 0..bmain.ids.len() {
        if bmain.ids[index].is_linked() && bmain.ids[index].in_main {
            if direct.contains(&index) {
                id_lib_extern(bmain, index, true);
            } else {
                id_lib_indirect(bmain, index, true);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Names, queries, order, blend records

pub fn bke_id_full_name_get(bmain: &Main, index: usize, separator: char) -> String {
    let id = &bmain.ids[index];
    match id.lib {
        Some(lib) => format!(
            "{}{}[{}]",
            id.display_name(),
            if separator == '\0' { ' ' } else { separator },
            bmain.ids[lib].display_name()
        ),
        None => id.display_name().to_string(),
    }
}
pub fn bke_id_full_name_ui_prefix_get(
    bmain: &Main,
    index: usize,
    add_lib_hint: bool,
    separator: char,
) -> (String, usize) {
    let id = &bmain.ids[index];
    let mut prefix = String::new();
    if add_lib_hint {
        prefix.push(if id.is_linked() {
            if id.tag & tag::MISSING != 0 { 'M' } else { 'L' }
        } else if id.is_override_library() {
            'O'
        } else {
            ' '
        });
    }
    prefix.push(if id.flag & id_flag::FAKEUSER != 0 {
        'F'
    } else if id.us == 0 {
        '0'
    } else {
        ' '
    });
    prefix.push(' ');
    let len = prefix.len();
    (format!("{prefix}{}", bke_id_full_name_get(bmain, index, separator)), len)
}
pub fn bke_id_to_unique_string_key(bmain: &Main, index: usize) -> String {
    let id = &bmain.ids[index];
    match id.lib {
        None => id.name.clone(),
        Some(lib) => {
            let lib_name = &bmain.ids[lib].name;
            let marker = (bmain.ids[lib].display_name().len() + 32) as u8 as char;
            format!("{marker}{lib_name}{}", id.name)
        }
    }
}
pub fn bke_id_tag_set_atomic(id: &mut Id, tag_bit: i32) {
    id.tag |= tag_bit;
}
pub fn bke_id_tag_clear_atomic(id: &mut Id, tag_bit: i32) {
    id.tag &= !tag_bit;
}
pub fn bke_id_is_in_main(bmain: &Main, index: Option<usize>) -> bool {
    match index {
        None => true,
        Some(i) => bmain.ids.get(i).map(|id| id.in_main).unwrap_or(false),
    }
}
pub fn bke_id_can_be_asset(id: &Id) -> bool {
    id.is_editable() && !id.is_override_library() && idcode_is_linkable(id.type_code())
}
pub fn bke_id_owner_get(bmain: &Main, index: usize) -> Option<usize> {
    if let Some(owner) = bmain.ids[index].owner {
        return Some(owner);
    }
    bmain.ids.iter().position(|id| id.embedded.contains(&index))
}
pub fn bke_id_is_editable(_bmain: &Main, id: &Id) -> bool {
    id.is_editable()
}
pub fn bke_id_can_use_id(id_from: &Id, id_to: &Id) -> bool {
    if id_from.is_linked() && !id_to.is_linked() {
        return false;
    }
    if id_from.tag & tag::NO_MAIN == 0 && id_to.tag & tag::NO_MAIN != 0 {
        return false;
    }
    true
}

/// Ordered list for UI (workspaces by `order`, others by name); renumbers.
pub fn bke_id_ordered_list(bmain: &mut Main, type_code: [u8; 2]) -> Vec<usize> {
    let mut indices: Vec<usize> = bmain
        .ids
        .iter()
        .enumerate()
        .filter(|(_, id)| id.in_main && id.type_code() == type_code)
        .map(|(i, _)| i)
        .collect();
    indices.sort_by(|&a, &b| {
        bmain.ids[a]
            .order
            .cmp(&bmain.ids[b].order)
            .then_with(|| bmain.ids[a].name.cmp(&bmain.ids[b].name))
    });
    for (position, &index) in indices.iter().enumerate() {
        bmain.ids[index].order = position as i32;
    }
    indices
}
pub fn bke_id_reorder(
    bmain: &mut Main,
    type_code: [u8; 2],
    index: usize,
    relative: Option<usize>,
    after: bool,
) {
    let count = bmain.ids.iter().filter(|id| id.type_code() == type_code).count() as i32;
    let relative_order = relative.map(|r| bmain.ids[r].order).unwrap_or(if after { count } else { 0 });
    for id in &mut bmain.ids {
        if id.type_code() != type_code {
            continue;
        }
        if after && id.order > relative_order {
            id.order += 1;
        }
        if !after && id.order < relative_order {
            id.order -= 1;
        }
    }
    bmain.ids[index].order = if after { relative_order + 1 } else { relative_order - 1 };
    bke_id_ordered_list(bmain, type_code);
}
pub fn bke_id_blend_write(id: &Id) -> Vec<String> {
    vec![format!(
        "id\t{}\t{}\t{}\t{}",
        id.name,
        id.us,
        id.flag,
        id.lib.map(|l| l.to_string()).unwrap_or_else(|| "-".to_string())
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn user_counting_extra_and_fake() {
        let mut id = Id::new("OBCube");
        id_us_ensure_real(&mut id);
        assert_eq!(id.us, 1);
        id_us_plus_no_lib(&mut id); // absorbs extra user
        assert_eq!(id.us, 1);
        id_us_min(&mut id);
        assert_eq!(id.us, 1); // extra user re-asserted
        id_us_clear_real(&mut id);
        assert_eq!(id.us, 0);

        let mut bmain = Main::default();
        let index = bmain.add(Id::new("MECube"));
        id_fake_user_set(&mut bmain, index);
        assert_eq!(bmain.ids[index].us, 1);
        id_fake_user_clear(&mut bmain.ids[index]);
        assert_eq!(bmain.ids[index].us, 0);
    }
    #[test]
    fn copy_uniquifies_and_counts_uses() {
        let mut bmain = Main::default();
        let mesh = bke_id_new(&mut bmain, *b"ME", "Cube").unwrap();
        let object = bke_id_new(&mut bmain, *b"OB", "Cube").unwrap();
        // Find current indices by name (sorting may have moved them).
        let mesh = bke_libblock_find_name(&bmain, *b"ME", "Cube", None).unwrap_or(mesh);
        let object = bke_libblock_find_name(&bmain, *b"OB", "Cube", None).unwrap_or(object);
        bmain.ids[object].uses = vec![mesh];
        bmain.ids[mesh].us = 1;
        let copy = bke_id_copy(&mut bmain, object).unwrap();
        assert_eq!(bmain.ids[copy].display_name(), "Cube.001");
        let mesh = bke_libblock_find_name(&bmain, *b"ME", "Cube", None).unwrap();
        assert_eq!(bmain.ids[mesh].us, 2);
    }
    #[test]
    fn rename_collision_modes() {
        let mut bmain = Main::default();
        bke_id_new(&mut bmain, *b"OB", "OB_A");
        bke_id_new(&mut bmain, *b"OB", "OB_B");
        let b = bke_libblock_find_name(&bmain, *b"OB", "OB_B", None).unwrap();
        let result = bke_id_rename(&mut bmain, b, "OB_A", IdNewNameMode::RenameExistingNever);
        assert_eq!(result.action, IdNewNameAction::RenamedCollisionAdjusted);
        assert!(bke_libblock_find_name(&bmain, *b"OB", "OB_A.001", None).is_some());
    }
    #[test]
    fn refcount_recompute_and_indirect() {
        let mut bmain = Main::default();
        let mut lib = Id::new("LIlibrary");
        lib.filepath = "//lib.blend".into();
        let lib = bmain.add(lib);
        let mut mesh = Id::new("MECube");
        mesh.lib = Some(lib);
        mesh.tag = tag::INDIRECT;
        let mesh = bmain.add(mesh);
        let mut object = Id::new("OBCube");
        object.uses = vec![mesh];
        bmain.add(object);
        bke_main_id_refcount_recompute(&mut bmain, false);
        assert_eq!(bmain.ids[mesh].us, 1);
        bke_main_id_indirect_linked_update(&mut bmain, None);
        assert_ne!(bmain.ids[mesh].tag & tag::EXTERN, 0);
        assert_eq!(bke_id_full_name_get(&bmain, mesh, ' '), "Cube [library]");
    }
}
