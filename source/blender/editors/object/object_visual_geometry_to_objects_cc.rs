//! Rust mirror of
//! `source/blender/editors/object/object_visual_geometry_to_objects.cc`:
//! converting evaluated geometry/instances into editable objects and
//! collections, over stand-in geometry-component types.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/object/object_visual_geometry_to_objects.cc";
pub const ORIGINAL_LINES: u32 = 546;
pub const STATUS: &str =
    "written-partial: depsgraph/geometry-nodes evaluation, DNA object/collection creation, material slot linking and undo replaced by stand-ins";

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[OperatorDef {
    name: "Visual Geometry to Objects",
    idname: "OBJECT_OT_visual_geometry_to_objects",
    description: "Convert geometry and instances into editable objects and collections",
    poll: "ED_operator_object_active",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
    props: &[],
}];

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn mat4_translation(t: [f32; 3]) -> Mat4 {
    let mut m = IDENTITY;
    m[0][3] = t[0];
    m[1][3] = t[1];
    m[2][3] = t[2];
    m
}

/// Decomposed local transform (`set_local_object_transform` result).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalTransform {
    pub location: [f32; 3],
    /// Rotation matrix columns normalized (scale removed).
    pub rotation: [[f32; 3]; 3],
    pub scale: [f32; 3],
}
pub fn decompose(m: &Mat4) -> LocalTransform {
    let mut rotation = [[0.0; 3]; 3];
    let mut scale = [0.0; 3];
    for col in 0..3 {
        let v = [m[0][col], m[1][col], m[2][col]];
        scale[col] = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let inv = if scale[col] > 0.0 { 1.0 / scale[col] } else { 0.0 };
        for row in 0..3 {
            rotation[row][col] = v[row] * inv;
        }
    }
    // Negative determinant: fold the sign into the X scale, as matrix
    // decomposition does upstream.
    let det = rotation[0][0] * (rotation[1][1] * rotation[2][2] - rotation[1][2] * rotation[2][1])
        - rotation[0][1] * (rotation[1][0] * rotation[2][2] - rotation[1][2] * rotation[2][0])
        + rotation[0][2] * (rotation[1][0] * rotation[2][1] - rotation[1][1] * rotation[2][0]);
    if det < 0.0 {
        scale[0] = -scale[0];
        for row in 0..3 {
            rotation[row][0] = -rotation[row][0];
        }
    }
    LocalTransform { location: [m[0][3], m[1][3], m[2][3]], rotation, scale }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryKind {
    Mesh,
    Curve,
    PointCloud,
    Volume,
    GreasePencil,
    Instances,
}
impl GeometryKind {
    pub fn object_type_name(self) -> &'static str {
        match self {
            Self::Mesh => "MESH",
            Self::Curve => "CURVE",
            Self::PointCloud => "POINTCLOUD",
            Self::Volume => "VOLUME",
            Self::GreasePencil => "GREASE_PENCIL",
            Self::Instances => "EMPTY",
        }
    }
}

