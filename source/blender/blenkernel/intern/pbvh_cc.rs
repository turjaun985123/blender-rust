//! Paint BVH (PBVH): spatial tree over mesh faces / multires grids
//! used by sculpt and texture painting.
//!
//! Implemented here on plain owned data: recursive midpoint build
//! with material-split leaves, unique/shared leaf vertices, bounds
//! maintenance with dirty tagging, node search, ray casting and
//! nearest-to-ray against mesh triangles and grid quads, frustum
//! tests, mask/visibility summaries and normal recomputation.
//!
//! Flag values match `Node::Flags` in BKE_paint_bvh.hh
//! (Leaf=1<<0, FullyHidden=1<<10, FullyMasked=1<<11,
//! FullyUnmasked=1<<12, UpdateTopology=1<<13, TopologyUpdated=1<<17)
//! and the mesh leaf limit is 2500 faces.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh.cc";
pub const ORIGINAL_LINES: usize = 2576;
pub const STATUS: &str = "written-partial: BMesh tree build/update (pbvh_bmesh.cc unit), depsgraph/Object evaluated-geometry caches and position/normal source resolution, SubdivCCG grid layout internals (grid positions supplied by caller), GPU draw cache, spatial-groups fast path input, sync-visibility-from-verts on Object DNA";

use std::collections::HashSet;

pub type Float3 = [f32; 3];
pub const MESH_LEAF_LIMIT: usize = 2500;
pub const STACK_FIXED_DEPTH: usize = 100;

pub mod node_flags {
    pub const NONE: u32 = 0;
    pub const LEAF: u32 = 1 << 0;
    pub const FULLY_HIDDEN: u32 = 1 << 10;
    pub const FULLY_MASKED: u32 = 1 << 11;
    pub const FULLY_UNMASKED: u32 = 1 << 12;
    pub const UPDATE_TOPOLOGY: u32 = 1 << 13;
    pub const TOPOLOGY_UPDATED: u32 = 1 << 17;
}

