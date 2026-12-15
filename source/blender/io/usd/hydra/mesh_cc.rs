//! Mesh Hydra emission: per-material submeshes with vertex remapping, face/point/corner normals, st UVs, right-handed topology, geometry caching and prototype emission.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/hydra/mesh.cc";
pub const ORIGINAL_LINES: u32 = 401;
pub const STATUS: &str = "written-partial: Mesh DNA/attribute access and pxr schemas modeled as stand-in records; submesh splitting preserved";

use std::collections::HashMap;

/// Stand-in for pxr::SdfPath.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SdfPath(pub String);
impl SdfPath {
    pub fn new(path: &str) -> Self { Self(path.to_string()) }
    pub fn absolute_root() -> Self { Self("/".to_string()) }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn append_element(&self, element: &str) -> Self {
        if self.0 == "/" { Self(format!("/{element}")) }
        else { Self(format!("{}/{element}", self.0)) }
    }
    pub fn element_string(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or("")
    }
    pub fn parent(&self) -> Self {
        match self.0.rfind('/') {
            Some(0) | None => Self::absolute_root(),
            Some(i) => Self(self.0[..i].to_string()),
        }
    }
}
impl std::fmt::Display for SdfPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Stand-in for pxr::GfMatrix4d (row-major storage, USD convention).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix4d(pub [[f64; 4]; 4]);
impl Matrix4d {
    pub fn identity() -> Self {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 { m[i][i] = 1.0; }
        Self(m)
    }
    pub fn from_scale(s: [f64; 3]) -> Self {
        let mut m = Self::identity();
        m.0[0][0] = s[0]; m.0[1][1] = s[1]; m.0[2][2] = s[2];
        m
    }
    pub fn from_translate(t: [f64; 3]) -> Self {
        let mut m = Self::identity();
        m.0[3] = [t[0], t[1], t[2], 1.0];
        m
    }
    pub fn mul(&self, other: &Matrix4d) -> Matrix4d {
        let mut out = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                out[i][j] = (0..4).map(|k| self.0[i][k] * other.0[k][j]).sum();
            }
        }
        Matrix4d(out)
    }
}
impl Default for Matrix4d { fn default() -> Self { Self::identity() } }

pub fn gf_matrix_from_transform(m: &[[f32; 4]; 4]) -> Matrix4d {
    let mut out = [[0.0f64; 4]; 4];
    for i in 0..4 { for j in 0..4 { out[i][j] = m[i][j] as f64; } }
    Matrix4d(out)
}

/// Stand-in Hydra data-source value tree.
#[derive(Debug, Clone, PartialEq)]
pub enum DataValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    Double(f64),
    Token(String),
    Path(SdfPath),
    Vec2f([f32; 2]),
    Vec3f([f32; 3]),
    Matrix(Matrix4d),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    Vec2fArray(Vec<[f32; 2]>),
    Vec3fArray(Vec<[f32; 3]>),
    MatrixArray(Vec<Matrix4d>),
    PathArray(Vec<SdfPath>),
    Container(ContainerDataSource),
    Vector(Vec<DataValue>),
    AssetPath(String),
}

