// Hydra scene index populate: recalc-driven cache invalidation, cached-object reuse and transform-only overlay updates, dupli instancing with per-dupli lights/volumes, instancer/world/material emission, prim add/remove/dirty diffing and clear.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/hydra/scene_index.cc";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written-partial: depsgraph iteration and per-type emit functions modeled as injected callbacks over stand-in records; invalidation and diffing logic preserved";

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

pub const LOG_CHANNEL: &str = "hydra.scene_index";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType {
    Mesh, Surface, Font, CurvesLegacy, Metaball, Lamp, Curves, Volume, Other,
}

pub fn object_is_supported(object_type: ObjectType) -> bool {
    matches!(object_type,
        ObjectType::Mesh | ObjectType::Surface | ObjectType::Font
        | ObjectType::CurvesLegacy | ObjectType::Metaball | ObjectType::Lamp
        | ObjectType::Curves | ObjectType::Volume)
}

pub fn object_render_as_geometry(object_type: ObjectType) -> bool {
    matches!(object_type,
        ObjectType::Mesh | ObjectType::Surface | ObjectType::Font
        | ObjectType::CurvesLegacy | ObjectType::Metaball | ObjectType::Curves)
}

pub fn object_is_visible(
    render_mode: bool, visibility_flags: i32, mode: i32, visible_in_viewport: bool,
) -> bool {
    let is_visible = visibility_flags & mode != 0;
    if render_mode { is_visible } else { is_visible && visible_in_viewport }
}

#[derive(Debug, Clone)]
pub struct SceneObject {
    pub id: usize,
    pub data_id: Option<usize>,
    pub object_type: ObjectType,
    pub recalc_geometry: bool,
    pub recalc_transform: bool,
    pub data_recalc: bool,
    pub visible_self: bool,
    pub object_to_world: [[f32; 4]; 4],
    pub dupli_source: Option<usize>,
    pub dupli_source_type: ObjectType,
    pub dupli_visible: bool,
    pub dupli_matrix: [[f32; 4]; 4],
}

#[derive(Default)]
pub struct PopulateCallbacks<'a> {
    pub emit_hair: Option<&'a dyn Fn(&mut PopulateContext, &SceneObject, &mut EmittedObject)>,
    pub emit_object: Option<&'a dyn Fn(&mut PopulateContext, &SceneObject, &mut EmittedObject)>,
    pub emit_proto: Option<&'a dyn Fn(&mut PopulateContext, &SceneObject)>,
    pub emit_light_dupli: Option<&'a dyn Fn(&mut PopulateContext, &SceneObject)>,
    pub emit_volume_dupli: Option<&'a dyn Fn(&mut PopulateContext, &SceneObject)>,
    pub build_material: Option<&'a dyn Fn(usize, &SdfPath) -> EmittedMaterial>,
    pub emit_world: Option<&'a dyn Fn(&mut PopulateContext, &SdfPath, bool)>,
    pub build_instancer: Option<&'a dyn Fn(&[SdfPath], &[Vec<i32>], &[Matrix4d])
        -> ContainerDataSource>,
}

impl std::fmt::Debug for PopulateCallbacks<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PopulateCallbacks")
            .field("emit_hair", &self.emit_hair.is_some())
            .field("emit_object", &self.emit_object.is_some())
            .field("emit_proto", &self.emit_proto.is_some())
            .field("emit_light_dupli", &self.emit_light_dupli.is_some())
            .field("emit_volume_dupli", &self.emit_volume_dupli.is_some())
            .field("build_material", &self.build_material.is_some())
            .field("emit_world", &self.emit_world.is_some())
            .field("build_instancer", &self.build_instancer.is_some())
            .finish()
    }
}

#[derive(Debug, Clone, Default)]
pub struct HydraSceneIndex {
    root_path: SdfPath,
    use_materialx: bool,
    material_render_contexts: Vec<String>,
    shader_source_types: Vec<String>,
    emitted_paths: HashSet<SdfPath>,
    emitted_objects: HashMap<usize, EmittedObject>,
    emitted_materials: HashMap<usize, EmittedMaterial>,
    emitted_geometry: HashMap<EmittedGeometryKey, EmittedGeometry>,
    instance_geometries_by_object: HashMap<usize, Vec<usize>>,
    pub retained_prims: HashMap<SdfPath, (String, ContainerDataSource)>,
    pub last_removed: Vec<SdfPath>,
    pub last_dirtied: Vec<(SdfPath, Vec<String>)>,
    pub world_used: bool,
}

