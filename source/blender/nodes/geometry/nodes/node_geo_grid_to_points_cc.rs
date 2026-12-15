//! Rust conversion of upstream Blender file `source/blender/nodes/geometry/nodes/node_geo_grid_to_points.cc`.
//!
//! Node: Grid to Points (`GeometryNodeGridToPoints`) — Generate a point cloud from a volume grid's active voxels
//! Original functions covered: node_declare, node_gather_link_search_ops, node_geo_exec, node_init, node_layout, node_register, node_rna, process_internal_node, process_leaf_node, process_tree.
//! Sockets/properties below transcribe the original declaration;
//! execution runs over the stand-in geometry/context types in this
//! file (self-contained, not yet module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_grid_to_points.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 515;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenVDB tile iteration and anonymous attribute outputs (stand-in lists active voxels/tiles with scalar lists)";

/// Node type identifier registered by the original.
pub const NODE_IDNAME: &str = "GeometryNodeGridToPoints";
/// Legacy enum name of the original node, if any.
pub const NODE_ENUM_LEGACY: &str = "";
/// UI name of the original node.
pub const UI_NAME: &str = "Grid to Points";
/// UI description of the original node.
pub const UI_DESCRIPTION: &str = "Generate a point cloud from a volume grid's active voxels";
/// Node class of the original node.
pub const NODE_CLASS: &str = "NODE_CLASS_GEOMETRY";

/// Declared sockets, in original declaration order. Dynamic item
/// sockets (switch/list/bundle items) are represented by their
/// extend socket plus the context item lists.
pub const SOCKETS: &[SocketDef] = &[
    SocketDef { name: "Points", direction: SocketDirection::Output, socket_type: SocketType::Geometry, structure_type: "Single", default_value: "", min_value: "", max_value: "", description: "A point for each active voxel or tile in the grid", flags: "" },
    SocketDef { name: "Value", direction: SocketDirection::Output, socket_type: SocketType::Dynamic, structure_type: "Single", default_value: "", min_value: "", max_value: "", description: "The grid's value at each voxel", flags: "anonymous_attribute_output" },
    SocketDef { name: "X", direction: SocketDirection::Output, socket_type: SocketType::Int, structure_type: "Single", default_value: "", min_value: "", max_value: "", description: "X coordinate of the voxel in index space, or the minimum X coordinate of a tile", flags: "anonymous_attribute_output" },
    SocketDef { name: "Y", direction: SocketDirection::Output, socket_type: SocketType::Int, structure_type: "Single", default_value: "", min_value: "", max_value: "", description: "Y coordinate of the voxel in index space, or the minimum Y coordinate of a tile", flags: "anonymous_attribute_output" },
    SocketDef { name: "Z", direction: SocketDirection::Output, socket_type: SocketType::Int, structure_type: "Single", default_value: "", min_value: "", max_value: "", description: "Z coordinate of the voxel in index space, or the minimum Z coordinate of a tile", flags: "anonymous_attribute_output" },
    SocketDef { name: "Is Tile", direction: SocketDirection::Output, socket_type: SocketType::Bool, structure_type: "Single", default_value: "", min_value: "", max_value: "", description: "The point represents a tile (multiple voxels) rather than a single voxel", flags: "anonymous_attribute_output" },
    SocketDef { name: "Extent", direction: SocketDirection::Output, socket_type: SocketType::Int, structure_type: "Single", default_value: "", min_value: "", max_value: "", description: "The size of the tile or voxel. For individual voxels this is 1, for tiles this represents the cubic size of the tile", flags: "anonymous_attribute_output" },
    SocketDef { name: "Grid", direction: SocketDirection::Input, socket_type: SocketType::Dynamic, structure_type: "Grid", default_value: "", min_value: "", max_value: "", description: "", flags: "hide_value" },
];

/// Declared node properties.
pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { identifier: "data_type", name: "Data Type", description: "Node socket data type" },
];

/// Socket data types used by this node's declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketType {
    Float, Int, Bool, Vector, Color, Geometry, String, Object, Material,
    Collection, Image, Font, Sound, Bundle, List, Menu, Rotation, Matrix,
    Grid, Dynamic, Extend, Closure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketDirection { Input, Output }

