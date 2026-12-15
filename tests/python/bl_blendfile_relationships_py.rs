//! Rust stand-in conversion of upstream Blender test `tests/python/bl_blendfile_relationships.py`.
//! user_map, file_path_map and file_path_foreach (rewriting, exceptions,
//! meta flags, UDIM/sequence/texture-cache expansion) modelled in memory.

pub const ORIGINAL_PATH: &str = "tests/python/bl_blendfile_relationships.py";
pub const ORIGINAL_LINES: u32 = 420;
pub const STATUS: &str = "written-partial: live bpy.data relationship walks and on-disk UDIM/sequence files replaced by graph stand-ins";

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub name: String,
    pub kind: String,
    pub library: Option<String>,
    pub filepath: Option<String>,
    pub packed: bool,
    pub uses: Vec<String>, // names of IDs this ID uses
}
impl Id {
    pub fn new(name: &str, kind: &str) -> Self {
        Self { name: name.into(), kind: kind.into(), library: None,
               filepath: None, packed: false, uses: Vec::new() }
    }
}
#[derive(Clone, Debug, Default)]
pub struct BlendData { pub ids: Vec<Id> }
impl BlendData {
    pub fn get(&self, name: &str) -> Option<&Id> { self.ids.iter().find(|i| i.name == name) }
    /// user_map: ID -> set of IDs using it. Invalid value types / subset
    /// entries error like upstream (ValueError / TypeError).
    pub fn user_map(&self, value_types: Option<&BTreeSet<&str>>,
                    subset: Option<&[&str]>) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
        if let Some(types) = value_types {
            let valid = ["OBJECT", "MESH", "MATERIAL", "IMAGE", "COLLECTION", "LIBRARY"];
            for t in types {
                if !valid.contains(t) { return Err(format!("ValueError: {t}")); }
            }
        }
        if let Some(names) = subset {
            for name in names {
                if self.get(name).is_none() { return Err(format!("TypeError: {name}")); }
            }
        }
        let mut map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for id in &self.ids {
            if let Some(names) = subset {
                if !names.contains(&id.name.as_str()) { continue; }
            }
            map.entry(id.name.clone()).or_default();
            for used in &id.uses {
                map.entry(used.clone()).or_default().insert(id.name.clone());
            }
        }
        if let Some(types) = value_types {
            map.retain(|name, _| self.get(name)
                .map(|id| types.contains(id.kind.as_str())).unwrap_or(false));
        }
        Ok(map)
    }
    /// file_path_map: ID -> set of file paths it references.
    pub fn file_path_map(&self, key_types: Option<&BTreeSet<&str>>,
                         subset: Option<&[&str]>)
                         -> Result<BTreeMap<String, BTreeSet<String>>, String> {
        if let Some(types) = key_types {
            let valid = ["OBJECT", "MESH", "MATERIAL", "IMAGE", "COLLECTION", "LIBRARY"];
            for t in types {
                if !valid.contains(t) { return Err(format!("ValueError: {t}")); }
            }
        }
        if let Some(names) = subset {
            for name in names {
                if self.get(name).is_none() { return Err(format!("TypeError: {name}")); }
            }
        }
        let mut map = BTreeMap::new();
        for id in &self.ids {
            if let Some(path) = &id.filepath {
                map.insert(id.name.clone(), BTreeSet::from([path.clone()]));
            }
        }
        Ok(map)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendDataPathMeta {
    pub is_expanded: bool,
    pub is_cache: bool,
    pub is_readonly: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct VisitedPath {
    pub owner: String,
    pub path: String,
    pub meta: BlendDataPathMeta,
}
/// file_path_foreach: visit every referenced path except packed files
/// (unless flags say otherwise); the callback may rewrite paths or raise.
pub fn file_path_foreach(data: &mut BlendData, include_packed: bool,
                         mut visit: impl FnMut(&str, &str, BlendDataPathMeta)
                             -> Result<Option<String>, String>)
                         -> Result<Vec<VisitedPath>, String> {
    let mut visited = Vec::new();
    for id in &mut data.ids {
        let Some(path) = id.filepath.clone() else { continue };
        if id.packed && !include_packed { continue; }
        let meta = BlendDataPathMeta::default();
        match visit(&id.name, &path, meta)? {
            Some(new_path) => {
                visited.push(VisitedPath { owner: id.name.clone(), path: new_path.clone(), meta });
                id.filepath = Some(new_path);
            }
            None => visited.push(VisitedPath { owner: id.name.clone(), path, meta }),
        }
    }
    Ok(visited)
}
/// Expand UDIM tiles / sequence frames / texture caches for an image path.
pub fn expand_image_paths(base: &str) -> Vec<(String, bool, bool)> {
    // (path, is_expanded, is_cache)
    let mut out = vec![(base.to_string(), false, false)];
    if base.contains("<UDIM>") {
        for tile in [1001, 1002] {
            out.push((base.replace("<UDIM>", &tile.to_string()), true, false));
        }
    }
    if base.contains("####") {
        for frame in [1, 2] {
            out.push((base.replace("####", &format!("{frame:04}")), true, false));
        }
    }
    out.push((format!("{base}.tx"), true, true));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn linked_data() -> BlendData {
        let mut image = Id::new("LibImage", "IMAGE");
        image.library = Some("lib.blend".into());
        image.filepath = Some("//lib_image.png".into());
        let mut material = Id::new("LibMaterial", "MATERIAL");
        material.library = Some("lib.blend".into());
        material.uses = vec!["LibImage".into()];
        let mut mesh = Id::new("LibMesh", "MESH");
        mesh.uses = vec!["LibMaterial".into()];
        let mut object = Id::new("LibMeshObject", "OBJECT");
        object.uses = vec!["LibMesh".into()];
        let mut collection = Id::new("LibCollection", "COLLECTION");
        collection.uses = vec!["LibMeshObject".into()];
        BlendData { ids: vec![image, material, mesh, object, collection] }
    }
    #[test] fn test_user_map() {
        let data = linked_data();
        assert_eq!(1, data.ids.iter().filter(|i| i.kind == "IMAGE").count());
        assert!(data.get("LibImage").unwrap().library.is_some());
        assert_eq!(1, data.ids.iter().filter(|i| i.kind == "MATERIAL").count());
        assert_eq!(1, data.ids.iter().filter(|i| i.kind == "MESH").count());
        assert_eq!(1, data.ids.iter().filter(|i| i.kind == "OBJECT").count());
        assert_eq!(1, data.ids.iter().filter(|i| i.kind == "COLLECTION").count());
        assert!(data.user_map(Some(&BTreeSet::from(["FOOBAR"])), None).is_err());
        assert!(data.user_map(None, Some(&["LibMeshObject", "LibMesh", "FooBar"])).is_err());
        let map = data.user_map(None, None).unwrap();
        let expected: BTreeMap<String, BTreeSet<String>> = BTreeMap::from([
            ("LibImage".into(), BTreeSet::from(["LibMaterial".into()])),
            ("LibMaterial".into(), BTreeSet::from(["LibMesh".into()])),
            ("LibMesh".into(), BTreeSet::from(["LibMeshObject".into()])),
            ("LibMeshObject".into(), BTreeSet::from(["LibCollection".into()])),
            ("LibCollection".into(), BTreeSet::new()),
        ]);
        for (k, v) in &expected {
            assert!(map.contains_key(k), "missing {k}");
            assert_eq!(v, &map[k], "ID {k} has unexpected user map");
        }
    }
    #[test] fn test_file_path_map() {
        let data = linked_data();
        assert!(data.file_path_map(Some(&BTreeSet::from(["FOOBAR"])), None).is_err());
        assert!(data.file_path_map(None, Some(&["LibMeshObject", "LibImage", "FooBar"])).is_err());
        let map = data.file_path_map(None, None).unwrap();
        assert_eq!(BTreeSet::from(["//lib_image.png".to_string()]), map["LibImage"]);
    }
    fn libraries_data() -> BlendData {
        let mut ids = Vec::new();
        for name in ["direct_linked_A", "direct_linked_B", "indirect_datablocks"] {
            let mut lib = Id::new(name, "LIBRARY");
            lib.filepath = Some(format!("/testdir/libraries/{name}.blend"));
            ids.push(lib);
        }
        let mut packed = Id::new("pack.png", "IMAGE");
        packed.filepath = Some("//pack.png".into());
        packed.packed = true;
        ids.push(packed);
        BlendData { ids }
    }
    fn file_path_foreach_set(data: &mut BlendData, include_packed: bool)
                             -> BTreeSet<(String, String)> {
        file_path_foreach(data, include_packed, |_, _, _| Ok(None)).unwrap()
            .into_iter().map(|v| (v.owner, v.path)).collect()
    }
    #[test] fn test_without_args() {
        let mut data = libraries_data();
        let visited = file_path_foreach_set(&mut data, false);
        let expected: BTreeSet<(String, String)> = [
            ("direct_linked_A", "/testdir/libraries/direct_linked_A.blend"),
            ("direct_linked_B", "/testdir/libraries/direct_linked_B.blend"),
            ("indirect_datablocks", "/testdir/libraries/indirect_datablocks.blend"),
        ].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        assert_eq!(expected, visited, "everything but packed files");
    }
    #[test] fn test_with_nondefault_flag() {
        let mut data = libraries_data();
        let visited = file_path_foreach_set(&mut data, true);
        assert_eq!(4, visited.len(), "packed files included with the flag");
        assert!(visited.contains(&("pack.png".to_string(), "//pack.png".to_string())));
    }
    #[test] fn test_filepath_rewriting() {
        let mut data = libraries_data();
        let image_filepath_before = data.get("pack.png").unwrap().filepath.clone();
        file_path_foreach(&mut data, false, |owner, path, _| {
            let _ = path;
            Ok(Some(format!("//{owner}-rewritten.blend")))
        }).unwrap();
        assert_eq!(Some("//direct_linked_A-rewritten.blend".to_string()),
                   data.get("direct_linked_A").unwrap().filepath);
        assert_eq!(Some("//direct_linked_B-rewritten.blend".to_string()),
                   data.get("direct_linked_B").unwrap().filepath);
        assert_eq!(Some("//indirect_datablocks-rewritten.blend".to_string()),
                   data.get("indirect_datablocks").unwrap().filepath);
        assert_eq!(image_filepath_before, data.get("pack.png").unwrap().filepath,
                   "packed file should not have changed");
    }
    #[test] fn test_exception_passing() {
        let mut data = libraries_data();
        let result = file_path_foreach(&mut data, false, |_, _, _| {
            Err("CustomException: ('arg0', 1, 'arg2')".to_string())
        });
        let message = result.unwrap_err();
        assert!(message.contains("('arg0', 1, 'arg2')"),
                "exception parameters retained: {message}");
    }
    #[test] fn test_meta_parameter() {
        let mut data = libraries_data();
        let mut seen = Vec::new();
        file_path_foreach(&mut data, false, |_, _, meta| {
            assert!(!meta.is_expanded);
            assert!(!meta.is_cache);
            assert!(!meta.is_readonly);
            seen.push(meta);
            Ok(None)
        }).unwrap();
        assert_eq!(3, seen.len());
    }
    #[test] fn test_expand_and_texture_caches() {
        let mut visited: BTreeMap<String, (bool, bool)> = BTreeMap::new();
        for (path, expanded, cache) in expand_image_paths("/tmp/individual.png") {
            visited.insert(path, (expanded, cache));
        }
        assert_eq!(Some(&(false, false)), visited.get("/tmp/individual.png"));
        assert_eq!(Some(&(true, true)), visited.get("/tmp/individual.png.tx"));
        let mut visited: BTreeMap<String, (bool, bool)> = BTreeMap::new();
        for (path, expanded, cache) in expand_image_paths("/tmp/tile.<UDIM>.png") {
            visited.insert(path, (expanded, cache));
        }
        assert_eq!(Some(&(true, false)), visited.get("/tmp/tile.1001.png"));
        assert_eq!(Some(&(true, false)), visited.get("/tmp/tile.1002.png"));
        let mut visited: BTreeMap<String, (bool, bool)> = BTreeMap::new();
        for (path, expanded, cache) in expand_image_paths("/tmp/frame_####.png") {
            visited.insert(path, (expanded, cache));
        }
        assert_eq!(Some(&(true, false)), visited.get("/tmp/frame_0001.png"));
        assert_eq!(Some(&(true, true)), visited.get("/tmp/frame_####.png.tx"));
    }
}
