//! Camera delegate: overlay of ID custom properties over the free-camera data source, sync and dirty notification.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/hydra/camera_delegate.cc";
pub const ORIGINAL_LINES: u32 = 103;
pub const STATUS: &str = "written-partial: pxr retained scene index modeled as prim/dirty records";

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

#[derive(Debug, Clone, PartialEq)]
pub enum IdPropertyValue { Int(i32), Float(f32), Double(f64), Bool(bool), Other }

#[derive(Debug, Clone, Default)]
pub struct Camera {
    pub id_name: String,
    pub properties: Vec<(String, IdPropertyValue)>,
}

#[derive(Debug, Clone, Default)]
pub struct CameraObject {
    pub is_camera: bool,
    pub camera: Option<Camera>,
}

#[derive(Debug, Clone, Default)]
pub struct GfCamera {
    pub transform: Matrix4d,
    pub projection: String,
    pub horizontal_aperture: f64,
    pub vertical_aperture: f64,
    pub focal_length: f64,
    pub clipping_range: [f64; 2],
}

/// Container data source exposing camera ID custom properties; only
/// int/float/double/bool properties are forwarded.
#[derive(Debug, Clone, Default)]
pub struct BlenderCameraIdPropertiesDataSource {
    camera: Option<Camera>,
}
impl BlenderCameraIdPropertiesDataSource {
    pub fn set_camera(&mut self, camera: Option<Camera>) { self.camera = camera; }
    pub fn names(&self) -> Vec<String> {
        match &self.camera {
            Some(camera) => camera.properties.iter().map(|(n, _)| n.clone()).collect(),
            None => Vec::new(),
        }
    }
    pub fn get(&self, name: &str) -> Option<DataValue> {
        let camera = self.camera.as_ref()?;
        let (_, value) = camera.properties.iter().find(|(n, _)| n == name)?;
        match value {
            IdPropertyValue::Int(v) => Some(DataValue::Int(*v)),
            IdPropertyValue::Float(v) => Some(DataValue::Float(*v)),
            IdPropertyValue::Double(v) => Some(DataValue::Double(*v)),
            IdPropertyValue::Bool(v) => Some(DataValue::Bool(*v)),
            IdPropertyValue::Other => None,
        }
    }
    pub fn to_container(&self) -> ContainerDataSource {
        let mut builder = HdContainerBuilder::default();
        for name in self.names() {
            if let Some(value) = self.get(&name) {
                builder.add(&name, value);
            }
        }
        builder.build()
    }
}

#[derive(Debug, Clone, Default)]
pub struct FreeCameraPrimDataSource {
    pub camera: GfCamera,
}
impl FreeCameraPrimDataSource {
    pub fn set_camera(&mut self, camera: GfCamera) -> Vec<String> {
        if self.camera == camera { return Vec::new(); }
        self.camera = camera;
        vec!["camera".to_string()]
    }
    pub fn to_container(&self) -> ContainerDataSource {
        let mut builder = HdContainerBuilder::default();
        builder.add("transform", DataValue::Matrix(self.camera.transform));
        builder.add("projection", DataValue::Token(self.camera.projection.clone()));
        builder.add("horizontalAperture",
                    DataValue::Double(self.camera.horizontal_aperture));
        builder.add("verticalAperture",
                    DataValue::Double(self.camera.vertical_aperture));
        builder.add("focalLength", DataValue::Double(self.camera.focal_length));
        builder.build()
    }
}
impl PartialEq for GfCamera {
    fn eq(&self, other: &Self) -> bool {
        self.transform == other.transform
            && self.projection == other.projection
            && self.horizontal_aperture == other.horizontal_aperture
            && self.vertical_aperture == other.vertical_aperture
            && self.focal_length == other.focal_length
            && self.clipping_range == other.clipping_range
    }
}

#[derive(Debug, Clone)]
pub struct CameraDelegate {
    camera_id: SdfPath,
    pub prim_type: String,
    pub data_source: ContainerDataSource,
    pub dirty_entries: Vec<(SdfPath, Vec<String>)>,
    pub inserted_at_root: bool,
    free_camera: FreeCameraPrimDataSource,
    id_properties: BlenderCameraIdPropertiesDataSource,
}
impl CameraDelegate {
    pub fn new(camera_id: SdfPath) -> Self {
        let free_camera = FreeCameraPrimDataSource::default();
        let id_properties = BlenderCameraIdPropertiesDataSource::default();
        let data_source = overlay_data_source(
            &id_properties.to_container(), &free_camera.to_container());
        Self {
            camera_id,
            prim_type: "camera".to_string(),
            data_source,
            dirty_entries: Vec::new(),
            inserted_at_root: true, // Inserted at root, no prefixing.
            free_camera,
            id_properties,
        }
    }
    pub fn camera_id(&self) -> &SdfPath { &self.camera_id }
    fn refresh(&mut self) {
        self.data_source = overlay_data_source(
            &self.id_properties.to_container(), &self.free_camera.to_container());
    }
    pub fn sync(&mut self, camera_object: Option<&CameraObject>) {
        let camera = match camera_object {
            Some(object) if object.is_camera => object.camera.clone(),
            _ => None,
        };
        self.id_properties.set_camera(camera);
        self.refresh();
        // Empty locator: everything is dirty.
        self.dirty_entries.push((self.camera_id.clone(), Vec::new()));
    }
    pub fn set_camera(&mut self, camera: GfCamera) {
        let dirty_locators = self.free_camera.set_camera(camera);
        if !dirty_locators.is_empty() {
            self.refresh();
            self.dirty_entries.push((self.camera_id.clone(), dirty_locators));
        }
    }
}