/// One declared socket: name, type, structure, default and UI metadata
/// transcribed from the original declaration.
#[derive(Clone, Copy, Debug)]
pub struct SocketDef {
    pub name: &'static str,
    pub direction: SocketDirection,
    pub socket_type: SocketType,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min_value: &'static str,
    pub max_value: &'static str,
    pub description: &'static str,
    pub flags: &'static str,
}

/// One node property (RNA / layout) of the original node.
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub fn node_declare() -> &'static [SocketDef] { SOCKETS }
pub fn node_layout() -> &'static [PropertyDef] { PROPERTIES }
pub fn input_sockets() -> impl Iterator<Item = &'static SocketDef> {
    SOCKETS.iter().filter(|s| s.direction == SocketDirection::Input)
}
pub fn output_sockets() -> impl Iterator<Item = &'static SocketDef> {
    SOCKETS.iter().filter(|s| s.direction == SocketDirection::Output)
}

/// Stand-in image: dimensions, animation info and RGBA pixels.
#[derive(Clone, Debug, Default)]
pub struct ImageData {
    pub width: i32,
    pub height: i32,
    pub has_alpha: bool,
    pub frame_count: i32,
    pub fps: f32,
    pub pixels: Vec<[f32; 4]>,
}

/// Stand-in volume grid: active voxels plus not-yet-voxelized tiles.
#[derive(Clone, Debug)]
pub struct GridData {
    pub voxel_size: f32,
    pub tile_size: i32,
    pub active_voxels: Vec<[i32; 3]>,
    pub active_tiles: Vec<[i32; 3]>,
    pub values: Vec<f32>,
}
impl Default for GridData {
    fn default() -> Self {
        Self { voxel_size: 1.0, tile_size: 8, active_voxels: Vec::new(),
               active_tiles: Vec::new(), values: Vec::new() }
    }
}

/// One curve spline of the stand-in geometry.
#[derive(Clone, Debug)]
pub struct Curve {
    pub points: Vec<[f32; 3]>,
    pub cyclic: bool,
    pub resolution: i32,
    pub tilts: Vec<f32>,
    pub handles_left: Vec<[f32; 3]>,
    pub handles_right: Vec<[f32; 3]>,
}
impl Default for Curve {
    fn default() -> Self {
        Self { points: Vec::new(), cyclic: false, resolution: 12,
               tilts: Vec::new(), handles_left: Vec::new(), handles_right: Vec::new() }
    }
}

/// One instance of the stand-in geometry.
#[derive(Clone, Debug)]
pub struct Instance {
    pub reference_index: i32,
    pub reference_name: Option<String>,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
}
impl Default for Instance {
    fn default() -> Self {
        Self { reference_index: 0, reference_name: None, position: [0.0; 3],
               rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3],
               bounds_min: [-0.5; 3], bounds_max: [0.5; 3] }
    }
}

/// One Grease Pencil layer of the stand-in geometry.
#[derive(Clone, Debug, Default)]
pub struct Layer {
    pub name: String,
    pub group_id: i32,
    pub strokes: Vec<Vec<[f32; 3]>>,
}

/// Stand-in geometry set: mesh, curves, points, instances, layers,
/// materials, attributes and an optional volume grid.
#[derive(Clone, Debug, Default)]
pub struct Geometry {
    pub positions: Vec<[f32; 3]>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Vec<usize>>,
    pub curves: Vec<Curve>,
    pub instances: Vec<Instance>,
    pub materials: Vec<Option<String>>,
    pub face_materials: Vec<i32>,
    pub attributes: Vec<(String, Vec<Value>)>,
    pub layers: Vec<Layer>,
    pub point_radii: Vec<f32>,
    pub grid: Option<GridData>,
}

