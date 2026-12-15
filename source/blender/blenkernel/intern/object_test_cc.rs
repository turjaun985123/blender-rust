//! Object-to-mesh material-slot behaviour.
//!
//! Self-contained model of the upstream test fixture: a mesh carries its
//! own material slots, an object may override individual slots, and
//! converting the object to a fresh mesh resolves each slot to the
//! object-linked material when present and to the data material otherwise.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/object_test.cc";
pub const ORIGINAL_LINES: usize = 79;
pub const STATUS: &str = "written";

/// Object type tag for a mesh object (`OB_MESH`, DNA_object_types.h).
pub const OB_MESH: i16 = 1;
pub const OB_EMPTY: i16 = 0;

/// Where a material assignment is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialAssignTarget {
    ObjectData,
    Object,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Material {
    pub name: String,
}
impl Material {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_owned() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mesh {
    pub name: String,
    pub materials: Vec<Option<Material>>,
}
impl Mesh {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_owned(), materials: Vec::new() }
    }
    pub fn totcol(&self) -> usize {
        self.materials.len()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    pub name: String,
    pub object_type: i16,
    pub data: Option<Mesh>,
    /// Object-linked slots, parallel to the data slots; `None` falls back.
    pub material_slots: Vec<Option<Material>>,
}
impl Object {
    pub fn new_mesh_object(name: &str, mesh: Mesh) -> Self {
        Self {
            name: name.to_owned(),
            object_type: OB_MESH,
            data: Some(mesh),
            material_slots: Vec::new(),
        }
    }
}

/// Minimal main data-base owning created blocks by value.
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub meshes: Vec<Mesh>,
    pub objects: Vec<Object>,
    pub materials: Vec<Material>,
}
impl Main {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_mesh(&mut self, name: &str) -> Mesh {
        let mesh = Mesh::new(name);
        self.meshes.push(mesh.clone());
        mesh
    }
    pub fn add_material(&mut self, name: &str) -> Material {
        let material = Material::new(name);
        self.materials.push(material.clone());
        material
    }
    pub fn add_mesh_object(&mut self, name: &str, mesh: Mesh) -> Object {
        let object = Object::new_mesh_object(name, mesh);
        self.objects.push(object.clone());
        object
    }
}

fn ensure_slot(slots: &mut Vec<Option<Material>>, index: usize) {
    if slots.len() <= index {
        slots.resize_with(index + 1, || None);
    }
}

/// Assign to the 1-based `slot`, growing the slot array when needed
/// (assigning slot 2 to a fresh mesh creates two slots upstream).
pub fn object_material_assign(
    object: &mut Object,
    material: Material,
    slot: usize,
    target: MaterialAssignTarget,
) {
    assert!(slot >= 1, "material slots are 1-based");
    let index = slot - 1;
    match target {
        MaterialAssignTarget::ObjectData => {
            if let Some(mesh) = object.data.as_mut() {
                ensure_slot(&mut mesh.materials, index);
                mesh.materials[index] = Some(material);
            }
        }
        MaterialAssignTarget::Object => {
            let data_len = object.data.as_ref().map_or(0, |m| m.materials.len());
            ensure_slot(&mut object.material_slots, index.max(data_len.saturating_sub(1)));
            object.material_slots[index] = Some(material);
        }
    }
}

/// Build a new mesh from `object`; object-linked materials win per slot.
pub fn mesh_new_from_object(object: &Object) -> Option<Mesh> {
    let data = object.data.as_ref()?;
    let mut materials = data.materials.clone();
    for (index, slot) in object.material_slots.iter().enumerate() {
        if let Some(material) = slot {
            ensure_slot(&mut materials, index);
            materials[index] = Some(material.clone());
        }
    }
    Some(Mesh { name: data.name.clone(), materials })
}

/// Fixture mirroring the upstream setup.
pub struct ObjectToMeshFixture {
    pub main: Main,
    pub object: Object,
    pub data_material_0: Material,
    pub data_material_1: Material,
    pub object_material: Material,
}
impl ObjectToMeshFixture {
    pub fn set_up() -> Self {
        let mut main = Main::new();
        let mesh = main.add_mesh("Mesh");
        let mut object = main.add_mesh_object("Object", mesh);
        let data_material_0 = main.add_material("DataMaterial0");
        let data_material_1 = main.add_material("DataMaterial1");
        let object_material = main.add_material("ObjectMaterial");
        object_material_assign(&mut object, data_material_0.clone(), 1, MaterialAssignTarget::ObjectData);
        object_material_assign(&mut object, data_material_1.clone(), 2, MaterialAssignTarget::ObjectData);
        Self { main, object, data_material_0, data_material_1, object_material }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_linked_material_slot_wins_over_data_slot() {
        let mut fixture = ObjectToMeshFixture::set_up();
        object_material_assign(&mut fixture.object, fixture.object_material.clone(), 2, MaterialAssignTarget::Object);
        let data = fixture.object.data.as_ref().unwrap();
        assert_eq!(data.totcol(), 2);
        assert_eq!(data.materials[1].as_ref(), Some(&fixture.data_material_1));
        let new_mesh = mesh_new_from_object(&fixture.object).expect("mesh object converts");
        assert_eq!(new_mesh.totcol(), 2);
        assert_eq!(new_mesh.materials[0].as_ref(), Some(&fixture.data_material_0));
        assert_eq!(new_mesh.materials[1].as_ref(), Some(&fixture.object_material));
    }

    #[test]
    fn data_linked_material_slots_are_kept() {
        let fixture = ObjectToMeshFixture::set_up();
        let new_mesh = mesh_new_from_object(&fixture.object).expect("mesh object converts");
        assert_eq!(new_mesh.totcol(), 2);
        assert_eq!(new_mesh.materials[0].as_ref(), Some(&fixture.data_material_0));
        assert_eq!(new_mesh.materials[1].as_ref(), Some(&fixture.data_material_1));
    }

    #[test]
    fn object_without_data_does_not_convert() {
        let object = Object {
            name: "Empty".to_owned(),
            object_type: OB_EMPTY,
            data: None,
            material_slots: Vec::new(),
        };
        assert!(mesh_new_from_object(&object).is_none());
    }

    #[test]
    fn assigning_a_far_slot_grows_with_empty_slots() {
        let mut fixture = ObjectToMeshFixture::set_up();
        object_material_assign(&mut fixture.object, fixture.object_material.clone(), 4, MaterialAssignTarget::ObjectData);
        let data = fixture.object.data.as_ref().unwrap();
        assert_eq!(data.totcol(), 4);
        assert!(data.materials[2].is_none());
        assert_eq!(data.materials[3].as_ref(), Some(&fixture.object_material));
    }
}