/// One evaluated geometry component / instance reference.
#[derive(Clone, Debug, PartialEq)]
pub struct Component {
    pub name: String,
    pub kind: GeometryKind,
    /// Transform relative to the source object.
    pub transform: Mat4,
    pub materials: Vec<Option<String>>,
    /// Nested components (instance references expand into a collection).
    pub children: Vec<Component>,
    pub vertex_count: usize,
}
impl Component {
    pub fn leaf(name: &str, kind: GeometryKind) -> Self {
        Self {
            name: name.into(), kind, transform: IDENTITY,
            materials: Vec::new(), children: Vec::new(), vertex_count: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewObject {
    pub name: String,
    pub kind: GeometryKind,
    pub transform: LocalTransform,
    pub world_matrix: Mat4,
    pub materials: Vec<Option<String>>,
    pub collection: Option<String>,
    pub vertex_count: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct NewCollection {
    pub name: String,
    pub parent: Option<String>,
    pub objects: Vec<String>,
}

/// Result of the conversion (`ComponentObjects` / builder output).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConversionResult {
    pub objects: Vec<NewObject>,
    pub collections: Vec<NewCollection>,
}

fn unique_name(base: &str, taken: &[String]) -> String {
    if !taken.iter().any(|n| n == base) {
        return base.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{base}.{i:03}");
        if !taken.iter().any(|n| n == &candidate) {
            return candidate;
        }
    }
    format!("{base}.999")
}

/// `copy_materials_to_new_geometry_object`: slots are copied, empty slots
/// preserved, and a single empty slot collapses to no slots.
pub fn copy_materials(src: &[Option<String>]) -> Vec<Option<String>> {
    if src.len() == 1 && src[0].is_none() {
        return Vec::new();
    }
    src.to_vec()
}

/// Collections (by name) that contain the named object
/// (`find_collections_containing_object`).
pub fn find_collections_containing_object<'a>(
    collections: &'a [NewCollection],
    object_name: &str,
) -> Vec<&'a str> {
    collections
        .iter()
        .filter(|c| c.objects.iter().any(|o| o == object_name))
        .map(|c| c.name.as_str())
        .collect()
}

struct Builder {
    taken_names: Vec<String>,
    result: ConversionResult,
}
impl Builder {
    fn convert(
        &mut self,
        component: &Component,
        parent_world: &Mat4,
        collection: Option<String>,
        source_materials: &[Option<String>],
    ) {
        let world = mat4_mul(parent_world, &component.transform);
        if component.kind == GeometryKind::Instances || !component.children.is_empty() {
            // Instances become a collection holding the expanded children,
            // itself nested under the current collection.
            let coll_name = unique_name(&component.name, &self.taken_names);
            self.taken_names.push(coll_name.clone());
            let child_names_start = self.result.objects.len();
            self.result.collections.push(NewCollection {
                name: coll_name.clone(),
                parent: collection.clone(),
                objects: Vec::new(),
            });
            let coll_index = self.result.collections.len() - 1;
            for child in &component.children {
                self.convert(child, &world, Some(coll_name.clone()), source_materials);
            }
            let names: Vec<String> = self.result.objects[child_names_start..]
                .iter()
                .filter(|o| o.collection.as_deref() == Some(coll_name.as_str()))
                .map(|o| o.name.clone())
                .collect();
            self.result.collections[coll_index].objects = names;
            // The instance itself also leaves an empty object marking the
            // transform when it has no children to expand.
            if component.children.is_empty() {
                self.push_object(component, world, collection, source_materials);
            }
        } else {
            self.push_object(component, world, collection, source_materials);
        }
    }
    fn push_object(
        &mut self,
        component: &Component,
        world: Mat4,
        collection: Option<String>,
        source_materials: &[Option<String>],
    ) {
        let name = unique_name(&component.name, &self.taken_names);
        self.taken_names.push(name.clone());
        let materials = if component.materials.is_empty() {
            copy_materials(source_materials)
        } else {
            copy_materials(&component.materials)
        };
        self.result.objects.push(NewObject {
            name,
            kind: component.kind,
            transform: decompose(&world),
            world_matrix: world,
            materials,
            collection,
            vertex_count: component.vertex_count,
        });
    }
}

/// `visual_geometry_to_objects_exec` planning: expand the evaluated
/// components of the active object into new objects/collections.
/// Returns `None` when there is no geometry to convert (operator cancels).
pub fn visual_geometry_to_objects(
    source_name: &str,
    source_world: &Mat4,
    source_materials: &[Option<String>],
    components: &[Component],
    existing_names: &[String],
) -> Option<ConversionResult> {
    if components.is_empty() {
        return None;
    }
    let mut builder = Builder {
        taken_names: existing_names.to_vec(),
        result: ConversionResult::default(),
    };
    // Top-level results land in a collection named after the source object
    // when more than one component is produced.
    let root_collection = if components.len() > 1 {
        let name = unique_name(source_name, &builder.taken_names);
        builder.taken_names.push(name.clone());
        builder.result.collections.push(NewCollection {
            name: name.clone(),
            parent: None,
            objects: Vec::new(),
        });
        Some(name)
    } else {
        None
    };
    for component in components {
        builder.convert(component, source_world, root_collection.clone(), source_materials);
    }
    if let Some(root) = &root_collection {
        let names: Vec<String> = builder
            .result
            .objects
            .iter()
            .filter(|o| o.collection.as_deref() == Some(root.as_str()))
            .map(|o| o.name.clone())
            .collect();
        if let Some(coll) = builder.result.collections.iter_mut().find(|c| &c.name == root) {
            coll.objects = names;
        }
    }
    Some(builder.result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_mesh_becomes_object_with_materials() {
        let mut mesh = Component::leaf("Cube", GeometryKind::Mesh);
        mesh.transform = mat4_translation([1.0, 0.0, 0.0]);
        mesh.vertex_count = 8;
        let src = mat4_translation([10.0, 0.0, 0.0]);
        let result = visual_geometry_to_objects(
            "Source", &src, &[Some("Mat".into())], &[mesh], &["Source".into()],
        )
        .unwrap();
        assert_eq!(result.objects.len(), 1);
        assert_eq!(result.objects[0].transform.location, [11.0, 0.0, 0.0]);
        assert_eq!(result.objects[0].materials, [Some("Mat".to_string())]);
        assert!(result.collections.is_empty());
    }
    #[test]
    fn instances_expand_into_collection() {
        let mut inst = Component::leaf("Scatter", GeometryKind::Instances);
        inst.children = vec![
            Component::leaf("Rock", GeometryKind::Mesh),
            Component::leaf("Rock", GeometryKind::Mesh),
        ];
        let result = visual_geometry_to_objects("Source", &IDENTITY, &[], &[inst], &[]).unwrap();
        assert_eq!(result.objects.len(), 2);
        assert_eq!(result.objects[1].name, "Rock.001");
        assert_eq!(result.collections.len(), 1);
        assert_eq!(result.collections[0].objects.len(), 2);
        assert_eq!(
            find_collections_containing_object(&result.collections, "Rock"),
            ["Scatter"]
        );
    }
    #[test]
    fn empty_geometry_cancels_and_decompose_scale() {
        assert!(visual_geometry_to_objects("S", &IDENTITY, &[], &[], &[]).is_none());
        let mut m = IDENTITY;
        m[0][0] = 2.0;
        m[1][1] = 3.0;
        assert_eq!(decompose(&m).scale, [2.0, 3.0, 1.0]);
        assert!(copy_materials(&[None]).is_empty());
    }
}