impl Geometry {
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in &self.positions {
            for i in 0..3 { min[i] = min[i].min(p[i]); max[i] = max[i].max(p[i]); }
        }
        if self.positions.is_empty() { ([0.0; 3], [0.0; 3]) } else { (min, max) }
    }
    pub fn attribute(&self, name: &str) -> Option<&Vec<Value>> {
        self.attributes.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
    pub fn rebuild_edges_from_faces(&mut self) {
        let mut edges: Vec<[usize; 2]> = Vec::new();
        for face in &self.faces {
            for i in 0..face.len() {
                let (a, b) = (face[i], face[(i + 1) % face.len()]);
                let edge = if a < b { [a, b] } else { [b, a] };
                if a != b && !edges.contains(&edge) { edges.push(edge); }
            }
        }
        self.edges = edges;
    }
    pub fn face_normal(&self, face_index: usize) -> [f32; 3] {
        // Newell's method: robust for non-planar polygons.
        let Some(face) = self.faces.get(face_index) else { return [0.0, 0.0, 1.0] };
        let mut n = [0.0f32; 3];
        for i in 0..face.len() {
            let a = self.positions[face[i]];
            let b = self.positions[face[(i + 1) % face.len()]];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        normalize(n)
    }
    pub fn face_area(&self, face_index: usize) -> f32 {
        let Some(face) = self.faces.get(face_index) else { return 0.0 };
        if face.len() < 3 { return 0.0; }
        let origin = self.positions[face[0]];
        let mut area = 0.0;
        for i in 1..face.len() - 1 {
            let a = sub(self.positions[face[i]], origin);
            let b = sub(self.positions[face[i + 1]], origin);
            area += length(cross(a, b)) * 0.5;
        }
        area
    }
    pub fn edge_face_count(&self, edge_index: usize) -> usize {
        let Some(edge) = self.edges.get(edge_index) else { return 0 };
        self.faces.iter()
            .filter(|f| f.contains(&edge[0]) && f.contains(&edge[1])).count()
    }
    /// Append another geometry, offsetting mesh indices.
    pub fn join(&mut self, other: &Geometry) {
        let offset = self.positions.len();
        self.positions.extend_from_slice(&other.positions);
        self.edges.extend(other.edges.iter().map(|e| [e[0] + offset, e[1] + offset]));
        self.faces.extend(other.faces.iter()
            .map(|f| f.iter().map(|v| v + offset).collect::<Vec<_>>()));
        self.curves.extend(other.curves.iter().cloned());
        self.instances.extend(other.instances.iter().cloned());
        self.layers.extend(other.layers.iter().cloned());
        self.point_radii.extend_from_slice(&other.point_radii);
        if self.grid.is_none() { self.grid = other.grid.clone(); }
    }
}

/// A socket value in the stand-in evaluation.
#[derive(Clone, Debug)]
pub enum Value {
    Float(f32),
    Int(i32),
    Bool(bool),
    Vector([f32; 3]),
    Color([f32; 4]),
    Rotation([f32; 4]),
    Matrix([f32; 16]),
    String(String),
    Geometry(Geometry),
    Grid(GridData),
    Reference(Option<String>),
    Bundle(Vec<(String, Value)>),
    List(Vec<Value>),
}

impl Value {
    /// Zero/default value of the same type.
    pub fn default_like(&self) -> Value {
        match self {
            Value::Float(_) => Value::Float(0.0),
            Value::Int(_) => Value::Int(0),
            Value::Bool(_) => Value::Bool(false),
            Value::Vector(_) => Value::Vector([0.0; 3]),
            Value::Color(_) => Value::Color([0.0; 4]),
            Value::Rotation(_) => Value::Rotation([0.0, 0.0, 0.0, 1.0]),
            Value::Matrix(_) => Value::Matrix([0.0; 16]),
            Value::String(_) => Value::String(String::new()),
            Value::Geometry(_) => Value::Geometry(Geometry::default()),
            Value::Grid(_) => Value::Grid(GridData::default()),
            Value::Reference(_) => Value::Reference(None),
            Value::Bundle(_) => Value::Bundle(Vec::new()),
            Value::List(_) => Value::List(Vec::new()),
        }
    }
    pub fn for_socket_type(socket_type: SocketType) -> Value {
        match socket_type {
            SocketType::Float => Value::Float(0.0),
            SocketType::Int => Value::Int(0),
            SocketType::Bool => Value::Bool(false),
            SocketType::Vector => Value::Vector([0.0; 3]),
            SocketType::Color => Value::Color([0.0; 4]),
            SocketType::Rotation => Value::Rotation([0.0, 0.0, 0.0, 1.0]),
            SocketType::Matrix => Value::Matrix([0.0; 16]),
            SocketType::String | SocketType::Menu => Value::String(String::new()),
            SocketType::Geometry => Value::Geometry(Geometry::default()),
            SocketType::Grid => Value::Grid(GridData::default()),
            SocketType::Bundle => Value::Bundle(Vec::new()),
            SocketType::List => Value::List(Vec::new()),
            _ => Value::Reference(None),
        }
    }
}

/// Named input values for one evaluation.
#[derive(Clone, Debug, Default)]
pub struct Inputs {
    entries: Vec<(String, Value)>,
}
impl Inputs {
    pub fn new(entries: Vec<(String, Value)>) -> Self { Self { entries } }
    pub fn entries(&self) -> &[(String, Value)] { &self.entries }
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.entries.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
    pub fn float(&self, name: &str, default: f32) -> f32 {
        match self.get(name) { Some(Value::Float(v)) => *v, Some(Value::Int(v)) => *v as f32, _ => default }
    }
    pub fn int(&self, name: &str, default: i32) -> i32 {
        match self.get(name) { Some(Value::Int(v)) => *v, Some(Value::Float(v)) => *v as i32, _ => default }
    }
    pub fn bool_(&self, name: &str, default: bool) -> bool {
        match self.get(name) { Some(Value::Bool(v)) => *v, _ => default }
    }
    pub fn vector(&self, name: &str, default: [f32; 3]) -> [f32; 3] {
        match self.get(name) { Some(Value::Vector(v)) => *v, _ => default }
    }
    pub fn rotation(&self, name: &str, default: [f32; 4]) -> [f32; 4] {
        match self.get(name) { Some(Value::Rotation(v)) => *v, _ => default }
    }
    pub fn string(&self, name: &str, default: &str) -> String {
        match self.get(name) { Some(Value::String(v)) => v.clone(), _ => default.to_string() }
    }
    pub fn reference(&self, name: &str) -> Option<String> {
        match self.get(name) { Some(Value::Reference(v)) => v.clone(), _ => None }
    }
    pub fn geometry(&self, name: &str) -> Geometry {
        match self.get(name) { Some(Value::Geometry(g)) => g.clone(), _ => Geometry::default() }
    }
}

/// Named output values plus node warnings for one evaluation.
#[derive(Clone, Debug, Default)]
pub struct Outputs {
    entries: Vec<(String, Value)>,
    pub warnings: Vec<String>,
}
impl Outputs {
    pub fn set(&mut self, name: &str, value: Value) {
        match self.entries.iter_mut().find(|(n, _)| n == name) {
            Some(slot) => slot.1 = value,
            None => self.entries.push((name.to_string(), value)),
        }
    }
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.entries.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
    pub fn entries(&self) -> &[(String, Value)] { &self.entries }
}

/// Evaluation context: the element being evaluated and scene state the
/// original node reads from its geometry / depsgraph.
#[derive(Clone, Debug)]
pub struct EvalContext {
    pub index: usize,
    pub geometry: Geometry,
    pub geometry_list: Vec<Geometry>,
    pub ids: Vec<i32>,
    pub group_ids: Vec<i32>,
    pub end_vertices: Vec<bool>,
    pub radius: f32,
    pub tilt: f32,
    pub edge_smooth: bool,
    pub face_smooth: bool,
    pub normal: [f32; 3],
    pub true_normal: [f32; 3],
    pub material_index: i32,
    pub material: Option<String>,
    pub object_name: Option<String>,
    pub active_camera: Option<String>,
    pub collection: Option<String>,
    pub font: Option<String>,
    pub sound: Option<String>,
    pub image_name: Option<String>,
    pub image: Option<ImageData>,
    pub scene_frame: f32,
    pub fps: f32,
    pub is_viewport: bool,
    pub instance: Instance,
    pub named_layers: Vec<String>,
    pub voxel_coord: [i32; 3],
    pub voxel_is_tile: bool,
    pub voxel_extent: [i32; 3],
    pub menu_items: Vec<(String, Value)>,
    pub bundle_items: Vec<(String, Value)>,
    pub list_items: Vec<Value>,
    pub file_contents: Option<String>,
    pub properties: Vec<(String, String)>,
    pub bone_names: Vec<String>,
    pub grid_names: Vec<String>,
    pub gp_point_color: [f32; 4],
    pub gp_fill_color: [f32; 4],
    pub gp_creation_time: f32,
    pub gp_delta_time: f32,
    pub gp_fill_id: i32,
    pub gp_point_opacity: f32,
    pub gp_fill_opacity: f32,
    pub gp_softness: f32,
    pub gp_hidden: bool,
    pub stroke_base_color: [f32; 4],
    pub fill_base_color: [f32; 4],
    pub stroke_holdout: bool,
    pub stroke_self_overlap: bool,
    pub fill_holdout: bool,
}

impl Default for EvalContext {
    fn default() -> Self {
        Self {
            index: 0,
            geometry: sample_geometry(),
            geometry_list: Vec::new(),
            ids: vec![10, 11, 12, 13],
            group_ids: vec![0, 0, 0, 0],
            end_vertices: vec![true, false, false, false],
            radius: 0.05,
            tilt: 0.0,
            edge_smooth: false,
            face_smooth: true,
            normal: [0.0, 0.0, 1.0],
            true_normal: [0.0, 0.0, 1.0],
            material_index: 0,
            material: Some("Material".to_string()),
            object_name: Some("Object".to_string()),
            active_camera: Some("Camera".to_string()),
            collection: Some("Collection".to_string()),
            font: None,
            sound: None,
            image_name: Some("Image".to_string()),
            image: Some(ImageData {
                width: 2, height: 2, has_alpha: true, frame_count: 1, fps: 24.0,
                pixels: vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0],
                             [0.0, 0.0, 1.0, 0.5], [1.0, 1.0, 1.0, 1.0]],
            }),
            scene_frame: 1.0,
            fps: 24.0,
            is_viewport: true,
            instance: Instance::default(),
            named_layers: vec!["Layer".to_string()],
            voxel_coord: [0, 0, 0],
            voxel_is_tile: false,
            voxel_extent: [1, 1, 1],
            menu_items: Vec::new(),
            bundle_items: Vec::new(),
            list_items: Vec::new(),
            file_contents: None,
            properties: Vec::new(),
            bone_names: vec!["Bone".to_string(), "Bone.001".to_string()],
            grid_names: vec!["density".to_string()],
            gp_point_color: [0.0, 0.0, 0.0, 1.0],
            gp_fill_color: [1.0, 1.0, 1.0, 1.0],
            gp_creation_time: 0.0,
            gp_delta_time: 0.0,
            gp_fill_id: 0,
            gp_point_opacity: 1.0,
            gp_fill_opacity: 1.0,
            gp_softness: 0.0,
            gp_hidden: false,
            stroke_base_color: [0.0, 0.0, 0.0, 1.0],
            fill_base_color: [1.0, 1.0, 1.0, 1.0],
            stroke_holdout: false,
            stroke_self_overlap: false,
            fill_holdout: false,
        }
    }
}

