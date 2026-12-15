// Rust port of upstream Blender file `source/blender/blenkernel/BKE_lib_id.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// ID data-block management: allocation, naming, user counts, copy/free/delete, tagging and library linking state.
// Omissions: Main listbases and per-type copy/free callbacks; IDs are records in a local Main with name/library/user/tag state.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_lib_id.hh";
pub const ORIGINAL_LINES: u32 = 1135;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub const MAIN_ID_SESSION_UID_UNSET: u32 = 0;
pub const MAX_ID_FULL_NAME: usize = 256 + 256 + 3 + 1;
pub const ID_TAG_EXTERN: i32 = 1 << 0;
pub const ID_TAG_INDIRECT: i32 = 1 << 1;
pub const ID_TAG_MISSING: i32 = 1 << 3;
pub const ID_TAG_NEW: i32 = 1 << 12;
pub const ID_TAG_DOIT: i32 = 1 << 30;
pub const ID_FLAG_FAKEUSER: i32 = 1 << 9;
pub const LIB_ID_CREATE_NO_USER_REFCOUNT: i32 = 1 << 0;
pub const LIB_ID_CREATE_NO_MAIN: i32 = 1 << 1;
pub const LIB_ID_COPY_NO_PREVIEW: i32 = 1 << 0;
pub const LIB_ID_COPY_NO_ANIMDATA: i32 = 1 << 1;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdRuntimeRemap {
    pub new_id_name: Option<String>,
    pub status: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdRuntime {
    pub session_uid: u32,
    pub remap: IdRuntimeRemap,
    pub owner_main_name: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Id {
    pub name: String,
    pub id_code: i16,
    pub library: Option<String>,
    pub user_count: i32,
    pub fake_user: bool,
    pub tag: i32,
    pub flag: i32,
    pub runtime: IdRuntime,
    pub properties: HashMap<String, String>,
}
impl Id {
    pub fn is_linked(&self) -> bool { self.library.is_some() }
    pub fn has_fake_user(&self) -> bool { self.fake_user || self.flag & ID_FLAG_FAKEUSER != 0 }
    pub fn is_tagged(&self) -> bool { self.tag & ID_TAG_DOIT != 0 }
}
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub name: String,
    pub ids: Vec<Id>,
    next_session_uid: u32,
}
impl Main {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ids: Vec::new(), next_session_uid: 1 }
    }
    pub fn find(&self, name: &str) -> Option<&Id> { self.ids.iter().find(|id| id.name == name) }
    pub fn find_mut(&mut self, name: &str) -> Option<&mut Id> {
        self.ids.iter_mut().find(|id| id.name == name)
    }
}

pub fn bke_libblock_get_alloc_info(id_code: i16) -> (usize, &'static str) {
    match id_code {
        x if x == make_id2(b'O', b'B') => (1024, "Object"),
        x if x == make_id2(b'M', b'E') => (2048, "Mesh"),
        x if x == make_id2(b'S', b'C') => (4096, "Scene"),
        _ => (512, "ID"),
    }
}
pub const fn make_id2(c: u8, d: u8) -> i16 { ((d as i16) << 8) | c as i16 }

