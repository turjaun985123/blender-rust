//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/patch_map.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/patch_map.cc";
pub const ORIGINAL_LINES: u32 = 193;
pub const STATUS: &str = "written";

//! PatchMap construction: handles from patch arrays, quadtree assembly
//! for quad (UV bits) and tri (interior UV point) patches.

/// PatchTable::PatchHandle stand-in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchHandle {
    pub array_index: i32,
    pub patch_index: i32,
    pub vert_index: i32,
}

/// One patch's PatchParam facts the map construction reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchParamInfo {
    pub face_id: i32,
    pub depth: i32,
    pub non_quad_root: i32,
    pub u: i32,
    pub v: i32,
    /// Interior UV point after UnnormalizeTriangle for tri patches.
    pub tri_u: i32, // milli-units to keep Eq; see tri_uv()
    pub tri_v: i32,
}
impl PatchParamInfo {
    pub fn tri_uv(&self) -> (f64, f64) {
        (self.tri_u as f64 / 1000.0, self.tri_v as f64 / 1000.0)
    }
}

/// PatchTable stand-in: arrays of (descriptor control-vert count, params).
#[derive(Clone, Debug, Default)]
pub struct PatchTableStandIn {
    /// Control vertices of the varying patch descriptor (3 => triangular).
    pub varying_num_control_vertices: i32,
    /// Per patch array: (num control vertices, patch params in order).
    pub arrays: Vec<(i32, Vec<PatchParamInfo>)>,
}
impl PatchTableStandIn {
    pub fn num_patches_total(&self) -> usize {
        self.arrays.iter().map(|a| a.1.len()).sum()
    }
    pub fn patch_params_flat(&self) -> Vec<PatchParamInfo> {
        self.arrays.iter().flat_map(|a| a.1.iter().copied()).collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuadChild { pub is_set: bool, pub is_leaf: bool, pub index: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuadNode { pub children: [QuadChild; 4] }
impl QuadNode {
    fn set_children(&mut self, index: i32) {
        for c in &mut self.children {
            *c = QuadChild { is_set: true, is_leaf: true, index: index as u32 };
        }
    }
    fn set_child(&mut self, quadrant: usize, index: i32, is_leaf: bool) {
        debug_assert!(!self.children[quadrant].is_set);
        self.children[quadrant] =
            QuadChild { is_set: true, is_leaf, index: index as u32 };
    }
}

pub fn transform_uv_to_tri_quadrant(median: f64, u: &mut f64, v: &mut f64,
                                    rotated: &mut bool) -> usize {
    if !*rotated {
        if *u >= median { *u -= median; return 1; }
        if *v >= median { *v -= median; return 2; }
        if (*u + *v) >= median { *rotated = true; return 3; }
        return 0;
    }
    if *u < median { *v -= median; return 1; }
    if *v < median { *u -= median; return 2; }
    *u -= median; *v -= median;
    if (*u + *v) < median { *rotated = false; return 3; }
    0
}

#[derive(Clone, Debug)]
pub struct PatchMap {
    pub patches_are_triangular: bool,
    pub min_patch_face: i32,
    pub max_patch_face: i32,
    pub max_depth: i32,
    pub handles: Vec<PatchHandle>,
    pub quadtree: Vec<QuadNode>,
}

impl PatchMap {
    pub fn new(patch_table: &PatchTableStandIn) -> Self {
        let mut map = Self {
            patches_are_triangular: patch_table.varying_num_control_vertices == 3,
            min_patch_face: -1, max_patch_face: -1, max_depth: 0,
            handles: Vec::new(), quadtree: Vec::new(),
        };
        if patch_table.num_patches_total() > 0 {
            map.initialize_handles(patch_table);
            map.initialize_quadtree(patch_table);
        }
        map
    }

    fn initialize_handles(&mut self, patch_table: &PatchTableStandIn) {
        let flat = patch_table.patch_params_flat();
        self.min_patch_face = flat[0].face_id;
        self.max_patch_face = self.min_patch_face;
        self.handles = vec![PatchHandle::default(); patch_table.num_patches_total()];
        let mut handle_index = 0usize;
        for (array_index, (patch_size, params)) in patch_table.arrays.iter().enumerate() {
            for (j, param) in params.iter().enumerate() {
                self.handles[handle_index] = PatchHandle {
                    array_index: array_index as i32,
                    patch_index: handle_index as i32,
                    vert_index: j as i32 * patch_size,
                };
                self.min_patch_face = self.min_patch_face.min(param.face_id);
                self.max_patch_face = self.max_patch_face.max(param.face_id);
                handle_index += 1;
            }
        }
    }

    /// Returns node index to descend into (assignLeafOrChildNode).
    fn assign_leaf_or_child_node(&mut self, node: usize, is_leaf: bool,
                                 quadrant: usize, index: i32) -> usize {
        if is_leaf {
            self.quadtree[node].set_child(quadrant, index, true);
            return node;
        }
        if self.quadtree[node].children[quadrant].is_set {
            return self.quadtree[node].children[quadrant].index as usize;
        }
        let new_index = self.quadtree.len();
        self.quadtree.push(QuadNode::default());
        self.quadtree[node].set_child(quadrant, new_index as i32, false);
        new_index
    }

    fn initialize_quadtree(&mut self, patch_table: &PatchTableStandIn) {
        let n_patch_faces = (self.max_patch_face - self.min_patch_face + 1) as usize;
        let n_handles = self.handles.len();
        self.quadtree.reserve(n_patch_faces + n_handles);
        self.quadtree.resize(n_patch_faces, QuadNode::default());
        let params = patch_table.patch_params_flat();
        for (handle, param) in params.iter().enumerate() {
            let depth = param.depth;
            let root_depth = param.non_quad_root;
            self.max_depth = self.max_depth.max(depth);
            let mut node = (param.face_id - self.min_patch_face) as usize;
            if depth == root_depth {
                self.quadtree[node].set_children(handle as i32);
                continue;
            }
            if !self.patches_are_triangular {
                for j in (root_depth + 1)..=depth {
                    let u_bit = (param.u >> (depth - j)) & 1;
                    let v_bit = (param.v >> (depth - j)) & 1;
                    let quadrant = ((v_bit << 1) | u_bit) as usize;
                    node = self.assign_leaf_or_child_node(
                        node, j == depth, quadrant, handle as i32);
                }
            } else {
                // Interior point (0.25,0.25) unnormalized by the param.
                let (mut u, mut v) = param.tri_uv();
                if u == 0.0 && v == 0.0 { u = 0.25; v = 0.25; }
                let mut median = 0.5f64;
                let mut tri_rotated = false;
                for j in (root_depth + 1)..=depth {
                    let quadrant =
                        transform_uv_to_tri_quadrant(median, &mut u, &mut v, &mut tri_rotated);
                    node = self.assign_leaf_or_child_node(
                        node, j == depth, quadrant, handle as i32);
                    median *= 0.5;
                }
            }
        }
        // Upstream swaps with a copy to shrink worst-case allocation;
        // shrink_to_fit is the equivalent here.
        self.quadtree.shrink_to_fit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn param(face: i32, depth: i32, u: i32, v: i32) -> PatchParamInfo {
        PatchParamInfo { face_id: face, depth, non_quad_root: 0, u, v, tri_u: 0, tri_v: 0 }
    }
    #[test]
    fn root_and_subdivided_faces() {
        // Face 0: one root patch. Face 1: four depth-1 sub-patches.
        let table = PatchTableStandIn {
            varying_num_control_vertices: 4,
            arrays: vec![(16, vec![
                param(0, 0, 0, 0),
                param(1, 1, 0, 0), param(1, 1, 1, 0),
                param(1, 1, 0, 1), param(1, 1, 1, 1),
            ])],
        };
        let map = PatchMap::new(&table);
        assert_eq!((map.min_patch_face, map.max_patch_face, map.max_depth), (0, 1, 1));
        assert_eq!(map.handles.len(), 5);
        assert_eq!(map.handles[4].vert_index, 4 * 16);
        assert!(map.quadtree[0].children.iter().all(|c| c.is_leaf && c.index == 0));
        // Face 1 root children are leaves 1..=4 in quadrant order.
        let idx: Vec<u32> = map.quadtree[1].children.iter().map(|c| c.index).collect();
        assert_eq!(idx, vec![1, 2, 3, 4]);
    }
    #[test]
    fn empty_table() {
        let map = PatchMap::new(&PatchTableStandIn::default());
        assert_eq!(map.min_patch_face, -1);
        assert!(map.handles.is_empty());
    }
}