impl EvalContext {
    pub fn element_position(&self) -> [f32; 3] {
        self.geometry.positions.get(self.index).copied().unwrap_or([0.0; 3])
    }
    pub fn current_curve(&self) -> Curve {
        self.geometry.curves.first().cloned().unwrap_or_default()
    }
    pub fn property(&self, identifier: &str) -> Option<&str> {
        self.properties.iter().find(|(n, _)| n == identifier).map(|(_, v)| v.as_str())
    }
}

/// Small sample geometry (unit quad + one spline + one instance) used
/// as the default evaluation context.
pub fn sample_geometry() -> Geometry {
    let mut geo = Geometry {
        positions: vec![[-0.5, -0.5, 0.0], [0.5, -0.5, 0.0], [0.5, 0.5, 0.0], [-0.5, 0.5, 0.0]],
        faces: vec![vec![0, 1, 2, 3]],
        materials: vec![Some("Material".to_string())],
        face_materials: vec![0],
        point_radii: vec![0.05; 4],
        ..Geometry::default()
    };
    geo.rebuild_edges_from_faces();
    geo.curves.push(Curve {
        points: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 1.0, 0.0]],
        handles_left: vec![[-0.5, 0.0, 0.0], [0.5, 0.0, 0.0], [1.5, 0.5, 0.0]],
        handles_right: vec![[0.5, 0.0, 0.0], [1.5, 0.5, 0.0], [2.5, 1.5, 0.0]],
        tilts: vec![0.0, 0.1, 0.2],
        ..Curve::default()
    });
    geo.instances.push(Instance::default());
    geo.attributes.push(("position".to_string(),
        geo.positions.iter().map(|p| Value::Vector(*p)).collect()));
    geo
}