/// Ordered name -> value container, mirroring HdRetainedContainerDataSource.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ContainerDataSource {
    pub entries: Vec<(String, DataValue)>,
}
impl ContainerDataSource {
    pub fn new(entries: Vec<(String, DataValue)>) -> Self { Self { entries } }
    pub fn single(name: &str, value: DataValue) -> Self {
        Self { entries: vec![(name.to_string(), value)] }
    }
    pub fn get(&self, name: &str) -> Option<&DataValue> {
        self.entries.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
    pub fn names(&self) -> Vec<&str> {
        self.entries.iter().map(|(n, _)| n.as_str()).collect()
    }
}

/// Helper for building flat name -> value Hydra container data sources.
#[derive(Debug, Default)]
pub struct HdContainerBuilder {
    pub names: Vec<String>,
    pub values: Vec<DataValue>,
}
impl HdContainerBuilder {
    pub fn reserve(&mut self, n: usize) {
        self.names.reserve(n);
        self.values.reserve(n);
    }
    pub fn add(&mut self, name: &str, value: DataValue) {
        self.names.push(name.to_string());
        self.values.push(value);
    }
    pub fn build(self) -> ContainerDataSource {
        ContainerDataSource { entries: self.names.into_iter().zip(self.values).collect() }
    }
}

pub fn xform_data_source(transform: Matrix4d, reset_stack: bool) -> ContainerDataSource {
    let mut b = HdContainerBuilder::default();
    b.add("matrix", DataValue::Matrix(transform));
    b.add("resetXformStack", DataValue::Bool(reset_stack));
    b.build()
}

pub fn visibility_data_source(visible: bool) -> ContainerDataSource {
    ContainerDataSource::single("visibility", DataValue::Bool(visible))
}

pub fn primvar_data_source(
    value: DataValue, interpolation: &str, role: Option<&str>,
) -> ContainerDataSource {
    let mut b = HdContainerBuilder::default();
    b.add("primvarValue", value);
    b.add("interpolation", DataValue::Token(interpolation.to_string()));
    if let Some(role) = role {
        b.add("role", DataValue::Token(role.to_string()));
    }
    b.build()
}

pub fn material_binding_data_source(material_path: &SdfPath) -> ContainerDataSource {
    let binding = ContainerDataSource::single(
        "path", DataValue::Path(material_path.clone()));
    ContainerDataSource::single("allPurpose", DataValue::Container(binding))
}

/// Overlay: entries from `overlay` win over `base` on name conflicts.
pub fn overlay_data_source(
    overlay: &ContainerDataSource, base: &ContainerDataSource,
) -> ContainerDataSource {
    let mut entries: Vec<(String, DataValue)> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for (name, value) in base.entries.iter().chain(overlay.entries.iter()) {
        if let Some(&index) = seen.get(name) {
            entries[index].1 = value.clone();
        } else {
            seen.insert(name.clone(), entries.len());
            entries.push((name.clone(), value.clone()));
        }
    }
    ContainerDataSource { entries }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EmittedGeometryKey {
    pub id: usize,
    pub prim_type: String,
}
impl EmittedGeometryKey {
    pub fn hash(&self) -> u64 {
        // FNV-1a over id and type, standing in for get_default_hash.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in self.id.to_le_bytes().iter().chain(self.prim_type.as_bytes()) {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EmittedGeometryPrim {
    pub schema_token: String,
    pub geometry: Option<ContainerDataSource>,
    pub primvars: Option<ContainerDataSource>,
    pub bindings: Option<ContainerDataSource>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EmittedGeometry {
    pub prims: Vec<EmittedGeometryPrim>,
    pub materials: Vec<Option<usize>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EmittedObjectPrim {
    pub path: SdfPath,
    pub prim_type: String,
    pub base_data_source: Option<ContainerDataSource>,
    pub xform_overlay: Option<ContainerDataSource>,
    pub geometry_xform: Matrix4d,
}
impl EmittedObjectPrim {
    pub fn compose(&self) -> Option<ContainerDataSource> {
        match (&self.xform_overlay, &self.base_data_source) {
            (Some(overlay), Some(base)) => Some(overlay_data_source(overlay, base)),
            (None, base) => base.clone(),
            (Some(overlay), None) => Some(overlay.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EmittedObject {
    pub prims: Vec<EmittedObjectPrim>,
    pub materials: Vec<Option<usize>>,
    pub geometry_keys: Vec<EmittedGeometryKey>,
}
impl EmittedObject {
    pub fn add_material(&mut self, material: Option<usize>) {
        if !self.materials.contains(&material) { self.materials.push(material); }
    }
    pub fn add_geometry_key(&mut self, key: EmittedGeometryKey) {
        if !self.geometry_keys.contains(&key) { self.geometry_keys.push(key); }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EmittedMaterial {
    pub path: SdfPath,
    pub data_source: Option<ContainerDataSource>,
    pub double_sided: bool,
}
impl Default for EmittedMaterial {
    fn default() -> Self {
        Self { path: SdfPath::default(), data_source: None, double_sided: true }
    }
}

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BObjectInfo {
    pub iter_object: usize,
    pub real_object: usize,
    pub object_data: Option<usize>,
    pub real_object_data: Option<usize>,
}
impl BObjectInfo {
    pub fn is_real_object_data(&self) -> bool {
        self.object_data.is_some() && self.object_data == self.real_object_data
    }
}

#[derive(Debug, Clone, Default)]
pub struct PopulateContext {
    pub root_path: SdfPath,
    pub emitted_materials: HashMap<usize, EmittedMaterial>,
    pub emitted_geometry: HashMap<EmittedGeometryKey, EmittedGeometry>,
    pub emitted_paths: HashSet<SdfPath>,
    pub instance_geometries_by_object: HashMap<usize, Vec<usize>>,
    pub used_emitted_materials: HashSet<usize>,
    pub new_emitted_materials: Vec<usize>,
    pub used_emitted_geometry: HashSet<EmittedGeometryKey>,
    pub used_instance_sources: HashSet<usize>,
    pub new_paths: HashSet<SdfPath>,
    pub to_add: Vec<(SdfPath, String, ContainerDataSource)>,
    pub to_dirty: Vec<(SdfPath, Vec<String>)>,
    pub new_emitted_objects: HashMap<usize, EmittedObject>,
    pub all_proto_paths: Vec<SdfPath>,
    pub per_proto_indices: Vec<Vec<i32>>,
    pub instance_transforms: Vec<Matrix4d>,
    pub proto_range_by_source: HashMap<usize, (usize, usize)>,
    pub nonmesh_instance_count: HashMap<usize, i32>,
}
impl PopulateContext {
    pub fn object_prim_id(&self, object: usize) -> SdfPath {
        self.root_path.append_element(&format!("O_{object:#x}"))
    }
    pub fn submesh_prim_id(&self, object: usize, submesh_index: usize) -> SdfPath {
        self.object_prim_id(object)
            .append_element(&format!("SM_{submesh_index:04}"))
    }
    pub fn hair_prim_id(&self, object: usize, psys: usize) -> SdfPath {
        self.root_path.append_element(&format!("O_{object:#x}_PS_{psys:#x}"))
    }
    pub fn material_prim_id(&self, material: usize) -> SdfPath {
        self.root_path.append_element(&format!("M_{material:#x}"))
    }
    pub fn instancer_prim_id(&self) -> SdfPath {
        self.root_path.append_element("Instancer")
    }
    pub fn instancer_proto_root(&self, source: usize) -> SdfPath {
        self.instancer_prim_id().append_element(&format!("O_{source:#x}"))
    }
    pub fn instancer_proto_submesh(&self, source: usize, index: usize) -> SdfPath {
        self.instancer_proto_root(source)
            .append_element(&format!("SM_{index:04}"))
    }
    pub fn instance_clone_prim_id(&self, source: usize, index: i32) -> SdfPath {
        self.instancer_proto_root(source)
            .append_element(&format!("NM_{index:08}"))
    }
    pub fn emit_prim(&mut self, path: SdfPath, prim_type: &str,
                     ds: ContainerDataSource) {
        self.new_paths.insert(path.clone());
        if self.emitted_paths.contains(&path) {
            self.to_dirty.push((path.clone(), Vec::new()));
        }
        self.to_add.push((path, prim_type.to_string(), ds));
    }
    pub fn emit_object_prim(&mut self, emitted: &mut EmittedObject, path: SdfPath,
                            prim_type: &str, ds: ContainerDataSource,
                            geometry_xform: Matrix4d) {
        emitted.prims.push(EmittedObjectPrim {
            path: path.clone(), prim_type: prim_type.to_string(),
            base_data_source: Some(ds.clone()), xform_overlay: None,
            geometry_xform,
        });
        self.emit_prim(path, prim_type, ds);
    }
    pub fn proto_instanced_by(&self, source: usize) -> ContainerDataSource {
        let mut inner = HdContainerBuilder::default();
        inner.add("paths", DataValue::PathArray(vec![self.instancer_prim_id()]));
        inner.add("prototypeRoots",
                  DataValue::PathArray(vec![self.instancer_proto_root(source)]));
        ContainerDataSource::single(
            "instancedBy", DataValue::Container(inner.build()))
    }
    pub fn add_instance(&mut self, source: usize, dupli_mat: &[[f32; 4]; 4]) {
        let instance_idx = self.instance_transforms.len() as i32;
        self.instance_transforms.push(gf_matrix_from_transform(dupli_mat));
        if let Some(&(start, len)) = self.proto_range_by_source.get(&source) {
            for proto_idx in start..start + len {
                self.per_proto_indices[proto_idx].push(instance_idx);
            }
        }
    }
    pub fn get_or_create_material(
        &mut self, material: Option<usize>,
        build: &dyn Fn(usize, &SdfPath) -> EmittedMaterial,
    ) -> Option<EmittedMaterial> {
        let material = material?;
        self.used_emitted_materials.insert(material);
        if let Some(existing) = self.emitted_materials.get(&material) {
            return Some(existing.clone());
        }
        self.new_emitted_materials.push(material);
        let path = self.material_prim_id(material);
        let entry = build(material, &path);
        self.emitted_materials.insert(material, entry.clone());
        Some(entry)
    }
}

pub fn compose_gprim_data_source(
    gprim: &EmittedGeometryPrim,
    transform: Matrix4d,
    visible: bool,
    instanced_by_overlay: Option<&ContainerDataSource>,
) -> ContainerDataSource {
    let mut b = HdContainerBuilder::default();
    b.reserve(5);
    if let Some(geometry) = &gprim.geometry {
        b.add(&gprim.schema_token, DataValue::Container(geometry.clone()));
    }
    if let Some(primvars) = &gprim.primvars {
        b.add("primvars", DataValue::Container(primvars.clone()));
    }
    b.add("xform", DataValue::Container(xform_data_source(transform, false)));
    b.add("visibility",
          DataValue::Container(visibility_data_source(visible)));
    if let Some(bindings) = &gprim.bindings {
        b.add("materialBindings", DataValue::Container(bindings.clone()));
    }
    let prim_ds = b.build();
    match instanced_by_overlay {
        Some(overlay) => overlay_data_source(&prim_ds, overlay),
        None => prim_ds,
    }
}

pub const USD_ST_TOKEN: &str = "st";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormalDomain { Face, Point, Corner }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubMesh {
    pub face_vertex_counts: Vec<i32>,
    pub face_vertex_indices: Vec<i32>,
    pub points: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub mat_index: usize,
}

#[derive(Debug, Clone, Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
    pub corner_tris: Vec<[i32; 3]>,
    pub corner_tri_faces: Vec<i32>,
    pub material_indices: Vec<i32>,
    pub normals_domain: NormalDomain,
    pub face_normals: Vec<[f32; 3]>,
    pub vert_normals: Vec<[f32; 3]>,
    pub corner_normals: Vec<[f32; 3]>,
    pub uv_map: Vec<[f32; 2]>,
    pub verts_no_face_empty: bool,
}
impl Default for NormalDomain { fn default() -> Self { Self::Corner } }

#[derive(Debug, Clone, Default)]
pub struct MeshObject {
    pub id: usize,
    pub data_id: usize,
    pub material_slots: Vec<Option<usize>>,
    pub material_double_sided: Vec<bool>,
    pub mesh: Option<MeshData>,
    pub object_to_world: [[f32; 4]; 4],
}

fn copy_submesh(mesh: &MeshData, triangles: &[usize], submesh: &mut SubMesh) {
    let copy_all_verts = triangles.len() == mesh.corner_tris.len()
        && mesh.verts_no_face_empty;
    submesh.face_vertex_indices = vec![0; triangles.len() * 3];
    let mut verts: Vec<i32> = Vec::new();
    if copy_all_verts {
        for (dst, &src) in triangles.iter().enumerate() {
            let tri = mesh.corner_tris[src];
            for c in 0..3 {
                submesh.face_vertex_indices[dst * 3 + c] =
                    mesh.corner_verts[tri[c] as usize];
            }
        }
        submesh.points = mesh.positions.clone();
    } else {
        // Remap to a contiguous range of only the used vertices.
        for (dst, &src) in triangles.iter().enumerate() {
            let tri = mesh.corner_tris[src];
            for c in 0..3 {
                let vertex = mesh.corner_verts[tri[c] as usize];
                let index = match verts.iter().position(|&v| v == vertex) {
                    Some(index) => index,
                    None => { verts.push(vertex); verts.len() - 1 }
                };
                submesh.face_vertex_indices[dst * 3 + c] = index as i32;
            }
        }
        submesh.points = verts.iter()
            .map(|&v| mesh.positions[v as usize]).collect();
    }
    submesh.face_vertex_counts = vec![3; triangles.len()];
    submesh.normals = Vec::with_capacity(triangles.len() * 3);
    for &src in triangles {
        let tri = mesh.corner_tris[src];
        for c in 0..3 {
            let normal = match mesh.normals_domain {
                NormalDomain::Face =>
                    mesh.face_normals[mesh.corner_tri_faces[src] as usize],
                NormalDomain::Point =>
                    mesh.vert_normals[mesh.corner_verts[tri[c] as usize] as usize],
                NormalDomain::Corner => mesh.corner_normals[tri[c] as usize],
            };
            submesh.normals.push(normal);
        }
    }
    if !mesh.uv_map.is_empty() {
        submesh.uvs = Vec::with_capacity(triangles.len() * 3);
        for &src in triangles {
            let tri = mesh.corner_tris[src];
            for c in 0..3 {
                submesh.uvs.push(mesh.uv_map[tri[c] as usize]);
            }
        }
    }
}

pub fn build_submeshes(object: &MeshObject, mesh: &MeshData) -> Vec<SubMesh> {
    let mat_count = object.material_slots.len();
    let mut submeshes: Vec<SubMesh> = (0..mat_count.max(1))
        .map(|i| SubMesh { mat_index: i, ..Default::default() }).collect();
    if mesh.material_indices.is_empty() {
        let all: Vec<usize> = (0..mesh.corner_tris.len()).collect();
        copy_submesh(mesh, &all, &mut submeshes[0]);
    } else {
        let max_index = mat_count.saturating_sub(1) as i32;
        let mut by_material: Vec<Vec<usize>> = vec![Vec::new(); submeshes.len()];
        for tri in 0..mesh.corner_tris.len() {
            let face = mesh.corner_tri_faces[tri] as usize;
            let index = mesh.material_indices[face].clamp(0, max_index) as usize;
            by_material[index].push(tri);
        }
        for (i, triangles) in by_material.iter().enumerate() {
            copy_submesh(mesh, triangles, &mut submeshes[i]);
        }
    }
    submeshes.retain(|sm| !sm.face_vertex_counts.is_empty());
    submeshes
}

pub fn build_submesh_geometry(
    submesh: &SubMesh, material_path: &SdfPath, double_sided: bool,
) -> EmittedGeometryPrim {
    let mut topology = HdContainerBuilder::default();
    topology.add("faceVertexCounts",
                 DataValue::IntArray(submesh.face_vertex_counts.clone()));
    topology.add("faceVertexIndices",
                 DataValue::IntArray(submesh.face_vertex_indices.clone()));
    topology.add("orientation", DataValue::Token("rightHanded".to_string()));
    let mut geometry = HdContainerBuilder::default();
    geometry.add("topology", DataValue::Container(topology.build()));
    geometry.add("subdivisionScheme", DataValue::Token("none".to_string()));
    geometry.add("doubleSided", DataValue::Bool(double_sided));

    let mut primvars = HdContainerBuilder::default();
    primvars.add("points", DataValue::Container(primvar_data_source(
        DataValue::Vec3fArray(submesh.points.clone()), "vertex", Some("point"))));
    if !submesh.normals.is_empty() {
        primvars.add("normals", DataValue::Container(primvar_data_source(
            DataValue::Vec3fArray(submesh.normals.clone()), "faceVarying",
            Some("normal"))));
    }
    if !submesh.uvs.is_empty() {
        primvars.add(USD_ST_TOKEN, DataValue::Container(primvar_data_source(
            DataValue::Vec2fArray(submesh.uvs.clone()), "faceVarying",
            Some("textureCoordinate"))));
    }
    EmittedGeometryPrim {
        schema_token: "mesh".to_string(),
        geometry: Some(geometry.build()),
        primvars: Some(primvars.build()),
        bindings: if material_path.is_empty() {
            None
        } else {
            Some(material_binding_data_source(material_path))
        },
    }
}

fn get_or_build_emitted_mesh(
    ctx: &mut PopulateContext,
    info: &BObjectInfo,
    key: &EmittedGeometryKey,
    object: &MeshObject,
    build_material: &dyn Fn(usize, &SdfPath) -> EmittedMaterial,
) -> EmittedGeometry {
    ctx.used_emitted_geometry.insert(key.clone());
    if !info.is_real_object_data() {
        if let Some(data) = info.object_data {
            let entry = ctx.instance_geometries_by_object
                .entry(info.real_object).or_default();
            if !entry.contains(&data) { entry.push(data); }
            ctx.used_instance_sources.insert(info.real_object);
        }
    }
    if let Some(cached) = ctx.emitted_geometry.get(key).cloned() {
        for material in &cached.materials {
            ctx.get_or_create_material(*material, build_material);
        }
        return cached;
    }
    let mut entry = EmittedGeometry::default();
    if let Some(mesh) = &object.mesh {
        for submesh in build_submeshes(object, mesh) {
            let material = object.material_slots
                .get(submesh.mat_index).copied().flatten();
            let mat_entry = ctx.get_or_create_material(material, build_material);
            let material_path = mat_entry.as_ref()
                .map(|e| e.path.clone()).unwrap_or_default();
            let double_sided = mat_entry.map(|e| e.double_sided).unwrap_or(true);
            entry.prims.push(build_submesh_geometry(
                &submesh, &material_path, double_sided));
            entry.materials.push(material);
        }
    }
    ctx.emitted_geometry.insert(key.clone(), entry.clone());
    entry
}

fn mesh_key(info: &BObjectInfo, object: &MeshObject) -> EmittedGeometryKey {
    EmittedGeometryKey {
        id: if info.is_real_object_data() {
            info.object_data.unwrap_or(object.id)
        } else {
            object.id
        },
        prim_type: "mesh".to_string(),
    }
}

pub fn emit_mesh_object(
    ctx: &mut PopulateContext, info: &BObjectInfo, object: &MeshObject,
    emitted: &mut EmittedObject,
    build_material: &dyn Fn(usize, &SdfPath) -> EmittedMaterial,
) {
    let key = mesh_key(info, object);
    let cached = get_or_build_emitted_mesh(ctx, info, &key, object, build_material);
    emitted.add_geometry_key(key);
    for material in &cached.materials { emitted.add_material(*material); }
    let transform = gf_matrix_from_transform(&object.object_to_world);
    for (index, prim) in cached.prims.iter().enumerate() {
        let path = ctx.submesh_prim_id(info.iter_object, index);
        let prim_ds = compose_gprim_data_source(prim, transform, true, None);
        ctx.emit_object_prim(emitted, path, "mesh", prim_ds, Matrix4d::identity());
    }
}

pub fn emit_mesh_proto(
    ctx: &mut PopulateContext, info: &BObjectInfo, object: &MeshObject,
    build_material: &dyn Fn(usize, &SdfPath) -> EmittedMaterial,
) {
    let key = mesh_key(info, object);
    let cached = get_or_build_emitted_mesh(ctx, info, &key, object, build_material);
    let instanced_by = ctx.proto_instanced_by(info.real_object);
    for (index, prim) in cached.prims.iter().enumerate() {
        let proto_path = ctx.instancer_proto_submesh(info.real_object, index);
        let prim_ds = compose_gprim_data_source(
            prim, Matrix4d::identity(), true, Some(&instanced_by));
        ctx.emit_prim(proto_path.clone(), "mesh", prim_ds);
        ctx.all_proto_paths.push(proto_path);
        ctx.per_proto_indices.push(Vec::new());
    }
}
