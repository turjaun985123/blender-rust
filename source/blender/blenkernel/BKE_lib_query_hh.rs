//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_lib_query.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Library ID query: foreach-ID walking flags, usage tests and unused-ID tagging.
//! Omissions: per-type foreach callbacks and Main; IDs declare their used ID names with callback flags.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_lib_query.hh";
pub const ORIGINAL_LINES: u32 = 518;
pub const STATUS: &str = "written-partial";

pub const IDWALK_CB_NEVER_NULL: i32 = 1 << 0;
pub const IDWALK_CB_NEVER_SELF: i32 = 1 << 1;
pub const IDWALK_CB_INDIRECT_USAGE: i32 = 1 << 2;
pub const IDWALK_CB_DIRECT_WEAK_LINK: i32 = 1 << 3;
pub const IDWALK_CB_EMBEDDED: i32 = 1 << 4;
pub const IDWALK_CB_EMBEDDED_NOT_OWNING: i32 = 1 << 5;
pub const IDWALK_CB_LOOPBACK: i32 = 1 << 6;
pub const IDWALK_CB_INTERNAL: i32 = 1 << 9;
pub const IDWALK_CB_READFILE_IGNORE: i32 = 1 << 10;
pub const IDWALK_CB_WRITEFILE_IGNORE: i32 = 1 << 11;
pub const IDWALK_CB_USER: i32 = 1 << 12;
pub const IDWALK_CB_USER_ONE: i32 = 1 << 13;
pub const IDWALK_CB_OVERRIDE_LIBRARY_REFERENCE: i32 = 1 << 16;
pub const IDWALK_CB_OVERRIDE_LIBRARY_HIERARCHY_ROOT: i32 = 1 << 17;
pub const IDWALK_CB_OVERRIDE_LIBRARY_NOT_OVERRIDABLE: i32 = 1 << 18;
pub const IDWALK_CB_OVERRIDE_LIBRARY_HIERARCHY_DEFAULT: i32 = 1 << 19;
pub const IDWALK_CB_HASH_IGNORE: i32 = 1 << 20;

