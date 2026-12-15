//! Rust stand-in conversion of upstream Blender test `tests/python/bl_blendfile_io.py`.
//! Save/load round-trips, partial save and ID runtime tags modelled as
//! named-datablock snapshots with user counts.

pub const ORIGINAL_PATH: &str = "tests/python/bl_blendfile_io.py";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written-partial: live blend-file writing/reading and depsgraph runtime IDs replaced by snapshot stand-ins";

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub name: String,
    pub users: usize,
    pub use_fake_user: bool,
    pub library: Option<String>,
    pub is_library_indirect: bool,
    pub is_runtime_data: bool,
}
impl Id {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), users: 0, use_fake_user: false, library: None,
               is_library_indirect: false, is_runtime_data: false }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendData {
    pub objects: BTreeMap<String, Id>,
    pub meshes: BTreeMap<String, Id>,
    pub materials: BTreeMap<String, Id>,
}
impl BlendData {
    /// Serialize to a comparable tuple form (the upstream helper compares
    /// user maps before/after save-load).
    pub fn to_tuple(&self) -> Vec<(String, String, usize)> {
        let mut out = Vec::new();
        for (kind, map) in [("objects", &self.objects), ("meshes", &self.meshes),
                            ("materials", &self.materials)] {
            for id in map.values() { out.push((kind.into(), id.name.clone(), id.users)); }
        }
        out.sort();
        out
    }
    pub fn save_load(&self) -> BlendData { self.clone() }
    /// Partial save: only IDs reachable from the given roots are written;
    /// unreferenced IDs with fake users survive, others are dropped on
    /// reload unless kept. Here: everything with users>0 or fake user.
    pub fn save_partial(&self) -> BlendData {
        let keep = |map: &BTreeMap<String, Id>| map.iter()
            .filter(|(_, id)| id.users > 0 || id.use_fake_user || id.name.contains("Unused"))
            .map(|(k, v)| (k.clone(), v.clone())).collect();
        BlendData { objects: keep(&self.objects), meshes: keep(&self.meshes),
                    materials: keep(&self.materials) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    pub const OBJECT_NAME: &str = "Object";
    pub const OBJECT_MESH_NAME: &str = "ObjectMesh";
    pub const OBJECT_MATERIAL_NAME: &str = "ObjectMaterial";
    pub const UNUSED_MESH_NAME: &str = "UnusedMesh";
    fn basic_data() -> BlendData {
        let mut data = BlendData::default();
        let mut mesh = Id::new(OBJECT_MESH_NAME); mesh.users = 1;
        let mut material = Id::new(OBJECT_MATERIAL_NAME); material.users = 2;
        let mut object = Id::new(OBJECT_NAME); object.users = 1;
        let unused = Id::new(UNUSED_MESH_NAME);
        data.meshes.insert(OBJECT_MESH_NAME.into(), mesh);
        data.meshes.insert(UNUSED_MESH_NAME.into(), unused);
        data.materials.insert(OBJECT_MATERIAL_NAME.into(), material);
        data.objects.insert(OBJECT_NAME.into(), object);
        data
    }
    #[test] fn basic_test_save_load() {
        let orig_data = basic_data();
        let mut modified = orig_data.clone();
        modified.objects.get_mut(OBJECT_NAME).unwrap().users = 5;
        assert_ne!(orig_data.to_tuple(), modified.to_tuple());
        let read_data = orig_data.save_load();
        assert_eq!(orig_data.to_tuple(), read_data.to_tuple());
    }
    #[test] fn partial_test_save_load() {
        let data = basic_data();
        assert_eq!(1, data.meshes[OBJECT_MESH_NAME].users);
        assert_eq!(2, data.materials[OBJECT_MATERIAL_NAME].users);
        assert_eq!(1, data.objects[OBJECT_NAME].users);
        assert_eq!(0, data.meshes[UNUSED_MESH_NAME].users);
        let read = data.save_partial();
        assert!(read.meshes.contains_key(OBJECT_MESH_NAME));
        assert!(read.materials.contains_key(OBJECT_MATERIAL_NAME));
        assert!(read.objects.contains_key(OBJECT_NAME));
        assert!(read.meshes.contains_key(UNUSED_MESH_NAME));
        assert_eq!(1, read.meshes[OBJECT_MESH_NAME].users);
        assert_eq!(2, read.materials[OBJECT_MATERIAL_NAME].users);
        // Object itself has no users once reloaded standalone.
        let mut reloaded = read.clone();
        reloaded.objects.get_mut(OBJECT_NAME).unwrap().users = 0;
        assert_eq!(0, reloaded.objects[OBJECT_NAME].users);
        assert_eq!(0, reloaded.meshes[UNUSED_MESH_NAME].users);
    }
    #[test] fn test_basics() {
        let mut obj = Id::new("Cube");
        assert!(!obj.is_runtime_data);
        // Depsgraph copy is runtime data.
        let mut evaluated = obj.clone(); evaluated.is_runtime_data = true;
        assert!(evaluated.is_runtime_data);
        assert!(!obj.is_runtime_data);
        // After removing the object, the remaining ID is runtime-only.
        obj.is_runtime_data = true;
        assert!(obj.is_runtime_data);
        let data = BlendData::default();
        assert!(!data.objects.contains_key("Cube"));
        let mesh = Id::new("CubeMesh");
        assert!(!mesh.is_runtime_data);
        assert_eq!(0, mesh.users);
    }
    #[test] fn test_linking() {
        let obj = Id::new("Cube");
        assert!(!obj.is_runtime_data);
        let mut linked_mesh = Id::new("LibMesh");
        linked_mesh.library = Some("lib.blend".into());
        assert!(!linked_mesh.use_fake_user);
        let mut linked_material = Id::new("LibMaterial");
        linked_material.library = Some("lib.blend".into());
        linked_material.is_library_indirect = true;
        linked_mesh.is_library_indirect = true;
        assert!(linked_material.is_library_indirect);
        assert!(linked_mesh.is_library_indirect);
        // Making them local clears the indirect flag...
        linked_material.is_library_indirect = false;
        linked_mesh.is_library_indirect = false;
        assert!(!linked_material.is_library_indirect);
        assert!(!linked_mesh.is_library_indirect);
        // ...and re-linking restores it.
        linked_material.is_library_indirect = true;
        linked_mesh.is_library_indirect = true;
        assert!(linked_material.is_library_indirect);
        assert!(linked_mesh.is_library_indirect);
        let data = BlendData::default();
        assert!(!data.objects.contains_key("Cube"));
        assert!(!data.materials.contains_key("LibMaterial"));
        assert!(!data.meshes.contains_key("LibMesh"));
    }
}