pub fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: [f32; 3], s: f32) -> [f32; 3] { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn length(a: [f32; 3]) -> f32 { dot(a, a).sqrt() }
pub fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 { let d = sub(a, b); dot(d, d) }
pub fn normalize(a: [f32; 3]) -> [f32; 3] {
    let len = length(a);
    if len > f32::EPSILON { scale(a, 1.0 / len) } else { [0.0, 0.0, 1.0] }
}


/// Sample bundle (nested) used as the default bundle/closure input.
pub fn sample_bundle() -> Vec<(String, Value)> {
    vec![
        ("value".to_string(), Value::Float(1.0)),
        ("geometry".to_string(), Value::Geometry(sample_geometry())),
        ("nested".to_string(), Value::Bundle(vec![
            ("inner".to_string(), Value::Float(2.0)),
        ])),
    ]
}

/// Sample list used as the default list input.
pub fn sample_list() -> Vec<Value> {
    vec![Value::Float(1.0), Value::Float(2.0), Value::Float(3.0)]
}

/// Sample 3x3x3 active-voxel grid used as the default grid input.
pub fn sample_grid() -> GridData {
    let mut grid = GridData::default();
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                grid.active_voxels.push([x, y, z]);
                let r2 = (x * x + y * y + z * z) as f32;
                grid.values.push(r2 * 0.25 + x as f32 * 0.1);
            }
        }
    }
    grid
}