/// Unique name within a type: `Name`, `Name.001`, ...
pub fn unique_name(main: &Main, id_code: i16, desired: &str) -> String {
    let taken = |name: &str| main.ids.iter()
        .any(|id| id.id_code == id_code && id.name == name);
    if !taken(desired) { return desired.to_string(); }
    for i in 1..1000 {
        let candidate = format!("{desired}.{i:03}");
        if !taken(&candidate) { return candidate; }
    }
    format!("{desired}.999")
}
pub fn bke_libblock_alloc(main: &mut Main, id_code: i16, name: &str, _flag: i32) -> String {
    let unique = unique_name(main, id_code, name);
    let session_uid = main.next_session_uid;
    main.next_session_uid += 1;
    main.ids.push(Id { name: unique.clone(), id_code,
        runtime: IdRuntime { session_uid, ..IdRuntime::default() }, ..Id::default() });
    unique
}
pub fn bke_id_new(main: &mut Main, id_code: i16, name: &str) -> String {
    bke_libblock_alloc(main, id_code, name, 0)
}
pub fn bke_id_new_nomain(id_code: i16, name: &str) -> Id {
    Id { name: name.to_string(), id_code, tag: ID_TAG_NEW, ..Id::default() }
}
pub fn bke_libblock_init_empty(id: &mut Id) {
    let name = id.name.clone();
    let code = id.id_code;
    *id = Id { name, id_code: code, ..Id::default() };
}
pub fn bke_libblock_runtime_ensure(id: &mut Id, session_uid: u32) {
    if id.runtime.session_uid == MAIN_ID_SESSION_UID_UNSET {
        id.runtime.session_uid = session_uid;
    }
}
pub fn bke_lib_libblock_session_uid_ensure(main: &mut Main, name: &str) -> u32 {
    let Some(index) = main.ids.iter().position(|id| id.name == name) else {
        return MAIN_ID_SESSION_UID_UNSET;
    };
    if main.ids[index].runtime.session_uid == MAIN_ID_SESSION_UID_UNSET {
        main.ids[index].runtime.session_uid = main.next_session_uid;
        main.next_session_uid += 1;
    }
    main.ids[index].runtime.session_uid
}
pub fn bke_lib_libblock_session_uid_renew(main: &mut Main, name: &str) {
    let next = main.next_session_uid;
    main.next_session_uid += 1;
    if let Some(id) = main.find_mut(name) { id.runtime.session_uid = next; }
}
pub fn bke_libblock_owner_bmain_set(id: &mut Id, main_name: Option<String>) {
    id.runtime.owner_main_name = main_name;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdNewNameMode { Always, OnlyIfNeeded }
#[derive(Clone, Debug, PartialEq)]
pub struct IdNewNameResult {
    pub new_name: String,
    pub was_renamed: bool,
}
pub fn bke_libblock_rename(main: &mut Main, old_name: &str, new_name: &str) -> IdNewNameResult {
    let Some(index) = main.ids.iter().position(|id| id.name == old_name) else {
        return IdNewNameResult { new_name: new_name.to_string(), was_renamed: false };
    };
    let code = main.ids[index].id_code;
    let mut probe = Main { ids: main.ids.iter().enumerate()
        .filter(|(i, _)| *i != index).map(|(_, id)| id.clone()).collect(),
        ..Main::default() };
    probe.next_session_uid = main.next_session_uid;
    let unique = unique_name(&probe, code, new_name);
    // Upstream `BKE_id_new_name_validate`: the generated unique name may
    // end up being the ID's current name (UNCHANGED_COLLISION), which is
    // not a rename.
    let renamed = unique != main.ids[index].name;
    main.ids[index].name = unique.clone();
    IdNewNameResult { new_name: unique, was_renamed: renamed }
}
pub fn bke_id_rename(main: &mut Main, old_name: &str, new_name: &str) -> IdNewNameResult {
    bke_libblock_rename(main, old_name, new_name)
}
pub fn bke_libblock_find_name<'a>(main: &'a Main, id_code: i16, name: &str) -> Option<&'a Id> {
    main.ids.iter().find(|id| id.id_code == id_code && id.name == name)
}
pub fn bke_libblock_find_session_uid(main: &Main, session_uid: u32) -> Option<&Id> {
    main.ids.iter().find(|id| id.runtime.session_uid == session_uid)
}
pub fn bke_libblock_find_name_and_library<'a>(
    main: &'a Main, id_code: i16, name: &str, library: Option<&str>,
) -> Option<&'a Id> {
    main.ids.iter().find(|id| id.id_code == id_code && id.name == name
        && id.library.as_deref() == library)
}

pub fn bke_libblock_copy(main: &mut Main, name: &str) -> Option<String> {
    let source = main.find(name)?.clone();
    let unique = unique_name(main, source.id_code, &source.name);
    let session_uid = main.next_session_uid;
    main.next_session_uid += 1;
    let mut copy = source;
    copy.name = unique.clone();
    copy.user_count = 0;
    copy.runtime.session_uid = session_uid;
    main.ids.push(copy);
    Some(unique)
}
pub fn bke_id_copy(main: &mut Main, name: &str) -> Option<String> {
    bke_libblock_copy(main, name)
}
pub fn bke_id_copy_is_allowed(id: &Id) -> bool { id.library.is_none() || id.user_count >= 0 }
pub fn bke_id_move_to_same_lib(main: &mut Main, name: &str, owner_name: &str) {
    let library = main.find(owner_name).and_then(|id| id.library.clone());
    if let Some(id) = main.find_mut(name) { id.library = library; }
}

