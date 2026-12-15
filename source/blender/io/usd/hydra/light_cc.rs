//! Hydra light emission: prim type by light shape, parameter conversion (sizes, cone, intensity), object and per-dupli emission.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/hydra/light.cc";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written-partial: pxr Hd schemas and PopulateContext modeled as stand-in records";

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightType { Area, Point, Spot, Sun }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AreaShape { Square, Rect, Disk, Ellipse }

#[derive(Debug, Clone)]
pub struct Light {
    pub light_type: LightType,
    pub area_shape: AreaShape,
    pub area_size: f32,
    pub area_sizey: f32,
    pub area_spread: f32,
    pub radius: f32,
    pub spotsize: f32,
    pub spotblend: f32,
    pub sun_angle: f32,
    pub energy: f32,
    pub color: [f32; 3],
    pub use_temperature: bool,
    pub temperature: f32,
    pub exposure: f32,
    pub diff_fac: f32,
    pub spec_fac: f32,
    pub unnormalized: bool,
}

#[derive(Debug, Clone)]
pub struct LightObject {
    pub id: usize,
    pub light: Light,
    pub object_to_world: [[f32; 4]; 4],
}

fn rad2deg(radians: f32) -> f32 { radians * 180.0 / std::f32::consts::PI }

pub fn light_prim_type(light: &Light) -> &'static str {
    match light.light_type {
        LightType::Area => match light.area_shape {
            AreaShape::Square | AreaShape::Rect => "rectLight",
            AreaShape::Disk | AreaShape::Ellipse => "diskLight",
        },
        LightType::Point | LightType::Spot => "sphereLight",
        LightType::Sun => "distantLight",
    }
}

pub fn build_light_params_data_source(light: &Light) -> ContainerDataSource {
    let mut b = HdContainerBuilder::default();
    match light.light_type {
        LightType::Area => {
            match light.area_shape {
                AreaShape::Square => {
                    b.add("width", DataValue::Float(light.area_size));
                    b.add("height", DataValue::Float(light.area_size));
                }
                AreaShape::Rect => {
                    b.add("width", DataValue::Float(light.area_size));
                    b.add("height", DataValue::Float(light.area_sizey));
                }
                AreaShape::Disk => {
                    b.add("radius", DataValue::Float(light.area_size / 2.0));
                }
                AreaShape::Ellipse => {
                    // An ellipse light deteriorates into a disk light.
                    b.add("radius",
                          DataValue::Float((light.area_size + light.area_sizey) / 4.0));
                }
            }
            b.add("shapingConeAngle",
                  DataValue::Float(rad2deg(light.area_spread * 0.5)));
        }
        LightType::Point | LightType::Spot => {
            b.add("radius", DataValue::Float(light.radius));
            if light.radius == 0.0 {
                b.add("treatAsPoint", DataValue::Bool(true));
            }
            if light.light_type == LightType::Spot {
                b.add("shapingConeAngle",
                      DataValue::Float(rad2deg(light.spotsize * 0.5)));
                b.add("shapingConeSoftness", DataValue::Float(light.spotblend));
            }
        }
        LightType::Sun => {
            b.add("angle", DataValue::Float(rad2deg(light.sun_angle * 0.5)));
        }
    }
    let intensity = if light.light_type == LightType::Sun {
        // Approximately matches Karma.
        light.energy / 4.0
    } else {
        // Convert from radiant flux to intensity.
        light.energy / std::f32::consts::PI
    };
    b.add("color", DataValue::Vec3f(light.color));
    b.add("enableColorTemperature", DataValue::Bool(light.use_temperature));
    b.add("colorTemperature", DataValue::Float(light.temperature));
    b.add("intensity", DataValue::Float(intensity));
    b.add("exposure", DataValue::Float(light.exposure));
    b.add("diffuse", DataValue::Float(light.diff_fac));
    b.add("specular", DataValue::Float(light.spec_fac));
    b.add("normalize", DataValue::Bool(!light.unnormalized));
    b.build()
}

pub fn build_light_prim_data_source(
    light_params: ContainerDataSource, transform: Matrix4d, visible: bool,
) -> ContainerDataSource {
    let mut b = HdContainerBuilder::default();
    b.add("light", DataValue::Container(light_params));
    b.add("xform", DataValue::Container(xform_data_source(transform, false)));
    b.add("visibility", DataValue::Container(visibility_data_source(visible)));
    b.build()
}

/// Minimal populate sink used by the emit functions.
#[derive(Debug, Default)]
pub struct LightEmitContext {
    pub root_path: SdfPath,
    pub uses_scene_lights: bool,
    pub emitted_prims: Vec<(SdfPath, String, ContainerDataSource)>,
    pub nonmesh_instance_count: HashMap<usize, i32>,
}
impl LightEmitContext {
    pub fn object_prim_id(&self, id: usize) -> SdfPath {
        self.root_path.append_element(&format!("O_{id:#x}"))
    }
    pub fn instance_clone_prim_id(&self, id: usize, index: i32) -> SdfPath {
        self.root_path.append_element("Instancer")
            .append_element(&format!("O_{id:#x}"))
            .append_element(&format!("NM_{index:08}"))
    }
}

pub fn emit_light_object(ctx: &mut LightEmitContext, object: &LightObject,
                         emitted: &mut EmittedObject) {
    if !ctx.uses_scene_lights {
        // Lookdev mode where the user disabled scene lights.
        return;
    }
    let path = ctx.object_prim_id(object.id);
    let prim_type = light_prim_type(&object.light).to_string();
    let params = build_light_params_data_source(&object.light);
    let prim_ds = build_light_prim_data_source(
        params, gf_matrix_from_transform(&object.object_to_world), true);
    emitted.prims.push(EmittedObjectPrim {
        path: path.clone(), prim_type: prim_type.clone(),
        base_data_source: Some(prim_ds.clone()), xform_overlay: None,
        geometry_xform: Matrix4d::identity(),
    });
    ctx.emitted_prims.push((path, prim_type, prim_ds));
}

pub fn emit_light_dupli(ctx: &mut LightEmitContext, source: &LightObject,
                        dupli_mat: &[[f32; 4]; 4]) {
    if !ctx.uses_scene_lights { return; }
    // Lights aren't gprims; emit one prim per dupli.
    let index = *ctx.nonmesh_instance_count.get(&source.id).unwrap_or(&0);
    ctx.nonmesh_instance_count.insert(source.id, index + 1);
    let path = ctx.instance_clone_prim_id(source.id, index);
    let prim_type = light_prim_type(&source.light).to_string();
    let params = build_light_params_data_source(&source.light);
    let prim_ds = build_light_prim_data_source(
        params, gf_matrix_from_transform(dupli_mat), true);
    ctx.emitted_prims.push((path, prim_type, prim_ds));
}
