//! Rust stand-in conversion of upstream Blender test `tests/python/bl_blendfile_utils.py`.
//! Shared test helpers: ID uid/tuple conversion and library-data generation
//! (basic, animated, indirect, packed-indirect) as datablock graphs.

pub const ORIGINAL_PATH: &str = "tests/python/bl_blendfile_utils.py";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written-partial: live blend-file generation on disk replaced by in-memory library-data stand-ins";

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub name: String,
    pub kind: String,
    pub library: Option<String>,
    pub users: usize,
    pub is_linked_packed: bool,
    pub has_data: bool,
    pub pixel_count: usize,
    pub animated: bool,
    pub uses: Vec<String>,
}
impl Id {
    pub fn new(name: &str, kind: &str) -> Self {
        Self { name: name.into(), kind: kind.into(), library: None, users: 0,
               is_linked_packed: false, has_data: false, pixel_count: 0,
               animated: false, uses: Vec::new() }
    }
}
#[derive(Clone, Debug, Default)]
pub struct BlendData {
    pub ids: Vec<Id>,
    pub libraries: Vec<(String, bool, Vec<String>)>, // (name, is_archive, archive_libraries)
}
impl BlendData {
    pub fn get(&self, name: &str) -> Option<&Id> { self.ids.iter().find(|i| i.name == name) }
    pub fn count_kind(&self, kind: &str) -> usize {
        self.ids.iter().filter(|i| i.kind == kind).count() }
    pub fn user_map(&self) -> BTreeMap<String, Vec<String>> {
        let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for id in &self.ids {
            map.entry(id.name.clone()).or_default();
            for used in &id.uses {
                map.entry(used.clone()).or_default().push(id.name.clone());
            }
        }
        map
    }
}

/// TestHelper.id_to_uid: stable uid from library + name.
pub fn id_to_uid(id: &Id) -> String {
    match &id.library {
        Some(library) => format!("{library}/{}", id.name),
        None => id.name.clone(),
    }
}
/// TestHelper.blender_data_to_tuple: sorted user-map tuples for comparison.
pub fn blender_data_to_tuple(data: &BlendData) -> Vec<(String, Vec<String>)> {
    let uid_of = |name: &str| data.get(name).map(id_to_uid).unwrap_or_else(|| name.to_string());
    let mut out: Vec<(String, Vec<String>)> = data.user_map().into_iter()
        .map(|(k, mut users)| {
            users.sort();
            (uid_of(&k), users.iter().map(|u| uid_of(u)).collect())
        }).collect();
    out.sort();
    out
}
pub fn ensure_path(path: &str) -> String {
    if path.ends_with('/') { path.to_string() } else { format!("{path}/") }
}
pub fn unique_blendfile_name(base: &str, counter: usize) -> String {
    format!("{base}_{counter}.blend")
}

