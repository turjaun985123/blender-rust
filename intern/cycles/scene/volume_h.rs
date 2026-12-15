//! Rust equivalent of upstream `intern/cycles/scene/volume.h`.
//! Volume geometry and volume-manager declarations over stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/volume.h";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: OpenVDB grids replaced by dense voxel maps; octree is a density-sampled stand-in";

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

#[derive(Debug, Default)]
pub struct VolumeManager {
    pub need_update_step_size: bool,
    pub object_octrees: HashMap<(usize, usize), std::rc::Rc<std::cell::RefCell<Octree>>>,
    pub update_root_indices_flag: bool,
    pub need_rebuild: bool,
    pub update_visualization: bool,
    pub algorithm_modified: bool,
    pub num_octree_nodes_cached: usize,
    pub num_octree_roots_cached: usize,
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
    pub fn num_octree_nodes(&self) -> usize { self.num_octree_nodes_cached }
    pub fn num_octree_roots(&self) -> usize { self.num_octree_roots_cached }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults_match_sockets() {
        let v = Volume::new();
        assert_eq!(v.step_size, 0.0); assert!(!v.object_space);
        assert_eq!(v.velocity_scale, 1.0);
        let m = VolumeManager::new();
        assert!(m.need_rebuild && m.need_update_step_size);
    }
    #[test] fn octree_uniform_density_leaf() {
        let mut o = Octree::new(BoundBox::new(Float3::default(), Float3::splat(1.0)));
        o.root.build(&|_| 0.5, 0, 4);
        assert_eq!(o.get_num_nodes(), 1);
    }
}
