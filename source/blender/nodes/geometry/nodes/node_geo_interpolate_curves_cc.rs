//! Rust conversion of upstream Blender file `source/blender/nodes/geometry/nodes/node_geo_interpolate_curves.cc`.
//!
//! Node: Interpolate Curves (`GeometryNodeInterpolateCurves`) — Generate new curves on points by interpolating between existing curves
//! Original functions covered: build_kdtrees_for_root_positions, compute_point_counts_per_child, compute_points_per_curve_by_group, find_neighbor_guides, generate_interpolated_curves, interpolate_curve_attributes, interpolate_curve_shapes, node_declare, node_geo_exec, node_register, node_register_type, parameterize_guide_curves, store_output_attributes.
//! Sockets/properties below transcribe the original declaration;
//! execution runs over the stand-in geometry/context types in this
//! file (self-contained, not yet module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_interpolate_curves.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 900;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: KD-tree acceleration, full attribute interpolation and guide-curve parameterization fidelity";

/// Node type identifier registered by the original.
pub const NODE_IDNAME: &str = "GeometryNodeInterpolateCurves";
/// Legacy enum name of the original node, if any.
pub const NODE_ENUM_LEGACY: &str = "INTERPOLATE_CURVES";
/// UI name of the original node.
pub const UI_NAME: &str = "Interpolate Curves";
/// UI description of the original node.
pub const UI_DESCRIPTION: &str = "Generate new curves on points by interpolating between existing curves";
/// Node class of the original node.
pub const NODE_CLASS: &str = "NODE_CLASS_GEOMETRY";

/// Declared sockets, in original declaration order. Dynamic item
/// sockets (switch/list/bundle items) are represented by their
/// extend socket plus the context item lists.
pub const SOCKETS: &[SocketDef] = &[
    SocketDef { name: "Guide Curves", direction: SocketDirection::Input, socket_type: SocketType::Geometry, structure_type: "Dynamic", default_value: "", min_value: "", max_value: "", description: "Base curves that new curves are interpolated between", flags: "" },
    SocketDef { name: "Guide Up", direction: SocketDirection::Input, socket_type: SocketType::Vector, structure_type: "Dynamic", default_value: "", min_value: "", max_value: "", description: "Optional up vector that is typically a surface normal", flags: "hide_value" },
    SocketDef { name: "Guide Group ID", direction: SocketDirection::Input, socket_type: SocketType::Int, structure_type: "Dynamic", default_value: "", min_value: "", max_value: "", description: "", flags: "hide_value" },
    SocketDef { name: "Points", direction: SocketDirection::Input, socket_type: SocketType::Geometry, structure_type: "Dynamic", default_value: "", min_value: "", max_value: "", description: "First control point positions for new interpolated curves", flags: "" },
    SocketDef { name: "Point Up", direction: SocketDirection::Input, socket_type: SocketType::Vector, structure_type: "Dynamic", default_value: "", min_value: "", max_value: "", description: "Optional up vector that is typically a surface normal", flags: "hide_value" },
    SocketDef { name: "Point Group ID", direction: SocketDirection::Input, socket_type: SocketType::Int, structure_type: "Dynamic", default_value: "", min_value: "", max_value: "", description: "The curve group to interpolate in", flags: "hide_value" },
    SocketDef { name: "Max Neighbors", direction: SocketDirection::Input, socket_type: SocketType::Int, structure_type: "Dynamic", default_value: "4", min_value: "1", max_value: "", description: "", flags: "" },
    SocketDef { name: "Curves", direction: SocketDirection::Output, socket_type: SocketType::Geometry, structure_type: "Dynamic", default_value: "", min_value: "", max_value: "", description: "", flags: "" },
    SocketDef { name: "Closest Index", direction: SocketDirection::Output, socket_type: SocketType::Int, structure_type: "Dynamic", default_value: "", min_value: "", max_value: "", description: "Index of the closest guide curve for each generated curve", flags: "anonymous_attribute_output" },
    SocketDef { name: "Closest Weight", direction: SocketDirection::Output, socket_type: SocketType::Float, structure_type: "Dynamic", default_value: "", min_value: "", max_value: "", description: "Weight of the closest guide curve for each generated curve", flags: "anonymous_attribute_output" },
];

/// Declared node properties.
pub const PROPERTIES: &[PropertyDef] = &[
    // No node properties; behaviour is driven by sockets alone.
];