pub const IDWALK_READONLY: i32 = 1 << 0;
pub const IDWALK_RECURSE: i32 = 1 << 1;
pub const IDWALK_INCLUDE_UI: i32 = 1 << 2;
pub const IDWALK_IGNORE_EMBEDDED_ID: i32 = 1 << 3;
pub const IDWALK_NO_ORIG_POINTERS_ACCESS: i32 = 1 << 5;
pub const IDWALK_IGNORE_MISSING_OWNER_ID: i32 = 1 << 6;
pub const IDWALK_DO_INTERNAL_RUNTIME_POINTERS: i32 = 1 << 9;
pub const IDWALK_DO_LIBRARY_POINTER: i32 = 1 << 10;
pub const IDWALK_DO_DEPRECATED_POINTERS: i32 = 1 << 11;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdLink {
    pub used_name: Option<String>,
    pub cb_flag: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Id {
    pub name: String,
    pub id_code: i16,
    pub library: Option<String>,
    pub user_count: i32,
    pub tag: i32,
    pub links: Vec<IdLink>,
    pub embedded_names: Vec<String>,
}
impl Id {
    pub fn is_linked(&self) -> bool { self.library.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub name: String,
    pub ids: Vec<Id>,
}
impl Main {
    pub fn find(&self, name: &str) -> Option<&Id> { self.ids.iter().find(|id| id.name == name) }
    pub fn find_mut(&mut self, name: &str) -> Option<&mut Id> {
        self.ids.iter_mut().find(|id| id.name == name)
    }
}

#[derive(Clone, Debug, Default)]
pub struct LibraryForeachIdData {
    pub flags: i32,
    pub main_name: String,
    pub callback_flag_override: Option<i32>,
    pub visited: Vec<String>,
    pub stop: bool,
}
pub fn bke_lib_query_foreachid_iter_stop(data: &LibraryForeachIdData) -> bool { data.stop }
pub fn bke_lib_query_foreachid_process_flags_get(data: &LibraryForeachIdData) -> i32 {
    data.flags
}
pub fn bke_lib_query_foreachid_process_main_get(data: &LibraryForeachIdData) -> &str {
    &data.main_name
}
pub fn bke_lib_query_foreachid_process_callback_flag_override(
    data: &mut LibraryForeachIdData, flag: i32,
) -> i32 {
    let previous = data.callback_flag_override.unwrap_or(0);
    data.callback_flag_override = Some(flag);
    previous
}
/// Process one ID pointer slot: apply override/never-null/never-self rules,
/// then invoke the callback. Returns the callback's result code.
pub fn bke_lib_query_foreachid_process(
    data: &mut LibraryForeachIdData,
    owner_name: &str,
    link: &IdLink,
    callback: &mut dyn FnMut(&str, i32) -> i32,
) -> i32 {
    let cb_flag = data.callback_flag_override.unwrap_or(link.cb_flag);
    let Some(used) = &link.used_name else {
        return if cb_flag & IDWALK_CB_NEVER_NULL != 0 { 0 } else { callback("", cb_flag) };
    };
    if cb_flag & IDWALK_CB_NEVER_SELF != 0 && used == owner_name { return 0; }
    data.visited.push(used.clone());
    callback(used, cb_flag)
}
pub fn bke_library_foreach_id_embedded(
    data: &mut LibraryForeachIdData, id: &Id,
    callback: &mut dyn FnMut(&str, i32) -> i32,
) {
    if data.flags & IDWALK_IGNORE_EMBEDDED_ID != 0 { return; }
    for name in &id.embedded_names {
        let link = IdLink { used_name: Some(name.clone()), cb_flag: IDWALK_CB_EMBEDDED };
        bke_lib_query_foreachid_process(data, &id.name, &link, callback);
        if data.stop { return; }
    }
}
/// Walk every ID link of every ID in Main (optionally recursing).
pub fn bke_library_foreach_id_link(
    main: &Main, flags: i32, callback: &mut dyn FnMut(&str, &str, i32) -> i32,
) {
    let mut data = LibraryForeachIdData {
        flags, main_name: main.name.clone(), ..LibraryForeachIdData::default() };
    for id in &main.ids {
        for link in &id.links {
            let owner = id.name.clone();
            bke_lib_query_foreachid_process(&mut data, &owner, link,
                &mut |used, flag| callback(&owner, used, flag));
            if data.stop { return; }
        }
        if flags & IDWALK_IGNORE_EMBEDDED_ID == 0 {
            bke_library_foreach_id_embedded(&mut data, id,
                &mut |used, flag| callback(&id.name, used, flag));
        }
    }
}
pub fn bke_library_update_id_link_user(main: &mut Main, dst_name: &str, src_name: &str, cb_flag: i32) {
    let delta = if cb_flag & IDWALK_CB_USER_ONE != 0 { 1 } else { 0 };
    if delta == 0 { return; }
    if let Some(dst) = main.find_mut(dst_name) { dst.user_count += delta; }
    if let Some(src) = main.find_mut(src_name) {
        src.user_count = (src.user_count - delta).max(0);
    }
}
pub fn bke_library_id_use_id(main: &Main, user_name: &str, used_name: &str) -> i32 {
    main.find(user_name).map(|user| user.links.iter()
        .filter(|link| link.used_name.as_deref() == Some(used_name)).count() as i32)
        .unwrap_or(0)
}
pub fn bke_library_id_can_use_idtype(owner: &Id, used_id_code: i16) -> bool {
    // Library IDs themselves are never used as data.
    used_id_code != ((b'I' as i16) << 8 | b'L' as i16) && owner.id_code != 0
}
pub fn bke_library_id_is_locally_used(main: &Main, name: &str) -> bool {
    main.ids.iter().any(|id| !id.is_linked() && id.name != name
        && id.links.iter().any(|l| l.used_name.as_deref() == Some(name)))
}
pub fn bke_library_id_is_indirectly_used(main: &Main, name: &str) -> bool {
    main.ids.iter().any(|id| id.is_linked() && id.name != name
        && id.links.iter().any(|l| l.used_name.as_deref() == Some(name)))
}
/// Recompute user counts from links.
pub fn bke_library_id_test_usages(main: &mut Main) {
    for id in &mut main.ids { id.user_count = 0; }
    let uses: Vec<String> = main.ids.iter()
        .flat_map(|id| id.links.iter().filter_map(|l| l.used_name.clone())).collect();
    for used in uses {
        if let Some(id) = main.find_mut(&used) { id.user_count += 1; }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LibQueryUnusedIdsData {
    pub num_unused: i32,
    pub num_unused_linked: i32,
    pub num_unused_local: i32,
}
fn is_unused(main: &Main, id: &Id) -> bool {
    id.user_count == 0 && !bke_library_id_is_locally_used(main, &id.name)
        && !bke_library_id_is_indirectly_used(main, &id.name)
}
pub fn bke_lib_query_unused_ids_amounts(main: &Main) -> LibQueryUnusedIdsData {
    let mut data = LibQueryUnusedIdsData::default();
    for id in &main.ids {
        if is_unused(main, id) {
            data.num_unused += 1;
            if id.is_linked() { data.num_unused_linked += 1; }
            else { data.num_unused_local += 1; }
        }
    }
    data
}
pub fn bke_lib_query_unused_ids_tag(main: &mut Main, tag: i32) {
    let unused: Vec<String> = main.ids.iter()
        .filter(|id| is_unused(main, id)).map(|id| id.name.clone()).collect();
    for id in &mut main.ids {
        if unused.contains(&id.name) { id.tag |= tag; }
    }
}
pub fn bke_library_unused_linked_data_set_tag(main: &mut Main, tag: i32, do_init_tag: bool) {
    if do_init_tag {
        for id in &mut main.ids { id.tag &= !tag; }
    }
    let unused: Vec<String> = main.ids.iter()
        .filter(|id| id.is_linked() && is_unused(main, id))
        .map(|id| id.name.clone()).collect();
    for id in &mut main.ids {
        if unused.contains(&id.name) { id.tag |= tag; }
    }
}
pub fn bke_library_indirectly_used_data_tag_clear(main: &mut Main, tag: i32) {
    let indirect: Vec<String> = main.ids.iter()
        .filter(|id| bke_library_id_is_indirectly_used(main, &id.name))
        .map(|id| id.name.clone()).collect();
    for id in &mut main.ids {
        if indirect.contains(&id.name) { id.tag &= !tag; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walk_and_unused() {
        let mut main = Main { name: "Main".into(), ids: vec![
            Id { name: "Cube".into(), links: vec![IdLink {
                used_name: Some("Material".into()), cb_flag: IDWALK_CB_USER_ONE }],
                ..Id::default() },
            Id { name: "Material".into(), ..Id::default() },
            Id { name: "Orphan".into(), library: Some("/lib.blend".into()), ..Id::default() },
        ] };
        let mut seen = Vec::new();
        bke_library_foreach_id_link(&main, 0, &mut |owner, used, _| {
            seen.push(format!("{owner}->{used}")); 0
        });
        assert_eq!(seen, vec!["Cube->Material".to_string()]);
        assert!(bke_library_id_is_locally_used(&main, "Material"));
        let amounts = bke_lib_query_unused_ids_amounts(&main);
        assert_eq!(amounts.num_unused_linked, 1);
        bke_lib_query_unused_ids_tag(&mut main, 1 << 30);
        assert!(main.find("Orphan").unwrap().tag & (1 << 30) != 0);
    }
}
