//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/patch_map.h` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/patch_map.h";
pub const ORIGINAL_LINES: u32 = 246;
pub const STATUS: &str = "written";

//! Quadtree map from coarse (ptex) faces to sub-patches: node layout,
//! UV->quadrant transforms and FindPatch search.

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
pub struct QuadChild {
    pub is_set: bool,
    /// True: index is a Handle; false: index is a QuadNode.
    pub is_leaf: bool,
    /// 30-bit field upstream.
    pub index: u32,
}
impl QuadChild {
    pub const INDEX_MASK: u32 = (1 << 30) - 1;
    pub fn new(is_leaf: bool, index: i32) -> Self {
        Self { is_set: true, is_leaf, index: (index as u32) & Self::INDEX_MASK }
    }
    /// Packed bitfield form: isSet | isLeaf<<1 | index<<2.
    pub fn pack(&self) -> u32 {
        (self.is_set as u32) | ((self.is_leaf as u32) << 1) | (self.index << 2)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuadNode { pub children: [QuadChild; 4] }
impl QuadNode {
    pub fn set_children(&mut self, index: i32) {
        for c in &mut self.children { *c = QuadChild::new(true, index); }
    }
    pub fn set_child(&mut self, quadrant: usize, index: i32, is_leaf: bool) {
        debug_assert!(!self.children[quadrant].is_set);
        self.children[quadrant] = QuadChild::new(is_leaf, index);
    }
}

/// Quadrant for quad patches: (v_half<<1)|u_half, coordinates rebased.
pub fn transform_uv_to_quad_quadrant(median: f64, u: &mut f64, v: &mut f64) -> usize {
    let u_half = *u >= median;
    if u_half { *u -= median; }
    let v_half = *v >= median;
    if v_half { *v -= median; }
    ((v_half as usize) << 1) | (u_half as usize)
}

/// Quadrant for tri patches; quadrant 3 flips `rotated`.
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
    *u -= median;
    *v -= median;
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
    pub fn get_min_patch_face(&self) -> i32 { self.min_patch_face }
    pub fn get_max_patch_face(&self) -> i32 { self.max_patch_face }
    pub fn get_max_depth(&self) -> i32 { self.max_depth }
    pub fn get_patches_are_triangular(&self) -> bool { self.patches_are_triangular }
    pub fn get_handles(&self) -> &[PatchHandle] { &self.handles }
    pub fn nodes(&self) -> &[QuadNode] { &self.quadtree }

    /// Handle of the sub-patch containing (u,v) on `face_id`, or None for
    /// out-of-range faces and holes (root children unset).
    pub fn find_patch(&self, face_id: i32, mut u: f64, mut v: f64)
        -> Option<&PatchHandle> {
        if face_id < self.min_patch_face || face_id > self.max_patch_face {
            return None;
        }
        let mut node = &self.quadtree[(face_id - self.min_patch_face) as usize];
        if !node.children[0].is_set { return None; }
        debug_assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v));
        let mut median = 0.5f64;
        let mut tri_rotated = false;
        for _depth in 0..=self.max_depth {
            let quadrant = if self.patches_are_triangular {
                transform_uv_to_tri_quadrant(median, &mut u, &mut v, &mut tri_rotated)
            } else {
                transform_uv_to_quad_quadrant(median, &mut u, &mut v)
            };
            let child = node.children[quadrant];
            debug_assert!(child.is_set);
            if child.is_leaf {
                return Some(&self.handles[child.index as usize]);
            }
            node = &self.quadtree[child.index as usize];
            median *= 0.5;
        }
        None // assert(0) upstream
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quadrants() {
        let (mut u, mut v) = (0.75, 0.25);
        assert_eq!(transform_uv_to_quad_quadrant(0.5, &mut u, &mut v), 1);
        assert_eq!((u, v), (0.25, 0.25));
        let (mut u, mut v, mut r) = (0.1, 0.1, false);
        assert_eq!(transform_uv_to_tri_quadrant(0.5, &mut u, &mut v, &mut r), 0);
        let (mut u, mut v, mut r) = (0.4, 0.4, false);
        assert_eq!(transform_uv_to_tri_quadrant(0.5, &mut u, &mut v, &mut r), 3);
        assert!(r);
    }
    #[test]
    fn find_root_patch_and_hole() {
        let mut root = QuadNode::default();
        root.set_children(0);
        let map = PatchMap {
            patches_are_triangular: false, min_patch_face: 2, max_patch_face: 3,
            max_depth: 0,
            handles: vec![PatchHandle { array_index: 0, patch_index: 0, vert_index: 0 }],
            quadtree: vec![root, QuadNode::default()],
        };
        assert_eq!(map.find_patch(2, 0.9, 0.1).unwrap().patch_index, 0);
        assert!(map.find_patch(3, 0.5, 0.5).is_none()); // hole
        assert!(map.find_patch(9, 0.5, 0.5).is_none()); // out of range
    }
}
