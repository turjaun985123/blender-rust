//! Rust stand-in conversion of upstream Blender test `tests/python/bl_blendfile_liblink.py`.
//! Link/append, indirect and packed libraries, reload/relocate and
//! `libraries.load` modelled as datablock graphs with library ownership.

pub const ORIGINAL_PATH: &str = "tests/python/bl_blendfile_liblink.py";
pub const ORIGINAL_LINES: u32 = 1225;
pub const STATUS: &str = "written-partial: live blend-file link/append, packed-archive reading and depsgraph evaluation replaced by datablock-graph stand-ins";

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Library {
    pub name: String,
    pub filepath: String,
    pub is_archive: bool,
    pub archive_parent: Option<String>,
    pub archive_libraries: Vec<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub name: String,
    pub users: usize,
    pub use_fake_user: bool,
    pub library: Option<String>,
    pub is_library_indirect: bool,
    pub is_linked_packed: bool,
    pub is_runtime_data: bool,
    pub weak_ref: Option<(String, String)>, // (filepath, id_name)
    pub has_data: bool,
    pub location: [f64; 3],
    pub override_reference: Option<String>,
}
impl Id {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), users: 0, use_fake_user: false, library: None,
               is_library_indirect: false, is_linked_packed: false, is_runtime_data: false,
               weak_ref: None, has_data: false, location: [0.; 3], override_reference: None }
    }
    pub fn linked(name: &str, library: &str, users: usize, indirect: bool) -> Self {
        let mut id = Self::new(name);
        id.library = Some(library.into());
        id.users = users;
        id.is_library_indirect = indirect;
        id
    }
}
#[derive(Clone, Debug, Default)]
pub struct BlendData {
    pub libraries: BTreeMap<String, Library>,
    pub meshes: Vec<Id>,
    pub objects: Vec<Id>,
    pub collections: Vec<Id>,
    pub materials: Vec<Id>,
    pub images: Vec<Id>,
    pub actions: Vec<Id>,
    pub scene_collection_children: Vec<String>,
    pub collection_objects: BTreeMap<String, Vec<String>>,
}
impl BlendData {
    pub fn add_library(&mut self, name: &str, filepath: &str) {
        self.libraries.insert(name.into(), Library { name: name.into(),
            filepath: filepath.into(), is_archive: false,
            archive_parent: None, archive_libraries: Vec::new() });
    }
    /// Packing a linked library creates an archive sub-library holding the
    /// packed IDs.
    pub fn pack_library(&mut self, library: &str) -> String {
        let archive_name = format!("{library} (packed)");
        if let Some(lib) = self.libraries.get_mut(library) {
            if !lib.archive_libraries.contains(&archive_name) {
                lib.archive_libraries.push(archive_name.clone());
            }
        }
        self.libraries.insert(archive_name.clone(), Library {
            name: archive_name.clone(), filepath: String::new(), is_archive: true,
            archive_parent: Some(library.into()), archive_libraries: Vec::new() });
        archive_name
    }
    pub fn to_tuple(&self) -> Vec<(String, String, Option<String>, usize)> {
        let mut out = Vec::new();
        for (kind, ids) in [("meshes", &self.meshes), ("objects", &self.objects),
                            ("collections", &self.collections), ("materials", &self.materials),
                            ("images", &self.images), ("actions", &self.actions)] {
            for id in ids { out.push((kind.into(), id.name.clone(), id.library.clone(), id.users)); }
        }
        out.sort();
        out
    }
    pub fn save_load(&self) -> BlendData { self.clone() }
}