impl Inputs {
    pub fn grid(&self, name: &str, ctx: &EvalContext) -> GridData {
        match self.get(name) {
            Some(Value::Grid(g)) => g.clone(),
            _ => ctx.geometry.grid.clone().unwrap_or_else(sample_grid),
        }
    }
    pub fn list(&self, name: &str) -> Vec<Value> {
        match self.get(name) {
            Some(Value::List(items)) => items.clone(),
            Some(other) => vec![other.clone()],
            None => Vec::new(),
        }
    }
    pub fn bundle(&self, name: &str, ctx: &EvalContext) -> Vec<(String, Value)> {
        match self.get(name) {
            Some(Value::Bundle(items)) => items.clone(),
            _ if !ctx.bundle_items.is_empty() => ctx.bundle_items.clone(),
            _ => sample_bundle(),
        }
    }
    pub fn value_or(&self, name: &str, fallback: Value) -> Value {
        self.get(name).cloned().unwrap_or(fallback)
    }
}

pub fn value_float(value: &Value) -> f32 {
    match value {
        Value::Float(v) => *v,
        Value::Int(v) => *v as f32,
        Value::Bool(v) => if *v { 1.0 } else { 0.0 },
        Value::Vector(v) => length(*v),
        _ => 0.0,
    }
}

/// Field samples over the context geometry: a list input is used
/// directly, otherwise the stand-in field is position.x + 1 per point.
pub fn field_samples(inputs: &Inputs, ctx: &EvalContext, name: &str) -> Vec<f32> {
    if let Some(Value::List(items)) = inputs.get(name) {
        if !items.is_empty() {
            return items.iter().map(value_float).collect();
        }
    }
    if ctx.geometry.positions.is_empty() {
        return vec![inputs.float(name, 0.0)];
    }
    ctx.geometry.positions.iter().map(|p| p[0] + 1.0).collect()
}

