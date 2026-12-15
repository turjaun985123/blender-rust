//! Rust port of `intern/cycles/bvh/octree.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/octree.cpp";
pub const ORIGINAL_LINES: u32 = 473;
pub const STATUS: &str = "written-partial: device shader-eval dispatch, OpenVDB interior-mask sampling and parallel task-pool build omitted; grid indexing, extrema gathering, split threshold, recursive subdivision, flattening, volume scale cases and visualisation modelled over stand-ins";

/// Maximum subdivision depth of the volume octree.
pub const VOLUME_OCTREE_MAX_DEPTH: i32 = 6;
/// Split threshold factor: ideally one sample per node.
pub const SPLIT_THRESHOLD: f32 = 1.442;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl BoundBox {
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extrema {
    pub min: f32,
    pub max: f32,
}

impl Extrema {
    pub fn range(&self) -> f32 {
        self.max - self.min
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OctreeNode {
    pub bbox: BoundBox,
    pub depth: i32,
    pub sigma: Extrema,
    pub children: Option<Box<[OctreeNode; 8]>>,
}

/// Density-grid octree builder over a regular resolution^3 grid.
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
            root: OctreeNode { bbox, depth: 0, sigma: Extrema::default(), children: None },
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

    /// Extrema over the grid cells inside an index box (clamped).
    pub fn get_extrema(&self, index_min: [i32; 3], index_max: [i32; 3]) -> Extrema {
        let r = self.resolution.max(1);
        let mut out = Extrema { min: f32::INFINITY, max: f32::NEG_INFINITY };
        for z in index_min[2].clamp(0, r - 1)..=index_max[2].clamp(0, r - 1) {
            for y in index_min[1].clamp(0, r - 1)..=index_max[1].clamp(0, r - 1) {
                for x in index_min[0].clamp(0, r - 1)..=index_max[0].clamp(0, r - 1) {
                    if let Some(s) = self.sigmas.get(self.flatten_index(x, y, z)) {
                        out.min = out.min.min(s.min);
                        out.max = out.max.max(s.max);
                    }
                }
            }
        }
        if out.min.is_infinite() {
            Extrema::default()
        } else {
            out
        }
    }

    fn position_to_index(&self, p: [f32; 3]) -> [f32; 3] {
        let size = self.root.bbox.size();
        let r = self.resolution.max(1) as f32;
        let mut out = [0.0; 3];
        for i in 0..3 {
            out[i] = if size[i] > 0.0 {
                (p[i] - self.root.bbox.min[i]) / size[i] * r
            } else {
                0.0
            };
        }
        out
    }
    pub fn position_to_floor_index(&self, p: [f32; 3]) -> [i32; 3] {
        let f = self.position_to_index(p);
        [f[0].floor() as i32, f[1].floor() as i32, f[2].floor() as i32]
    }
    pub fn position_to_ceil_index(&self, p: [f32; 3]) -> [i32; 3] {
        let f = self.position_to_index(p);
        [f[0].ceil() as i32 - 1, f[1].ceil() as i32 - 1, f[2].ceil() as i32 - 1]
    }
    pub fn index_to_position(&self, x: i32, y: i32, z: i32) -> [f32; 3] {
        let v = self.voxel_size();
        [
            self.root.bbox.min[0] + x as f32 * v[0],
            self.root.bbox.min[1] + y as f32 * v[1],
            self.root.bbox.min[2] + z as f32 * v[2],
        ]
    }
    pub fn voxel_size(&self) -> [f32; 3] {
        let size = self.root.bbox.size();
        let r = self.resolution.max(1) as f32;
        [size[0] / r, size[1] / r, size[2] / r]
    }

    /// Split when density range times node diagonal (scaled) exceeds
    /// the threshold and depth allows; degenerate boxes never split.
    pub fn should_split(&self, node: &mut OctreeNode) -> bool {
        let index_min = self.position_to_floor_index(node.bbox.min);
        let index_max = self.position_to_ceil_index(node.bbox.max);
        node.sigma = self.get_extrema(index_min, index_max);
        let size = node.bbox.size();
        if size.iter().any(|v| *v == 0.0) {
            return false;
        }
        let diagonal = (size[0] * size[0] + size[1] * size[1] + size[2] * size[2]).sqrt();
        node.sigma.range() * diagonal * self.scale > SPLIT_THRESHOLD
            && node.depth < VOLUME_OCTREE_MAX_DEPTH
    }

    fn make_internal(&mut self, node: &mut OctreeNode) {
        self.num_nodes += 8;
        let center = node.bbox.center();
        let children: [OctreeNode; 8] = std::array::from_fn(|i| {
            let mut min = node.bbox.min;
            let mut max = center;
            for axis in 0..3 {
                if i & (1 << axis) != 0 {
                    min[axis] = center[axis];
                    max[axis] = node.bbox.max[axis];
                }
            }
            OctreeNode {
                bbox: BoundBox { min, max },
                depth: node.depth + 1,
                sigma: Extrema::default(),
                children: None,
            }
        });
        node.children = Some(Box::new(children));
    }

    fn recursive_build(&mut self, node: &mut OctreeNode) {
        // Split decision needs &self grid data while mutating the node;
        // compute extrema first, then decide on plain values.
        let index_min = self.position_to_floor_index(node.bbox.min);
        let index_max = self.position_to_ceil_index(node.bbox.max);
        node.sigma = self.get_extrema(index_min, index_max);
        let size = node.bbox.size();
        let diagonal = (size[0] * size[0] + size[1] * size[1] + size[2] * size[2]).sqrt();
        let split = !size.iter().any(|v| *v == 0.0)
            && node.sigma.range() * diagonal * self.scale > SPLIT_THRESHOLD
            && node.depth < VOLUME_OCTREE_MAX_DEPTH;
        if !split {
            return;
        }
        self.make_internal(node);
        if let Some(children) = &mut node.children {
            for child in children.iter_mut() {
                // SAFETY-free reborrow dance: clone-free recursion via
                // raw split of self fields is avoided by rebuilding
                // through a temporary take of the child.
                let mut taken = std::mem::replace(
                    child,
                    OctreeNode { bbox: node.bbox, depth: 0, sigma: Extrema::default(), children: None },
                );
                self.recursive_build(&mut taken);
                *child = taken;
            }
        }
    }

    /// Build from a density grid: homogeneous volumes need a 1^3 grid,
    /// heterogeneous ones 2^max_depth per axis.
    pub fn build(&mut self, homogeneous: bool, sigmas: Vec<Extrema>, scale: f32) {
        self.resolution = if homogeneous { 1 } else { 1 << VOLUME_OCTREE_MAX_DEPTH };
        self.sigmas = sigmas;
        self.scale = scale;
        self.num_nodes = 1;
        let mut root = std::mem::replace(
            &mut self.root,
            OctreeNode { bbox: BoundBox { min: [0.0; 3], max: [0.0; 3] }, depth: 0, sigma: Extrema::default(), children: None },
        );
        self.recursive_build(&mut root);
        self.root = root;
        self.is_built = true;
    }

    /// Flatten into kernel nodes in depth-first order; child_index
    /// points at the first of eight consecutive children, -1 for leaves.
    pub fn flatten(&self) -> Vec<KernelOctreeNode> {
        fn walk(node: &OctreeNode, out: &mut Vec<KernelOctreeNode>) {
            let index = out.len();
            out.push(KernelOctreeNode {
                min: node.bbox.min,
                max: node.bbox.max,
                sigma_min: node.sigma.min,
                sigma_max: node.sigma.max,
                child_index: -1,
            });
            if let Some(children) = &node.children {
                out[index].child_index = out.len() as i32;
                // Reserve the eight child slots so they stay consecutive.
                let base = out.len();
                for _ in 0..8 {
                    out.push(KernelOctreeNode {
                        min: [0.0; 3],
                        max: [0.0; 3],
                        sigma_min: 0.0,
                        sigma_max: 0.0,
                        child_index: -1,
                    });
                }
                for (i, child) in children.iter().enumerate() {
                    let mut sub = Vec::new();
                    walk(child, &mut sub);
                    out[base + i] = sub[0];
                    // Descendants of a child follow the reserved block.
                    let offset = out.len() as i32 - 1;
                    if out[base + i].child_index >= 0 {
                        out[base + i].child_index += offset;
                    }
                    out.extend_from_slice(&sub[1..]);
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut out);
        out
    }

    pub fn set_flattened(&mut self, flattened: bool) {
        self.is_flattened = flattened;
    }
    pub fn is_flattened(&self) -> bool {
        self.is_flattened
    }
    pub fn is_built(&self) -> bool {
        self.is_built
    }
    pub fn get_num_nodes(&self) -> usize {
        self.num_nodes
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelOctreeNode {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub sigma_min: f32,
    pub sigma_max: f32,
    pub child_index: i32,
}

/// Volume scale cases: density follows object scale only for
/// object-space volumes with the transform applied, and the inverse
/// pairing; non-volume geometry scales when transform is unapplied.
pub fn volume_scale(
    is_volume: bool,
    object_space: bool,
    transform_applied: bool,
    unit_direction_length: f32,
) -> f32 {
    if unit_direction_length <= 0.0 {
        return 1.0;
    }
    if is_volume {
        if object_space && transform_applied {
            return 1.0 / unit_direction_length;
        }
        if !object_space && !transform_applied {
            return unit_direction_length;
        }
        1.0
    } else if !transform_applied {
        unit_direction_length
    } else {
        1.0
    }
}

/// Shader-eval input count: two inputs (min/max corners) per voxel,
/// two output channels.
pub fn shader_eval_counts(resolution: i32) -> (usize, usize) {
    let size = (resolution.max(1) as usize).pow(3);
    (size * 2, 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn homogeneous_build_single_node() {
        let mut tree = Octree::new(BoundBox { min: [0.0; 3], max: [1.0; 3] });
        tree.build(true, vec![Extrema { min: 0.5, max: 0.5 }], 1.0);
        assert!(tree.is_built());
        assert_eq!(tree.get_num_nodes(), 1);
        assert_eq!(tree.flatten().len(), 1);
    }
    #[test]
    fn dense_grid_splits() {
        let mut tree = Octree::new(BoundBox { min: [0.0; 3], max: [8.0; 3] });
        let r = 1usize << VOLUME_OCTREE_MAX_DEPTH;
        let mut sigmas = vec![Extrema { min: 0.0, max: 0.0 }; r * r * r];
        sigmas[0] = Extrema { min: 0.0, max: 10.0 };
        tree.build(false, sigmas, 1.0);
        assert!(tree.get_num_nodes() > 1);
        let flat = tree.flatten();
        assert_eq!(flat[0].child_index, 1);
        assert_eq!(flat.len(), tree.get_num_nodes());
    }
    #[test]
    fn scale_cases() {
        assert_eq!(volume_scale(true, true, true, 2.0), 0.5);
        assert_eq!(volume_scale(true, false, false, 2.0), 2.0);
        assert_eq!(volume_scale(true, true, false, 2.0), 1.0);
        assert_eq!(volume_scale(false, false, false, 3.0), 3.0);
        assert_eq!(shader_eval_counts(4), (128, 2));
    }
}
