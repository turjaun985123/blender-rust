//! Rust port of upstream Blender `source/blender/blenkernel/intern/geometry_set_instances.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//!
//! Evaluated geometry lookup for objects and the two `Instances` walks that
//! resolve object/collection references into geometry sets. Depsgraph
//! evaluation, modifier/subdivision mesh production and collection traversal
//! are external in Blender; here they are supplied as data on [`Object`] /
//! [`Collection`] (already-evaluated mesh ids, recursive object lists), and
//! the decision logic of the original is reproduced over that data.
//!
//! Omissions: live `Object`/`Collection` DNA, depsgraph queries, modifier
//! evaluation and mesh-wrapper materialisation (modelled as inputs).

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_set_instances.cc";
pub const ORIGINAL_LINES: u32 = 172;
pub const STATUS: &str = "written-partial";

/// Object types distinguished by this file (`OB_*` subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Mesh,
    Empty,
    Lamp,
    Camera,
    Speaker,
    Armature,
    Other,
}

/// A mesh produced by evaluation; identity stands in for the `Mesh *`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshId(pub u64);

/// 4x4 transform, column-major like Blender's `float4x4`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [[f32; 4]; 4]);

impl Mat4 {
    pub fn identity() -> Self {
        let mut m = [[0.0f32; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        Self(m)
    }
    pub fn location(&self) -> [f32; 3] {
        [self.0[3][0], self.0[3][1], self.0[3][2]]
    }
    pub fn set_location(&mut self, loc: [f32; 3]) {
        self.0[3][0] = loc[0];
        self.0[3][1] = loc[1];
        self.0[3][2] = loc[2];
    }
}

impl Default for Mat4 {
    fn default() -> Self {
        Self::identity()
    }
}

/// Minimal geometry set: an optional mesh component, an optional instances
/// component, and a name. Other component kinds are not needed here.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySet {
    pub name: String,
    pub mesh: Option<MeshId>,
    pub instances: Option<Box<Instances>>,
}

impl GeometrySet {
    pub fn from_instances(instances: Instances) -> Self {
        Self {
            name: String::new(),
            mesh: None,
            instances: Some(Box::new(instances)),
        }
    }
    pub fn has_mesh(&self) -> bool {
        self.mesh.is_some()
    }
    pub fn has_instances(&self) -> bool {
        self.instances
            .as_ref()
            .map(|i| i.instances_num() >= 1)
            .unwrap_or(false)
    }
    /// `replace_mesh(mesh, ReadOnly)`.
    pub fn replace_mesh_readonly(&mut self, mesh: MeshId) {
        self.mesh = Some(mesh);
    }
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }
}

/// An evaluated object as seen by this file.
#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub name: String,
    pub object_type: ObjectType,
    /// `DEG_object_geometry_is_evaluated`.
    pub geometry_is_evaluated: bool,
    /// `object.runtime->geometry_set_eval`.
    pub geometry_set_eval: Option<GeometrySet>,
    /// Mesh from the evaluated-object modifier path (subdivision applied).
    pub evaluated_mesh_with_subdiv: Option<MeshId>,
    /// Mesh from the no-subsurf evaluated path, if any.
    pub evaluated_mesh_no_subsurf: Option<MeshId>,
    /// `object.instance_collection` for empties.
    pub instance_collection: Option<Collection>,
    pub object_to_world: Mat4,
}

impl Object {
    pub fn new(name: impl Into<String>, object_type: ObjectType) -> Self {
        Self {
            name: name.into(),
            object_type,
            geometry_is_evaluated: true,
            geometry_set_eval: None,
            evaluated_mesh_with_subdiv: None,
            evaluated_mesh_no_subsurf: None,
            instance_collection: None,
            object_to_world: Mat4::identity(),
        }
    }
}

/// A collection: name, instance offset, and its objects already flattened
/// recursively (`FOREACH_COLLECTION_OBJECT_RECURSIVE`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Collection {
    pub name: String,
    pub instance_offset: [f32; 3],
    pub objects_recursive: Vec<Object>,
}

/// What an instance reference points at (`InstanceReference::Type`).
#[derive(Clone, Debug, PartialEq)]
pub enum InstanceReference {
    None,
    Object(Box<Object>),
    Collection(Box<Collection>),
    GeometrySet(GeometrySet),
}

impl InstanceReference {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Object(_) => "Object",
            Self::Collection(_) => "Collection",
            Self::GeometrySet(_) => "GeometrySet",
        }
    }
}

/// Instances component: per-instance reference handles and transforms, plus
/// the reference table handles index into.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Instances {
    pub references: Vec<InstanceReference>,
    pub reference_handles: Vec<i32>,
    pub transforms: Vec<Mat4>,
}

