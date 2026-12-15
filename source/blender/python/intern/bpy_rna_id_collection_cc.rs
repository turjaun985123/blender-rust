//! Rust port of `source/blender/python/intern/bpy_rna_id_collection.cc`.
//!
//! BlendData-wide ID helpers: `user_map`, `file_path_map`,
//! `file_path_foreach` (with BlendDataPathMeta), `batch_remove` and
//! `orphans_purge`. Filtering by ID type / subset, linked-ID handling and
//! the foreach flag set follow the original.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_id_collection.cc";
pub const ORIGINAL_LINES: u32 = 1156;
pub const STATUS: &str = "written-partial";
// Omitted: CPython dict/set construction and callbacks, live Main /
// BPath traversal (C-API runtime / DNA); map/filter/purge logic ported
// over stand-in ID records.

use std::collections::{BTreeMap, BTreeSet};

pub const ID_COLLECTION_METHODS: [(&str, &str); 5] = [
    ("user_map", "METH_VARARGS|METH_KEYWORDS"),
    ("file_path_map", "METH_VARARGS|METH_KEYWORDS"),
    ("file_path_foreach", "METH_VARARGS|METH_KEYWORDS"),
    ("batch_remove", "METH_VARARGS|METH_KEYWORDS"),
    ("orphans_purge", "METH_VARARGS|METH_KEYWORDS"),
];
pub const USER_MAP_KEYWORDS: [&str; 3] = ["subset", "key_types", "value_types"];
pub const FILE_PATH_MAP_KEYWORDS: [&str; 3] = ["subset", "key_types", "include_libraries"];
pub const FILE_PATH_FOREACH_KEYWORDS: [&str; 4] =
    ["visit_path_fn", "subset", "visit_types", "flags"];
/// Default flags of file_path_foreach.
pub const FILE_PATH_FOREACH_DEFAULT_FLAGS: [&str; 2] = ["SKIP_PACKED", "SKIP_WEAK_REFERENCES"];
pub const FILE_PATH_FOREACH_FLAGS: [&str; 4] =
    ["SKIP_LINKED", "SKIP_PACKED", "SKIP_WEAK_REFERENCES", "RESOLVE_TOKEN"];
pub const ORPHANS_PURGE_KEYWORDS: [&str; 3] =
    ["do_local_ids", "do_linked_ids", "do_recursive"];
pub const BLEND_DATA_PATH_META_TYPE_NAME: &str = "BlendDataPathMeta";

/// Stand-in ID datablock.
#[derive(Clone, Debug, PartialEq)]
pub struct IdRec {
    pub name: String,
    pub id_type: &'static str, // e.g. "OBJECT", "MESH", "IMAGE"
    pub users: Vec<String>,    // names of IDs using this one
    pub file_paths: Vec<FilePathRec>,
    pub linked: bool,
    pub embedded: bool, // ID_FLAG_EMBEDDED_DATA: skipped by purge/remove
    pub in_main: bool,
    pub user_count: i32, // <= 0 means orphan (fake users keep it > 0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilePathRec {
    pub path: String,
    pub is_expanded: bool,
    pub is_cache: bool,
    pub is_readonly: bool,
    pub is_packed: bool,
    pub is_library: bool,
}

/// BlendDataPathMeta attributes handed to the foreach callback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlendDataPathMeta {
    pub is_expanded: bool,
    pub is_cache: bool,
    pub is_readonly: bool,
}
impl From<&FilePathRec> for BlendDataPathMeta {
    fn from(p: &FilePathRec) -> Self {
        Self { is_expanded: p.is_expanded, is_cache: p.is_cache, is_readonly: p.is_readonly }
    }
}

fn type_allowed(types: Option<&BTreeSet<&str>>, id: &IdRec) -> bool {
    types.is_none_or(|t| t.contains(id.id_type))
}

/// `user_map(subset=None, key_types=None, value_types=None)`:
/// ID -> set of IDs using it. Subset restricts keys (and their users).
pub fn user_map(ids: &[IdRec], subset: Option<&BTreeSet<&str>>,
                key_types: Option<&BTreeSet<&str>>, value_types: Option<&BTreeSet<&str>>)
    -> BTreeMap<String, BTreeSet<String>> {
    let by_name: BTreeMap<&str, &IdRec> = ids.iter().map(|i| (i.name.as_str(), i)).collect();
    let mut out = BTreeMap::new();
    for id in ids {
        if subset.is_some_and(|s| !s.contains(id.name.as_str())) { continue; }
        if !type_allowed(key_types, id) { continue; }
        let users: BTreeSet<String> = id.users.iter()
            .filter(|u| by_name.get(u.as_str()).is_some_and(|rec| type_allowed(value_types, rec)))
            .cloned().collect();
        out.insert(id.name.clone(), users);
    }
    out
}