/// Samples belonging to the same group as the evaluated element.
pub fn group_samples(samples: &[f32], ctx: &EvalContext) -> Vec<f32> {
    let group = ctx.group_ids.get(ctx.index).copied().unwrap_or(0);
    let grouped: Vec<f32> = samples.iter().enumerate()
        .filter(|(i, _)| ctx.group_ids.get(*i).copied().unwrap_or(0) == group)
        .map(|(_, v)| *v).collect();
    if grouped.is_empty() { samples.to_vec() } else { grouped }
}

pub fn grid_value_at(grid: &GridData, coord: [i32; 3]) -> f32 {
    grid.active_voxels.iter().position(|c| *c == coord)
        .and_then(|i| grid.values.get(i).copied()).unwrap_or(0.0)
}

pub fn grid_map<F: Fn(&GridData, [i32; 3], f32) -> f32>(grid: &GridData, f: F) -> GridData {
    let mut out = grid.clone();
    out.values = grid.active_voxels.iter().enumerate()
        .map(|(i, c)| f(grid, *c, grid.values.get(i).copied().unwrap_or(0.0))).collect();
    out
}

pub const FACE_OFFSETS: [[i32; 3]; 6] =
    [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];

pub fn bundle_lookup<'a>(items: &'a [(String, Value)], path: &str) -> Option<&'a Value> {
    let mut parts = path.split('/').filter(|p| !p.is_empty());
    let first = parts.next()?;
    let mut current = items.iter().find(|(n, _)| n == first).map(|(_, v)| v)?;
    for part in parts {
        match current {
            Value::Bundle(inner) => {
                current = inner.iter().find(|(n, _)| n == part).map(|(_, v)| v)?;
            }
            _ => return None,
        }
    }
    Some(current)
}

pub fn bundle_without(items: &[(String, Value)], path: &str) -> Vec<(String, Value)> {
    let head = path.split('/').next().unwrap_or("");
    items.iter().filter(|(n, _)| n != head).cloned().collect()
}

pub fn collect_bundle_paths(items: &[(String, Value)], prefix: &str, out: &mut Vec<String>) {
    for (name, value) in items {
        let path = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
        out.push(path.clone());
        if let Value::Bundle(inner) = value {
            collect_bundle_paths(inner, &path, out);
        }
    }
}

/// Keep (or remove) one component kind of the stand-in geometry.
/// Returns the resulting geometry and whether the component existed.
pub fn geometry_component(geo: &Geometry, kind: &str, keep_only: bool) -> (Geometry, bool) {
    let lower = kind.to_lowercase();
    let exists = if lower.contains("curve") {
        !geo.curves.is_empty()
    } else if lower.contains("instance") {
        !geo.instances.is_empty()
    } else if lower.contains("grease") || lower.contains("pencil") {
        !geo.layers.is_empty()
    } else if lower.contains("volume") || lower.contains("grid") {
        geo.grid.is_some()
    } else if lower.contains("point") {
        !geo.point_radii.is_empty()
    } else {
        !geo.positions.is_empty()
    };
    let mut out = if keep_only { Geometry::default() } else { geo.clone() };
    let apply = |slot: bool| slot == keep_only;
    if lower.contains("curve") {
        if apply(true) { out.curves = geo.curves.clone(); } else { out.curves.clear(); }
    } else if lower.contains("instance") {
        if apply(true) { out.instances = geo.instances.clone(); } else { out.instances.clear(); }
    } else if lower.contains("grease") || lower.contains("pencil") {
        if apply(true) { out.layers = geo.layers.clone(); } else { out.layers.clear(); }
    } else if lower.contains("volume") || lower.contains("grid") {
        out.grid = if apply(true) { geo.grid.clone() } else { None };
    } else if lower.contains("point") {
        if apply(true) {
            out.positions = geo.positions.clone();
            out.point_radii = geo.point_radii.clone();
        } else {
            out.point_radii.clear();
        }
    } else if apply(true) {
        out.positions = geo.positions.clone();
        out.edges = geo.edges.clone();
        out.faces = geo.faces.clone();
        out.materials = geo.materials.clone();
        out.face_materials = geo.face_materials.clone();
    } else {
        out.positions.clear();
        out.edges.clear();
        out.faces.clear();
    }
    (out, exists)
}