impl Instances {
    pub fn new(instances_num: usize) -> Self {
        Self {
            references: Vec::new(),
            reference_handles: vec![0; instances_num],
            transforms: vec![Mat4::identity(); instances_num],
        }
    }
    pub fn instances_num(&self) -> usize {
        self.reference_handles.len()
    }
    /// `add_reference`: returns the handle for the reference, deduplicating
    /// structurally equal references in this owned model.
    pub fn add_reference(&mut self, reference: InstanceReference) -> i32 {
        if let Some(pos) = self.references.iter().position(|r| *r == reference) {
            return pos as i32;
        }
        self.references.push(reference);
        (self.references.len() - 1) as i32
    }
    pub fn add_object_reference(&mut self, object: Object) -> i32 {
        self.add_reference(InstanceReference::Object(Box::new(object)))
    }
    pub fn add_collection_reference(&mut self, collection: Collection) -> i32 {
        self.add_reference(InstanceReference::Collection(Box::new(collection)))
    }
}

/// `add_final_mesh_as_geometry_component`: put the final evaluated mesh into
/// the set (read-only), choosing the subdiv or no-subsurf variant. The
/// mesh-wrapper `mdata` ensure is a no-op in this model.
fn add_final_mesh_as_geometry_component(
    object: &Object,
    geometry_set: &mut GeometrySet,
    apply_subdiv: bool,
) {
    let mesh = if apply_subdiv {
        object.evaluated_mesh_with_subdiv
    } else {
        object.evaluated_mesh_no_subsurf
    };
    if let Some(mesh) = mesh {
        geometry_set.replace_mesh_readonly(mesh);
    }
}

/// `object_get_evaluated_geometry_set(object, apply_subdiv = true)`.
pub fn object_get_evaluated_geometry_set(object: &Object, apply_subdiv: bool) -> GeometrySet {
    if !object.geometry_is_evaluated {
        return GeometrySet::default();
    }
    if let Some(eval) = &object.geometry_set_eval {
        let mut geometry_set = eval.clone();
        // Ensure subdivision is performed on the CPU.
        if geometry_set.has_mesh() {
            add_final_mesh_as_geometry_component(object, &mut geometry_set, apply_subdiv);
        }
        return geometry_set;
    }
    if object.object_type == ObjectType::Mesh {
        let mut geometry_set = GeometrySet::default();
        add_final_mesh_as_geometry_component(object, &mut geometry_set, apply_subdiv);
        return geometry_set;
    }
    if object.object_type == ObjectType::Empty {
        if let Some(collection) = &object.instance_collection {
            let mut instances = Instances::new(1);
            let handle = instances.add_collection_reference(collection.clone());
            instances.reference_handles[0] = handle;
            instances.transforms[0] = Mat4::identity();
            return GeometrySet::from_instances(instances);
        }
    }
    GeometrySet::default()
}

impl Instances {
    /// `Instances::foreach_referenced_geometry`.
    pub fn foreach_referenced_geometry<F: FnMut(&GeometrySet)>(&self, mut callback: F) {
        for reference in &self.references {
            match reference {
                InstanceReference::Object(object) => {
                    let set = object_get_evaluated_geometry_set(object, true);
                    callback(&set);
                }
                InstanceReference::Collection(collection) => {
                    for object in &collection.objects_recursive {
                        let set = object_get_evaluated_geometry_set(object, true);
                        callback(&set);
                    }
                }
                InstanceReference::GeometrySet(set) => callback(set),
                InstanceReference::None => {}
            }
        }
    }

    /// `Instances::ensure_geometry_instances`: rewrite every reference so it
    /// holds a geometry set, except lamp/camera/speaker/armature objects,
    /// which stay object references.
    pub fn ensure_geometry_instances(&mut self) {
        let mut new_references: Vec<InstanceReference> =
            Vec::with_capacity(self.references.len());
        for reference in std::mem::take(&mut self.references) {
            match reference {
                InstanceReference::None => {
                    new_references.push(InstanceReference::GeometrySet(GeometrySet::default()));
                }
                InstanceReference::GeometrySet(set) => {
                    new_references.push(InstanceReference::GeometrySet(set));
                }
                InstanceReference::Object(object) => {
                    if matches!(
                        object.object_type,
                        ObjectType::Lamp
                            | ObjectType::Camera
                            | ObjectType::Speaker
                            | ObjectType::Armature
                    ) {
                        new_references.push(InstanceReference::Object(object));
                        continue;
                    }
                    let mut set = object_get_evaluated_geometry_set(&object, true);
                    set.set_name(object.name.clone());
                    if set.has_instances() {
                        if let Some(instances) = set.instances.as_mut() {
                            instances.ensure_geometry_instances();
                        }
                    }
                    new_references.push(InstanceReference::GeometrySet(set));
                }
                InstanceReference::Collection(collection) => {
                    let objects = &collection.objects_recursive;
                    let mut instances = Instances::new(objects.len());
                    for (i, object) in objects.iter().enumerate() {
                        instances.reference_handles[i] =
                            instances.add_object_reference(object.clone());
                        let mut transform = object.object_to_world;
                        let loc = transform.location();
                        transform.set_location([
                            loc[0] - collection.instance_offset[0],
                            loc[1] - collection.instance_offset[1],
                            loc[2] - collection.instance_offset[2],
                        ]);
                        instances.transforms[i] = transform;
                    }
                    instances.ensure_geometry_instances();
                    let mut set = GeometrySet::from_instances(instances);
                    set.set_name(collection.name.clone());
                    new_references.push(InstanceReference::GeometrySet(set));
                }
            }
        }
        self.references = new_references;
    }
}

