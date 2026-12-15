//! Hydra material building: node/network data sources from surface, volume and displacement terminals, published under every render context plus universal; MaterialX with preview-surface fallback.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/hydra/material.cc";
pub const ORIGINAL_LINES: u32 = 237;
pub const STATUS: &str = "written-partial: USD stage/MaterialX export modeled as injected terminal networks; network composition preserved";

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

#[derive(Debug, Clone, Default)]
pub struct Material {
    pub id: usize,
    pub name: String,
    pub cull_backface: bool,
}

#[derive(Debug, Clone, Default)]
pub struct MaterialConnection {
    pub upstream_node: String,
    pub upstream_output_name: String,
}

#[derive(Debug, Clone, Default)]
pub struct MaterialNode {
    pub node_type_id: String,
    pub parameters: Vec<(String, DataValue)>,
    pub input_connections: Vec<(String, Vec<MaterialConnection>)>,
}

#[derive(Debug, Clone, Default)]
pub struct MaterialNetwork {
    pub nodes: Vec<(String, MaterialNode)>,
    pub terminals: Vec<(String, MaterialConnection)>,
}

fn connection_data_source(conn: &MaterialConnection) -> ContainerDataSource {
    let mut b = HdContainerBuilder::default();
    b.add("upstreamNodePath", DataValue::Token(conn.upstream_node.clone()));
    b.add("upstreamNodeOutputName",
          DataValue::Token(conn.upstream_output_name.clone()));
    b.build()
}

pub fn build_material_node_data_source(node: &MaterialNode) -> ContainerDataSource {
    let mut params = HdContainerBuilder::default();
    params.reserve(node.parameters.len());
    for (name, value) in &node.parameters {
        let param = ContainerDataSource::single("value", value.clone());
        params.add(name, DataValue::Container(param));
    }
    let mut inputs = HdContainerBuilder::default();
    inputs.reserve(node.input_connections.len());
    for (name, connections) in &node.input_connections {
        let values: Vec<DataValue> = connections.iter()
            .map(|c| DataValue::Container(connection_data_source(c))).collect();
        inputs.add(name, DataValue::Vector(values));
    }
    let mut b = HdContainerBuilder::default();
    b.add("parameters", DataValue::Container(params.build()));
    b.add("inputConnections", DataValue::Container(inputs.build()));
    b.add("nodeIdentifier", DataValue::Token(node.node_type_id.clone()));
    b.build()
}

pub fn build_material_network_data_source(
    network: &MaterialNetwork,
) -> ContainerDataSource {
    let mut nodes = HdContainerBuilder::default();
    nodes.reserve(network.nodes.len());
    for (name, node) in &network.nodes {
        nodes.add(name, DataValue::Container(build_material_node_data_source(node)));
    }
    let mut terminals = HdContainerBuilder::default();
    terminals.reserve(network.terminals.len());
    for (name, conn) in &network.terminals {
        terminals.add(name, DataValue::Container(connection_data_source(conn)));
    }
    let mut b = HdContainerBuilder::default();
    b.add("nodes", DataValue::Container(nodes.build()));
    b.add("terminals", DataValue::Container(terminals.build()));
    b.build()
}

#[derive(Debug, Clone, Default)]
pub struct MaterialBuildContext {
    pub root_path: SdfPath,
    pub use_materialx: bool,
    pub material_render_contexts: Vec<String>,
    pub shader_source_types: Vec<String>,
    pub warnings: Vec<String>,
}

/// Terminal networks produced by USD/MaterialX export for one material.
#[derive(Debug, Clone, Default)]
pub struct ExportedMaterial {
    pub valid: bool,
    pub materialx_has_surface: bool,
    pub surface: Option<MaterialNetwork>,
    pub volume: Option<MaterialNetwork>,
    pub displacement: Option<MaterialNetwork>,
}

pub const MATERIAL_LIBRARY_PATH: &str = "/_materials";
pub const UV_PRIMVAR_NAME: &str = "st";

pub fn build_emitted_material(
    ctx: &mut MaterialBuildContext,
    material: &Material,
    export_material: &dyn Fn(&Material, bool) -> ExportedMaterial,
) -> EmittedMaterial {
    let path = ctx.root_path.append_element(&format!("M_{:#x}", material.id));
    let mut entry = EmittedMaterial {
        path,
        data_source: None,
        // Double side is a geometry-level parameter in USD.
        double_sided: !material.cull_backface,
    };
    let exported = export_material(material, ctx.use_materialx);
    if ctx.use_materialx && !exported.valid {
        ctx.warnings.push(format!(
            "MaterialX export failed for '{}'", material.name));
    }
    if !exported.valid && !ctx.use_materialx {
        return entry;
    }
    // Merge surface, volume and displacement terminals into one network.
    let mut merged = MaterialNetwork::default();
    for (terminal, network) in [
        ("surface", &exported.surface),
        ("volume", &exported.volume),
        ("displacement", &exported.displacement),
    ] {
        if let Some(network) = network {
            merged.nodes.extend(network.nodes.iter().cloned());
            for (name, conn) in &network.terminals {
                let _ = terminal;
                merged.terminals.push((name.clone(), conn.clone()));
            }
        }
    }
    if merged.terminals.is_empty() {
        return entry;
    }
    // Publish under every render context plus the universal fallback.
    let network_ds = build_material_network_data_source(&merged);
    let mut contexts = HdContainerBuilder::default();
    contexts.reserve(ctx.material_render_contexts.len() + 1);
    for context in &ctx.material_render_contexts {
        contexts.add(context, DataValue::Container(network_ds.clone()));
    }
    contexts.add("universalRenderContext", DataValue::Container(network_ds));
    entry.data_source = Some(ContainerDataSource::single(
        "material", DataValue::Container(contexts.build())));
    entry
}
