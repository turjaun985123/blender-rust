//! Rust equivalent of upstream `intern/cycles/scene/volume.cpp`.
//! Volume proxy-mesh building from voxel topology, velocity padding
//! estimation, scalar-grid merging, and octree management.
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/volume.cpp";
pub const ORIGINAL_LINES: u32 = 1316;
pub const STATUS: &str = "written-partial: OpenVDB/NanoVDB replaced by dense voxel sets/maps (no resampling, no SDF level-set; interior mask by ray parity); device octree build sampled from density closure";

use std::collections::{HashMap, HashSet};
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn is_zero(self) -> bool { self.x == 0.0 && self.y == 0.0 && self.z == 0.0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Int3 { pub x: i32, pub y: i32, pub z: i32 }
impl Int3 {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    pub fn offset(self, d: Int3) -> Self { Self::new(self.x+d.x, self.y+d.y, self.z+d.z) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl Default for BoundBox {
    fn default() -> Self { Self { min: Float3::splat(f32::MAX), max: Float3::splat(f32::MIN) } }
}
impl BoundBox {
    pub fn new(min: Float3, max: Float3) -> Self { Self { min, max } }
    pub fn size(&self) -> Float3 { self.max.sub(self.min) }
    pub fn grow(&mut self, p: Float3) {
        self.min = Float3::new(self.min.x.min(p.x), self.min.y.min(p.y), self.min.z.min(p.z));
        self.max = Float3::new(self.max.x.max(p.x), self.max.y.max(p.y), self.max.z.max(p.z));
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeElement { Vertex, Corner, Face, Voxel }
#[derive(Clone, Debug)]
pub struct VolumeAttribute {
    pub name: String, pub element: AttributeElement,
    /// Dense voxel values keyed by index-space coordinate (grid stand-in).
    pub voxel_scalar: HashMap<Int3, f32>,
    pub voxel_vector: HashMap<Int3, Float3>,
}
impl VolumeAttribute {
    pub fn new(name: &str, element: AttributeElement) -> Self {
        Self { name: name.into(), element, voxel_scalar: HashMap::new(), voxel_vector: HashMap::new() }
    }
}
pub const ATTR_STD_VOLUME_VELOCITY: &str = "velocity";
pub const ATTR_STD_VOLUME_VELOCITY_X: &str = "velocity_x";
pub const ATTR_STD_VOLUME_VELOCITY_Y: &str = "velocity_y";
pub const ATTR_STD_VOLUME_VELOCITY_Z: &str = "velocity_z";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeInterpolation { Linear, Cubic }
#[derive(Clone, Debug)]
pub struct VolumeShader {
    pub id: usize, pub has_volume: bool, pub has_volume_spatial_varying: bool,
    pub has_volume_attribute_dependency: bool,
    pub interpolation: VolumeInterpolation,
}
impl Default for VolumeShader {
    fn default() -> Self { Self { id: 0, has_volume: true,
        has_volume_spatial_varying: false, has_volume_attribute_dependency: false,
        interpolation: VolumeInterpolation::Linear } }
}
/// Volume geometry: mesh stand-in plus voxel attributes.
#[derive(Clone, Debug)]
pub struct Volume {
    pub name: String,
    pub step_size: f32, pub object_space: bool, pub velocity_scale: f32,
    pub positions: Vec<Float3>, pub triangles: Vec<[i32; 3]>,
    pub tri_shader: Vec<i32>, pub tri_smooth: Vec<bool>,
    pub attributes: Vec<VolumeAttribute>,
    pub used_shaders: Vec<VolumeShader>,
    pub bounds: BoundBox, pub need_update_rebuild: bool,
    /// Index-to-object transform: p = origin + index * voxel_size.
    pub grid_origin: Float3, pub voxel_size: Float3,
}
impl Default for Volume {
    fn default() -> Self { Self { name: String::new(), step_size: 0.0,
        object_space: false, velocity_scale: 1.0, positions: Vec::new(),
        triangles: Vec::new(), tri_shader: Vec::new(), tri_smooth: Vec::new(),
        attributes: Vec::new(), used_shaders: Vec::new(), bounds: BoundBox::default(),
        need_update_rebuild: false, grid_origin: Float3::default(),
        voxel_size: Float3::splat(1.0) } }
}
impl Volume {
    pub fn new() -> Self { Self::default() }
    pub fn clear(&mut self, preserve_shaders: bool) {
        self.positions.clear(); self.triangles.clear();
        self.tri_shader.clear(); self.tri_smooth.clear();
        if !preserve_shaders { self.used_shaders.clear(); }
    }
    pub fn find_attribute(&self, name: &str) -> Option<&VolumeAttribute> {
        self.attributes.iter().find(|a| a.name == name)
    }
    pub fn resize_mesh(&mut self, num_verts: usize, num_tris: usize) {
        self.positions = vec![Float3::default(); num_verts];
        self.triangles = vec![[0; 3]; num_tris];
        self.tri_shader = vec![0; num_tris];
        self.tri_smooth = vec![false; num_tris];
    }
}
/// Octree node over a bound box; children built by density sampling.
#[derive(Clone, Debug)]
pub struct OctreeNode {
    pub bbox: BoundBox, pub children: Vec<OctreeNode>,
    pub density: f32, pub built: bool, pub flattened: bool,
}
impl OctreeNode {
    pub fn new(bbox: BoundBox) -> Self {
        Self { bbox, children: Vec::new(), density: 0.0, built: false, flattened: false }
    }
    pub fn num_nodes(&self) -> usize {
        1 + self.children.iter().map(|c| c.num_nodes()).sum::<usize>()
    }
    /// Subdivide while density varies (sampled at child centers) and depth allows.
    pub fn build(&mut self, density_fn: &dyn Fn(Float3) -> f32, depth: usize, max_depth: usize) {
        let c = self.bbox.min.add(self.bbox.size().scale(0.5));
        self.density = density_fn(c);
        self.built = true;
        if depth >= max_depth { return; }
        let half = self.bbox.size().scale(0.5);
        let mut child_densities = Vec::new();
        for i in 0..8 {
            let off = Float3::new(
                if i & 1 != 0 { half.x } else { 0.0 },
                if i & 2 != 0 { half.y } else { 0.0 },
                if i & 4 != 0 { half.z } else { 0.0 });
            let min = self.bbox.min.add(off);
            let child = OctreeNode::new(BoundBox::new(min, min.add(half)));
            let cc = min.add(half.scale(0.5));
            child_densities.push(density_fn(cc));
            self.children.push(child);
        }
        let (lo, hi) = child_densities.iter().fold((f32::MAX, f32::MIN),
            |(lo, hi), &d| (lo.min(d), hi.max(d)));
        if hi - lo <= 1e-6 {
            self.children.clear();
            return;
        }
        for child in &mut self.children { child.build(density_fn, depth + 1, max_depth); }
    }
    pub fn flatten_into(&self, out: &mut Vec<KernelOctreeNode>, parent: i32) -> i32 {
        let index = out.len() as i32;
        out.push(KernelOctreeNode { parent, density: self.density,
            child_offset: -1, num_children: self.children.len() as i32 });
        if !self.children.is_empty() {
            let first = out.len() as i32;
            out[index as usize].child_offset = first;
            // Reserve child slots first so they are contiguous.
            for _ in &self.children {
                out.push(KernelOctreeNode { parent: index, density: 0.0,
                    child_offset: -1, num_children: 0 });
            }
            for (i, child) in self.children.iter().enumerate() {
                let slot = first as usize + i;
                let mut tmp = Vec::new();
                child.flatten_into(&mut tmp, index);
                out[slot] = tmp[0].clone();
                let base = out.len() as i32;
                if tmp[0].child_offset >= 0 {
                    out[slot].child_offset = base + (tmp[0].child_offset - 1);
                }
                out.extend(tmp.into_iter().skip(1));
            }
        }
        index
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct KernelOctreeNode {
    pub parent: i32, pub density: f32, pub child_offset: i32, pub num_children: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct KernelOctreeRoot {
    pub shader: usize, pub id: i32, pub scale: Float3, pub translation: Float3,
}
#[derive(Clone, Debug)]
pub struct Octree { pub root: OctreeNode, pub flattened: bool }
impl Octree {
    pub fn new(bbox: BoundBox) -> Self { Self { root: OctreeNode::new(bbox), flattened: false } }
    pub fn is_built(&self) -> bool { self.root.built }
    pub fn get_num_nodes(&self) -> usize { self.root.num_nodes() }
}

pub const QUAD_X_MIN: usize = 0;
pub const QUAD_X_MAX: usize = 1;
pub const QUAD_Y_MIN: usize = 2;
pub const QUAD_Y_MAX: usize = 3;
pub const QUAD_Z_MIN: usize = 4;
pub const QUAD_Z_MAX: usize = 5;
pub const QUADS_INDICES: [[usize; 4]; 6] = [
    [4, 0, 3, 7], [1, 5, 6, 2], [4, 5, 1, 0],
    [3, 2, 6, 7], [0, 1, 2, 3], [5, 4, 7, 6],
];
pub const QUADS_NORMALS: [Float3; 6] = [
    Float3 { x: -1.0, y: 0.0, z: 0.0 }, Float3 { x: 1.0, y: 0.0, z: 0.0 },
    Float3 { x: 0.0, y: -1.0, z: 0.0 }, Float3 { x: 0.0, y: 1.0, z: 0.0 },
    Float3 { x: 0.0, y: 0.0, z: -1.0 }, Float3 { x: 0.0, y: 0.0, z: 1.0 },
];
pub const LEAF_DIM: i32 = 8;
pub const VOLUME_OCTREE_MAX_DEPTH: usize = 6;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuadData { pub v: [i32; 4], pub normal: Float3 }
pub fn add_vertex(v: Int3, vertices: &mut Vec<Int3>, used: &mut HashMap<Int3, i32>) -> i32 {
    if let Some(&i) = used.get(&v) { return i; }
    let i = vertices.len() as i32;
    used.insert(v, i); vertices.push(v); i
}
pub fn create_quad(corners: &[Int3; 8], vertices: &mut Vec<Int3>,
                   quads: &mut Vec<QuadData>, used: &mut HashMap<Int3, i32>, face: usize) {
    let idx = QUADS_INDICES[face];
    let v = [add_vertex(corners[idx[0]], vertices, used),
             add_vertex(corners[idx[1]], vertices, used),
             add_vertex(corners[idx[2]], vertices, used),
             add_vertex(corners[idx[3]], vertices, used)];
    quads.push(QuadData { v, normal: QUADS_NORMALS[face] });
}
pub fn box_corners(min: Int3, max: Int3) -> [Int3; 8] {
    [Int3::new(min.x, min.y, min.z), Int3::new(max.x, min.y, min.z),
     Int3::new(max.x, max.y, min.z), Int3::new(min.x, max.y, min.z),
     Int3::new(min.x, min.y, max.z), Int3::new(max.x, min.y, max.z),
     Int3::new(max.x, max.y, max.z), Int3::new(min.x, max.y, max.z)]
}
/// Topology builder over an active-voxel set (mask-grid stand-in).
#[derive(Debug, Default)]
pub struct VolumeMeshBuilder {
    pub active: HashSet<Int3>, pub first_grid: bool,
    pub origin: Float3, pub voxel_size: Float3,
}
impl VolumeMeshBuilder {
    pub fn new() -> Self {
        Self { active: HashSet::new(), first_grid: true,
               origin: Float3::default(), voxel_size: Float3::splat(1.0) }
    }
    pub fn add_grid(&mut self, voxels: &HashSet<Int3>) {
        if self.first_grid { self.active = voxels.clone(); self.first_grid = false; return; }
        self.active.extend(voxels.iter().copied());
    }
    /// Dilate active voxels by `pad` in all 26 neighbor directions.
    pub fn add_padding(&mut self, pad: i32) {
        for _ in 0..pad.max(0) {
            let mut added = Vec::new();
            for v in &self.active {
                for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
                    added.push(v.offset(Int3::new(dx, dy, dz)));
                } } }
            }
            self.active.extend(added);
        }
    }
    pub fn empty_grid(&self) -> bool { self.active.is_empty() }
    pub fn active_bbox(&self) -> Option<(Int3, Int3)> {
        let mut it = self.active.iter();
        let first = *it.next()?;
        let (mut lo, mut hi) = (first, first);
        for v in it {
            lo = Int3::new(lo.x.min(v.x), lo.y.min(v.y), lo.z.min(v.z));
            hi = Int3::new(hi.x.max(v.x), hi.y.max(v.y), hi.z.max(v.z));
        }
        Some((lo, hi))
    }
    fn leaf_origin(v: Int3) -> Int3 {
        Int3::new(v.x.div_euclid(LEAF_DIM) * LEAF_DIM,
                  v.y.div_euclid(LEAF_DIM) * LEAF_DIM,
                  v.z.div_euclid(LEAF_DIM) * LEAF_DIM)
    }
    pub fn generate_vertices_and_quads(&self, ray_marching: bool)
        -> (Vec<Int3>, Vec<QuadData>)
    {
        let (mut vertices, mut quads, mut used) = (Vec::new(), Vec::new(), HashMap::new());
        let Some((bbox_min, bbox_max_incl)) = self.active_bbox() else {
            return (vertices, quads);
        };
        let bbox_max = bbox_max_incl.offset(Int3::new(1, 1, 1));
        if !ray_marching {
            let corners = box_corners(bbox_min, bbox_max_incl);
            for face in 0..6 { create_quad(&corners, &mut vertices, &mut quads, &mut used, face); }
            return (vertices, quads);
        }
        // Leaf-block surface: quad where the neighboring leaf is empty.
        let mut leaves: HashSet<Int3> = HashSet::new();
        for v in &self.active { leaves.insert(Self::leaf_origin(*v)); }
        let mut sorted: Vec<Int3> = leaves.iter().copied().collect();
        sorted.sort_by_key(|v| (v.z, v.y, v.x));
        for leaf in sorted {
            let lo = Int3::new(leaf.x.max(bbox_min.x), leaf.y.max(bbox_min.y), leaf.z.max(bbox_min.z));
            let hi_raw = leaf.offset(Int3::new(LEAF_DIM, LEAF_DIM, LEAF_DIM));
            let hi = Int3::new(hi_raw.x.min(bbox_max.x), hi_raw.y.min(bbox_max.y), hi_raw.z.min(bbox_max.z));
            let corners = box_corners(lo, hi);
            let dirs = [(QUAD_X_MIN, Int3::new(-LEAF_DIM, 0, 0)),
                        (QUAD_X_MAX, Int3::new(LEAF_DIM, 0, 0)),
                        (QUAD_Y_MIN, Int3::new(0, -LEAF_DIM, 0)),
                        (QUAD_Y_MAX, Int3::new(0, LEAF_DIM, 0)),
                        (QUAD_Z_MIN, Int3::new(0, 0, -LEAF_DIM)),
                        (QUAD_Z_MAX, Int3::new(0, 0, LEAF_DIM))];
            for (face, d) in dirs {
                if !leaves.contains(&leaf.offset(d)) {
                    create_quad(&corners, &mut vertices, &mut quads, &mut used, face);
                }
            }
        }
        (vertices, quads)
    }
    pub fn convert_object_space(&self, vertices: &[Int3]) -> Vec<Float3> {
        vertices.iter().map(|v| Float3::new(
            self.origin.x + v.x as f32 * self.voxel_size.x,
            self.origin.y + v.y as f32 * self.voxel_size.y,
            self.origin.z + v.z as f32 * self.voxel_size.z)).collect()
    }
    pub fn negative_scale(&self) -> bool {
        self.voxel_size.x * self.voxel_size.y * self.voxel_size.z < 0.0
    }
    pub fn convert_quads_to_tris(&self, quads: &[QuadData]) -> Vec<i32> {
        let neg = self.negative_scale();
        let mut tris = Vec::with_capacity(quads.len() * 6);
        for q in quads {
            tris.push(q.v[0]);
            tris.push(if neg { q.v[1] } else { q.v[2] });
            tris.push(if neg { q.v[2] } else { q.v[1] });
            tris.push(q.v[0]);
            tris.push(if neg { q.v[2] } else { q.v[3] });
            tris.push(if neg { q.v[3] } else { q.v[2] });
        }
        tris
    }
    pub fn create_mesh(&self, ray_marching: bool) -> (Vec<Float3>, Vec<i32>) {
        let (verts_is, quads) = self.generate_vertices_and_quads(ray_marching);
        (self.convert_object_space(&verts_is), self.convert_quads_to_tris(&quads))
    }
}
/// Online mean/variance per dimension (Knuth).
#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3Stats { pub avg: [f64; 3], pub var: [f64; 3], pub size: u32 }
impl Vec3Stats {
    pub fn add_value(&mut self, value: [f64; 3]) {
        self.size += 1;
        for i in 0..3 {
            let delta = value[i] - self.avg[i];
            self.avg[i] += delta / self.size as f64;
            self.var[i] += delta * (value[i] - self.avg[i]);
        }
    }
    pub fn add(&mut self, other: &Vec3Stats) {
        if other.size == 0 { return; }
        let denom = 1.0 / (self.size + other.size) as f64;
        for i in 0..3 {
            let delta = other.avg[i] - self.avg[i];
            self.avg[i] += denom * delta * other.size as f64;
            self.var[i] += other.var[i]
                + denom * delta * delta * self.size as f64 * other.size as f64;
        }
        self.size += other.size;
    }
    pub fn finalize(&mut self) {
        if self.size < 2 { self.var = [0.0; 3]; }
        else { for v in &mut self.var { *v /= self.size as f64; } }
    }
}
pub fn compute_stats(values: &HashMap<Int3, Float3>) -> Vec3Stats {
    let mut s = Vec3Stats::default();
    for v in values.values() { s.add_value([v.x as f64, v.y as f64, v.z as f64]); }
    s
}
pub fn estimate_required_velocity_padding(
    velocity: &HashMap<Int3, Float3>, voxel_size: Float3,
    bbox_dim: [i32; 3], velocity_scale: f32) -> i32
{
    let max_voxel = voxel_size.x.max(voxel_size.y).max(voxel_size.z);
    if max_voxel == 0.0 || velocity_scale == 0.0 { return 0; }
    let mut stats = compute_stats(velocity);
    stats.finalize();
    let score = 2.32635f64; // 99th percentile
    let vs = [voxel_size.x, voxel_size.y, voxel_size.z];
    let mut estimated = 0.0f64;
    for i in 0..3 {
        let max_velocity = (stats.avg[i] + score * stats.var[i].sqrt()).abs()
            .max((stats.avg[i] - score * stats.var[i].sqrt()).abs());
        let dist = max_velocity * velocity_scale as f64 / vs[i] as f64;
        estimated = estimated.max(dist.min(0.5 * bbox_dim[i] as f64));
    }
    estimated.ceil() as i32
}
/// Merge velocity_x/y/z scalar grids into one vector grid.
pub fn merge_scalar_grids_for_velocity(volume: &mut Volume) {
    if volume.find_attribute(ATTR_STD_VOLUME_VELOCITY).is_some() { return; }
    let get = |v: &Volume, name: &str| v.find_attribute(name).map(|a| a.voxel_scalar.clone());
    let (Some(xs), Some(ys), Some(zs)) = (
        get(volume, ATTR_STD_VOLUME_VELOCITY_X),
        get(volume, ATTR_STD_VOLUME_VELOCITY_Y),
        get(volume, ATTR_STD_VOLUME_VELOCITY_Z)) else { return };
    let mut merged = VolumeAttribute::new(ATTR_STD_VOLUME_VELOCITY, AttributeElement::Voxel);
    let keys: HashSet<Int3> = xs.keys().chain(ys.keys()).chain(zs.keys()).copied().collect();
    for k in keys {
        merged.voxel_vector.insert(k, Float3::new(
            xs.get(&k).copied().unwrap_or(0.0),
            ys.get(&k).copied().unwrap_or(0.0),
            zs.get(&k).copied().unwrap_or(0.0)));
    }
    volume.attributes.push(merged);
}
impl Volume {
    pub fn merge_grids(&mut self) { merge_scalar_grids_for_velocity(self); }
}
/// Build the proxy mesh for a volume (GeometryManager::create_volume_mesh).
pub fn create_volume_mesh(volume: &mut Volume, ray_marching: bool, need_motion: bool) {
    let mut volume_shader: Option<VolumeShader> = None;
    let mut pad_size = 0i32;
    for shader in &volume.used_shaders {
        if !shader.has_volume { continue; }
        pad_size = pad_size.max(match shader.interpolation {
            VolumeInterpolation::Linear => 1, VolumeInterpolation::Cubic => 2 });
        volume_shader = Some(shader.clone());
        break;
    }
    volume.clear(true);
    volume.need_update_rebuild = true;
    let Some(shader) = volume_shader else { return };
    let mut builder = VolumeMeshBuilder::new();
    builder.origin = volume.grid_origin;
    builder.voxel_size = volume.voxel_size;
    for attr in &volume.attributes {
        if attr.element != AttributeElement::Voxel { continue; }
        let mut voxels: HashSet<Int3> = attr.voxel_scalar.keys().copied().collect();
        voxels.extend(attr.voxel_vector.keys().copied());
        if voxels.is_empty() { continue; }
        if attr.name == ATTR_STD_VOLUME_VELOCITY && need_motion {
            if let Some((lo, hi)) = builder.active_bbox().or_else(|| {
                let mut b = VolumeMeshBuilder::new(); b.add_grid(&voxels); b.active_bbox()
            }) {
                let dim = [hi.x - lo.x + 1, hi.y - lo.y + 1, hi.z - lo.z + 1];
                pad_size = pad_size.max(estimate_required_velocity_padding(
                    &attr.voxel_vector, volume.voxel_size, dim, volume.velocity_scale));
            }
        }
        builder.add_grid(&voxels);
    }
    if builder.empty_grid() { return; }
    builder.add_padding(pad_size);
    let (vertices, indices) = builder.create_mesh(ray_marching);
    volume.resize_mesh(vertices.len(), indices.len() / 3);
    volume.used_shaders = vec![shader];
    volume.positions = vertices;
    for (i, tri) in volume.triangles.iter_mut().enumerate() {
        *tri = [indices[i*3], indices[i*3+1], indices[i*3+2]];
    }
}
pub fn mesh_is_closed(triangles: &[[i32; 3]]) -> bool {
    if triangles.len() % 2 != 0 { return false; }
    let mut edges: HashMap<(i32, i32), usize> = HashMap::new();
    let mut num_edges = 0usize;
    for tri in triangles {
        for i in 0..3 {
            let e = (tri[i], tri[(i + 1) % 3]);
            if edges.contains_key(&e) { return false; }
            let rev = (e.1, e.0);
            let count = edges.get(&rev).copied().unwrap_or(0);
            if count > 1 { return false; }
            if count == 1 { *edges.get_mut(&rev).unwrap() += 1; }
            else { num_edges += 1; edges.insert(e, 1); }
        }
    }
    triangles.len() * 3 == num_edges * 2
}
#[derive(Clone, Debug)]
pub struct SceneObject {
    pub id: usize, pub geometry_id: usize, pub has_volume: bool,
    pub is_mesh: bool, pub is_background_light: bool,
    pub bounds: BoundBox, pub shaders: Vec<VolumeShader>,
    pub voxel_attributes: bool, pub transform_applied: bool,
    pub name: String, pub volume_step_size: f32,
}
impl Default for SceneObject {
    fn default() -> Self { Self { id: 0, geometry_id: 0, has_volume: false,
        is_mesh: true, is_background_light: false, bounds: BoundBox::default(),
        shaders: Vec::new(), voxel_attributes: false, transform_applied: false,
        name: String::new(), volume_step_size: 0.0 } }
}
pub const OBJECT_REMOVED: u32 = 1;
pub const VISIBILITY_MODIFIED: u32 = 2;
pub const TRANSFORM_MODIFIED: u32 = 4;
#[derive(Debug, Default)]
pub struct VolumeManager {
    pub need_update_step_size: bool,
    pub object_octrees: HashMap<(usize, usize), std::rc::Rc<std::cell::RefCell<Octree>>>,
    pub update_root_indices_flag: bool, pub need_rebuild: bool,
    pub update_visualization: bool, pub algorithm_modified: bool,
    pub num_octree_nodes_cached: usize, pub num_octree_roots_cached: usize,
    pub vdb_map: HashMap<(usize, usize), HashSet<Int3>>,
    pub volume_tree_nodes: Vec<KernelOctreeNode>,
    pub volume_tree_roots: Vec<KernelOctreeRoot>,
    pub volume_tree_root_ids: Vec<i32>,
    pub volume_step_size: Vec<f32>,
}
impl VolumeManager {
    pub fn new() -> Self {
        Self { need_rebuild: true, need_update_step_size: true,
               algorithm_modified: true, ..Default::default() }
    }
    pub fn tag_update(&mut self) { self.need_rebuild = true; }
    pub fn tag_update_objects(&mut self, objects: &[SceneObject], flag: u32) {
        if self.object_octrees.is_empty() { return; }
        let mut updated = false;
        for object in objects {
            if !object.has_volume { continue; }
            updated = true;
            for shader in &object.shaders {
                if shader.has_volume_spatial_varying || flag & OBJECT_REMOVED != 0 {
                    self.tag_update();
                    self.object_octrees.remove(&(object.id, shader.id));
                }
            }
        }
        if updated {
            if flag & VISIBILITY_MODIFIED != 0 { self.tag_update(); }
            if !self.need_rebuild && flag & TRANSFORM_MODIFIED != 0 {
                self.update_visualization = true;
            }
        }
    }
    pub fn tag_update_shader(&mut self, shader_id: usize) {
        self.tag_update();
        self.object_octrees.retain(|&(_, s), _| s != shader_id);
    }
    pub fn tag_update_geometry(&mut self, objects: &[SceneObject], geometry_ids: &HashSet<usize>) {
        if !objects.iter().any(|o| o.has_volume && geometry_ids.contains(&o.geometry_id)) {
            return;
        }
        self.tag_update();
        let geom_of: HashMap<usize, usize> =
            objects.iter().map(|o| (o.id, o.geometry_id)).collect();
        self.object_octrees.retain(|&(oid, _), _| {
            !geom_of.get(&oid).map(|g| geometry_ids.contains(g)).unwrap_or(false)
        });
        self.vdb_map.retain(|&(gid, _), _| !geometry_ids.contains(&gid));
    }
    pub fn tag_update_indices(&mut self) { self.update_root_indices_flag = true; }
    pub fn tag_update_algorithm(&mut self) {
        self.need_rebuild = true; self.algorithm_modified = true;
    }
    pub fn is_homogeneous_volume(object: &SceneObject, shader: &VolumeShader) -> bool {
        if !shader.has_volume || shader.has_volume_spatial_varying { return false; }
        if shader.has_volume_attribute_dependency && object.voxel_attributes { return false; }
        true
    }
    /// Interior mask stand-in: empty set for open meshes (evaluate whole
    /// box), voxelized interior sample points for closed meshes.
    pub fn mesh_to_sdf_grid(&self, positions: &[Float3], triangles: &[[i32; 3]],
                            tri_shader: &[i32], shader_index: i32) -> HashSet<Int3> {
        let tris: Vec<[i32; 3]> = triangles.iter().enumerate()
            .filter(|(i, _)| tri_shader.get(*i).copied().unwrap_or(0) == shader_index)
            .map(|(_, t)| *t).collect();
        if !mesh_is_closed(&tris) { return HashSet::new(); }
        let mut bbox = BoundBox::default();
        for p in positions { bbox.grow(*p); }
        let size = bbox.size();
        let n = 1i32 << VOLUME_OCTREE_MAX_DEPTH;
        let mut interior = HashSet::new();
        // Point-in-mesh by ray parity along +x at voxel centers (sampled
        // coarsely: every 4th voxel to bound cost in this stand-in).
        for iz in (0..n).step_by(4) { for iy in (0..n).step_by(4) { for ix in (0..n).step_by(4) {
            let p = Float3::new(
                bbox.min.x + (ix as f32 + 0.5) / n as f32 * size.x,
                bbox.min.y + (iy as f32 + 0.5) / n as f32 * size.y,
                bbox.min.z + (iz as f32 + 0.5) / n as f32 * size.z);
            if point_in_mesh(p, positions, &tris) {
                interior.insert(Int3::new(ix, iy, iz));
            }
        } } }
        interior
    }
    pub fn initialize_octree(&mut self, objects: &[SceneObject]) {
        // Share octrees between instances without spatial variation.
        let mut geometry_octrees: HashMap<(usize, usize),
            std::rc::Rc<std::cell::RefCell<Octree>>> = HashMap::new();
        let geom_of: HashMap<usize, usize> =
            objects.iter().map(|o| (o.id, o.geometry_id)).collect();
        for (&(oid, sid), octree) in &self.object_octrees {
            if let Some(&gid) = geom_of.get(&oid) {
                geometry_octrees.insert((gid, sid), octree.clone());
            }
        }
        for object in objects {
            if !object.has_volume { continue; }
            for shader in &object.shaders {
                if !shader.has_volume { continue; }
                let key = (object.id, shader.id);
                if self.object_octrees.contains_key(&key) { continue; }
                if object.is_background_light {
                    let size = Float3::splat(10000.0);
                    self.object_octrees.insert(key, std::rc::Rc::new(
                        std::cell::RefCell::new(Octree::new(
                            BoundBox::new(size.scale(-1.0), size)))));
                } else {
                    if object.bounds.size().is_zero() { continue; }
                    if !shader.has_volume_spatial_varying {
                        if let Some(shared) = geometry_octrees.get(&(object.geometry_id, shader.id)) {
                            self.object_octrees.insert(key, shared.clone());
                            continue;
                        }
                        let octree = std::rc::Rc::new(std::cell::RefCell::new(
                            Octree::new(object.bounds)));
                        geometry_octrees.insert((object.geometry_id, shader.id), octree.clone());
                        self.object_octrees.insert(key, octree);
                    } else {
                        self.object_octrees.insert(key, std::rc::Rc::new(
                            std::cell::RefCell::new(Octree::new(object.bounds))));
                    }
                }
            }
        }
    }
    pub fn build_octree(&mut self, density_fn: &dyn Fn(Float3) -> f32) {
        let mut seen: HashSet<*const std::cell::RefCell<Octree>> = HashSet::new();
        for octree in self.object_octrees.values() {
            if !seen.insert(std::rc::Rc::as_ptr(octree)) { continue; }
            let mut o = octree.borrow_mut();
            if !o.is_built() { o.root.build(density_fn, 0, VOLUME_OCTREE_MAX_DEPTH); }
        }
        self.update_num_octree_nodes();
    }
    pub fn update_num_octree_nodes(&mut self) {
        let mut seen: HashSet<*const std::cell::RefCell<Octree>> = HashSet::new();
        self.num_octree_nodes_cached = 0;
        self.num_octree_roots_cached = 0;
        for octree in self.object_octrees.values() {
            if !seen.insert(std::rc::Rc::as_ptr(octree)) { continue; }
            self.num_octree_roots_cached += 1;
            self.num_octree_nodes_cached += octree.borrow().get_num_nodes();
        }
    }
    pub fn num_octree_nodes(&self) -> usize { self.num_octree_nodes_cached }
    pub fn num_octree_roots(&self) -> usize { self.num_octree_roots_cached }
    pub fn update_root_indices(&mut self, num_objects: usize) {
        if self.object_octrees.is_empty() { return; }
        self.volume_tree_root_ids = vec![-1; num_objects];
        let mut root_indices: HashMap<*const std::cell::RefCell<Octree>, i32> = HashMap::new();
        let mut root_index = 0i32;
        let mut keys: Vec<(usize, usize)> = self.object_octrees.keys().copied().collect();
        keys.sort();
        for key in keys {
            let ptr = std::rc::Rc::as_ptr(&self.object_octrees[&key]);
            let idx = *root_indices.entry(ptr).or_insert_with(|| {
                let i = root_index; root_index += 1; i
            });
            if key.0 < num_objects { self.volume_tree_root_ids[key.0] = idx; }
        }
    }
    pub fn flatten_octree(&mut self, num_objects: usize) {
        if self.object_octrees.is_empty() { return; }
        self.update_root_indices(num_objects);
        for octree in self.object_octrees.values() { octree.borrow_mut().flattened = false; }
        self.volume_tree_roots.clear();
        self.volume_tree_nodes.clear();
        let mut keys: Vec<(usize, usize)> = self.object_octrees.keys().copied().collect();
        keys.sort();
        for key in keys {
            let octree_rc = self.object_octrees[&key].clone();
            let mut octree = octree_rc.borrow_mut();
            if octree.flattened { continue; }
            let node_index = self.volume_tree_nodes.len() as i32;
            let size = octree.root.bbox.size();
            let scale = Float3::new(1.0 / size.x, 1.0 / size.y, 1.0 / size.z);
            let translation = octree.root.bbox.min.scale(-1.0).mul(scale).add(Float3::splat(1.0));
            self.volume_tree_roots.push(KernelOctreeRoot {
                shader: key.1, id: node_index, scale, translation });
            octree.root.flatten_into(&mut self.volume_tree_nodes, -1);
            octree.flattened = true;
        }
    }
    pub fn visualize_octree(&self, objects: &[SceneObject]) -> String {
        let mut s = String::from("# Visualize volume octree.\n\nimport bpy\nimport mathutils\n\n");
        for &(oid, _) in self.object_octrees.keys() {
            let name = objects.iter().find(|o| o.id == oid)
                .map(|o| o.name.as_str()).unwrap_or("");
            s.push_str(&format!("# octree for {}\n", name));
        }
        s
    }
    pub fn update_step_size(&mut self, objects: &[SceneObject], step_rate: f32) {
        if self.volume_step_size.len() != objects.len() {
            self.volume_step_size = vec![0.0; objects.len()];
        }
        for (i, object) in objects.iter().enumerate() {
            if object.has_volume {
                self.volume_step_size[i] = step_rate * object.volume_step_size;
            }
        }
        self.need_update_step_size = false;
    }
    pub fn device_update(&mut self, objects: &[SceneObject], ray_marching: bool,
                         step_rate: f32, density_fn: &dyn Fn(Float3) -> f32) {
        if ray_marching {
            if self.algorithm_modified {
                self.volume_tree_nodes.clear();
                self.volume_tree_roots.clear();
                self.volume_tree_root_ids.clear();
            }
            self.update_step_size(objects, step_rate);
            self.algorithm_modified = false;
            return;
        }
        if self.need_rebuild {
            self.initialize_octree(objects);
            self.build_octree(density_fn);
            self.flatten_octree(objects.len());
            self.update_visualization = true;
            self.need_rebuild = false;
            self.update_root_indices_flag = false;
        } else if self.update_root_indices_flag {
            self.update_root_indices(objects.len());
            self.update_root_indices_flag = false;
        }
        self.update_visualization = false;
        if self.algorithm_modified {
            self.volume_step_size.clear();
            self.algorithm_modified = false;
        }
    }
    pub fn device_free(&mut self) {
        self.volume_tree_nodes.clear(); self.volume_tree_roots.clear();
        self.volume_tree_root_ids.clear(); self.volume_step_size.clear();
    }
}
pub fn point_in_mesh(p: Float3, positions: &[Float3], triangles: &[[i32; 3]]) -> bool {
    // Ray +x, Moller-Trumbore parity count.
    let mut crossings = 0;
    for tri in triangles {
        let (a, b, c) = (positions[tri[0] as usize], positions[tri[1] as usize],
                         positions[tri[2] as usize]);
        let (e1, e2) = (b.sub(a), c.sub(a));
        let dir = Float3::new(1.0, 0.0, 0.0);
        let pv = Float3::new(dir.y*e2.z-dir.z*e2.y, dir.z*e2.x-dir.x*e2.z, dir.x*e2.y-dir.y*e2.x);
        let det = e1.x*pv.x + e1.y*pv.y + e1.z*pv.z;
        if det.abs() < 1e-12 { continue; }
        let inv = 1.0 / det;
        let tv = p.sub(a);
        let u = (tv.x*pv.x + tv.y*pv.y + tv.z*pv.z) * inv;
        if !(0.0..=1.0).contains(&u) { continue; }
        let qv = Float3::new(tv.y*e1.z-tv.z*e1.y, tv.z*e1.x-tv.x*e1.z, tv.x*e1.y-tv.y*e1.x);
        let v = (dir.x*qv.x + dir.y*qv.y + dir.z*qv.z) * inv;
        if v < 0.0 || u + v > 1.0 { continue; }
        let t = (e2.x*qv.x + e2.y*qv.y + e2.z*qv.z) * inv;
        if t > 1e-9 { crossings += 1; }
    }
    crossings % 2 == 1
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn bbox_mesh_six_quads() {
        let mut b = VolumeMeshBuilder::new();
        let mut voxels = HashSet::new();
        voxels.insert(Int3::new(0, 0, 0)); voxels.insert(Int3::new(1, 0, 0));
        b.add_grid(&voxels);
        let (verts, idx) = b.create_mesh(false);
        assert_eq!(verts.len(), 8);
        assert_eq!(idx.len(), 36);
    }
    #[test] fn ray_marching_leaf_surface() {
        let mut b = VolumeMeshBuilder::new();
        let mut voxels = HashSet::new(); voxels.insert(Int3::new(0, 0, 0));
        b.add_grid(&voxels);
        let (_, quads) = b.generate_vertices_and_quads(true);
        assert_eq!(quads.len(), 6);
    }
    #[test] fn stats_and_padding() {
        let mut s = Vec3Stats::default();
        s.add_value([1.0, 2.0, 3.0]); s.add_value([3.0, 2.0, 1.0]);
        s.finalize();
        assert_eq!(s.avg, [2.0, 2.0, 2.0]);
        assert_eq!(s.var, [1.0, 0.0, 1.0]);
        let mut vel = HashMap::new();
        vel.insert(Int3::new(0,0,0), Float3::new(2.0, 0.0, 0.0));
        assert_eq!(estimate_required_velocity_padding(
            &vel, Float3::splat(1.0), [100, 100, 100], 1.0), 2);
    }
    #[test] fn closed_tetrahedron() {
        let tris = [[0,2,1],[0,1,3],[1,2,3],[2,0,3]];
        assert!(mesh_is_closed(&tris));
        assert!(!mesh_is_closed(&tris[..3]));
    }
    #[test] fn manager_octree_flow() {
        let mut mgr = VolumeManager::new();
        let obj = SceneObject { id: 0, geometry_id: 0, has_volume: true,
            bounds: BoundBox::new(Float3::default(), Float3::splat(2.0)),
            shaders: vec![VolumeShader::default()], ..Default::default() };
        mgr.device_update(&[obj], false, 1.0, &|p| p.x);
        assert_eq!(mgr.num_octree_roots(), 1);
        assert!(!mgr.volume_tree_nodes.is_empty());
        assert_eq!(mgr.volume_tree_root_ids, vec![0]);
        mgr.device_free();
        assert!(mgr.volume_tree_nodes.is_empty());
    }
    #[test] fn merge_velocity_grids() {
        let mut v = Volume::new();
        for (name, val) in [(ATTR_STD_VOLUME_VELOCITY_X, 1.0),
                            (ATTR_STD_VOLUME_VELOCITY_Y, 2.0),
                            (ATTR_STD_VOLUME_VELOCITY_Z, 3.0)] {
            let mut a = VolumeAttribute::new(name, AttributeElement::Voxel);
            a.voxel_scalar.insert(Int3::new(0,0,0), val);
            v.attributes.push(a);
        }
        v.merge_grids();
        let merged = v.find_attribute(ATTR_STD_VOLUME_VELOCITY).unwrap();
        assert_eq!(merged.voxel_vector[&Int3::new(0,0,0)], Float3::new(1.,2.,3.));
    }
}