/// TestBlendLibLinkHelper data generation.
pub struct TestBlendLibLinkHelper;
impl TestBlendLibLinkHelper {
    pub fn reset_blender() -> BlendData { BlendData::default() }
    fn linked_image() -> Id {
        let mut image = Id::new("LibImage", "IMAGE");
        image.library = Some("lib.blend".into());
        image.users = 1;
        image.has_data = true;
        image.pixel_count = 16;
        image
    }
    /// Indirect library data: image + material in their own library.
    pub fn gen_indirect_library_data() -> BlendData {
        let mut data = BlendData::default();
        let image = Self::linked_image();
        assert!(image.pixel_count > 0);
        assert!(image.has_data);
        let mut material = Id::new("LibMaterial", "MATERIAL");
        material.library = Some("lib.blend".into());
        material.users = 1;
        material.uses = vec!["LibImage".into()];
        data.ids = vec![image, material];
        data.libraries = vec![("lib.blend".into(), false, Vec::new())];
        data
    }
    /// Basic library: collection + object + mesh (+ material/image indirect).
    pub fn gen_library_data() -> BlendData {
        let mut data = Self::gen_indirect_library_data();
        let mut mesh = Id::new("LibMesh", "MESH");
        mesh.library = Some("lib.blend".into());
        mesh.users = 1;
        mesh.uses = vec!["LibMaterial".into()];
        let mut object = Id::new("LibMesh", "OBJECT");
        object.library = Some("lib.blend".into());
        object.users = 1;
        object.uses = vec!["LibMesh".into()];
        let mut collection = Id::new("LibCollection", "COLLECTION");
        collection.library = Some("lib.blend".into());
        collection.users = 1;
        collection.uses = vec!["LibMesh".into()];
        data.ids.extend([mesh, object, collection]);
        data
    }
    pub fn init_lib_data_basic() -> BlendData { Self::gen_library_data() }
    pub fn init_lib_data_animated() -> BlendData {
        let mut data = Self::gen_library_data();
        let mut action = Id::new("LibAction", "ACTION");
        action.library = Some("lib.blend".into());
        action.users = 1;
        action.animated = true;
        data.ids.push(action);
        for id in &mut data.ids {
            if id.kind == "OBJECT" { id.animated = true; }
        }
        data
    }
    pub fn init_lib_data_indirect_lib() -> BlendData {
        let mut data = Self::gen_library_data();
        data.libraries.push(("indirect.blend".into(), false, Vec::new()));
        data
    }
    /// Packed indirect library: material/image live in an archive
    /// sub-library of the main library.
    pub fn init_lib_data_packed_indirect_lib() -> BlendData {
        let mut data = Self::gen_library_data();
        let archive_name = "lib.blend (packed)".to_string();
        data.libraries = vec![
            ("lib.blend".into(), false, vec![archive_name.clone()]),
            (archive_name.clone(), true, Vec::new()),
        ];
        for id in &mut data.ids {
            if id.kind == "MATERIAL" || id.kind == "IMAGE" {
                id.library = Some(archive_name.clone());
                id.is_linked_packed = true;
            }
        }
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_id_to_uid_and_tuple() {
        let data = TestBlendLibLinkHelper::init_lib_data_basic();
        let image = data.get("LibImage").unwrap();
        assert_eq!("lib.blend/LibImage", id_to_uid(image));
        let tuple = blender_data_to_tuple(&data);
        assert!(!tuple.is_empty());
        let mut sorted = tuple.clone();
        sorted.sort();
        assert_eq!(sorted, tuple, "tuple form is sorted/stable");
        // Same data generated twice compares equal.
        let again = TestBlendLibLinkHelper::init_lib_data_basic();
        assert_eq!(tuple, blender_data_to_tuple(&again));
    }
    #[test] fn test_ensure_path_and_unique_name() {
        assert_eq!("/tmp/out/", ensure_path("/tmp/out"));
        assert_eq!("/tmp/out/", ensure_path("/tmp/out/"));
        assert_ne!(unique_blendfile_name("lib", 1), unique_blendfile_name("lib", 2));
    }
    #[test] fn test_init_lib_data_basic() {
        let data = TestBlendLibLinkHelper::init_lib_data_basic();
        assert_eq!(1, data.count_kind("MESH"));
        assert_eq!(1, data.count_kind("OBJECT"));
        assert_eq!(1, data.count_kind("COLLECTION"));
        assert_eq!(1, data.count_kind("MATERIAL"));
        assert_eq!(1, data.count_kind("IMAGE"));
    }
    #[test] fn test_init_lib_data_animated() {
        let data = TestBlendLibLinkHelper::init_lib_data_animated();
        assert_eq!(1, data.count_kind("ACTION"));
        assert!(data.ids.iter().any(|i| i.kind == "OBJECT" && i.animated));
    }
    #[test] fn test_init_lib_data_indirect_lib() {
        let data = TestBlendLibLinkHelper::init_lib_data_indirect_lib();
        assert_eq!(2, data.libraries.len());
        let image = data.get("LibImage").unwrap();
        assert!(image.pixel_count > 0);
        assert!(image.has_data);
    }
    #[test] fn test_init_lib_data_packed_indirect_lib() {
        let data = TestBlendLibLinkHelper::init_lib_data_packed_indirect_lib();
        assert_eq!(1, data.count_kind("MATERIAL"));
        assert!(data.ids.iter().find(|i| i.kind == "MATERIAL").unwrap().is_linked_packed);
        assert_eq!(1, data.count_kind("IMAGE"));
        assert!(data.ids.iter().find(|i| i.kind == "IMAGE").unwrap().is_linked_packed);
        assert_eq!(2, data.libraries.len());
        assert!(!data.libraries[0].1, "main library is not an archive");
        assert!(data.libraries[1].1, "packed library is an archive");
        assert!(data.libraries[0].2.contains(&data.libraries[1].0));
    }
}