/// `file_path_map(subset=None, key_types=None, include_libraries=False)`:
/// ID -> set of file paths. key_types is ignored when subset is given.
pub fn file_path_map(ids: &[IdRec], subset: Option<&BTreeSet<&str>>,
                     key_types: Option<&BTreeSet<&str>>, include_libraries: bool)
    -> BTreeMap<String, BTreeSet<String>> {
    let mut out = BTreeMap::new();
    for id in ids {
        if let Some(s) = subset {
            if !s.contains(id.name.as_str()) { continue; }
        } else if !type_allowed(key_types, id) { continue; }
        let paths: BTreeSet<String> = id.file_paths.iter()
            .filter(|p| include_libraries || !p.is_library)
            .map(|p| p.path.clone()).collect();
        if !paths.is_empty() { out.insert(id.name.clone(), paths); }
    }
    out
}

/// `file_path_foreach(visit_path_fn, subset=None, visit_types=None,
/// flags={SKIP_PACKED, SKIP_WEAK_REFERENCES})`: the callback may return a
/// replacement path. Empty paths are skipped; a callback error stops the
/// traversal and propagates (seen_error upstream).
pub fn file_path_foreach<F: FnMut(&str, &str, BlendDataPathMeta) -> Result<Option<String>, String>>(
    ids: &mut [IdRec], subset: Option<&BTreeSet<&str>>,
    visit_types: Option<&BTreeSet<&str>>, flags: &BTreeSet<&str>, mut visit: F,
) -> Result<usize, String> {
    let mut visited = 0;
    for id in ids.iter_mut() {
        if let Some(s) = subset {
            if !s.contains(id.name.as_str()) { continue; }
        } else if !type_allowed(visit_types, id) { continue; }
        if flags.contains("SKIP_LINKED") && id.linked { continue; }
        for p in id.file_paths.iter_mut() {
            if p.path.is_empty() { continue; }
            if flags.contains("SKIP_PACKED") && p.is_packed { continue; }
            let meta = BlendDataPathMeta::from(&*p);
            if let Some(new_path) = visit(&id.name, &p.path, meta)? {
                p.path = new_path;
            }
            visited += 1;
        }
    }
    Ok(visited)
}

/// `batch_remove(ids)`: validate all first (type + in-main), then remove.
/// Returns the number removed. Embedded data is left alone.
pub fn batch_remove(ids: &mut Vec<IdRec>, names: &[&str]) -> Result<usize, String> {
    for name in names {
        match ids.iter().find(|i| i.name == *name) {
            None => return Err(format!("Expected an ID type, not '{name}'")),
            Some(id) if !id.in_main => return Err(format!(
                "{} '{}' is outside of main database and cannot be removed from it",
                id.id_type, id.name)),
            _ => {}
        }
    }
    let before = ids.len();
    ids.retain(|i| !(names.contains(&i.name.as_str()) && !i.embedded));
    Ok(before - ids.len())
}

/// `orphans_purge(do_local_ids=True, do_linked_ids=True,
/// do_recursive=False)`: remove user-less IDs; recursive repeats until
/// no new orphans appear (removal can orphan dependencies). Returns the
/// number purged.
pub fn orphans_purge(ids: &mut Vec<IdRec>, do_local_ids: bool, do_linked_ids: bool,
                     do_recursive: bool) -> usize {
    let mut total = 0;
    loop {
        let before = ids.len();
        ids.retain(|id| {
            let orphan = id.user_count <= 0 && !id.embedded;
            let selected = if id.linked { do_linked_ids } else { do_local_ids };
            !(orphan && selected)
        });
        total += before - ids.len();
        if !do_recursive || ids.len() == before { break; }
        // Recompute user counts from remaining users for the next pass.
        let names: BTreeSet<String> = ids.iter().map(|i| i.name.clone()).collect();
        for id in ids.iter_mut() {
            id.users.retain(|u| names.contains(u));
            if id.user_count > 0 && id.users.is_empty() { id.user_count = 0; }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    fn id(name: &str, ty: &'static str) -> IdRec {
        IdRec { name: name.into(), id_type: ty, users: vec![], file_paths: vec![],
                linked: false, embedded: false, in_main: true, user_count: 1 }
    }
    #[test]
    fn maps_foreach_remove_purge() {
        let mut mesh = id("Cube", "MESH");
        mesh.users = vec!["Obj".into()];
        mesh.file_paths = vec![FilePathRec { path: "//tex.png".into(), is_expanded: false,
            is_cache: false, is_readonly: false, is_packed: false, is_library: false }];
        let obj = id("Obj", "OBJECT");
        let mut orphan = id("Unused", "IMAGE"); orphan.user_count = 0;
        let mut ids = vec![mesh, obj, orphan];
        let map = user_map(&ids, None, None, None);
        assert!(map["Cube"].contains("Obj"));
        let fmap = file_path_map(&ids, None, None, false);
        assert!(fmap["Cube"].contains("//tex.png"));
        let flags: BTreeSet<&str> = FILE_PATH_FOREACH_DEFAULT_FLAGS.into_iter().collect();
        let n = file_path_foreach(&mut ids, None, None, &flags,
            |_, path, _| Ok(Some(path.replace("//", "/abs/")))).unwrap();
        assert_eq!(n, 1);
        assert_eq!(ids[0].file_paths[0].path, "/abs/tex.png");
        assert_eq!(orphans_purge(&mut ids, true, true, false), 1);
        assert_eq!(batch_remove(&mut ids, &["Obj"]).unwrap(), 1);
        assert!(batch_remove(&mut ids, &["Nope"]).is_err());
    }
}