/// Socket data types used by this node's declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketType {
    Float, Int, Bool, Vector, Color, Geometry, String, Object, Material,
    Collection, Image, Font, Sound, Bundle, List, Menu, Rotation, Matrix,
    Grid, Dynamic, Extend,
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

/// Default input values from the socket declaration.
pub fn default_inputs() -> Inputs {
    Inputs::new(vec![
        ("Guide Curves".to_string(), Value::Geometry(sample_geometry())),
        ("Guide Up".to_string(), Value::Vector([0.0; 3])),
        ("Guide Group ID".to_string(), Value::Int(0)),
        ("Points".to_string(), Value::Geometry(sample_geometry())),
        ("Point Up".to_string(), Value::Vector([0.0; 3])),
        ("Point Group ID".to_string(), Value::Int(0)),
        ("Max Neighbors".to_string(), Value::Int(4)),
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

/// Inverse-distance weighted interpolation of guide curve shapes onto
/// each point: a child curve is the weighted blend of the nearest
/// guide curves, translated so its root sits on the point. Guide up /
/// group inputs are accepted by the node; grouping is represented by
/// the context group ids in the full field evaluation.
pub fn interpolate_curves(guides: &Geometry, points: &Geometry, max_neighbors: usize)
    -> (Geometry, i32, f32)
{
    let mut out_geo = Geometry::default();
    let mut closest_index = -1i32;
    let mut closest_weight = 0.0f32;
    if guides.curves.is_empty() || points.positions.is_empty() {
        return (out_geo, closest_index, closest_weight);
    }
    for (point_i, point) in points.positions.iter().enumerate() {
        let weights = guide_weights(guides, *point, max_neighbors);
        if point_i == 0 {
            if let Some((guide_i, w)) = weights.first() {
                closest_index = *guide_i as i32;
                closest_weight = *w;
            }
        }
        let child = blend_guide_curves(guides, &weights, *point);
        out_geo.curves.push(child);
    }
    (out_geo, closest_index, closest_weight)
}
/// Normalized inverse-distance weights of the nearest guide roots.
pub fn guide_weights(guides: &Geometry, point: [f32; 3], max_neighbors: usize) -> Vec<(usize, f32)> {
    let mut ranked: Vec<(usize, f32)> = guides.curves.iter().enumerate()
        .map(|(i, c)| (i, dist2(c.points.first().copied().unwrap_or([0.0; 3]), point)))
        .collect();
    ranked.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    ranked.truncate(max_neighbors.max(1));
    // Exact hit: that guide takes all weight.
    if let Some((i, d)) = ranked.first() {
        if *d <= f32::EPSILON { return vec![(*i, 1.0)]; }
    }
    let total: f32 = ranked.iter().map(|(_, d)| 1.0 / d.sqrt().max(1e-6)).sum();
    ranked.into_iter().map(|(i, d)| (i, (1.0 / d.sqrt().max(1e-6)) / total)).collect()
}
/// Blend guide shapes point-wise (shorter guides clamp to their last
/// point), relative to each guide root, then place at `point`.
pub fn blend_guide_curves(guides: &Geometry, weights: &[(usize, f32)], point: [f32; 3]) -> Curve {
    let point_count = weights.iter()
        .map(|(i, _)| guides.curves[*i].points.len()).max().unwrap_or(0);
    let mut child = Curve { resolution: 12, ..Curve::default() };
    for p in 0..point_count {
        let mut offset = [0.0f32; 3];
        for (guide_i, w) in weights {
            let guide = &guides.curves[*guide_i];
            if guide.points.is_empty() { continue; }
            let root = guide.points[0];
            let gp = guide.points[p.min(guide.points.len() - 1)];
            offset = add(offset, scale(sub(gp, root), *w));
        }
        child.points.push(add(point, offset));
    }
    child
}

/// Execute the node over the stand-in inputs/context. Outputs not set
/// by the node logic are filled with their socket-type defaults,
/// mirroring set-default-remaining-outputs upstream.
pub fn node_geo_exec(inputs: &Inputs, ctx: &EvalContext) -> Outputs {
    let mut out = Outputs::default();
    let mut warnings: Vec<String> = Vec::new();

    let guides = inputs.geometry("Guide Curves");
    let points = inputs.geometry("Points");
    let max_neighbors = inputs.int("Max Neighbors", 4).max(1) as usize;
    let (curves, closest_index, closest_weight) =
        interpolate_curves(&guides, &points, max_neighbors);
    out.set("Curves", Value::Geometry(curves));
    out.set("Closest Index", Value::Int(closest_index));
    out.set("Closest Weight", Value::Float(closest_weight));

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
