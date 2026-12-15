//! Rust port of `intern/cycles/bvh/octree.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/octree.h";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written";

/// Bounding box stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl BoundBox {
    pub fn empty() -> Self {
        Self { min: [f32::INFINITY; 3], max: [f32::NEG_INFINITY; 3] }
    }
    pub fn size(&self) -> [f32; 3] {
        [self.max[0] - self.min[0], self.max[1] - self.min[1], self.max[2] - self.min[2]]
    }
    pub fn center(&self) -> [f32; 3] {
        [
            0.5 * (self.min[0] + self.max[0]),
            0.5 * (self.min[1] + self.max[1]),
            0.5 * (self.min[2] + self.max[2]),
        ]
    }
}

/// Min/max density pair.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extrema {
    pub min: f32,
    pub max: f32,
}

impl Extrema {
    pub fn range(&self) -> f32 {
        self.max - self.min
    }
    pub fn grow(&mut self, other: Extrema) {
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
    }
}

/// Octree node: bounds, depth, density extrema, optional 8 children.
#[derive(Clone, Debug, PartialEq)]
pub struct OctreeNode {
    pub bbox: BoundBox,
    pub depth: i32,
    pub sigma: Extrema,
    pub children: Option<Box<[OctreeNode; 8]>>,
}

impl OctreeNode {
    pub fn new(bbox: BoundBox, depth: i32) -> Self {
        Self { bbox, depth, sigma: Extrema::default(), children: None }
    }
    pub fn is_internal(&self) -> bool {
        self.children.is_some()
    }
    /// Text visualisation: one indented line per node.
    pub fn visualize(&self, out: &mut String) {
        out.push_str(&format!(
            "{}depth {} sigma [{}, {}]\n",
            "  ".repeat(self.depth.max(0) as usize),
            self.depth,
            self.sigma.min,
            self.sigma.max
        ));
        if let Some(children) = &self.children {
            for child in children.iter() {
                child.visualize(out);
            }
        }
    }
    pub fn count_nodes(&self) -> usize {
        1 + self
            .children
            .as_ref()
            .map(|c| c.iter().map(|n| n.count_nodes()).sum::<usize>())
            .unwrap_or(0)
    }
}

/// Flattened kernel node descriptor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelOctreeNode {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub sigma_min: f32,
    pub sigma_max: f32,
    pub child_index: i32,
}

/// Volume-density octree: one per object/shader pair, splitting a node
/// into eight when its density spread is too large.
#[derive(Clone, Debug, PartialEq)]
pub struct Octree {
    pub root: OctreeNode,
    pub resolution: i32,
    pub sigmas: Vec<Extrema>,
    pub scale: f32,
    pub is_built: bool,
    pub is_flattened: bool,
    pub num_nodes: usize,
}

impl Octree {
    pub fn new(bbox: BoundBox) -> Self {
        Self {
            root: OctreeNode::new(bbox, 0),
            resolution: 0,
            sigmas: Vec::new(),
            scale: 1.0,
            is_built: false,
            is_flattened: false,
            num_nodes: 1,
        }
    }
    pub fn flatten_index(&self, x: i32, y: i32, z: i32) -> usize {
        let r = self.resolution.max(1) as usize;
        (z as usize * r + y as usize) * r + x as usize
    }
    pub fn voxel_size(&self) -> [f32; 3] {
        let size = self.root.bbox.size();
        let r = self.resolution.max(1) as f32;
        [size[0] / r, size[1] / r, size[2] / r]
    }
    pub fn index_to_position(&self, x: i32, y: i32, z: i32) -> [f32; 3] {
        let v = self.voxel_size();
        [
            self.root.bbox.min[0] + x as f32 * v[0],
            self.root.bbox.min[1] + y as f32 * v[1],
            self.root.bbox.min[2] + z as f32 * v[2],
        ]
    }
    pub fn set_flattened(&mut self, flattened: bool) {
        self.is_flattened = flattened;
    }
    pub fn is_flattened(&self) -> bool {
        self.is_flattened
    }
    pub fn get_num_nodes(&self) -> usize {
        self.num_nodes
    }
    pub fn is_built(&self) -> bool {
        self.is_built
    }
    /// Blender-Python style box dump header for visualisation.
    pub fn visualize_header(object_name: &str) -> String {
        format!("# octree boxes for {object_name}\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_math() {
        let mut tree = Octree::new(BoundBox { min: [0.0; 3], max: [4.0; 3] });
        tree.resolution = 4;
        assert_eq!(tree.flatten_index(1, 2, 3), 3 * 16 + 2 * 4 + 1);
        assert_eq!(tree.voxel_size(), [1.0; 3]);
        assert_eq!(tree.index_to_position(1, 0, 0), [1.0, 0.0, 0.0]);
        assert!(!tree.is_built());
        tree.set_flattened(true);
        assert!(tree.is_flattened());
    }
}