// User counts.
pub fn id_us_plus(id: &mut Id) { id.user_count += 1; }
pub fn id_us_min(id: &mut Id) { id.user_count = (id.user_count - 1).max(0); }
pub fn id_us_ensure_real(id: &mut Id) {
    if id.user_count == 0 && !id.has_fake_user() { id.user_count = 1; }
}
pub fn id_us_clear_real(id: &mut Id) {
    if !id.has_fake_user() { id.user_count = 0; }
}
pub fn id_fake_user_set(id: &mut Id) { id.fake_user = true; id.flag |= ID_FLAG_FAKEUSER; }
pub fn id_fake_user_clear(id: &mut Id) { id.fake_user = false; id.flag &= !ID_FLAG_FAKEUSER; }
pub fn id_lib_extern(id: &mut Id) { id.tag |= ID_TAG_EXTERN; id.tag &= !ID_TAG_INDIRECT; }
pub fn id_lib_indirect(id: &mut Id) { id.tag |= ID_TAG_INDIRECT; id.tag &= !ID_TAG_EXTERN; }
pub fn id_lib_set(id: &mut Id, library: Option<String>) { id.library = library; }
pub fn bke_id_newptr_and_tag_clear(id: &mut Id) {
    id.runtime.remap = IdRuntimeRemap::default();
    id.tag = 0;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BkeIdDeleteOptions {
    pub do_tagged_only: bool,
    pub do_id_user: bool,
}
pub fn bke_id_free(main: &mut Main, name: &str) -> bool {
    let before = main.ids.len();
    main.ids.retain(|id| id.name != name);
    main.ids.len() != before
}
pub fn bke_id_delete(main: &mut Main, name: &str, _options: BkeIdDeleteOptions) -> bool {
    bke_id_free(main, name)
}
/// Delete every tagged ID; returns how many were removed.
pub fn bke_id_multi_tagged_delete(main: &mut Main, _options: BkeIdDeleteOptions) -> usize {
    let before = main.ids.len();
    main.ids.retain(|id| !id.is_tagged());
    before - main.ids.len()
}
pub fn bke_libblock_free_data(id: &mut Id, _do_id_user: bool) {
    id.properties.clear();
    id.user_count = 0;
}
pub fn bke_lib_id_make_local(main: &mut Main, name: &str, _flags: i32) -> bool {
    match main.find_mut(name) {
        Some(id) => {
            id.library = None;
            id.tag &= !(ID_TAG_EXTERN | ID_TAG_INDIRECT);
            true
        }
        None => false,
    }
}
pub fn bke_library_make_local(main: &mut Main, library: &str) {
    for id in &mut main.ids {
        if id.library.as_deref() == Some(library) {
            id.library = None;
            id.tag &= !(ID_TAG_EXTERN | ID_TAG_INDIRECT);
        }
    }
}
pub fn bke_lib_id_clear_library_data(main: &mut Main, name: &str, _flags: i32) {
    if let Some(id) = main.find_mut(name) { id.library = None; }
}
pub fn id_single_user(main: &mut Main, name: &str) -> Option<String> {
    let users = main.find(name)?.user_count;
    if users <= 1 { return Some(name.to_string()); }
    bke_libblock_copy(main, name)
}
pub fn bke_lib_id_swap(main: &mut Main, name_a: &str, name_b: &str) {
    let (Some(a), Some(b)) = (
        main.ids.iter().position(|id| id.name == name_a),
        main.ids.iter().position(|id| id.name == name_b),
    ) else { return };
    main.ids.swap(a, b);
}
pub fn id_sort_by_name(main: &mut Main) {
    main.ids.sort_by(|a, b| (a.id_code, &a.name).cmp(&(b.id_code, &b.name)));
}

// Tagging / flags over a whole Main.
pub fn bke_main_id_tag_all(main: &mut Main, tag: i32, value: bool) {
    for id in &mut main.ids {
        if value { id.tag |= tag; } else { id.tag &= !tag; }
    }
}
pub fn bke_main_id_tag_idcode(main: &mut Main, id_code: i16, tag: i32, value: bool) {
    for id in &mut main.ids {
        if id.id_code == id_code {
            if value { id.tag |= tag; } else { id.tag &= !tag; }
        }
    }
}
pub fn bke_main_id_flag_all(main: &mut Main, flag: i32, value: bool) {
    for id in &mut main.ids {
        if value { id.flag |= flag; } else { id.flag &= !flag; }
    }
}
pub fn bke_main_id_newptr_and_tag_clear(main: &mut Main) {
    for id in &mut main.ids { bke_id_newptr_and_tag_clear(id); }
}
pub fn bke_main_id_repair_duplicate_names(main: &mut Main) {
    let mut seen: Vec<(i16, String)> = Vec::new();
    for i in 0..main.ids.len() {
        let key = (main.ids[i].id_code, main.ids[i].name.clone());
        if seen.contains(&key) {
            let desired = main.ids[i].name.clone();
            let code = main.ids[i].id_code;
            let probe = Main { ids: main.ids[..i].to_vec(), ..Main::default() };
            main.ids[i].name = unique_name(&probe, code, &desired);
        }
        seen.push((main.ids[i].id_code, main.ids[i].name.clone()));
    }
}
pub fn bke_id_full_name_get(id: &Id, separator: char) -> String {
    match &id.library {
        Some(library) => format!("{}{separator}{}", id.name, library),
        None => id.name.clone(),
    }
}
pub fn bke_id_name(id: &Id) -> &str { &id.name }
pub fn bke_id_tag_set_atomic(id: &mut Id, tag: i32) { id.tag |= tag; }
pub fn bke_id_tag_clear_atomic(id: &mut Id, tag: i32) { id.tag &= !tag; }
pub fn bke_id_is_in_main(main: &Main, name: &str) -> bool { main.find(name).is_some() }
pub fn bke_id_can_be_asset(id: &Id) -> bool { !id.is_linked() }
pub fn bke_id_is_editable(main: &Main, name: &str) -> bool {
    main.find(name).map(|id| !id.is_linked()).unwrap_or(false)
}
pub fn bke_id_can_use_id(id_from: &Id, id_to: &Id) -> bool {
    // Local data may use linked data; linked data may not use local data.
    !id_from.is_linked() || id_to.is_linked()
}
pub fn bke_id_ordered_list(main: &Main) -> Vec<String> {
    let mut ids: Vec<&Id> = main.ids.iter().collect();
    ids.sort_by(|a, b| a.name.cmp(&b.name));
    ids.into_iter().map(|id| id.name.clone()).collect()
}
pub fn bke_id_reorder(main: &mut Main, name: &str, relative: &str, after: bool) {
    let (Some(from), Some(to)) = (
        main.ids.iter().position(|id| id.name == name),
        main.ids.iter().position(|id| id.name == relative),
    ) else { return };
    let id = main.ids.remove(from);
    let insert_at = if after { to + 1 } else { to }.min(main.ids.len());
    main.ids.insert(insert_at, id);
}
pub fn bke_id_eval_properties_copy(dst: &mut Id, src: &Id) {
    dst.properties = src.properties.clone();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alloc_rename_copy_delete() {
        let mut main = Main::new("Main");
        let cube = bke_id_new(&mut main, make_id2(b'O', b'B'), "Cube");
        let cube2 = bke_id_new(&mut main, make_id2(b'O', b'B'), "Cube");
        assert_eq!(cube, "Cube");
        assert_eq!(cube2, "Cube.001");
        let result = bke_libblock_rename(&mut main, "Cube.001", "Cube");
        // Upstream: renaming onto a taken name uniquifies against the
        // other IDs, landing back on the current name (unchanged), so
        // "Cube.001" is still taken and a copy of "Cube" is "Cube.002".
        assert!(!result.was_renamed);
        assert_eq!(result.new_name, "Cube.001");
        let copy = bke_id_copy(&mut main, "Cube").unwrap();
        assert_eq!(copy, "Cube.002");
        if let Some(id) = main.find_mut("Cube") { id_us_plus(id); id_fake_user_set(id); }
        assert_eq!(main.find("Cube").unwrap().user_count, 1);
        bke_main_id_tag_all(&mut main, ID_TAG_DOIT, true);
        assert_eq!(bke_id_multi_tagged_delete(&mut main, BkeIdDeleteOptions::default()), 3);
        assert!(main.ids.is_empty());
    }
}