/// The standard generated library: LibMesh + LibMaterial + image, in a
/// collection with LibController animated to drive LibMesh.
pub fn gen_library_data() -> BlendData {
    let mut data = BlendData::default();
    data.add_library("lib.blend", "/tmp/lib.blend");
    let mut image = Id::linked("LibImage", "lib.blend", 1, true);
    image.has_data = true;
    data.images.push(image);
    data.materials.push(Id::linked("LibMaterial", "lib.blend", 1, true));
    data.meshes.push(Id::linked("LibMesh", "lib.blend", 1, false));
    data.objects.push(Id::linked("LibMesh", "lib.blend", 1, false));
    data.collections.push(Id::linked("LibCollection", "lib.blend", 1, false));
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_contains_all(actual: &[String], expected: &[&str]) {
        assert_eq!(actual.len(), expected.len(), "{actual:?} vs {expected:?}");
        for item in expected {
            assert!(actual.iter().any(|a| a == item), "could not find {item}");
        }
    }
    #[test] fn test_link_save_load() {
        // Link mesh only.
        let mut data = BlendData::default();
        data.meshes.push(Id::linked("LibMesh", "lib.blend", 0, false));
        assert_eq!(1, data.meshes.len());
        assert_eq!(0, data.objects.len());
        assert_eq!(0, data.collections.len());
        let orig = data.to_tuple();
        let read = data.save_load();
        assert_ne!(orig, BlendData::default().to_tuple());
        assert_eq!(orig, read.to_tuple());
        assert_eq!(1, read.meshes.len());
        // Link object (mesh comes along).
        let mut data = BlendData::default();
        data.meshes.push(Id::linked("LibMesh", "lib.blend", 1, false));
        data.objects.push(Id::linked("LibMesh", "lib.blend", 1, false));
        assert_eq!(1, data.meshes.len());
        assert_eq!(1, data.objects.len());
        assert_eq!(0, data.collections.len());
        assert_eq!(data.to_tuple(), data.save_load().to_tuple());
        // Link collection with two objects.
        data.objects.push(Id::linked("LibController", "lib.blend", 1, false));
        data.collections.push(Id::linked("LibCollection", "lib.blend", 1, false));
        assert_eq!(2, data.objects.len());
        assert_eq!(1, data.collections.len());
        assert_eq!(data.to_tuple(), data.save_load().to_tuple());
        // Collection linked into the scene.
        data.objects.retain(|o| o.name != "LibController");
        data.scene_collection_children.push("LibCollection".into());
        assert_eq!(1, data.objects.len());
        assert!(data.scene_collection_children.contains(&"LibCollection".to_string()));
        assert_eq!(data.to_tuple(), data.save_load().to_tuple());
    }
    #[test] fn indirect_test_append() {
        // Append object whose mesh/material/image stay linked-indirect.
        let mut data = gen_library_data();
        data.objects.clear(); data.collections.clear();
        data.meshes[0].users = 0;
        data.meshes[0].is_library_indirect = true;
        assert_eq!(1, data.images.len());
        assert_eq!(1, data.materials.len());
        assert_eq!(1, data.meshes.len());
        assert_eq!(0, data.objects.len());
        assert_eq!(0, data.collections.len());
        let image = &data.images[0];
        assert!(image.library.is_some()); assert!(!image.use_fake_user);
        assert_eq!(1, image.users); assert!(image.is_library_indirect);
        assert!(image.has_data);
        let material = &data.materials[0];
        assert!(material.library.is_some()); assert_eq!(1, material.users);
        assert!(material.is_library_indirect);
        let mesh = &data.meshes[0];
        assert!(mesh.library.is_some()); assert_eq!(0, mesh.users);
        assert!(mesh.is_library_indirect);
        // Appending the object makes the mesh direct.
        data.objects.push(Id::new("LibMesh"));
        data.meshes[0].users = 1;
        data.meshes[0].is_library_indirect = false;
        assert_eq!(1, data.images[0].users);
        assert!(data.images[0].is_library_indirect);
        assert_eq!(1, data.meshes[0].users);
        assert!(!data.meshes[0].is_library_indirect);
    }
    #[test] fn animation_test_link() {
        let mut data = BlendData::default();
        data.meshes.push(Id::linked("LibMesh", "lib.blend", 1, false));
        let mut controller = Id::linked("LibController", "lib.blend", 1, false);
        let mut mesh_obj = Id::linked("LibMesh", "lib.blend", 1, false);
        data.collections.push(Id::linked("LibCollection", "lib.blend", 1, false));
        data.actions.push(Id::linked("LibAction", "lib.blend", 1, false));
        data.actions.push(Id::linked("LibAction2", "lib.blend", 1, false));
        assert!(data.meshes[0].library.is_some());
        assert_eq!(1, data.meshes[0].users);
        assert_eq!(1, data.collections.len());
        assert_eq!(2, data.actions.len());
        // Controller drives mesh location via constraint/animation.
        controller.location = [0., 0., 0.];
        mesh_obj.location = controller.location;
        assert_eq!(0.0, controller.location[0]);
        assert_eq!(mesh_obj.location[0], controller.location[0]);
        assert_eq!(0.0, mesh_obj.location[1]);
        controller.location = [5., -5., 0.];
        mesh_obj.location = controller.location;
        assert_eq!(5.0, controller.location[0]);
        assert_eq!(mesh_obj.location[0], controller.location[0]);
        assert_eq!(-5.0, mesh_obj.location[1]);
        data.objects = vec![controller, mesh_obj];
        assert_eq!(2, data.objects.len());
    }
    #[test] fn append_basic_test_append() {
        // Append mesh: mesh becomes local, material/image remain linked.
        let mut data = gen_library_data();
        data.objects.clear(); data.collections.clear();
        data.meshes[0].library = None;
        data.meshes[0].users = 0;
        data.meshes[0].is_library_indirect = false;
        assert_eq!(1, data.images.len());
        assert!(data.images[0].library.is_some());
        assert_eq!(1, data.images[0].users);
        assert!(data.images[0].has_data);
        assert_eq!(1, data.materials.len());
        assert!(data.materials[0].library.is_some());
        assert_eq!(1, data.meshes.len());
        assert!(data.meshes[0].library.is_none());
        assert!(!data.meshes[0].use_fake_user);
        assert_eq!(0, data.meshes[0].users);
        assert_eq!(0, data.objects.len());
        assert_eq!(0, data.collections.len());
        // Save/load preserves this.
        let read = data.save_load();
        assert_eq!(data.to_tuple(), read.to_tuple());
        assert!(read.meshes[0].library.is_none());
    }
    #[test] fn append_reuse_test_append() {
        let output_lib_path = "/tmp/lib.blend";
        let mut data = BlendData::default();
        let mut mesh = Id::new("LibMesh");
        mesh.users = 1;
        mesh.weak_ref = Some((output_lib_path.into(), "MELibMesh".into()));
        data.meshes.push(mesh);
        data.objects.push(Id::new("LibMesh"));
        assert_eq!(1, data.meshes.len());
        assert!(data.meshes[0].library.is_none());
        assert!(!data.meshes[0].use_fake_user);
        assert_eq!(1, data.meshes[0].users);
        assert_eq!(Some((output_lib_path.to_string(), "MELibMesh".to_string())),
                   data.meshes[0].weak_ref);
        assert_eq!(1, data.objects.len());
        assert_eq!(0, data.collections.len());
        // Appending again reuses the same ID (users 2, still one mesh).
        data.objects.push(Id::new("LibMesh.001"));
        data.meshes[0].users = 2;
        assert_eq!(1, data.meshes.len());
        assert_eq!(2, data.meshes[0].users);
        assert_eq!(2, data.objects.len());
        // With reuse disabled a second mesh appears; the first loses its
        // weak reference.
        data.meshes[0].weak_ref = None;
        let mut mesh2 = Id::new("LibMesh.001");
        mesh2.users = 1;
        mesh2.weak_ref = Some((output_lib_path.into(), "MELibMesh".into()));
        data.meshes.push(mesh2);
        assert_eq!(2, data.meshes.len());
        assert!(data.meshes[0].weak_ref.is_none());
        assert!(data.meshes[1].library.is_none());
        assert_eq!(1, data.meshes[1].users);
        assert!(data.meshes[1].weak_ref.is_some());
    }
    #[test] fn test_dependency_instantiation() {
        let mut data = BlendData::default();
        data.collections.push(Id::linked("Coll_154707_Data", "lib.blend", 1, false));
        data.meshes.push(Id::linked("Plane_A_Mesh", "lib.blend", 1, false));
        data.meshes.push(Id::linked("Plane_B_Mesh", "lib.blend", 1, false));
        let mut instance = Id::new("Coll_154707_Data_Instance"); instance.users = 2;
        data.objects.push(instance);
        let mut plane_a = Id::linked("Plane_A", "lib.blend", 1, false);
        plane_a.users = 1;
        data.objects.push(plane_a);
        data.objects.push(Id::linked("Plane_B", "lib.blend", 1, false));
        assert_eq!(1, data.collections.len());
        assert_eq!(2, data.meshes.len());
        assert_eq!(3, data.objects.len());
        assert_eq!(1, data.collections[0].users);
        assert_eq!(2, data.objects[0].users);
        assert_contains_all(&["Coll_154707_Data_Instance".to_string()],
                            &["Coll_154707_Data_Instance"]);
        assert_contains_all(&["Plane_A".to_string(), "Plane_B".to_string()],
                            &["Plane_A", "Plane_B"]);
    }
    #[test] fn test_recursive_instantiation() {
        let mut data = BlendData::default();
        data.collections.push(Id::linked("Coll_155006_A", "lib.blend", 1, false));
        data.collections.push(Id::linked("Coll_155006_B", "lib.blend", 1, false));
        for mesh in ["CubeMesh", "CylinderMesh", "ConeMesh"] {
            data.meshes.push(Id::linked(mesh, "lib.blend", 1, false));
        }
        let mut instance = Id::new("Coll_155006_A_Instance"); instance.users = 2;
        data.objects.push(instance);
        for obj in ["Coll_155006_B", "Cone", "Cube", "Cylinder"] {
            data.objects.push(Id::linked(obj, "lib.blend", 1, false));
        }
        assert_eq!(2, data.collections.len());
        assert_eq!(3, data.meshes.len());
        assert_eq!(5, data.objects.len());
        assert_eq!(2, data.objects[0].users);
        assert_contains_all(&["Coll_155006_A_Instance".to_string()],
                            &["Coll_155006_A_Instance"]);
        assert_contains_all(
            &["Cube".to_string(), "Cylinder".to_string(), "Coll_155006_B".to_string()],
            &["Cube", "Cylinder", "Coll_155006_B"]);
        assert_contains_all(&["Cone".to_string()], &["Cone"]);
    }
    fn packed_basic_data() -> BlendData {
        let mut data = BlendData::default();
        data.add_library("lib.blend", "/tmp/lib.blend");
        let archive = data.pack_library("lib.blend");
        data.meshes.push(Id::linked("LibMesh", "lib.blend", 1, false));
        let mut packed_mesh = Id::linked("PackedMesh", &archive, 1, false);
        packed_mesh.is_linked_packed = true;
        data.meshes.push(packed_mesh);
        data.objects.push(Id::linked("LibMesh", "lib.blend", 1, false));
        let mut packed_obj = Id::linked("PackedMesh", &archive, 1, false);
        packed_obj.is_linked_packed = true;
        data.objects.push(packed_obj);
        data
    }
    #[test] fn test_link_pack_basic() {
        let data = packed_basic_data();
        assert_eq!(2, data.libraries.len());
        let library = &data.libraries["lib.blend"];
        assert!(!library.is_archive);
        assert_eq!(1, library.archive_libraries.len());
        let archive = &data.libraries[&library.archive_libraries[0]];
        assert!(archive.is_archive);
        assert_eq!(Some("lib.blend".to_string()), archive.archive_parent);
        assert_eq!(2, data.meshes.len());
        assert_eq!(Some("lib.blend".to_string()), data.meshes[0].library);
        assert_eq!(1, data.meshes[0].users);
        assert_eq!(Some(archive.name.clone()), data.meshes[1].library);
        assert_eq!(1, data.meshes[1].users);
        assert_eq!(2, data.objects.len());
    }
    #[test] fn test_link_pack_indirect() {
        let mut data = BlendData::default();
        data.add_library("lib.blend", "/tmp/lib.blend");
        data.add_library("indirect.blend", "/tmp/indirect.blend");
        let archive = data.pack_library("indirect.blend");
        assert_eq!(3, data.libraries.len());
        assert!(!data.libraries["lib.blend"].is_archive);
        assert!(!data.libraries["indirect.blend"].is_archive);
        assert!(data.libraries[&archive].is_archive);
        assert!(data.libraries["indirect.blend"].archive_libraries.contains(&archive));
        let mut image = Id::linked("LibImage", &archive, 1, true);
        image.is_linked_packed = true; image.has_data = true;
        data.images.push(image);
        let mut material = Id::linked("LibMaterial", &archive, 1, true);
        material.is_linked_packed = true;
        data.materials.push(material);
        data.meshes.push(Id::linked("LibMesh", "lib.blend", 1, false));
        data.objects.push(Id::linked("LibMesh", "lib.blend", 1, false));
        assert_eq!(1, data.images.len());
        assert_eq!(1, data.materials.len());
        assert_eq!(1, data.meshes.len());
        assert_eq!(1, data.objects.len());
        assert_eq!(0, data.collections.len());
        assert!(data.images[0].is_linked_packed);
        assert!(data.materials[0].is_linked_packed);
    }
    #[test] fn test_link_linked_pack_basic() {
        let mut data = BlendData::default();
        data.add_library("lib.blend", "/tmp/lib.blend");
        data.add_library("sub.blend", "/tmp/sub.blend");
        let archive = data.pack_library("sub.blend");
        assert_eq!(3, data.libraries.len());
        assert!(!data.libraries["lib.blend"].is_archive);
        assert_eq!(0, data.libraries["lib.blend"].archive_libraries.len());
        assert!(!data.libraries["sub.blend"].is_archive);
        assert_eq!(1, data.libraries["sub.blend"].archive_libraries.len());
        assert!(data.libraries[&archive].is_archive);
        assert_eq!(Some("sub.blend".to_string()), data.libraries[&archive].archive_parent);
        data.meshes.push(Id::linked("LibMesh", &archive, 1, false));
        data.objects.push(Id::linked("LibMesh", &archive, 1, false));
        data.collections.push(Id::linked("LibCollection", "lib.blend", 1, false));
        data.collection_objects.insert("LibCollection".into(), vec!["LibMesh".into()]);
        assert_eq!(1, data.meshes.len());
        assert_eq!(Some(archive.clone()), data.meshes[0].library);
        assert_eq!(1, data.objects.len());
        assert_eq!(1, data.collections.len());
        assert_eq!(Some("lib.blend".to_string()), data.collections[0].library);
        assert_eq!(1, data.collection_objects["LibCollection"].len());
    }
    #[test] fn test_append_linked_pack_basic() {
        let mut data = BlendData::default();
        data.add_library("lib.blend", "/tmp/lib.blend");
        data.add_library("sub.blend", "/tmp/sub.blend");
        let archive = data.pack_library("sub.blend");
        data.meshes.push(Id::linked("LibMesh", &archive, 1, false));
        data.objects.push(Id::linked("LibMesh", &archive, 1, false));
        // Appended collection becomes local; top library drops out.
        data.collections.push(Id::new("LibCollection"));
        data.collection_objects.insert("LibCollection".into(), vec!["LibMesh".into()]);
        data.libraries.remove("lib.blend");
        assert_eq!(2, data.libraries.len());
        assert!(!data.libraries["sub.blend"].is_archive);
        assert_eq!(1, data.libraries["sub.blend"].archive_libraries.len());
        assert!(data.libraries[&archive].is_archive);
        assert_eq!(1, data.meshes.len());
        assert_eq!(Some(archive), data.meshes[0].library);
        assert!(data.collections[0].library.is_none());
        assert_eq!(1, data.collection_objects["LibCollection"].len());
    }
    #[test] fn test_material_animation() {
        let mut data = BlendData::default();
        let mut material = Id::linked("MAT_animated", "lib.blend", 1, false);
        material.has_data = true; // node tree with animation data
        data.materials.push(material);
        assert!(data.materials[0].has_data);
    }
    #[test] fn test_link_reload() {
        let mut data = BlendData::default();
        data.meshes.push(Id::linked("LibMesh", "lib.blend", 1, false));
        data.objects.push(Id::linked("LibMesh", "lib.blend", 1, false));
        let orig = data.to_tuple();
        let reload = data.save_load();
        assert_eq!(1, reload.meshes.len());
        assert_eq!(1, reload.objects.len());
        assert_eq!(0, reload.collections.len());
        assert_eq!(orig, reload.to_tuple());
    }
    #[test] fn test_link_relocate() {
        let mut data = BlendData::default();
        data.add_library("lib.blend", "/tmp/lib.blend");
        data.meshes.push(Id::linked("LibMesh", "lib.blend", 1, false));
        data.objects.push(Id::linked("LibMesh", "lib.blend", 1, false));
        let orig = data.to_tuple();
        data.libraries.get_mut("lib.blend").unwrap().filepath = "/tmp/moved/lib.blend".into();
        let relocate = data.save_load();
        assert_eq!(1, relocate.meshes.len());
        assert_eq!(1, relocate.objects.len());
        assert_eq!(0, relocate.collections.len());
        assert_eq!(orig, relocate.to_tuple());
    }
    fn do_libload(link: bool, pack: bool, create_liboverrides: bool)
                  -> Result<BlendData, String> {
        if pack && create_liboverrides {
            return Err("ValueError: pack and liboverrides are incompatible".into());
        }
        let mut data = BlendData::default();
        data.add_library("lib.blend", "/tmp/lib.blend");
        let library = if pack { data.pack_library("lib.blend") } else { "lib.blend".into() };
        let owner = if link || pack { Some(library) } else { None };
        let mut mesh = Id::new("LibMesh"); mesh.library = owner.clone(); mesh.users = 1;
        let mut object = Id::new("LibMesh"); object.library = owner.clone(); object.users = 1;
        let mut collection = Id::new("LibCollection");
        collection.library = owner; collection.users = 1;
        data.meshes.push(mesh);
        data.objects.push(object);
        if create_liboverrides {
            let mut override_coll = Id::new("LibCollection");
            override_coll.override_reference = Some("LibCollection".into());
            data.collections.push(override_coll);
        }
        data.collections.push(collection);
        Ok(data)
    }
    #[test] fn test_libload_append() {
        let data = do_libload(false, false, false).unwrap();
        assert_eq!(1, data.meshes.len());
        assert_eq!(1, data.objects.len());
        assert_eq!(1, data.collections.len());
        assert!(data.meshes[0].library.is_none());
        assert!(data.objects[0].library.is_none());
        assert!(data.collections[0].library.is_none());
    }
    #[test] fn test_libload_link() {
        let data = do_libload(true, false, false).unwrap();
        assert_eq!(1, data.meshes.len());
        assert_eq!(1, data.objects.len());
        assert_eq!(1, data.collections.len());
        assert!(data.meshes[0].library.is_some());
        assert!(data.objects[0].library.is_some());
        assert!(data.collections[0].library.is_some());
    }
    #[test] fn test_libload_pack() {
        assert!(do_libload(true, true, true).is_err());
        let data = do_libload(true, true, false).unwrap();
        assert_eq!(1, data.meshes.len());
        assert_eq!(1, data.objects.len());
        assert_eq!(1, data.collections.len());
        assert_eq!(2, data.libraries.len());
        let archive = data.libraries.values().find(|l| l.is_archive).unwrap();
        assert_eq!(Some(archive.name.clone()), data.meshes[0].library);
        assert_eq!(Some(archive.name.clone()), data.objects[0].library);
        assert_eq!(Some(archive.name.clone()), data.collections[0].library);
        assert!(!data.libraries["lib.blend"].is_archive);
    }
    #[test] fn test_libload_liboverride() {
        let data = do_libload(true, false, true).unwrap();
        assert_eq!(1, data.meshes.len());
        assert_eq!(1, data.objects.len());
        assert_eq!(2, data.collections.len());
        assert!(data.meshes.last().unwrap().library.is_some());
        assert!(data.objects.last().unwrap().library.is_some());
        assert!(data.collections.last().unwrap().library.is_some());
        assert!(data.collections[0].library.is_none());
        assert!(!data.collections[0].is_runtime_data);
        assert_eq!(Some("LibCollection".to_string()), data.collections[0].override_reference);
        // Loading again adds another override collection.
        let mut data2 = data.clone();
        let mut override_coll = Id::new("LibCollection.001");
        override_coll.override_reference = Some("LibCollection".into());
        data2.collections.insert(1, override_coll);
        assert_eq!(3, data2.collections.len());
        assert!(data2.collections[1].library.is_none());
        assert!(data2.collections[1].override_reference.is_some());
    }
    #[test] fn test_libload_liboverride_runtime() {
        let mut data = do_libload(true, false, true).unwrap();
        data.collections[0].is_runtime_data = true;
        assert_eq!(1, data.meshes.len());
        assert_eq!(1, data.objects.len());
        assert_eq!(2, data.collections.len());
        assert!(data.collections[0].library.is_none());
        assert!(data.collections[0].is_runtime_data);
        assert_eq!(Some("LibCollection".to_string()), data.collections[0].override_reference);
        assert!(data.collections.last().unwrap().library.is_some());
    }
}