/// Count referenced geometry sets by whether they contain a mesh; a small
/// convenience built on `foreach_referenced_geometry` for callers/tests.
pub fn referenced_mesh_counts(instances: &Instances) -> HashMap<bool, usize> {
    let mut counts = HashMap::new();
    instances.foreach_referenced_geometry(|set| {
        *counts.entry(set.has_mesh()).or_insert(0) += 1;
    });
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh_object(name: &str) -> Object {
        let mut object = Object::new(name, ObjectType::Mesh);
        object.evaluated_mesh_with_subdiv = Some(MeshId(2));
        object.evaluated_mesh_no_subsurf = Some(MeshId(1));
        object
    }

    #[test]
    fn unevaluated_object_gives_empty_set() {
        let mut object = mesh_object("Cube");
        object.geometry_is_evaluated = false;
        assert_eq!(
            object_get_evaluated_geometry_set(&object, true),
            GeometrySet::default()
        );
    }

    #[test]
    fn subdiv_choice_selects_mesh() {
        let object = mesh_object("Cube");
        assert_eq!(
            object_get_evaluated_geometry_set(&object, true).mesh,
            Some(MeshId(2))
        );
        assert_eq!(
            object_get_evaluated_geometry_set(&object, false).mesh,
            Some(MeshId(1))
        );
    }

    #[test]
    fn eval_set_mesh_is_replaced_by_final_mesh() {
        let mut object = mesh_object("Cube");
        let mut eval = GeometrySet::default();
        eval.mesh = Some(MeshId(99));
        object.geometry_set_eval = Some(eval);
        assert_eq!(
            object_get_evaluated_geometry_set(&object, false).mesh,
            Some(MeshId(1))
        );
    }

    #[test]
    fn empty_with_collection_instances_it_once() {
        let mut object = Object::new("Empty", ObjectType::Empty);
        object.instance_collection = Some(Collection {
            name: "Col".into(),
            instance_offset: [0.0; 3],
            objects_recursive: vec![mesh_object("Cube")],
        });
        let set = object_get_evaluated_geometry_set(&object, true);
        let instances = set.instances.expect("instances");
        assert_eq!(instances.instances_num(), 1);
        assert_eq!(instances.transforms[0], Mat4::identity());
        assert!(matches!(
            instances.references[0],
            InstanceReference::Collection(_)
        ));
    }

    #[test]
    fn ensure_keeps_lamp_but_resolves_mesh_and_none() {
        let mut instances = Instances::new(3);
        instances.add_reference(InstanceReference::None);
        instances.add_object_reference(Object::new("Lamp", ObjectType::Lamp));
        instances.add_object_reference(mesh_object("Cube"));
        instances.ensure_geometry_instances();
        assert!(matches!(
            instances.references[0],
            InstanceReference::GeometrySet(_)
        ));
        assert!(matches!(
            instances.references[1],
            InstanceReference::Object(_)
        ));
        match &instances.references[2] {
            InstanceReference::GeometrySet(set) => {
                assert_eq!(set.name, "Cube");
                assert_eq!(set.mesh, Some(MeshId(2)));
            }
            other => panic!("expected geometry set, got {}", other.type_name()),
        }
    }

    #[test]
    fn ensure_collection_offsets_transforms_and_names_set() {
        let mut cube = mesh_object("Cube");
        cube.object_to_world.set_location([5.0, 0.0, 0.0]);
        let collection = Collection {
            name: "Col".into(),
            instance_offset: [2.0, 0.0, 0.0],
            objects_recursive: vec![cube],
        };
        let mut instances = Instances::new(1);
        instances.add_collection_reference(collection);
        instances.ensure_geometry_instances();
        match &instances.references[0] {
            InstanceReference::GeometrySet(set) => {
                assert_eq!(set.name, "Col");
                let inner = set.instances.as_ref().expect("inner instances");
                assert_eq!(inner.transforms[0].location(), [3.0, 0.0, 0.0]);
                assert!(matches!(
                    inner.references[0],
                    InstanceReference::GeometrySet(_)
                ));
            }
            other => panic!("expected geometry set, got {}", other.type_name()),
        }
    }

    #[test]
    fn foreach_visits_collection_objects_recursively() {
        let collection = Collection {
            name: "Col".into(),
            instance_offset: [0.0; 3],
            objects_recursive: vec![mesh_object("A"), mesh_object("B")],
        };
        let mut instances = Instances::new(1);
        instances.add_collection_reference(collection);
        let counts = referenced_mesh_counts(&instances);
        assert_eq!(counts.get(&true), Some(&2));
    }
}