impl HydraSceneIndex {
    pub fn new(root_path: SdfPath, use_materialx: bool,
               material_render_contexts: Vec<String>,
               shader_source_types: Vec<String>) -> Self {
        Self { root_path, use_materialx, material_render_contexts,
               shader_source_types, ..Default::default() }
    }
    pub fn use_materialx(&self) -> bool { self.use_materialx }
    pub fn emitted_paths(&self) -> &HashSet<SdfPath> { &self.emitted_paths }

    pub fn populate(
        &mut self,
        objects: &[SceneObject],
        id_recalc: &HashMap<usize, i32>,
        world_id: Option<usize>,
        world_nodetree_id: Option<usize>,
        callbacks: &PopulateCallbacks,
    ) {
        const ID_RECALC_ALL: i32 = 0xffff;
        const ID_RECALC_GEOMETRY: i32 = 1 << 1;
        let has_recalc = |id: usize, flag: i32| {
            id_recalc.get(&id).map(|r| r & flag != 0).unwrap_or(false)
        };
        // Drop materials marked for update; they will be recreated.
        self.emitted_materials.retain(|id, _| !has_recalc(*id, ID_RECALC_ALL));
        // Geometry of updated instance sources is dirty too.
        let mut dirty_instance_geometries: HashSet<usize> = HashSet::new();
        for (object, geometries) in &self.instance_geometries_by_object {
            if has_recalc(*object, ID_RECALC_GEOMETRY) {
                dirty_instance_geometries.extend(geometries.iter().copied());
            }
        }
        self.emitted_geometry.retain(|key, _| {
            !has_recalc(key.id, ID_RECALC_GEOMETRY)
                && !dirty_instance_geometries.contains(&key.id)
        });

        let build_material = |id: usize, path: &SdfPath| -> EmittedMaterial {
            match callbacks.build_material {
                Some(build) => build(id, path),
                None => EmittedMaterial { path: path.clone(), ..Default::default() },
            }
        };

        let mut ctx = PopulateContext {
            root_path: self.root_path.clone(),
            emitted_materials: std::mem::take(&mut self.emitted_materials),
            emitted_geometry: std::mem::take(&mut self.emitted_geometry),
            emitted_paths: self.emitted_paths.clone(),
            instance_geometries_by_object:
                std::mem::take(&mut self.instance_geometries_by_object),
            ..Default::default()
        };

        for object in objects {
            let updated_geometry = object.recalc_geometry || object.data_recalc;
            let updated_transform = object.recalc_transform;
            if updated_geometry && object.dupli_source.is_none() {
                if let Some(prev) = self.emitted_objects.get(&object.id) {
                    for key in &prev.geometry_keys {
                        ctx.emitted_geometry.remove(key);
                    }
                }
            }
            if object.dupli_source.is_none() && !updated_geometry {
                if let Some(cached) = self.emitted_objects.get(&object.id).cloned() {
                    if !updated_transform {
                        // Reuse the previous emission as-is.
                        for prim in &cached.prims {
                            ctx.new_paths.insert(prim.path.clone());
                        }
                        for material in &cached.materials {
                            ctx.get_or_create_material(*material, &build_material);
                        }
                        for key in &cached.geometry_keys {
                            ctx.used_emitted_geometry.insert(key.clone());
                        }
                        ctx.new_emitted_objects.insert(object.id, cached);
                        continue;
                    }
                    // Transform-only update via overlay.
                    let obj_xform = gf_matrix_from_transform(&object.object_to_world);
                    let mut updated = cached.clone();
                    for prim in updated.prims.iter_mut() {
                        if prim.base_data_source.is_none() { continue; }
                        let new_xform = prim.geometry_xform.mul(&obj_xform);
                        prim.xform_overlay = Some(ContainerDataSource::single(
                            "xform",
                            DataValue::Container(xform_data_source(new_xform, false))));
                        ctx.new_paths.insert(prim.path.clone());
                        if let Some(ds) = prim.compose() {
                            ctx.to_add.push((prim.path.clone(),
                                             prim.prim_type.clone(), ds));
                        }
                        ctx.to_dirty.push((prim.path.clone(),
                                           vec!["xform".to_string()]));
                    }
                    for material in &cached.materials {
                        ctx.get_or_create_material(*material, &build_material);
                    }
                    for key in &cached.geometry_keys {
                        ctx.used_emitted_geometry.insert(key.clone());
                    }
                    ctx.new_emitted_objects.insert(object.id, updated);
                    continue;
                }
            }
            if let Some(source) = object.dupli_source {
                if !object.dupli_visible { continue; }
                // Lights and volumes aren't gprims: one prim per dupli.
                if object.dupli_source_type == ObjectType::Lamp {
                    if let Some(emit) = callbacks.emit_light_dupli {
                        emit(&mut ctx, object);
                    }
                    continue;
                }
                if object.dupli_source_type == ObjectType::Volume {
                    if let Some(emit) = callbacks.emit_volume_dupli {
                        emit(&mut ctx, object);
                    }
                    continue;
                }
                if !object_render_as_geometry(object.dupli_source_type) {
                    continue;
                }
                if !ctx.proto_range_by_source.contains_key(&source) {
                    let proto_start = ctx.all_proto_paths.len();
                    if let Some(emit) = callbacks.emit_proto {
                        emit(&mut ctx, object);
                    }
                    let count = ctx.all_proto_paths.len() - proto_start;
                    ctx.proto_range_by_source.insert(source, (proto_start, count));
                }
                ctx.add_instance(source, &object.dupli_matrix);
                continue;
            }
            if !object_is_supported(object.object_type) { continue; }
            let mut emitted = EmittedObject::default();
            if let Some(emit_hair) = callbacks.emit_hair {
                emit_hair(&mut ctx, object, &mut emitted);
            }
            if !object.visible_self {
                if !emitted.prims.is_empty() {
                    ctx.new_emitted_objects.insert(object.id, emitted);
                }
                continue;
            }
            if let Some(emit_object) = callbacks.emit_object {
                emit_object(&mut ctx, object, &mut emitted);
            }
            if !emitted.prims.is_empty() {
                ctx.new_emitted_objects.insert(object.id, emitted);
            }
        }

        if !ctx.all_proto_paths.is_empty() && !ctx.instance_transforms.is_empty() {
            let instancer_path = ctx.instancer_prim_id();
            let prim_ds = match callbacks.build_instancer {
                Some(build) => build(&ctx.all_proto_paths, &ctx.per_proto_indices,
                                     &ctx.instance_transforms),
                None => ContainerDataSource::default(),
            };
            ctx.emit_prim(instancer_path, "instancer", prim_ds);
        }

        // Drop unused materials, geometry and instance mappings.
        ctx.emitted_materials.retain(|id, _| ctx.used_emitted_materials.contains(id));
        ctx.emitted_geometry.retain(|key, _| ctx.used_emitted_geometry.contains(key));
        ctx.instance_geometries_by_object
            .retain(|id, _| ctx.used_instance_sources.contains(id));

        for entry in ctx.emitted_materials.values() {
            if entry.data_source.is_some() {
                ctx.new_paths.insert(entry.path.clone());
            }
        }
        for material in ctx.new_emitted_materials.clone() {
            if let Some(entry) = ctx.emitted_materials.get(&material).cloned() {
                if let Some(ds) = entry.data_source {
                    ctx.emit_prim(entry.path.clone(), "material", ds);
                }
            }
        }

        let world_path = self.root_path.append_element("World");
        let world_shading_changed = world_id
            .map(|id| has_recalc(id, ID_RECALC_ALL)).unwrap_or(false)
            || world_nodetree_id
                .map(|id| has_recalc(id, ID_RECALC_ALL)).unwrap_or(false);
        if let Some(emit_world) = callbacks.emit_world {
            emit_world(&mut ctx, &world_path, world_shading_changed);
        }

        // Add, remove and dirty prims as needed.
        let to_remove: Vec<SdfPath> = self.emitted_paths.iter()
            .filter(|path| !ctx.new_paths.contains(*path))
            .cloned().collect();
        for path in &to_remove {
            self.retained_prims.remove(path);
        }
        self.last_removed = to_remove;
        for (path, prim_type, ds) in &ctx.to_add {
            self.retained_prims.insert(path.clone(), (prim_type.clone(), ds.clone()));
        }
        self.last_dirtied = ctx.to_dirty.clone();

        self.emitted_paths = ctx.new_paths;
        self.emitted_objects = ctx.new_emitted_objects;
        self.emitted_materials = ctx.emitted_materials;
        self.emitted_geometry = ctx.emitted_geometry;
        self.instance_geometries_by_object = ctx.instance_geometries_by_object;
    }

    pub fn clear(&mut self) {
        self.last_removed = self.emitted_paths.iter().cloned().collect();
        self.retained_prims.clear();
        self.emitted_paths.clear();
        self.emitted_objects.clear();
        self.emitted_materials.clear();
        self.emitted_geometry.clear();
        self.instance_geometries_by_object.clear();
        self.world_used = false;
    }
}