// ---------- small vector helpers ----------
pub fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn length_sq(a: Float3) -> f32 { dot(a, a) }
pub fn normalize(a: Float3) -> Float3 {
    let l = length_sq(a).sqrt();
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}
fn dominant_axis(v: Float3) -> usize {
    let a = [v[0].abs(), v[1].abs(), v[2].abs()];
    if a[0] >= a[1] && a[0] >= a[2] { 0 } else if a[1] >= a[2] { 1 } else { 2 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds { pub min: Float3, pub max: Float3 }
impl Bounds {
    pub fn from_point(p: Float3) -> Self { Self { min: p, max: p } }
    pub fn negative() -> Self {
        Self { min: [f32::MAX; 3], max: [f32::MIN; 3] }
    }
    pub fn is_empty(&self) -> bool {
        self.min[0] > self.max[0] || self.min[1] > self.max[1] || self.min[2] > self.max[2]
    }
    pub fn expand(&mut self, p: Float3) {
        for i in 0..3 { self.min[i] = self.min[i].min(p[i]); self.max[i] = self.max[i].max(p[i]); }
    }
    pub fn merge(&self, other: &Bounds) -> Bounds {
        let mut out = *self;
        out.expand(other.min); out.expand(other.max); out
    }
    pub fn center(&self) -> Float3 {
        scale(add(self.min, self.max), 0.5)
    }
    pub fn size(&self) -> Float3 { sub(self.max, self.min) }
}
impl Default for Bounds { fn default() -> Self { Self::negative() } }

pub fn calc_face_bounds(positions: &[Float3], face_verts: &[i32]) -> Bounds {
    let mut b = Bounds::negative();
    for &v in face_verts { b.expand(positions[v as usize]); }
    b
}

// ---------- nodes ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeType { Mesh, Grids, BMesh }

#[derive(Clone, Debug, Default)]
pub struct Node {
    pub parent: i32,
    pub bounds: Bounds,
    pub bounds_orig: Bounds,
    /// Offset of the two children in the node array; 0 for leaves.
    pub children_offset: usize,
    pub flag: u32,
    pub debug_draw_gen: i32,
}
impl Node {
    pub fn is_leaf(&self) -> bool { self.flag & node_flags::LEAF != 0 }
    pub fn parent(&self) -> Option<usize> {
        if self.parent < 0 { None } else { Some(self.parent as usize) }
    }
    pub fn set_fully_hidden(&mut self, v: bool) { self.set_flag(node_flags::FULLY_HIDDEN, v); }
    pub fn fully_hidden(&self) -> bool { self.flag & node_flags::FULLY_HIDDEN != 0 }
    pub fn set_fully_masked(&mut self, v: bool) { self.set_flag(node_flags::FULLY_MASKED, v); }
    pub fn fully_masked(&self) -> bool { self.flag & node_flags::FULLY_MASKED != 0 }
    pub fn set_fully_unmasked(&mut self, v: bool) { self.set_flag(node_flags::FULLY_UNMASKED, v); }
    pub fn fully_unmasked(&self) -> bool { self.flag & node_flags::FULLY_UNMASKED != 0 }
    pub fn mark_topology_update(&mut self) { self.flag |= node_flags::UPDATE_TOPOLOGY; }
    fn set_flag(&mut self, flag: u32, v: bool) {
        if v { self.flag |= flag; } else { self.flag &= !flag; }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MeshNode {
    pub node: Node,
    /// Range into `Tree::prim_indices` (face indices).
    pub face_range: std::ops::Range<usize>,
    /// Unique (owned) verts first, then shared verts.
    pub vert_indices: Vec<i32>,
    pub unique_verts_num: usize,
    pub corners_num: usize,
}
impl MeshNode {
    pub fn verts(&self) -> &[i32] { &self.vert_indices[..self.unique_verts_num] }
    pub fn shared_verts(&self) -> &[i32] { &self.vert_indices[self.unique_verts_num..] }
    pub fn all_verts(&self) -> &[i32] { &self.vert_indices }
}

#[derive(Clone, Debug, Default)]
pub struct GridsNode {
    pub node: Node,
    /// Range into `Tree::prim_indices` (face indices owning grids).
    pub prim_range: std::ops::Range<usize>,
    /// Grid indices contained in this node.
    pub grids: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct BMeshNode {
    pub node: Node,
    pub unique_verts: Vec<i32>,
    pub other_verts: Vec<i32>,
    pub orig_positions: Vec<Float3>,
    pub orig_tris: Vec<[i32; 3]>,
}

pub enum Nodes {
    Mesh(Vec<MeshNode>),
    Grids(Vec<GridsNode>),
    BMesh(Vec<BMeshNode>),
}
impl Nodes {
    pub fn len(&self) -> usize {
        match self { Nodes::Mesh(v) => v.len(), Nodes::Grids(v) => v.len(),
                     Nodes::BMesh(v) => v.len() }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn node(&self, i: usize) -> &Node {
        match self { Nodes::Mesh(v) => &v[i].node, Nodes::Grids(v) => &v[i].node,
                     Nodes::BMesh(v) => &v[i].node }
    }
    pub fn node_mut(&mut self, i: usize) -> &mut Node {
        match self { Nodes::Mesh(v) => &mut v[i].node, Nodes::Grids(v) => &mut v[i].node,
                     Nodes::BMesh(v) => &mut v[i].node }
    }
}

/// Draw-cache invalidation surface; a GPU implementation lives in
/// the draw unit. The tree only forwards tags.
pub trait DrawCache {
    fn tag_positions_changed(&mut self, nodes: &[usize]);
    fn tag_visibility_changed(&mut self, nodes: &[usize]);
    fn tag_topology_changed(&mut self, nodes: &[usize]);
    fn tag_face_sets_changed(&mut self, nodes: &[usize]);
    fn tag_masks_changed(&mut self, nodes: &[usize]);
    fn tag_attribute_changed(&mut self, nodes: &[usize], name: &str);
}

pub struct Tree {
    pub tree_type: TreeType,
    pub nodes: Nodes,
    /// Backing store for leaf primitive (face) index ranges.
    pub prim_indices: Vec<i32>,
    bounds_dirty: Vec<bool>,
    normals_dirty: Vec<bool>,
    visibility_dirty: Vec<bool>,
    pub draw_data: Option<Box<dyn DrawCache>>,
    /// Set when pixel data must be rebuilt (texture painting).
    pub pixels_rebuild: bool,
}

// ---------- partitioning ----------
/// Partition `faces` so those with centre >= middle on `axis` come
/// first (matching upstream's predicate); returns the split point.
pub fn partition_along_axis(face_centers: &[Float3], faces: &mut [i32],
                            axis: usize, middle: f32) -> usize {
    let mut split = 0;
    for i in 0..faces.len() {
        if face_centers[faces[i] as usize][axis] >= middle {
            faces.swap(i, split);
            split += 1;
        }
    }
    split
}

pub fn partition_material_indices(material_indices: &[i32], faces: &mut [i32]) -> usize {
    if faces.is_empty() { return 0; }
    let first = material_indices[faces[0] as usize];
    let mut split = 0;
    for i in 0..faces.len() {
        if material_indices[faces[i] as usize] == first {
            faces.swap(i, split);
            split += 1;
        }
    }
    split
}

pub fn leaf_needs_material_split(faces: &[i32], material_indices: &[i32]) -> bool {
    if material_indices.is_empty() || faces.is_empty() { return false; }
    let first = material_indices[faces[0] as usize];
    faces.iter().any(|&f| material_indices[f as usize] != first)
}

// ---------- build ----------
struct BuildCtx<'a> {
    material_indices: &'a [i32],
    face_centers: &'a [Float3],
    leaf_limit: usize,
}

fn build_recursive_mesh(ctx: &BuildCtx, node_index: usize, parent: i32,
                        bounds_precalc: Option<Bounds>, depth: usize,
                        faces: std::ops::Range<usize>,
                        prim_indices: &mut [i32], nodes: &mut Vec<MeshNode>) {
    nodes[node_index].node.parent = parent;
    let count = faces.end - faces.start;
    let below_limit = count <= ctx.leaf_limit || depth >= STACK_FIXED_DEPTH - 1;
    if below_limit
        && !leaf_needs_material_split(&prim_indices[faces.clone()], ctx.material_indices) {
        nodes[node_index].node.flag |= node_flags::LEAF;
        nodes[node_index].face_range = faces;
        return;
    }
    let children_offset = nodes.len();
    nodes[node_index].node.children_offset = children_offset;
    nodes.push(MeshNode::default());
    nodes.push(MeshNode::default());

    let split = if !below_limit {
        let bounds = bounds_precalc.unwrap_or_else(|| {
            let mut b = Bounds::negative();
            for &f in &prim_indices[faces.clone()] {
                b.expand(ctx.face_centers[f as usize]);
            }
            b
        });
        let axis = dominant_axis(bounds.size());
        let middle = (bounds.min[axis] + bounds.max[axis]) * 0.5;
        let s = partition_along_axis(ctx.face_centers,
                                     &mut prim_indices[faces.clone()], axis, middle);
        // Degenerate split (all centres on one side): halve instead
        // of recursing forever on the same set.
        if s == 0 || s == count { count / 2 } else { s }
    } else {
        partition_material_indices(ctx.material_indices, &mut prim_indices[faces.clone()])
    };
    let mid = faces.start + split;
    build_recursive_mesh(ctx, children_offset, node_index as i32, None,
                         depth + 1, faces.start..mid, prim_indices, nodes);
    build_recursive_mesh(ctx, children_offset + 1, node_index as i32, None,
                         depth + 1, mid..faces.end, prim_indices, nodes);
}

/// Fill leaf vertex lists: sorted unique verts per leaf, split into
/// owned (first leaf to claim) then shared.
fn build_mesh_leaf_nodes(verts_num: usize, face_offsets: &[i32],
                         corner_verts: &[i32], prim_indices: &[i32],
                         nodes: &mut [MeshNode]) {
    let mut verts_per_node: Vec<Vec<i32>> = vec![Vec::new(); nodes.len()];
    for (i, node) in nodes.iter_mut().enumerate() {
        if !node.node.is_leaf() { continue; }
        let mut set = HashSet::new();
        let mut corners = 0;
        for &face in &prim_indices[node.face_range.clone()] {
            let (a, b) = (face_offsets[face as usize] as usize,
                          face_offsets[face as usize + 1] as usize);
            corners += b - a;
            for &v in &corner_verts[a..b] { set.insert(v); }
        }
        node.corners_num = corners;
        let mut verts: Vec<i32> = set.into_iter().collect();
        verts.sort_unstable();
        verts_per_node[i] = verts;
    }
    let mut vert_used = vec![false; verts_num];
    for (i, node) in nodes.iter_mut().enumerate() {
        if !node.node.is_leaf() { continue; }
        let (mut owned, mut shared) = (Vec::new(), Vec::new());
        for &v in &verts_per_node[i] {
            if vert_used[v as usize] { shared.push(v); }
            else { vert_used[v as usize] = true; owned.push(v); }
        }
        node.unique_verts_num = owned.len();
        node.vert_indices = owned;
        node.vert_indices.extend(shared);
    }
}

impl Tree {
    fn empty(tree_type: TreeType) -> Self {
        let nodes = match tree_type {
            TreeType::Mesh => Nodes::Mesh(Vec::new()),
            TreeType::Grids => Nodes::Grids(Vec::new()),
            TreeType::BMesh => Nodes::BMesh(Vec::new()),
        };
        Self { tree_type, nodes, prim_indices: Vec::new(),
               bounds_dirty: Vec::new(), normals_dirty: Vec::new(),
               visibility_dirty: Vec::new(), draw_data: None,
               pixels_rebuild: false }
    }

    pub fn nodes_num(&self) -> usize { self.nodes.len() }
    pub fn tree_type(&self) -> TreeType { self.tree_type }
    pub fn is_empty(&self) -> bool { self.nodes.is_empty() }

    /// Build from a mesh given as face corner ranges.
    /// `material_indices` / `hide_vert` may be empty.
    pub fn from_mesh(positions: &[Float3], face_offsets: &[i32],
                     corner_verts: &[i32], material_indices: &[i32],
                     hide_vert: &[bool], mask: &[f32]) -> Tree {
        let faces_num = face_offsets.len().saturating_sub(1);
        let mut tree = Tree::empty(TreeType::Mesh);
        if faces_num == 0 { return tree; }
        let mut face_centers = vec![[0.0; 3]; faces_num];
        let mut bounds = Bounds::negative();
        for face in 0..faces_num {
            let (a, b) = (face_offsets[face] as usize, face_offsets[face + 1] as usize);
            let fb = calc_face_bounds(positions, &corner_verts[a..b]);
            face_centers[face] = fb.center();
            bounds = bounds.merge(&fb);
        }
        tree.prim_indices = (0..faces_num as i32).collect();
        let mut nodes = vec![MeshNode::default()];
        let ctx = BuildCtx { material_indices, face_centers: &face_centers,
                             leaf_limit: MESH_LEAF_LIMIT };
        // Take prim_indices out to satisfy the borrow checker.
        let mut prim = std::mem::take(&mut tree.prim_indices);
        build_recursive_mesh(&ctx, 0, -1, Some(bounds), 0, 0..faces_num,
                             &mut prim, &mut nodes);
        tree.prim_indices = prim;
        build_mesh_leaf_nodes(positions.len(), face_offsets, corner_verts,
                              &tree.prim_indices.clone(), &mut nodes);
        tree.nodes = Nodes::Mesh(nodes);
        let all: Vec<usize> = (0..tree.nodes_num()).collect();
        tree.tag_positions_changed(&all);
        tree.update_bounds_mesh(positions);
        tree.store_bounds_orig();
        if !hide_vert.is_empty() {
            if let Nodes::Mesh(ns) = &mut tree.nodes {
                for n in ns.iter_mut() { node_update_visibility_mesh(hide_vert, n); }
            }
        }
        if !mask.is_empty() { tree.update_mask_mesh(mask, &all); }
        tree
    }

    /// Build a grids tree. `face_grid_offsets` groups grid indices by
    /// face; `grid_positions` holds `grid_area` positions per grid.
    /// Leaf limit scales down by grid area, as upstream.
    pub fn from_grids(face_centers: &[Float3], material_indices: &[i32],
                      face_grid_offsets: &[i32], grid_positions: &[Float3],
                      grid_area: usize) -> Tree {
        let faces_num = face_centers.len();
        let mut tree = Tree::empty(TreeType::Grids);
        if faces_num == 0 { return tree; }
        let leaf_limit = (MESH_LEAF_LIMIT / grid_area.max(1)).max(1);
        // Reuse the mesh recursion shape on a scratch node list, then
        // convert: the split logic is identical.
        let mut bounds = Bounds::negative();
        for c in face_centers { bounds.expand(*c); }
        let mut prim: Vec<i32> = (0..faces_num as i32).collect();
        let mut scratch = vec![MeshNode::default()];
        let ctx = BuildCtx { material_indices, face_centers, leaf_limit };
        build_recursive_mesh(&ctx, 0, -1, Some(bounds), 0, 0..faces_num,
                             &mut prim, &mut scratch);
        tree.prim_indices = prim;
        let mut nodes: Vec<GridsNode> = scratch.into_iter().map(|n| {
            let mut g = GridsNode { node: n.node, prim_range: n.face_range,
                                    grids: Vec::new() };
            if g.node.is_leaf() {
                for &face in &tree.prim_indices[g.prim_range.clone()] {
                    let (a, b) = (face_grid_offsets[face as usize] as usize,
                                  face_grid_offsets[face as usize + 1] as usize);
                    g.grids.extend((a..b).map(|i| i as i32));
                }
            }
            g
        }).collect();
        tree.nodes = Nodes::Grids(std::mem::take(&mut nodes));
        let all: Vec<usize> = (0..tree.nodes_num()).collect();
        tree.tag_positions_changed(&all);
        tree.update_bounds_grids(grid_positions, grid_area);
        tree.store_bounds_orig();
        tree
    }

    // ---------- dirty tagging ----------
    fn tag_dirty(dirty: &mut Vec<bool>, nodes: &[usize]) {
        if let Some(&max) = nodes.iter().max() {
            if dirty.len() <= max { dirty.resize(max + 1, false); }
        }
        for &i in nodes { dirty[i] = true; }
    }
    pub fn tag_positions_changed(&mut self, nodes: &[usize]) {
        Self::tag_dirty(&mut self.bounds_dirty, nodes);
        Self::tag_dirty(&mut self.normals_dirty, nodes);
        if let Some(d) = &mut self.draw_data { d.tag_positions_changed(nodes); }
    }
    pub fn tag_visibility_changed(&mut self, nodes: &[usize]) {
        Self::tag_dirty(&mut self.visibility_dirty, nodes);
        if let Some(d) = &mut self.draw_data { d.tag_visibility_changed(nodes); }
    }
    pub fn tag_topology_changed(&mut self, nodes: &[usize]) {
        for &i in nodes { self.nodes.node_mut(i).mark_topology_update(); }
        if let Some(d) = &mut self.draw_data { d.tag_topology_changed(nodes); }
    }
    pub fn tag_face_sets_changed(&mut self, nodes: &[usize]) {
        if let Some(d) = &mut self.draw_data { d.tag_face_sets_changed(nodes); }
    }
    pub fn tag_masks_changed(&mut self, nodes: &[usize]) {
        if let Some(d) = &mut self.draw_data { d.tag_masks_changed(nodes); }
    }
    pub fn tag_attribute_changed(&mut self, nodes: &[usize], name: &str) {
        if let Some(d) = &mut self.draw_data { d.tag_attribute_changed(nodes, name); }
    }
    pub fn bounds_dirty(&self, i: usize) -> bool {
        self.bounds_dirty.get(i).copied().unwrap_or(false)
    }
    pub fn normals_dirty(&self, i: usize) -> bool {
        self.normals_dirty.get(i).copied().unwrap_or(false)
    }

    pub fn store_bounds_orig(&mut self) {
        for i in 0..self.nodes.len() {
            let b = self.nodes.node(i).bounds;
            self.nodes.node_mut(i).bounds_orig = b;
        }
    }
    pub fn bounds_get(&self) -> Bounds {
        if self.nodes.is_empty() { Bounds::from_point([0.0; 3]) }
        else { self.nodes.node(0).bounds }
    }
    pub fn mark_rebuild_pixels(&mut self) { self.pixels_rebuild = true; }

    /// Propagate leaf bounds up to ancestors (children always have
    /// higher indices than parents in this layout).
    pub fn flush_bounds_to_parents(&mut self) {
        for i in (0..self.nodes.len()).rev() {
            if self.nodes.node(i).is_leaf() { continue; }
            let c = self.nodes.node(i).children_offset;
            if c + 1 >= self.nodes.len() { continue; }
            let b = self.nodes.node(c).bounds.merge(&self.nodes.node(c + 1).bounds);
            self.nodes.node_mut(i).bounds = b;
        }
    }

    pub fn update_bounds_mesh(&mut self, positions: &[Float3]) {
        if let Nodes::Mesh(nodes) = &mut self.nodes {
            for (i, n) in nodes.iter_mut().enumerate() {
                if !n.node.is_leaf() { continue; }
                if !self.bounds_dirty.get(i).copied().unwrap_or(true) { continue; }
                let mut b = Bounds::negative();
                for &v in n.all_verts() { b.expand(positions[v as usize]); }
                n.node.bounds = b;
            }
        }
        self.flush_bounds_to_parents();
        for d in &mut self.bounds_dirty { *d = false; }
    }

    pub fn update_bounds_grids(&mut self, positions: &[Float3], grid_area: usize) {
        if let Nodes::Grids(nodes) = &mut self.nodes {
            for (i, n) in nodes.iter_mut().enumerate() {
                if !n.node.is_leaf() { continue; }
                if !self.bounds_dirty.get(i).copied().unwrap_or(true) { continue; }
                let mut b = Bounds::negative();
                for &g in &n.grids {
                    let start = g as usize * grid_area;
                    for p in &positions[start..start + grid_area] { b.expand(*p); }
                }
                n.node.bounds = b;
            }
        }
        self.flush_bounds_to_parents();
        for d in &mut self.bounds_dirty { *d = false; }
    }

    pub fn update_mask_mesh(&mut self, mask: &[f32], nodes: &[usize]) {
        if let Nodes::Mesh(ns) = &mut self.nodes {
            for &i in nodes {
                if i < ns.len() { node_update_mask_mesh(mask, &mut ns[i]); }
            }
        }
    }

    pub fn all_leaf_nodes(&self) -> Vec<usize> {
        (0..self.nodes.len()).filter(|&i| self.nodes.node(i).is_leaf()).collect()
    }
    pub fn search_nodes(&self, filter: impl Fn(&Node) -> bool) -> Vec<usize> {
        (0..self.nodes.len()).filter(|&i| filter(self.nodes.node(i))).collect()
    }
}

pub fn node_update_mask_mesh(mask: &[f32], node: &mut MeshNode) {
    if !node.node.is_leaf() || node.all_verts().is_empty() { return; }
    let mut all_masked = true;
    let mut all_unmasked = true;
    for &v in node.all_verts() {
        let m = mask[v as usize];
        if m < 1.0 { all_masked = false; }
        if m > 0.0 { all_unmasked = false; }
    }
    node.node.set_fully_masked(all_masked);
    node.node.set_fully_unmasked(all_unmasked);
}

pub fn node_update_visibility_mesh(hide_vert: &[bool], node: &mut MeshNode) {
    if !node.node.is_leaf() || node.all_verts().is_empty() { return; }
    let hidden = node.all_verts().iter().all(|&v| hide_vert[v as usize]);
    node.node.set_fully_hidden(hidden);
}

/// Count visible quads in grids: each grid is `gridsize-1` quads per
/// side at display resolution; hidden elements subtract.
pub fn count_grid_quads(grid_hidden: &[Vec<bool>], grid_indices: &[i32],
                        gridsize: usize, display_gridsize: usize) -> usize {
    let quads_per_grid = display_gridsize.saturating_sub(1).pow(2);
    let mut count = 0;
    for &g in grid_indices {
        let hidden = &grid_hidden[g as usize];
        if hidden.iter().all(|&h| h) { continue; }
        if hidden.iter().all(|&h| !h) { count += quads_per_grid; continue; }
        // Partial: count quads whose four corners are visible,
        // mapping display quads onto the stored resolution.
        let side = gridsize.saturating_sub(1);
        let mut visible = 0;
        for y in 0..side { for x in 0..side {
            let idx = |dx: usize, dy: usize| (y + dy) * gridsize + (x + dx);
            if !hidden[idx(0,0)] && !hidden[idx(1,0)]
                && !hidden[idx(0,1)] && !hidden[idx(1,1)] { visible += 1; }
        }}
        count += visible;
    }
    count
}

// ---------- traversal ----------
#[derive(Clone, Copy, Debug)]
pub struct StackItem { pub node: usize, pub distance: f32 }

/// Visit leaf nodes accepted by `scb` (which returns a distance for
/// ordering, or `None` to prune), nearest first.
pub fn search_callback_occluded(tree: &Tree,
                                scb: impl Fn(&Node) -> Option<f32>,
                                mut hit: impl FnMut(usize)) {
    if tree.is_empty() { return; }
    let mut stack: Vec<StackItem> = Vec::new();
    if let Some(d) = scb(tree.nodes.node(0)) {
        stack.push(StackItem { node: 0, distance: d });
    }
    let mut hits: Vec<StackItem> = Vec::new();
    while let Some(item) = stack.pop() {
        let node = tree.nodes.node(item.node);
        if node.is_leaf() { hits.push(item); continue; }
        for child in [node.children_offset, node.children_offset + 1] {
            if child < tree.nodes.len() {
                if let Some(d) = scb(tree.nodes.node(child)) {
                    stack.push(StackItem { node: child, distance: d });
                }
            }
        }
    }
    hits.sort_by(|a, b| a.distance.partial_cmp(&b.distance)
        .unwrap_or(std::cmp::Ordering::Equal));
    for h in hits { hit(h.node); }
}

// ---------- ray tests ----------
/// Slab ray/AABB test; returns entry distance (0 if inside).
pub fn ray_aabb_intersect(bounds: &Bounds, start: Float3, normal: Float3) -> Option<f32> {
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    for i in 0..3 {
        if normal[i].abs() < 1e-20 {
            if start[i] < bounds.min[i] || start[i] > bounds.max[i] { return None; }
        } else {
            let inv = 1.0 / normal[i];
            let mut t0 = (bounds.min[i] - start[i]) * inv;
            let mut t1 = (bounds.max[i] - start[i]) * inv;
            if t0 > t1 { std::mem::swap(&mut t0, &mut t1); }
            tmin = tmin.max(t0);
            tmax = tmax.min(t1);
            if tmin > tmax { return None; }
        }
    }
    if tmax < 0.0 { None } else { Some(tmin.max(0.0)) }
}

/// Möller–Trumbore ray/triangle; depth along the (unit) ray.
pub fn ray_face_intersection_tri(ray_start: Float3, ray_normal: Float3,
                                 tri: [Float3; 3]) -> Option<f32> {
    let e1 = sub(tri[1], tri[0]);
    let e2 = sub(tri[2], tri[0]);
    let p = cross(ray_normal, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 { return None; }
    let inv = 1.0 / det;
    let t = sub(ray_start, tri[0]);
    let u = dot(t, p) * inv;
    if !(0.0..=1.0).contains(&u) { return None; }
    let q = cross(t, e1);
    let v = dot(ray_normal, q) * inv;
    if v < 0.0 || u + v > 1.0 { return None; }
    let depth = dot(e2, q) * inv;
    if depth < 0.0 { None } else { Some(depth) }
}

pub fn ray_face_intersection_quad(ray_start: Float3, ray_normal: Float3,
                                  quad: [Float3; 4]) -> Option<f32> {
    let a = ray_face_intersection_tri(ray_start, ray_normal, [quad[0], quad[1], quad[2]]);
    let b = ray_face_intersection_tri(ray_start, ray_normal, [quad[0], quad[2], quad[3]]);
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, None) => x,
        (None, y) => y,
    }
}

/// Closest point on a triangle to a point (Ericson's region tests).
pub fn closest_point_on_tri(p: Float3, tri: [Float3; 3]) -> Float3 {
    let (a, b, c) = (tri[0], tri[1], tri[2]);
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 { return b; }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 { return c; }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return add(b, scale(sub(c, b), w));
    }
    let denom = 1.0 / (va + vb + vc);
    add(a, add(scale(ab, vb * denom), scale(ac, vc * denom)))
}

#[derive(Clone, Copy, Debug)]
pub struct NearestHit { pub depth: f32, pub dist_sq: f32 }
impl Default for NearestHit {
    fn default() -> Self { Self { depth: 0.0, dist_sq: f32::MAX } }
}

/// Improve `best` with the closest point on `tri` to the ray.
/// The closest point on the (infinite) ray to a point q is found by
/// projecting q; distance is measured perpendicular to the ray, but
/// only points in front of the origin count.
pub fn ray_face_nearest_tri(ray_start: Float3, ray_normal: Float3,
                            tri: [Float3; 3], best: &mut NearestHit) -> bool {
    // Sample the triangle's closest approach via its plane projection
    // clamped to the triangle, plus edge/vertex candidates: evaluate
    // closest point to several ray points is wrong in general, so
    // instead minimise over the triangle by checking the projection
    // of the ray line: solve with candidate closest points to the
    // ray origin shifted along the ray is also wrong. Use the exact
    // segment-triangle style approach: candidates are (a) ray/plane
    // intersection if inside, (b) closest points on each edge to the
    // ray line.
    let mut improved = false;
    let mut consider = |q: Float3, best: &mut NearestHit| {
        let rel = sub(q, ray_start);
        let depth = dot(rel, ray_normal);
        if depth < 0.0 { return; }
        let perp = sub(rel, scale(ray_normal, depth));
        let d2 = length_sq(perp);
        if d2 < best.dist_sq {
            best.dist_sq = d2;
            best.depth = depth;
            improved = true;
        }
    };
    if let Some(depth) = ray_face_intersection_tri(ray_start, ray_normal, tri) {
        consider(add(ray_start, scale(ray_normal, depth)), best);
        return improved;
    }
    for i in 0..3 {
        let (a, b) = (tri[i], tri[(i + 1) % 3]);
        // Closest points between ray line and segment a-b.
        let u = ray_normal;
        let v = sub(b, a);
        let w0 = sub(ray_start, a);
        let (aa, bb, cc) = (dot(u, u), dot(u, v), dot(v, v));
        let (dd, ee) = (dot(u, w0), dot(v, w0));
        let denom = aa * cc - bb * bb;
        let t_seg = if denom > 1e-20 {
            ((aa * ee - bb * dd) / denom).clamp(0.0, 1.0)
        } else { 0.0 };
        consider(add(a, scale(v, t_seg)), best);
    }
    // Interior candidate: closest point on triangle to the point on
    // the ray nearest the triangle centroid plane crossing.
    let centroid = scale(add(add(tri[0], tri[1]), tri[2]), 1.0 / 3.0);
    let depth_c = dot(sub(centroid, ray_start), ray_normal).max(0.0);
    let q = closest_point_on_tri(add(ray_start, scale(ray_normal, depth_c)), tri);
    consider(q, best);
    improved
}

pub fn ray_face_nearest_quad(ray_start: Float3, ray_normal: Float3,
                             quad: [Float3; 4], best: &mut NearestHit) -> bool {
    let a = ray_face_nearest_tri(ray_start, ray_normal, [quad[0], quad[1], quad[2]], best);
    let b = ray_face_nearest_tri(ray_start, ray_normal, [quad[0], quad[2], quad[3]], best);
    a || b
}

/// Ray-cast the tree: `hit_fn` is called for each leaf the ray
/// passes through, with the current best depth to beat.
pub fn raycast(tree: &Tree, ray_start: Float3, ray_normal: Float3,
               mut hit_fn: impl FnMut(usize, &mut f32)) {
    let mut depth = f32::MAX;
    search_callback_occluded(tree, |node| {
        if node.fully_hidden() { return None; }
        ray_aabb_intersect(&node.bounds, ray_start, ray_normal)
    }, |leaf| hit_fn(leaf, &mut depth));
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MeshRayHit {
    pub depth: f32,
    pub face_index: i32,
    pub active_vertex: i32,
    pub face_normal: Float3,
}

/// Ray-cast one mesh leaf. `face_tri_offsets` groups corner
/// triangles by face (fan triangulation layout).
pub fn node_raycast_mesh(node: &MeshNode, prim_indices: &[i32],
                         positions: &[Float3], corner_verts: &[i32],
                         corner_tris: &[[i32; 3]], face_tri_offsets: &[i32],
                         hide_poly: &[bool], ray_start: Float3,
                         ray_normal: Float3, depth: &mut f32) -> Option<MeshRayHit> {
    let mut tris = Vec::new();
    let mut tri_faces = Vec::new();
    for &face in &prim_indices[node.face_range.clone()] {
        let (a, b) = (face_tri_offsets[face as usize] as usize,
                      face_tri_offsets[face as usize + 1] as usize);
        for t in a..b { tris.push(corner_tris[t]); tri_faces.push(face); }
    }
    raycast_mesh_tris(&tris, &tri_faces, corner_verts, positions,
                      hide_poly, ray_start, ray_normal, depth)
}

/// Ray-cast an explicit triangle list (the workhorse above wraps).
pub fn raycast_mesh_tris(tris: &[[i32; 3]], tri_faces: &[i32],
                         corner_verts: &[i32], positions: &[Float3],
                         hide_poly: &[bool], ray_start: Float3,
                         ray_normal: Float3, depth: &mut f32) -> Option<MeshRayHit> {
    let mut result = None;
    for (ti, tri) in tris.iter().enumerate() {
        let face = tri_faces[ti];
        if hide_poly.get(face as usize).copied().unwrap_or(false) { continue; }
        let verts = [corner_verts[tri[0] as usize], corner_verts[tri[1] as usize],
                     corner_verts[tri[2] as usize]];
        let pts = [positions[verts[0] as usize], positions[verts[1] as usize],
                   positions[verts[2] as usize]];
        if let Some(d) = ray_face_intersection_tri(ray_start, ray_normal, pts) {
            if d < *depth {
                *depth = d;
                // Active vertex: closest corner to the hit point.
                let hit = add(ray_start, scale(ray_normal, d));
                let active = *verts.iter()
                    .min_by(|&&a, &&b| length_sq(sub(positions[a as usize], hit))
                        .partial_cmp(&length_sq(sub(positions[b as usize], hit)))
                        .unwrap_or(std::cmp::Ordering::Equal)).unwrap();
                result = Some(MeshRayHit {
                    depth: d, face_index: face, active_vertex: active,
                    face_normal: normalize(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]))),
                });
            }
        }
    }
    result
}

/// Nearest leaf faces to a ray over an explicit triangle list.
pub fn nearest_mesh_tris(tris: &[[i32; 3]], corner_verts: &[i32],
                         positions: &[Float3], ray_start: Float3,
                         ray_normal: Float3, best: &mut NearestHit) -> bool {
    let mut any = false;
    for tri in tris {
        let pts = [positions[corner_verts[tri[0] as usize] as usize],
                   positions[corner_verts[tri[1] as usize] as usize],
                   positions[corner_verts[tri[2] as usize] as usize]];
        any |= ray_face_nearest_tri(ray_start, ray_normal, pts, best);
    }
    any
}

/// Clip an orthographic ray segment against the tree bounds so the
/// start sits just outside the geometry (brush picking helper).
pub fn clip_ray_ortho(tree: &Tree, ray_start: &mut Float3,
                      ray_end: &mut Float3, ray_normal: &mut Float3) {
    let dir = normalize(sub(*ray_end, *ray_start));
    *ray_normal = dir;
    let bounds = tree.bounds_get();
    if bounds.is_empty() { return; }
    // Project bounds corners onto the ray to find the span.
    let (mut tmin, mut tmax) = (f32::MAX, f32::MIN);
    for i in 0..8 {
        let corner = [if i & 1 == 0 { bounds.min[0] } else { bounds.max[0] },
                      if i & 2 == 0 { bounds.min[1] } else { bounds.max[1] },
                      if i & 4 == 0 { bounds.min[2] } else { bounds.max[2] }];
        let t = dot(sub(corner, *ray_start), dir);
        tmin = tmin.min(t); tmax = tmax.max(t);
    }
    let margin = 1e-4;
    *ray_start = add(*ray_start, scale(dir, tmin - margin));
    *ray_end = add(*ray_start, scale(dir, (tmax - tmin) + 2.0 * margin));
}

// ---------- frustum ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneAabbIsect { Inside, Outside, Intersect }

fn test_frustum_aabb(bounds: &Bounds, planes: &[[f32; 4]]) -> PlaneAabbIsect {
    let mut result = PlaneAabbIsect::Inside;
    for plane in planes {
        let n = [plane[0], plane[1], plane[2]];
        // Positive vertex: farthest along the normal.
        let p = [if n[0] >= 0.0 { bounds.max[0] } else { bounds.min[0] },
                 if n[1] >= 0.0 { bounds.max[1] } else { bounds.min[1] },
                 if n[2] >= 0.0 { bounds.max[2] } else { bounds.min[2] }];
        if dot(n, p) + plane[3] < 0.0 { return PlaneAabbIsect::Outside; }
        let q = [if n[0] >= 0.0 { bounds.min[0] } else { bounds.max[0] },
                 if n[1] >= 0.0 { bounds.min[1] } else { bounds.max[1] },
                 if n[2] >= 0.0 { bounds.min[2] } else { bounds.max[2] }];
        if dot(n, q) + plane[3] < 0.0 { result = PlaneAabbIsect::Intersect; }
    }
    result
}
pub fn node_frustum_contain_aabb(node: &Node, planes: &[[f32; 4]]) -> bool {
    test_frustum_aabb(&node.bounds, planes) == PlaneAabbIsect::Inside
}
pub fn node_frustum_exclude_aabb(node: &Node, planes: &[[f32; 4]]) -> bool {
    test_frustum_aabb(&node.bounds, planes) == PlaneAabbIsect::Outside
}

// ---------- normals ----------
pub fn face_normal(positions: &[Float3], face_verts: &[i32]) -> Float3 {
    // Newell's method, robust for n-gons.
    let mut n = [0.0; 3];
    for i in 0..face_verts.len() {
        let a = positions[face_verts[i] as usize];
        let b = positions[face_verts[(i + 1) % face_verts.len()] as usize];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize(n)
}

pub fn calc_face_normals(positions: &[Float3], face_offsets: &[i32],
                         corner_verts: &[i32]) -> Vec<Float3> {
    (0..face_offsets.len().saturating_sub(1)).map(|f| {
        let (a, b) = (face_offsets[f] as usize, face_offsets[f + 1] as usize);
        face_normal(positions, &corner_verts[a..b])
    }).collect()
}

/// Vertex normals as the normalised sum of adjacent face normals,
/// weighted by corner angle (simple average when `angle_weighted`
/// is false).
pub fn calc_vert_normals(positions: &[Float3], face_offsets: &[i32],
                         corner_verts: &[i32], face_normals: &[Float3],
                         angle_weighted: bool) -> Vec<Float3> {
    let mut sums = vec![[0.0; 3]; positions.len()];
    for f in 0..face_normals.len() {
        let (a, b) = (face_offsets[f] as usize, face_offsets[f + 1] as usize);
        let corners = &corner_verts[a..b];
        for (i, &v) in corners.iter().enumerate() {
            let w = if angle_weighted && corners.len() >= 3 {
                let prev = positions[corners[(i + corners.len() - 1) % corners.len()] as usize];
                let next = positions[corners[(i + 1) % corners.len()] as usize];
                let here = positions[v as usize];
                let u = normalize(sub(prev, here));
                let wv = normalize(sub(next, here));
                dot(u, wv).clamp(-1.0, 1.0).acos()
            } else { 1.0 };
            sums[v as usize] = add(sums[v as usize], scale(face_normals[f], w));
        }
    }
    sums.into_iter().map(normalize).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> (Vec<Float3>, Vec<i32>, Vec<i32>) {
        // Two triangles as two faces in the z=0 plane.
        let pos = vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]];
        (pos, vec![0,3,6], vec![0,1,2, 0,2,3])
    }
    #[test]
    fn build_and_bounds() {
        let (pos, offs, cv) = quad_mesh();
        let tree = Tree::from_mesh(&pos, &offs, &cv, &[], &[], &[]);
        assert_eq!(tree.nodes_num(), 1);
        assert_eq!(tree.bounds_get().max, [1.0,1.0,0.0]);
        assert_eq!(tree.all_leaf_nodes(), vec![0]);
        if let Nodes::Mesh(ns) = &tree.nodes {
            assert_eq!(ns[0].unique_verts_num, 4);
            assert_eq!(ns[0].corners_num, 6);
        } else { panic!("mesh nodes"); }
    }
    #[test]
    fn material_split_forces_leaves() {
        // Many coplanar faces alternating materials, tiny leaf limit
        // path exercised via partition helpers directly.
        let mut faces: Vec<i32> = (0..6).collect();
        let mats = vec![0,1,0,1,0,1];
        assert!(leaf_needs_material_split(&faces, &mats));
        let split = partition_material_indices(&mats, &mut faces);
        assert_eq!(split, 3);
        assert!(!leaf_needs_material_split(&faces[..split], &mats));
    }
    #[test]
    fn partition_axis() {
        let centers = vec![[0.0,0.0,0.0],[2.0,0.0,0.0],[1.0,0.0,0.0]];
        let mut faces = vec![0,1,2];
        let split = partition_along_axis(&centers, &mut faces, 0, 1.0);
        assert_eq!(split, 2);
        assert!(faces[..2].iter().all(|&f| centers[f as usize][0] >= 1.0));
    }
    #[test]
    fn ray_tri_and_quad() {
        let tri = [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
        assert_eq!(ray_face_intersection_tri([0.25,0.25,1.0],[0.0,0.0,-1.0],tri),
                   Some(1.0));
        assert_eq!(ray_face_intersection_tri([2.0,2.0,1.0],[0.0,0.0,-1.0],tri), None);
        let quad = [[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]];
        assert_eq!(ray_face_intersection_quad([0.75,0.75,2.0],[0.0,0.0,-1.0],quad),
                   Some(2.0));
    }
    #[test]
    fn nearest_to_ray() {
        let tri = [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
        let mut best = NearestHit::default();
        assert!(ray_face_nearest_tri([0.25,0.25,1.0],[0.0,0.0,-1.0],tri,&mut best));
        assert!(best.dist_sq < 1e-12 && (best.depth - 1.0).abs() < 1e-6);
        let mut best = NearestHit::default();
        ray_face_nearest_tri([2.0,0.0,1.0],[0.0,0.0,-1.0],tri,&mut best);
        assert!((best.dist_sq - 1.0).abs() < 1e-6); // closest vertex (1,0,0)
    }
    #[test]
    fn frustum_and_aabb() {
        let b = Bounds { min: [0.0;3], max: [1.0;3] };
        assert_eq!(ray_aabb_intersect(&b, [0.5,0.5,2.0], [0.0,0.0,-1.0]), Some(1.0));
        assert_eq!(ray_aabb_intersect(&b, [2.0,0.5,2.0], [0.0,0.0,-1.0]), None);
        let node = Node { bounds: b, ..Default::default() };
        let planes = [[1.0,0.0,0.0,0.0]]; // x >= 0 half-space
        assert!(node_frustum_contain_aabb(&node, &planes));
        assert!(!node_frustum_exclude_aabb(&node, &planes));
        let planes = [[1.0,0.0,0.0,-2.0]];
        assert!(node_frustum_exclude_aabb(&node, &planes));
    }
    #[test]
    fn normals_flat_quad() {
        let (pos, offs, cv) = quad_mesh();
        let fnormals = calc_face_normals(&pos, &offs, &cv);
        assert_eq!(fnormals[0], [0.0,0.0,1.0]);
        let vnormals = calc_vert_normals(&pos, &offs, &cv, &fnormals, true);
        assert!(vnormals.iter().all(|n| *n == [0.0,0.0,1.0]));
    }
    #[test]
    fn mask_and_visibility_flags() {
        let (pos, offs, cv) = quad_mesh();
        let tree = Tree::from_mesh(&pos, &offs, &cv, &[], &[true;4], &[1.0;4]);
        let node = tree.nodes.node(0);
        assert!(node.fully_hidden() && node.fully_masked() && !node.fully_unmasked());
    }
    #[test]
    fn large_mesh_splits() {
        // 3000 disjoint triangles along x: must split past leaf limit.
        let mut pos = Vec::new(); let mut offs = vec![0]; let mut cv = Vec::new();
        for i in 0..3000 {
            let x = i as f32;
            pos.extend([[x,0.0,0.0],[x+0.5,0.0,0.0],[x,0.5,0.0]]);
            cv.extend([3*i, 3*i+1, 3*i+2]);
            offs.push(offs.last().unwrap() + 3);
        }
        let tree = Tree::from_mesh(&pos, &offs, &cv, &[], &[], &[]);
        assert!(tree.nodes_num() > 1);
        let leaves = tree.all_leaf_nodes();
        assert!(leaves.len() >= 2);
        // Every face in exactly one leaf.
        if let Nodes::Mesh(ns) = &tree.nodes {
            let total: usize = leaves.iter()
                .map(|&i| ns[i].face_range.end - ns[i].face_range.start).sum();
            assert_eq!(total, 3000);
        }
    }
}