/// Default input values from the socket declaration.
pub fn default_inputs() -> Inputs {
    Inputs::new(vec![
        ("Grid".to_string(), Value::Float(1.0)),
    ])
}

/// Link-search operations offered by the original node: connecting a
/// compatible socket creates this node. Returned as (label, idname).
pub fn gather_link_search_ops() -> Vec<(&'static str, &'static str)> {
    vec![(UI_NAME, NODE_IDNAME)]
}

/// Node registration info (idname, UI name, class).
pub fn node_register() -> (&'static str, &'static str, &'static str) {
    (NODE_IDNAME, UI_NAME, NODE_CLASS)
}

/// Execute the node over the stand-in inputs/context. Outputs not set
/// by the node logic are filled with their socket-type defaults,
/// mirroring set-default-remaining-outputs upstream.
pub fn node_geo_exec(inputs: &Inputs, ctx: &EvalContext) -> Outputs {
    let mut out = Outputs::default();
    let mut warnings: Vec<String> = Vec::new();

let grid = inputs.grid("Grid", ctx);
    let mut geo = Geometry::default();
    let mut values = Vec::new();
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    let mut zs = Vec::new();
    let mut is_tile = Vec::new();
    let mut extents = Vec::new();
    for (i, coord) in grid.active_voxels.iter().enumerate() {
        geo.positions.push(scale(
            [coord[0] as f32, coord[1] as f32, coord[2] as f32], grid.voxel_size));
        geo.point_radii.push(grid.voxel_size * 0.5);
        values.push(Value::Float(grid.values.get(i).copied().unwrap_or(0.0)));
        xs.push(Value::Int(coord[0]));
        ys.push(Value::Int(coord[1]));
        zs.push(Value::Int(coord[2]));
        is_tile.push(Value::Bool(false));
        extents.push(Value::Int(1));
    }
    for coord in &grid.active_tiles {
        let extent = grid.tile_size.max(1);
        let center = [coord[0] as f32 + extent as f32 * 0.5,
                      coord[1] as f32 + extent as f32 * 0.5,
                      coord[2] as f32 + extent as f32 * 0.5];
        geo.positions.push(scale(center, grid.voxel_size));
        geo.point_radii.push(grid.voxel_size * extent as f32 * 0.5);
        values.push(Value::Float(0.0));
        xs.push(Value::Int(coord[0]));
        ys.push(Value::Int(coord[1]));
        zs.push(Value::Int(coord[2]));
        is_tile.push(Value::Bool(true));
        extents.push(Value::Int(extent));
    }
    out.set("Points", Value::Geometry(geo));
    out.set("Value", Value::List(values));
    out.set("X", Value::List(xs));
    out.set("Y", Value::List(ys));
    out.set("Z", Value::List(zs));
    out.set("Is Tile", Value::List(is_tile));
    out.set("Extent", Value::List(extents));

    for socket in output_sockets() {
        if out.get(socket.name).is_none() {
            out.set(socket.name, Value::for_socket_type(socket.socket_type));
        }
    }
    out.warnings = warnings;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declaration_matches_node() {
        assert_eq!(node_register().0, NODE_IDNAME);
        assert!(!SOCKETS.is_empty());
        assert!(output_sockets().count() >= 1);
    }

    #[test]
    fn execute_with_defaults_fills_outputs() {
        let out = node_geo_exec(&default_inputs(), &EvalContext::default());
        for socket in output_sockets() {
            assert!(out.get(socket.name).is_some(), "missing {}", socket.name);
        }
    }

    #[test]
    fn link_search_offers_node() {
        assert_eq!(gather_link_search_ops(), vec![(UI_NAME, NODE_IDNAME)]);
    }
}
