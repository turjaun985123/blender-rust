//! PBVH tree over a triangle BMesh: node building/splitting, dyntopo edge
//! split/collapse queues, raycasts and original-coordinate snapshots.
//!
//! Self-contained conversion: BMesh elements are index-addressed records in
//! vectors (dead elements are tombstoned), custom-data layers become plain
//! fields (`node`, `mask`), and the sculpt log is a simple record list.

use std::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap, HashMap};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh_bmesh.cc";
pub const ORIGINAL_LINES: usize = 2414;
pub const STATUS: &str = "written-partial: BMesh custom-data/attribute interpolation reduced to mask+hflag merging; BMLog undo entries recorded as id lists without attribute payloads; mask/bounds refresh of the whole Tree (update_mask_bmesh/update_bounds_bmesh) done inline per node; parallel node building done serially";

pub const LEAF_LIMIT: usize = 400;
pub const DYNTOPO_NODE_NONE: i32 = -1;

// BMesh element header flags (bmesh_class.hh).
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BM_ELEM_SEAM: u8 = 1 << 2;
pub const BM_ELEM_SMOOTH: u8 = 1 << 3;
pub const BM_ELEM_TAG: u8 = 1 << 4;

// PBVH node flags.
pub const NODE_LEAF: u32 = 1 << 0;
pub const NODE_FULLY_HIDDEN: u32 = 1 << 1;
pub const NODE_UPDATE_TOPOLOGY: u32 = 1 << 2;
pub const NODE_TOPOLOGY_UPDATED: u32 = 1 << 3;

// Topology update modes.
pub const PBVH_COLLAPSE: u32 = 1 << 0;
pub const PBVH_SUBDIVIDE: u32 = 1 << 1;

pub type Vec3 = [f32; 3];

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len_sq(a: Vec3) -> f32 {
    dot(a, a)
}
fn normalize(a: Vec3) -> Vec3 {
    let l = len_sq(a).sqrt();
    if l > 0.0 {
        scale(a, 1.0 / l)
    } else {
        [0.0; 3]
    }
}
fn midpoint(a: Vec3, b: Vec3) -> Vec3 {
    scale(add(a, b), 0.5)
}

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}

impl Bounds {
    pub fn negative() -> Self {
        Self {
            min: [f32::MAX; 3],
            max: [f32::MIN; 3],
        }
    }
    pub fn expand(&mut self, p: Vec3) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(p[i]);
            self.max[i] = self.max[i].max(p[i]);
        }
    }
    pub fn merge(self, other: Bounds) -> Bounds {
        let mut out = self;
        out.expand(other.min);
        out.expand(other.max);
        out
    }
    pub fn center(&self) -> Vec3 {
        midpoint(self.min, self.max)
    }
    pub fn is_empty(&self) -> bool {
        self.min[0] > self.max[0]
    }
}

impl Default for Bounds {
    fn default() -> Self {
        Self::negative()
    }
}

/* ------------------------------------------------------------------ */
/* Minimal triangle BMesh                                              */

#[derive(Clone, Debug)]
pub struct BMVert {
    pub co: Vec3,
    pub no: Vec3,
    pub mask: f32,
    pub hflag: u8,
    /// Owning PBVH node (`DYNTOPO_NODE_NONE` when unclaimed).
    pub node: i32,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct BMEdge {
    pub v: [usize; 2],
    pub hflag: u8,
    pub alive: bool,
    /// In an edge queue (upstream `BM_ELEM_TAG` role).
    pub queued: bool,
}

#[derive(Clone, Debug)]
pub struct BMFace {
    pub v: [usize; 3],
    pub no: Vec3,
    pub hflag: u8,
    pub node: i32,
    pub alive: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub edges: Vec<BMEdge>,
    pub faces: Vec<BMFace>,
}

impl BMesh {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn vert_create(&mut self, co: Vec3) -> usize {
        self.verts.push(BMVert {
            co,
            no: [0.0, 0.0, 1.0],
            mask: 0.0,
            hflag: 0,
            node: DYNTOPO_NODE_NONE,
            alive: true,
        });
        self.verts.len() - 1
    }

    pub fn edge_create(&mut self, v1: usize, v2: usize) -> usize {
        if let Some(e) = self.edge_exists(v1, v2) {
            return e;
        }
        self.edges.push(BMEdge {
            v: [v1, v2],
            hflag: BM_ELEM_SMOOTH,
            alive: true,
            queued: false,
        });
        self.edges.len() - 1
    }

    pub fn edge_exists(&self, v1: usize, v2: usize) -> Option<usize> {
        self.edges
            .iter()
            .position(|e| e.alive && ((e.v == [v1, v2]) || (e.v == [v2, v1])))
    }

    pub fn edges_from_tri(&mut self, tri: [usize; 3]) -> [usize; 3] {
        [
            self.edge_create(tri[0], tri[1]),
            self.edge_create(tri[1], tri[2]),
            self.edge_create(tri[2], tri[0]),
        ]
    }

    pub fn face_create(&mut self, tri: [usize; 3], hflag: u8) -> usize {
        self.edges_from_tri(tri);
        let no = self.tri_normal(tri);
        self.faces.push(BMFace {
            v: tri,
            no,
            hflag,
            node: DYNTOPO_NODE_NONE,
            alive: true,
        });
        self.faces.len() - 1
    }

    pub fn face_exists(&self, tri: [usize; 3]) -> Option<usize> {
        self.faces.iter().position(|f| {
            f.alive && tri.iter().all(|v| f.v.contains(v))
        })
    }

    pub fn tri_normal(&self, tri: [usize; 3]) -> Vec3 {
        let (a, b, c) = (
            self.verts[tri[0]].co,
            self.verts[tri[1]].co,
            self.verts[tri[2]].co,
        );
        normalize(cross(sub(b, a), sub(c, a)))
    }

    pub fn faces_of_vert(&self, v: usize) -> Vec<usize> {
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| f.alive && f.v.contains(&v))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn edges_of_vert(&self, v: usize) -> Vec<usize> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive && e.v.contains(&v))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn faces_of_edge(&self, e: usize) -> Vec<usize> {
        let [v1, v2] = self.edges[e].v;
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| f.alive && f.v.contains(&v1) && f.v.contains(&v2))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn vert_face_count(&self, v: usize) -> usize {
        self.faces_of_vert(v).len()
    }

    pub fn edge_face_count(&self, e: usize) -> usize {
        self.faces_of_edge(e).len()
    }

    pub fn edge_is_manifold(&self, e: usize) -> bool {
        self.edge_face_count(e) == 2
    }

    pub fn edge_is_wire(&self, e: usize) -> bool {
        self.edge_face_count(e) == 0
    }

    pub fn edge_length_sq(&self, e: usize) -> f32 {
        let [v1, v2] = self.edges[e].v;
        len_sq(sub(self.verts[v1].co, self.verts[v2].co))
    }

    pub fn face_bounds(&self, f: usize) -> Bounds {
        let mut bounds = Bounds::negative();
        for v in self.faces[f].v {
            bounds.expand(self.verts[v].co);
        }
        bounds
    }

    pub fn face_normal_update(&mut self, f: usize) {
        self.faces[f].no = self.tri_normal(self.faces[f].v);
    }

    pub fn vert_normal_update(&mut self, v: usize) {
        let mut sum = [0.0; 3];
        for f in self.faces_of_vert(v) {
            sum = add(sum, self.faces[f].no);
        }
        let n = normalize(sum);
        if len_sq(n) > 0.0 {
            self.verts[v].no = n;
        }
    }

    pub fn face_kill(&mut self, f: usize) {
        self.faces[f].alive = false;
        self.faces[f].node = DYNTOPO_NODE_NONE;
    }

    pub fn edge_kill(&mut self, e: usize) {
        self.edges[e].alive = false;
        self.edges[e].queued = false;
    }

    pub fn vert_kill(&mut self, v: usize) {
        self.verts[v].alive = false;
        self.verts[v].node = DYNTOPO_NODE_NONE;
    }

    pub fn alive_face_count(&self) -> usize {
        self.faces.iter().filter(|f| f.alive).count()
    }
}

/// Follow a deleted-vertex remap chain; `None` means removed outright.
pub fn bm_vert_hash_lookup_chain(
    deleted_verts: &HashMap<usize, Option<usize>>,
    mut v: usize,
) -> Option<usize> {
    loop {
        match deleted_verts.get(&v) {
            None => return Some(v),
            Some(None) => return None,
            Some(Some(next)) => v = *next,
        }
    }
}

/* ------------------------------------------------------------------ */
/* Sculpt log (record-only)                                            */

#[derive(Clone, Debug, Default)]
pub struct BMLog {
    pub verts_added: Vec<usize>,
    pub verts_removed: Vec<usize>,
    pub faces_added: Vec<usize>,
    pub faces_removed: Vec<usize>,
    /// Original positions captured before modification.
    pub original_positions: HashMap<usize, Vec3>,
}

impl BMLog {
    pub fn vert_added(&mut self, v: usize) {
        self.verts_added.push(v);
    }
    pub fn vert_removed(&mut self, v: usize) {
        self.verts_removed.push(v);
    }
    pub fn face_added(&mut self, f: usize) {
        self.faces_added.push(f);
    }
    pub fn face_removed(&mut self, f: usize) {
        self.faces_removed.push(f);
    }
    pub fn vert_before_modified(&mut self, bm: &BMesh, v: usize) {
        self.original_positions
            .entry(v)
            .or_insert(bm.verts[v].co);
    }
    pub fn find_original_vert_co(&self, v: usize) -> Option<Vec3> {
        self.original_positions.get(&v).copied()
    }
}

/* ------------------------------------------------------------------ */
/* Nodes and tree                                                      */

#[derive(Clone, Debug)]
pub struct BMeshNode {
    pub flag: u32,
    pub parent: i32,
    pub children_offset: Option<usize>,
    pub bounds: Bounds,
    pub bounds_orig: Bounds,
    pub unique_verts: BTreeSet<usize>,
    pub other_verts: BTreeSet<usize>,
    pub faces: BTreeSet<usize>,
    pub orig_positions: Vec<Vec3>,
    pub orig_tris: Vec<[i32; 3]>,
    pub orig_verts: Vec<usize>,
}

impl Default for BMeshNode {
    fn default() -> Self {
        Self {
            flag: 0,
            parent: -1,
            children_offset: None,
            bounds: Bounds::negative(),
            bounds_orig: Bounds::negative(),
            unique_verts: BTreeSet::new(),
            other_verts: BTreeSet::new(),
            faces: BTreeSet::new(),
            orig_positions: Vec::new(),
            orig_tris: Vec::new(),
            orig_verts: Vec::new(),
        }
    }
}

impl BMeshNode {
    pub fn is_leaf(&self) -> bool {
        self.flag & NODE_LEAF != 0
    }
    pub fn drop_orig(&mut self) {
        self.orig_positions.clear();
        self.orig_tris.clear();
        self.orig_verts.clear();
    }
}

#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub nodes: Vec<BMeshNode>,
}

fn node_finalize(bm: &mut BMesh, nodes: &mut [BMeshNode], node_index: usize) {
    let faces: Vec<usize> = nodes[node_index].faces.iter().copied().collect();
    let mut bounds = Bounds::negative();
    let mut has_visible = false;
    for f in faces {
        bm.faces[f].node = node_index as i32;
        if bm.faces[f].hflag & BM_ELEM_HIDDEN == 0 {
            has_visible = true;
        }
        for v in bm.faces[f].v {
            bounds.expand(bm.verts[v].co);
            if nodes[node_index].unique_verts.contains(&v)
                || nodes[node_index].other_verts.contains(&v)
            {
                continue;
            }
            if bm.verts[v].node != DYNTOPO_NODE_NONE {
                nodes[node_index].other_verts.insert(v);
            } else {
                nodes[node_index].unique_verts.insert(v);
                bm.verts[v].node = node_index as i32;
            }
        }
    }
    nodes[node_index].bounds = bounds;
    nodes[node_index].bounds_orig = bounds;
    if has_visible {
        nodes[node_index].flag &= !NODE_FULLY_HIDDEN;
    } else {
        nodes[node_index].flag |= NODE_FULLY_HIDDEN;
    }
}

fn dominant_axis(v: Vec3) -> usize {
    let mut axis = 0;
    for i in 1..3 {
        if v[i].abs() > v[axis].abs() {
            axis = i;
        }
    }
    axis
}

/// Recursively split `node_index` until leaves hold at most `leaf_limit`
/// faces, partitioning by face-centroid midpoint along the widest axis.
fn node_split(
    bm: &mut BMesh,
    nodes: &mut Vec<BMeshNode>,
    node_changed: &mut Vec<bool>,
    face_bounds: &HashMap<usize, Bounds>,
    node_index: usize,
    leaf_limit: usize,
) {
    if nodes[node_index].faces.len() <= leaf_limit {
        node_finalize(bm, nodes, node_index);
        return;
    }
    let mut centroid_bounds = Bounds::negative();
    for &f in &nodes[node_index].faces {
        centroid_bounds.expand(face_bounds[&f].center());
    }
    let axis = dominant_axis(sub(centroid_bounds.max, centroid_bounds.min));
    let mid = (centroid_bounds.min[axis] + centroid_bounds.max[axis]) * 0.5;

    let children = nodes.len();
    nodes[node_index].children_offset = Some(children);
    nodes.resize_with(children + 2, BMeshNode::default);
    node_changed.resize(children + 2, true);
    for child in children..children + 2 {
        nodes[child].flag |= NODE_LEAF;
        nodes[child].parent = node_index as i32;
    }

    let parent_faces: Vec<usize> = nodes[node_index].faces.iter().copied().collect();
    for f in parent_faces {
        let center = face_bounds[&f].center();
        let child = if center[axis] < mid { children } else { children + 1 };
        nodes[child].faces.insert(f);
    }
    // Enforce at least one face per child.
    for (empty, other) in [(children, children + 1), (children + 1, children)] {
        if nodes[empty].faces.is_empty() {
            if let Some(&f) = nodes[other].faces.iter().next() {
                nodes[other].faces.remove(&f);
                nodes[empty].faces.insert(f);
            }
        }
    }

    // Unclaim the parent's verts/faces before recursing.
    let unique: Vec<usize> = nodes[node_index].unique_verts.iter().copied().collect();
    for v in unique {
        bm.verts[v].node = DYNTOPO_NODE_NONE;
    }
    let faces: Vec<usize> = nodes[node_index].faces.iter().copied().collect();
    for f in faces {
        bm.faces[f].node = DYNTOPO_NODE_NONE;
    }
    nodes[node_index].faces.clear();
    nodes[node_index].unique_verts.clear();
    nodes[node_index].other_verts.clear();
    nodes[node_index].flag &= !NODE_LEAF;
    if node_index < node_changed.len() {
        node_changed[node_index] = true;
    }

    node_split(bm, nodes, node_changed, face_bounds, children, leaf_limit);
    node_split(
        bm,
        nodes,
        node_changed,
        face_bounds,
        children + 1,
        leaf_limit,
    );

    let merged = nodes[children].bounds.merge(nodes[children + 1].bounds);
    nodes[node_index].bounds = merged;
    nodes[node_index].bounds_orig = merged;
}

/// Split a leaf that grew past the limit. Returns true when it split.
pub fn node_limit_ensure(
    bm: &mut BMesh,
    nodes: &mut Vec<BMeshNode>,
    node_changed: &mut Vec<bool>,
    node_index: usize,
    leaf_limit: usize,
) -> bool {
    if nodes[node_index].faces.len() <= leaf_limit {
        return false;
    }
    let face_bounds: HashMap<usize, Bounds> = nodes[node_index]
        .faces
        .iter()
        .map(|&f| (f, bm.face_bounds(f)))
        .collect();
    node_split(bm, nodes, node_changed, &face_bounds, node_index, leaf_limit);
    true
}

impl Tree {
    pub fn from_bmesh(bm: &mut BMesh) -> Tree {
        Self::from_bmesh_with_limit(bm, LEAF_LIMIT)
    }

    pub fn from_bmesh_with_limit(bm: &mut BMesh, leaf_limit: usize) -> Tree {
        let mut tree = Tree::default();
        if bm.alive_face_count() == 0 {
            return tree;
        }
        for v in &mut bm.verts {
            v.node = DYNTOPO_NODE_NONE;
        }
        let mut face_bounds = HashMap::new();
        let mut root = BMeshNode {
            flag: NODE_LEAF,
            ..BMeshNode::default()
        };
        for (i, f) in bm.faces.iter_mut().enumerate() {
            if f.alive {
                f.node = DYNTOPO_NODE_NONE;
                root.faces.insert(i);
            }
        }
        for &f in &root.faces {
            face_bounds.insert(f, bm.face_bounds(f));
        }
        tree.nodes.push(root);
        let mut node_changed = vec![true];
        node_split(
            bm,
            &mut tree.nodes,
            &mut node_changed,
            &face_bounds,
            0,
            leaf_limit,
        );
        tree
    }

    pub fn mark_topology_update(node: &mut BMeshNode) {
        node.flag |= NODE_UPDATE_TOPOLOGY;
    }

    /// After a stroke: drop original snapshots and split oversized leaves.
    pub fn after_stroke(&mut self, bm: &mut BMesh) -> Vec<bool> {
        let mut node_changed = vec![false; self.nodes.len()];
        let orig_len = self.nodes.len();
        for i in 0..orig_len {
            if self.nodes[i].is_leaf() {
                self.nodes[i].drop_orig();
                node_limit_ensure(bm, &mut self.nodes, &mut node_changed, i, LEAF_LIMIT);
            }
        }
        node_changed
    }
}

/* ------------------------------------------------------------------ */
/* Vertex/face ownership                                               */

pub fn node_index_from_vert(bm: &BMesh, v: usize) -> i32 {
    debug_assert!(bm.verts[v].node != DYNTOPO_NODE_NONE);
    bm.verts[v].node
}

pub fn node_index_from_face(bm: &BMesh, f: usize) -> i32 {
    debug_assert!(bm.faces[f].node != DYNTOPO_NODE_NONE);
    bm.faces[f].node
}

#[allow(clippy::too_many_arguments)]
pub fn vert_create(
    bm: &mut BMesh,
    nodes: &mut [BMeshNode],
    node_changed: &mut [bool],
    log: &mut BMLog,
    v1: usize,
    v2: usize,
    node_index: usize,
    co: Vec3,
    no: Vec3,
) -> usize {
    let v = bm.vert_create(co);
    bm.verts[v].mask = (bm.verts[v1].mask + bm.verts[v2].mask) * 0.5;
    bm.verts[v].no = no;
    bm.verts[v].node = node_index as i32;
    nodes[node_index].unique_verts.insert(v);
    nodes[node_index].flag |= NODE_TOPOLOGY_UPDATED;
    node_changed[node_index] = true;
    log.vert_added(v);
    v
}

pub fn face_create(
    bm: &mut BMesh,
    nodes: &mut [BMeshNode],
    node_changed: &mut [bool],
    log: &mut BMLog,
    node_index: usize,
    tri: [usize; 3],
    example_face: usize,
) -> Option<usize> {
    if bm.face_exists(tri).is_some() {
        return None;
    }
    let hflag = bm.faces[example_face].hflag;
    let f = bm.face_create(tri, hflag);
    bm.faces[f].node = node_index as i32;
    nodes[node_index].faces.insert(f);
    nodes[node_index].flag |= NODE_TOPOLOGY_UPDATED;
    nodes[node_index].flag &= !NODE_FULLY_HIDDEN;
    node_changed[node_index] = true;
    log.face_added(f);
    Some(f)
}

/// How many faces of `node_index` use `v`, counting at most `count_max`.
pub fn node_vert_use_count_at_most(
    bm: &BMesh,
    node_index: usize,
    v: usize,
    count_max: usize,
) -> usize {
    let mut count = 0;
    for f in bm.faces_of_vert(v) {
        if bm.faces[f].node == node_index as i32 {
            count += 1;
            if count == count_max {
                return count;
            }
        }
    }
    count
}

pub fn vert_other_node_find(bm: &BMesh, v: usize) -> Option<usize> {
    let current = bm.verts[v].node;
    for f in bm.faces_of_vert(v) {
        let f_node = bm.faces[f].node;
        if f_node != current && f_node != DYNTOPO_NODE_NONE {
            return Some(f_node as usize);
        }
    }
    None
}

pub fn vert_ownership_transfer(
    bm: &mut BMesh,
    nodes: &mut [BMeshNode],
    node_changed: &mut [bool],
    new_owner_index: usize,
    v: usize,
) {
    let current = bm.verts[v].node as usize;
    debug_assert!(current != new_owner_index);
    nodes[current].unique_verts.remove(&v);
    nodes[current].flag |= NODE_TOPOLOGY_UPDATED;
    bm.verts[v].node = new_owner_index as i32;
    nodes[new_owner_index].unique_verts.insert(v);
    nodes[new_owner_index].other_verts.remove(&v);
    nodes[new_owner_index].flag |= NODE_TOPOLOGY_UPDATED;
    node_changed[new_owner_index] = true;
}

pub fn vert_remove(
    bm: &mut BMesh,
    nodes: &mut [BMeshNode],
    node_changed: &mut [bool],
    v: usize,
) {
    if bm.verts[v].node != DYNTOPO_NODE_NONE {
        let owner = bm.verts[v].node as usize;
        nodes[owner].unique_verts.remove(&v);
        bm.verts[v].node = DYNTOPO_NODE_NONE;
    }
    let mut prev_node = DYNTOPO_NODE_NONE;
    for f in bm.faces_of_vert(v) {
        let f_node = bm.faces[f].node;
        if f_node != prev_node && f_node != DYNTOPO_NODE_NONE {
            prev_node = f_node;
            let idx = f_node as usize;
            nodes[idx].flag |= NODE_TOPOLOGY_UPDATED;
            node_changed[idx] = true;
            nodes[idx].other_verts.remove(&v);
        }
    }
}

pub fn face_remove(
    bm: &mut BMesh,
    nodes: &mut [BMeshNode],
    node_changed: &mut [bool],
    log: &mut BMLog,
    f: usize,
) {
    let node_index = bm.faces[f].node as usize;
    for v in bm.faces[f].v {
        if node_vert_use_count_at_most(bm, node_index, v, 2) == 1 {
            if nodes[node_index].unique_verts.contains(&v) {
                if let Some(new_node) = vert_other_node_find(bm, v) {
                    vert_ownership_transfer(bm, nodes, node_changed, new_node, v);
                }
            } else {
                nodes[node_index].other_verts.remove(&v);
            }
        }
    }
    nodes[node_index].faces.remove(&f);
    bm.faces[f].node = DYNTOPO_NODE_NONE;
    log.face_removed(f);
    nodes[node_index].flag |= NODE_TOPOLOGY_UPDATED;
    node_changed[node_index] = true;
}

/* ------------------------------------------------------------------ */
/* Edge queue                                                          */

#[derive(Clone, Copy, PartialEq)]
struct Priority(f32);

impl Eq for Priority {}
impl PartialOrd for Priority {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Priority {
    fn cmp(&self, other: &Self) -> Ordering {
        // Min-heap by priority; NaN sorts last.
        match (self.0.is_nan(), other.0.is_nan()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => other.0.partial_cmp(&self.0).unwrap_or(Ordering::Equal),
        }
    }
}

pub struct EdgeQueue {
    heap: BinaryHeap<(Priority, u64, usize, usize)>,
    seq: u64,
    pub center: Vec3,
    pub center_proj: Vec3,
    pub radius_squared: f32,
    pub limit_len_squared: f32,
    pub limit_len: f32,
    pub view_normal: Option<Vec3>,
    pub use_front_face: bool,
    pub use_projected: bool,
}

impl EdgeQueue {
    fn new(
        center: Vec3,
        view_normal: Option<Vec3>,
        radius: f32,
        limit_len: f32,
        use_front_face: bool,
        use_projected: bool,
    ) -> Self {
        let center_proj = match (use_projected, view_normal) {
            (true, Some(n)) => project_plane(center, n),
            _ => center,
        };
        Self {
            heap: BinaryHeap::new(),
            seq: 0,
            center,
            center_proj,
            radius_squared: radius * radius,
            limit_len_squared: limit_len * limit_len,
            limit_len,
            view_normal,
            use_front_face,
            use_projected,
        }
    }

    fn push(&mut self, priority: f32, v1: usize, v2: usize) {
        self.seq += 1;
        self.heap.push((Priority(priority), self.seq, v1, v2));
    }

    fn pop(&mut self) -> Option<(usize, usize)> {
        self.heap.pop().map(|(_, _, v1, v2)| (v1, v2))
    }

    fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    fn tri_in_range(&self, bm: &BMesh, f: usize) -> bool {
        let tri = bm.faces[f].v;
        let positions = [
            bm.verts[tri[0]].co,
            bm.verts[tri[1]].co,
            bm.verts[tri[2]].co,
        ];
        if self.use_projected {
            let n = self.view_normal.expect("projected queue needs view normal");
            let projected = [
                project_plane(positions[0], n),
                project_plane(positions[1], n),
                project_plane(positions[2], n),
            ];
            let closest = closest_on_tri(self.center_proj, projected);
            len_sq(sub(self.center_proj, closest)) <= self.radius_squared
        } else {
            let closest = closest_on_tri(self.center, positions);
            len_sq(sub(self.center, closest)) <= self.radius_squared
        }
    }
}

fn project_plane(p: Vec3, normal: Vec3) -> Vec3 {
    sub(p, scale(normal, dot(p, normal)))
}

/// Closest point on a triangle to `p` (Ericson's region tests).
pub fn closest_on_tri(p: Vec3, tri: [Vec3; 3]) -> Vec3 {
    let (a, b, c) = (tri[0], tri[1], tri[2]);
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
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

pub struct EdgeQueueContext {
    pub queue: EdgeQueue,
    pub has_mask: bool,
}

fn check_mask(bm: &BMesh, v: usize) -> bool {
    bm.verts[v].mask < 1.0
}

fn edge_queue_insert(ctx: &mut EdgeQueueContext, bm: &mut BMesh, e: usize, priority: f32) {
    let [v1, v2] = bm.edges[e].v;
    let mask_ok = !ctx.has_mask || check_mask(bm, v1) || check_mask(bm, v2);
    let hidden = bm.verts[v1].hflag & BM_ELEM_HIDDEN != 0
        || bm.verts[v2].hflag & BM_ELEM_HIDDEN != 0;
    if mask_ok && !hidden && !bm.edges[e].queued {
        bm.edges[e].queued = true;
        ctx.queue.push(priority, v1, v2);
    }
}

pub fn is_boundary_edge(bm: &BMesh, e: usize) -> bool {
    let edge = &bm.edges[e];
    if edge.hflag & BM_ELEM_SEAM != 0 {
        return true;
    }
    if edge.hflag & BM_ELEM_SMOOTH == 0 {
        return true;
    }
    !bm.edge_is_manifold(e)
}

pub fn is_boundary_vert(bm: &BMesh, v: usize) -> bool {
    bm.edges_of_vert(v).iter().any(|&e| is_boundary_edge(bm, e))
}

pub fn is_edge_adjacent_to_boundary(bm: &BMesh, e: usize) -> bool {
    let [v1, v2] = bm.edges[e].v;
    is_boundary_vert(bm, v1) || is_boundary_vert(bm, v2)
}

fn long_edge_queue_priority(bm: &BMesh, e: usize) -> f32 {
    -bm.edge_length_sq(e)
}

fn short_edge_queue_priority(bm: &BMesh, e: usize) -> f32 {
    let mut priority = bm.edge_length_sq(e);
    if is_boundary_edge(bm, e) {
        priority *= 1.5;
    } else if is_edge_adjacent_to_boundary(bm, e) {
        priority *= 1.25;
    }
    priority
}

fn long_edge_queue_edge_add(ctx: &mut EdgeQueueContext, bm: &mut BMesh, e: usize) {
    if !bm.edges[e].queued && bm.edge_length_sq(e) > ctx.queue.limit_len_squared {
        let priority = long_edge_queue_priority(bm, e);
        edge_queue_insert(ctx, bm, e, priority);
    }
}

fn short_edge_queue_edge_add(ctx: &mut EdgeQueueContext, bm: &mut BMesh, e: usize) {
    if !bm.edges[e].queued && bm.edge_length_sq(e) < ctx.queue.limit_len_squared {
        let priority = short_edge_queue_priority(bm, e);
        edge_queue_insert(ctx, bm, e, priority);
    }
}

/// Queue a long edge, then look across its faces for even longer neighbours
/// (with a growing limit, so the walk stays local).
fn long_edge_queue_edge_add_recursive(
    ctx: &mut EdgeQueueContext,
    bm: &mut BMesh,
    e: usize,
    len_sq: f32,
    limit_len: f32,
) {
    if ctx.queue.use_front_face {
        if let Some(n) = ctx.queue.view_normal {
            let faces = bm.faces_of_edge(e);
            if faces.iter().all(|&f| dot(bm.faces[f].no, n) < 0.0) && !faces.is_empty() {
                return;
            }
        }
    }
    if !bm.edges[e].queued {
        let priority = long_edge_queue_priority(bm, e);
        edge_queue_insert(ctx, bm, e, priority);
    }
    const EVEN_EDGELEN_THRESHOLD: f32 = 1.2;
    const EVEN_GENERATION_SCALE: f32 = 1.6;
    let len_sq_cmp = len_sq * EVEN_EDGELEN_THRESHOLD;
    let new_limit_len = limit_len * EVEN_GENERATION_SCALE;
    let new_limit_len_sq = new_limit_len * new_limit_len;
    for f in bm.faces_of_edge(e) {
        let tri = bm.faces[f].v;
        for i in 0..3 {
            let other = bm.edge_exists(tri[i], tri[(i + 1) % 3]).unwrap();
            if other == e {
                continue;
            }
            let other_len_sq = bm.edge_length_sq(other);
            if other_len_sq > len_sq_cmp.max(new_limit_len_sq) {
                long_edge_queue_edge_add_recursive(ctx, bm, other, other_len_sq, new_limit_len);
            }
        }
    }
}

fn long_edge_queue_face_add(ctx: &mut EdgeQueueContext, bm: &mut BMesh, f: usize) {
    if ctx.queue.use_front_face {
        if let Some(n) = ctx.queue.view_normal {
            if dot(bm.faces[f].no, n) < 0.0 {
                return;
            }
        }
    }
    if ctx.queue.tri_in_range(bm, f) {
        let tri = bm.faces[f].v;
        for i in 0..3 {
            let e = bm.edge_exists(tri[i], tri[(i + 1) % 3]).unwrap();
            let len_sq = bm.edge_length_sq(e);
            if len_sq > ctx.queue.limit_len_squared {
                let limit = ctx.queue.limit_len;
                long_edge_queue_edge_add_recursive(ctx, bm, e, len_sq, limit);
            }
        }
    }
}

fn short_edge_queue_face_add(ctx: &mut EdgeQueueContext, bm: &mut BMesh, f: usize) {
    if ctx.queue.use_front_face {
        if let Some(n) = ctx.queue.view_normal {
            if dot(bm.faces[f].no, n) < 0.0 {
                return;
            }
        }
    }
    if ctx.queue.tri_in_range(bm, f) {
        let tri = bm.faces[f].v;
        for i in 0..3 {
            let e = bm.edge_exists(tri[i], tri[(i + 1) % 3]).unwrap();
            short_edge_queue_edge_add(ctx, bm, e);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn edge_queue_create(
    bm: &mut BMesh,
    nodes: &[BMeshNode],
    limit_len: f32,
    center: Vec3,
    view_normal: Option<Vec3>,
    radius: f32,
    use_front_face: bool,
    use_projected: bool,
    long_edges: bool,
) -> EdgeQueueContext {
    debug_assert!(view_normal.is_some() || (!use_front_face && !use_projected));
    let mut ctx = EdgeQueueContext {
        queue: EdgeQueue::new(
            center,
            view_normal,
            radius,
            limit_len,
            use_front_face,
            use_projected,
        ),
        has_mask: true,
    };
    for node in nodes {
        if node.is_leaf()
            && node.flag & NODE_UPDATE_TOPOLOGY != 0
            && node.flag & NODE_FULLY_HIDDEN == 0
        {
            let faces: Vec<usize> = node.faces.iter().copied().collect();
            for f in faces {
                if long_edges {
                    long_edge_queue_face_add(&mut ctx, bm, f);
                } else {
                    short_edge_queue_face_add(&mut ctx, bm, f);
                }
            }
        }
    }
    ctx
}

/* ------------------------------------------------------------------ */
/* Split / collapse                                                    */

fn copy_edge_data(bm: &mut BMesh, dst: usize, src: usize) {
    bm.edges[dst].hflag = bm.edges[src].hflag & !BM_ELEM_TAG;
}

fn merge_edge_data(bm: &mut BMesh, dst: usize, src: usize) {
    bm.edges[dst].hflag |= bm.edges[src].hflag & !(BM_ELEM_TAG | BM_ELEM_SMOOTH);
    if bm.edges[src].hflag & BM_ELEM_SMOOTH == 0 {
        bm.edges[dst].hflag &= !BM_ELEM_SMOOTH;
    }
}

#[allow(clippy::too_many_arguments)]
fn split_edge(
    ctx: &mut EdgeQueueContext,
    bm: &mut BMesh,
    nodes: &mut Vec<BMeshNode>,
    node_changed: &mut Vec<bool>,
    log: &mut BMLog,
    e: usize,
) {
    let [ev1, ev2] = bm.edges[e].v;
    let adjacent_faces = bm.faces_of_edge(e);
    let midpoint_co = midpoint(bm.verts[ev1].co, bm.verts[ev2].co);
    let midpoint_no = normalize(midpoint(bm.verts[ev1].no, bm.verts[ev2].no));
    let mut node_index = bm.verts[ev1].node as usize;
    let v_new = vert_create(
        bm,
        nodes,
        node_changed,
        log,
        ev1,
        ev2,
        node_index,
        midpoint_co,
        midpoint_no,
    );

    for (i, f_adj) in adjacent_faces.into_iter().enumerate() {
        if !bm.faces[f_adj].alive {
            continue;
        }
        let ni = bm.faces[f_adj].node as usize;
        let tri = bm.faces[f_adj].v;
        // Edge endpoints in face winding order, plus the opposite vertex.
        let pos = tri.iter().position(|&v| v == ev1 || v == ev2).unwrap();
        let (v1, v2, v_opp) = if tri[(pos + 1) % 3] == ev1 || tri[(pos + 1) % 3] == ev2 {
            (tri[pos], tri[(pos + 1) % 3], tri[(pos + 2) % 3])
        } else {
            (tri[(pos + 2) % 3], tri[pos], tri[(pos + 1) % 3])
        };
        if ni != node_index && i == 0 {
            vert_ownership_transfer(bm, nodes, node_changed, ni, v_new);
            node_index = ni;
        }
        let first_tri = [v1, v_new, v_opp];
        let first_edges = bm.edges_from_tri(first_tri);
        copy_edge_data(bm, first_edges[0], e);
        if let Some(f_new) = face_create(bm, nodes, node_changed, log, ni, first_tri, f_adj) {
            long_edge_queue_face_add(ctx, bm, f_new);
        }
        let second_tri = [v_new, v2, v_opp];
        let second_edges = bm.edges_from_tri(second_tri);
        copy_edge_data(bm, second_edges[0], e);
        if let Some(f_new) = face_create(bm, nodes, node_changed, log, ni, second_tri, f_adj) {
            long_edge_queue_face_add(ctx, bm, f_new);
        }
        face_remove(bm, nodes, node_changed, log, f_adj);
        bm.face_kill(f_adj);
        if !nodes[ni].unique_verts.contains(&v_new) {
            nodes[ni].other_verts.insert(v_new);
        }
        if bm.edges_of_vert(v_opp).len() > 8 {
            for e2 in bm.edges_of_vert(v_opp) {
                long_edge_queue_edge_add(ctx, bm, e2);
            }
        }
    }
    bm.edge_kill(e);
}

fn subdivide_long_edges(
    ctx: &mut EdgeQueueContext,
    bm: &mut BMesh,
    nodes: &mut Vec<BMeshNode>,
    node_changed: &mut Vec<bool>,
    log: &mut BMLog,
) -> bool {
    let mut any = false;
    while !ctx.queue.is_empty() {
        let (v1, v2) = ctx.queue.pop().unwrap();
        if !bm.verts[v1].alive || !bm.verts[v2].alive {
            continue;
        }
        let Some(e) = bm.edge_exists(v1, v2) else {
            continue;
        };
        bm.edges[e].queued = false;
        if bm.verts[v1].node == DYNTOPO_NODE_NONE || bm.verts[v2].node == DYNTOPO_NODE_NONE {
            continue;
        }
        any = true;
        split_edge(ctx, bm, nodes, node_changed, log, e);
    }
    any
}

fn vert_in_face_adjacent_to_edge(bm: &BMesh, vert: usize, e: usize) -> bool {
    bm.faces_of_edge(e)
        .iter()
        .any(|&f| bm.faces[f].v.contains(&vert))
}

/// Merge flap-face edge flags into the edge that survives a collapse.
fn merge_flap_edge_data(
    bm: &mut BMesh,
    e: usize,
    v_del: usize,
    del_face: usize,
    v_conn: usize,
) {
    let tri = bm.faces[del_face].v;
    let others: Vec<usize> = tri.iter().copied().filter(|&v| v != v_del).collect();
    if others.len() != 2 {
        return;
    }
    let Some(edge_v1_v2) = bm.edge_exists(others[0], others[1]) else {
        return;
    };
    let v2 = if vert_in_face_adjacent_to_edge(bm, others[0], e) {
        others[0]
    } else {
        others[1]
    };
    let v1 = if v2 == others[0] { others[1] } else { others[0] };
    let Some(dst) = bm.edge_exists(v1, v_conn) else {
        return;
    };
    let sources = [
        Some(edge_v1_v2),
        bm.edge_exists(v2, v_conn),
        bm.edge_exists(v1, v_del),
        bm.edge_exists(v2, v_del),
    ];
    for src in sources.into_iter().flatten() {
        if src != dst {
            merge_edge_data(bm, dst, src);
        }
    }
}

fn find_outer_flap_vert(bm: &BMesh, face: usize) -> Option<usize> {
    let mut flap_vert = None;
    for v in bm.faces[face].v {
        if bm.vert_face_count(v) == 1 {
            if flap_vert.is_some() {
                return None;
            }
            flap_vert = Some(v);
        }
    }
    flap_vert
}

fn try_merge_flap_edge_data_before_dissolve(bm: &mut BMesh, face: usize) {
    let Some(v_flap) = find_outer_flap_vert(bm, face) else {
        return;
    };
    let tri = bm.faces[face].v;
    let others: Vec<usize> = tri.iter().copied().filter(|&v| v != v_flap).collect();
    if others.len() != 2 {
        return;
    }
    if let Some(base) = bm.edge_exists(others[0], others[1]) {
        for other in others {
            if let Some(src) = bm.edge_exists(v_flap, other) {
                if src != base {
                    merge_edge_data(bm, base, src);
                }
            }
        }
    }
}

fn merge_face_edge_data(bm: &mut BMesh, new_face: usize, v_del: usize, v_conn: usize) {
    let tri = bm.faces[new_face].v;
    for &other in tri.iter().filter(|&&v| v != v_conn) {
        if let (Some(dst), Some(src)) = (
            bm.edge_exists(v_conn, other),
            bm.edge_exists(v_del, other),
        ) {
            if dst != src {
                merge_edge_data(bm, dst, src);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collapse_edge(
    bm: &mut BMesh,
    nodes: &mut Vec<BMeshNode>,
    node_changed: &mut Vec<bool>,
    log: &mut BMLog,
    e: usize,
    v1: usize,
    v2: usize,
    deleted_verts: &mut HashMap<usize, Option<usize>>,
) {
    let v1_boundary = is_boundary_vert(bm, v1);
    let v2_boundary = is_boundary_vert(bm, v2);
    let (v_del, mut v_conn) = if v1_boundary || v2_boundary {
        if v1_boundary {
            (v2, Some(v1))
        } else {
            (v1, Some(v2))
        }
    } else if bm.verts[v1].mask < bm.verts[v2].mask {
        (v1, Some(v2))
    } else {
        (v2, Some(v1))
    };
    let v_conn_id = v_conn.unwrap();

    vert_remove(bm, nodes, node_changed, v_del);

    // Faces of v_del not touching e get recreated with v_conn; faces that
    // would duplicate an existing face become flaps and are deleted.
    let mut deleted_faces: Vec<usize> = Vec::new();
    let mut flap_faces: BTreeSet<usize> = BTreeSet::new();
    for f in bm.faces_of_vert(v_del) {
        if bm.faces[f].v.contains(&v_conn_id) {
            continue; // around e, handled below
        }
        deleted_faces.push(f);
        let tri = bm.faces[f].v;
        let others: Vec<usize> = tri.iter().copied().filter(|&v| v != v_del).collect();
        if let Some(existing) = bm.face_exists([v_conn_id, others[0], others[1]]) {
            merge_flap_edge_data(bm, e, v_del, f, v_conn_id);
            deleted_faces.push(existing);
            flap_faces.insert(f);
        }
    }

    // Remove faces around e, then the edge itself.
    for f_adj in bm.faces_of_edge(e) {
        face_remove(bm, nodes, node_changed, log, f_adj);
        bm.face_kill(f_adj);
    }
    bm.edge_kill(e);

    // Recreate the surviving faces with v_conn in place of v_del,
    // preserving winding.
    for f in bm.faces_of_vert(v_del) {
        if flap_faces.contains(&f) || !bm.faces[f].alive {
            continue;
        }
        let tri = bm.faces[f].v;
        let pos = tri.iter().position(|&v| v == v_del).unwrap();
        let new_tri = [v_conn_id, tri[(pos + 1) % 3], tri[(pos + 2) % 3]];
        if bm.face_exists(new_tri).is_some() {
            continue;
        }
        let ni = bm.faces[f].node as usize;
        if let Some(new_face) = face_create(bm, nodes, node_changed, log, ni, new_tri, f) {
            merge_face_edge_data(bm, new_face, v_del, v_conn_id);
            if !nodes[ni].unique_verts.contains(&v_conn_id) {
                nodes[ni].other_verts.insert(v_conn_id);
            }
        }
    }

    // Delete the tagged original/flap faces and anything they orphan.
    for f_del in deleted_faces {
        if !bm.faces[f_del].alive {
            continue;
        }
        let tri = bm.faces[f_del].v;
        let edges = [
            bm.edge_exists(tri[0], tri[1]),
            bm.edge_exists(tri[1], tri[2]),
            bm.edge_exists(tri[2], tri[0]),
        ];
        try_merge_flap_edge_data_before_dissolve(bm, f_del);
        face_remove(bm, nodes, node_changed, log, f_del);
        bm.face_kill(f_del);
        for edge in edges.into_iter().flatten() {
            if bm.edges[edge].alive && bm.edge_is_wire(edge) {
                bm.edge_kill(edge);
            }
        }
        for v in tri {
            if v != v_del && bm.verts[v].alive && bm.edges_of_vert(v).is_empty() {
                vert_remove(bm, nodes, node_changed, v);
                log.vert_removed(v);
                if Some(v) == v_conn {
                    v_conn = None;
                }
                deleted_verts.insert(v, None);
                bm.vert_kill(v);
            }
        }
    }

    if let Some(vc) = v_conn {
        if !is_boundary_vert(bm, vc) {
            log.vert_before_modified(bm, vc);
            bm.verts[vc].co = midpoint(bm.verts[vc].co, bm.verts[v_del].co);
            let no = add(bm.verts[vc].no, bm.verts[v_del].no);
            bm.verts[vc].no = normalize(no);
        }
        for f in bm.faces_of_vert(vc) {
            let f_node = bm.faces[f].node;
            if f_node != DYNTOPO_NODE_NONE {
                node_changed[f_node as usize] = true;
            }
        }
    }

    log.vert_removed(v_del);
    deleted_verts.insert(v_del, v_conn);
    bm.vert_kill(v_del);
}

fn collapse_short_edges(
    ctx: &mut EdgeQueueContext,
    min_edge_len: f32,
    bm: &mut BMesh,
    nodes: &mut Vec<BMeshNode>,
    node_changed: &mut Vec<bool>,
    log: &mut BMLog,
) -> bool {
    let min_len_sq = min_edge_len * min_edge_len;
    let mut any = false;
    let mut deleted_verts: HashMap<usize, Option<usize>> = HashMap::new();
    while !ctx.queue.is_empty() {
        let (raw_v1, raw_v2) = ctx.queue.pop().unwrap();
        let (Some(v1), Some(v2)) = (
            bm_vert_hash_lookup_chain(&deleted_verts, raw_v1),
            bm_vert_hash_lookup_chain(&deleted_verts, raw_v2),
        ) else {
            continue;
        };
        if v1 == v2 || !bm.verts[v1].alive || !bm.verts[v2].alive {
            continue;
        }
        let Some(e) = bm.edge_exists(v1, v2) else {
            continue;
        };
        bm.edges[e].queued = false;
        if bm.edge_length_sq(e) >= min_len_sq {
            continue;
        }
        if bm.verts[v1].node == DYNTOPO_NODE_NONE || bm.verts[v2].node == DYNTOPO_NODE_NONE {
            continue;
        }
        any = true;
        collapse_edge(bm, nodes, node_changed, log, e, v1, v2, &mut deleted_verts);
    }
    any
}

/// Dyntopo topology update over nodes flagged `NODE_UPDATE_TOPOLOGY`.
#[allow(clippy::too_many_arguments)]
pub fn bmesh_update_topology(
    bm: &mut BMesh,
    tree: &mut Tree,
    log: &mut BMLog,
    mode: u32,
    min_edge_len: f32,
    max_edge_len: f32,
    center: Vec3,
    view_normal: Option<Vec3>,
    radius: f32,
    use_front_face: bool,
    use_projected: bool,
) -> bool {
    let mut modified = false;
    let mut node_changed = vec![false; tree.nodes.len()];

    if mode & PBVH_COLLAPSE != 0 {
        let mut ctx = edge_queue_create(
            bm,
            &tree.nodes,
            min_edge_len,
            center,
            view_normal,
            radius,
            use_front_face,
            use_projected,
            false,
        );
        modified |= collapse_short_edges(
            &mut ctx,
            min_edge_len,
            bm,
            &mut tree.nodes,
            &mut node_changed,
            log,
        );
    }
    if mode & PBVH_SUBDIVIDE != 0 {
        let mut ctx = edge_queue_create(
            bm,
            &tree.nodes,
            max_edge_len,
            center,
            view_normal,
            radius,
            use_front_face,
            use_projected,
            true,
        );
        modified |= subdivide_long_edges(
            &mut ctx,
            bm,
            &mut tree.nodes,
            &mut node_changed,
            log,
        );
    }

    for node in &mut tree.nodes {
        if node.is_leaf() {
            node.flag &= !NODE_UPDATE_TOPOLOGY;
            if node.flag & NODE_TOPOLOGY_UPDATED != 0 {
                node.flag &= !NODE_TOPOLOGY_UPDATED;
                if !node.orig_tris.is_empty() {
                    node.drop_orig();
                }
            }
        }
    }
    // Refresh bounds of changed leaves.
    for (i, node) in tree.nodes.iter_mut().enumerate() {
        if node.is_leaf() && node_changed.get(i).copied().unwrap_or(false) {
            let mut bounds = Bounds::negative();
            for &f in &node.faces {
                if bm.faces[f].alive {
                    bounds = bounds.merge(bm.face_bounds(f));
                }
            }
            if !bounds.is_empty() {
                node.bounds = bounds;
            }
        }
    }
    modified
}

/* ------------------------------------------------------------------ */
/* Raycasts                                                            */

/// Möller–Trumbore; updates `depth` when the hit is nearer.
pub fn ray_tri_intersection(
    ray_start: Vec3,
    ray_normal: Vec3,
    tri: [Vec3; 3],
    depth: &mut f32,
) -> bool {
    let e1 = sub(tri[1], tri[0]);
    let e2 = sub(tri[2], tri[0]);
    let pvec = cross(ray_normal, e2);
    let det = dot(e1, pvec);
    if det.abs() < 1e-8 {
        return false;
    }
    let inv_det = 1.0 / det;
    let tvec = sub(ray_start, tri[0]);
    let u = dot(tvec, pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let qvec = cross(tvec, e1);
    let v = dot(ray_normal, qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    let t = dot(e2, qvec) * inv_det;
    if t >= 0.0 && t < *depth {
        *depth = t;
        return true;
    }
    false
}

pub struct RaycastHit {
    pub depth: f32,
    pub face_normal: Vec3,
    pub active_vertex: Option<usize>,
}

pub fn node_raycast_bmesh(
    bm: &BMesh,
    node: &BMeshNode,
    ray_start: Vec3,
    ray_normal: Vec3,
    depth: &mut f32,
    use_original: bool,
) -> Option<RaycastHit> {
    let mut hit = None;
    let mut nearest_vertex_co = [0.0; 3];
    if use_original && !node.orig_tris.is_empty() {
        for tri_idx in &node.orig_tris {
            let positions = [
                node.orig_positions[tri_idx[0] as usize],
                node.orig_positions[tri_idx[1] as usize],
                node.orig_positions[tri_idx[2] as usize],
            ];
            if ray_tri_intersection(ray_start, ray_normal, positions, depth) {
                let location = add(ray_start, scale(ray_normal, *depth));
                let mut active = None;
                for (i, pos) in positions.iter().enumerate() {
                    if i == 0
                        || len_sq(sub(location, *pos))
                            < len_sq(sub(location, nearest_vertex_co))
                    {
                        nearest_vertex_co = *pos;
                        active = Some(node.orig_verts[tri_idx[i] as usize]);
                    }
                }
                hit = Some(RaycastHit {
                    depth: *depth,
                    face_normal: normalize(cross(
                        sub(positions[1], positions[0]),
                        sub(positions[2], positions[0]),
                    )),
                    active_vertex: active,
                });
            }
        }
    } else {
        for &f in &node.faces {
            if !bm.faces[f].alive || bm.faces[f].hflag & BM_ELEM_HIDDEN != 0 {
                continue;
            }
            let tri = bm.faces[f].v;
            let positions = [
                bm.verts[tri[0]].co,
                bm.verts[tri[1]].co,
                bm.verts[tri[2]].co,
            ];
            if ray_tri_intersection(ray_start, ray_normal, positions, depth) {
                let location = add(ray_start, scale(ray_normal, *depth));
                let mut active = None;
                for (i, pos) in positions.iter().enumerate() {
                    if i == 0
                        || len_sq(sub(location, *pos))
                            < len_sq(sub(location, nearest_vertex_co))
                    {
                        nearest_vertex_co = *pos;
                        active = Some(tri[i]);
                    }
                }
                hit = Some(RaycastHit {
                    depth: *depth,
                    face_normal: normalize(cross(
                        sub(positions[1], positions[0]),
                        sub(positions[2], positions[0]),
                    )),
                    active_vertex: active,
                });
            }
        }
    }
    hit
}

/// Raycast returning the longest edge of the hit face (dyntopo detail).
pub fn raycast_node_detail_bmesh(
    bm: &BMesh,
    node: &BMeshNode,
    ray_start: Vec3,
    ray_normal: Vec3,
    depth: &mut f32,
) -> Option<f32> {
    if node.flag & NODE_FULLY_HIDDEN != 0 {
        return None;
    }
    let mut hit_face = None;
    for &f in &node.faces {
        if !bm.faces[f].alive || bm.faces[f].hflag & BM_ELEM_HIDDEN != 0 {
            continue;
        }
        let tri = bm.faces[f].v;
        let positions = [
            bm.verts[tri[0]].co,
            bm.verts[tri[1]].co,
            bm.verts[tri[2]].co,
        ];
        if ray_tri_intersection(ray_start, ray_normal, positions, depth) {
            hit_face = Some(f);
        }
    }
    hit_face.map(|f| {
        let tri = bm.faces[f].v;
        let lens = [
            len_sq(sub(bm.verts[tri[0]].co, bm.verts[tri[1]].co)),
            len_sq(sub(bm.verts[tri[1]].co, bm.verts[tri[2]].co)),
            len_sq(sub(bm.verts[tri[2]].co, bm.verts[tri[0]].co)),
        ];
        lens.into_iter().fold(0.0f32, f32::max).sqrt()
    })
}

/// Closest distance between an infinite line and a segment; returns
/// (distance², line parameter).
fn line_segment_closest_sq(origin: Vec3, dir: Vec3, a: Vec3, b: Vec3) -> (f32, f32) {
    let u = dir;
    let v = sub(b, a);
    let w = sub(origin, a);
    let aa = dot(u, u);
    let bb = dot(u, v);
    let cc = dot(v, v);
    let dd = dot(u, w);
    let ee = dot(v, w);
    let denom = aa * cc - bb * bb;
    let (mut s, mut t) = if denom > 1e-12 {
        ((bb * ee - cc * dd) / denom, (aa * ee - bb * dd) / denom)
    } else {
        (0.0, if cc > 0.0 { ee / cc } else { 0.0 })
    };
    if t < 0.0 {
        t = 0.0;
        s = -dd / aa.max(1e-12);
    } else if t > 1.0 {
        t = 1.0;
        s = (bb - dd) / aa.max(1e-12);
    }
    let on_line = add(origin, scale(u, s));
    let on_seg = add(a, scale(v, t));
    (len_sq(sub(on_line, on_seg)), s)
}

/// Nearest approach of a ray to a triangle; updates depth/dist² when closer.
pub fn ray_tri_nearest(
    ray_start: Vec3,
    ray_normal: Vec3,
    tri: [Vec3; 3],
    depth: &mut f32,
    dist_sq: &mut f32,
) -> bool {
    let mut best = (*dist_sq, *depth);
    let mut found = false;
    // Vertices and edges cover the boundary; a direct hit covers interior.
    for i in 0..3 {
        let (d2, t) =
            line_segment_closest_sq(ray_start, ray_normal, tri[i], tri[(i + 1) % 3]);
        if t >= 0.0 && d2 < best.0 {
            best = (d2, t);
            found = true;
        }
    }
    let mut hit_depth = f32::MAX;
    if ray_tri_intersection(ray_start, ray_normal, tri, &mut hit_depth) && 0.0 < best.0 {
        best = (0.0, hit_depth);
        found = true;
    }
    if found {
        *dist_sq = best.0;
        *depth = best.1;
    }
    found
}

pub fn bmesh_node_nearest_to_ray(
    bm: &BMesh,
    node: &BMeshNode,
    ray_start: Vec3,
    ray_normal: Vec3,
    depth: &mut f32,
    dist_sq: &mut f32,
    use_original: bool,
) -> bool {
    let mut hit = false;
    if use_original && !node.orig_tris.is_empty() {
        for tri_idx in &node.orig_tris {
            let positions = [
                node.orig_positions[tri_idx[0] as usize],
                node.orig_positions[tri_idx[1] as usize],
                node.orig_positions[tri_idx[2] as usize],
            ];
            hit |= ray_tri_nearest(ray_start, ray_normal, positions, depth, dist_sq);
        }
    } else {
        for &f in &node.faces {
            if !bm.faces[f].alive || bm.faces[f].hflag & BM_ELEM_HIDDEN != 0 {
                continue;
            }
            let tri = bm.faces[f].v;
            let positions = [
                bm.verts[tri[0]].co,
                bm.verts[tri[1]].co,
                bm.verts[tri[2]].co,
            ];
            hit |= ray_tri_nearest(ray_start, ray_normal, positions, depth, dist_sq);
        }
    }
    hit
}

pub fn bmesh_normals_update(bm: &mut BMesh, tree: &Tree, nodes_to_update: &[usize]) {
    for &i in nodes_to_update {
        let node = &tree.nodes[i];
        let faces: Vec<usize> = node.faces.iter().copied().collect();
        for f in faces {
            if bm.faces[f].alive {
                bm.face_normal_update(f);
            }
        }
        let verts: Vec<usize> = node
            .unique_verts
            .iter()
            .chain(node.other_verts.iter())
            .copied()
            .collect();
        for v in verts {
            if bm.verts[v].alive {
                bm.vert_normal_update(v);
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* Original-coordinate snapshot                                        */

pub fn node_save_orig(
    bm: &BMesh,
    log: Option<&BMLog>,
    node: &mut BMeshNode,
    use_original: bool,
) {
    if !node.orig_tris.is_empty() {
        return;
    }
    let totvert = node.unique_verts.len() + node.other_verts.len();
    node.orig_positions = Vec::with_capacity(totvert);
    node.orig_verts = Vec::with_capacity(totvert);
    let mut vert_map: HashMap<usize, i32> = HashMap::new();
    for &v in node.unique_verts.iter().chain(node.other_verts.iter()) {
        let co = if use_original {
            log.and_then(|l| l.find_original_vert_co(v))
                .unwrap_or(bm.verts[v].co)
        } else {
            bm.verts[v].co
        };
        vert_map.insert(v, node.orig_positions.len() as i32);
        node.orig_positions.push(co);
        node.orig_verts.push(v);
    }
    node.orig_tris = node
        .faces
        .iter()
        .filter(|&&f| bm.faces[f].alive && bm.faces[f].hflag & BM_ELEM_HIDDEN == 0)
        .map(|&f| {
            let tri = bm.faces[f].v;
            [vert_map[&tri[0]], vert_map[&tri[1]], vert_map[&tri[2]]]
        })
        .collect();
}

pub fn node_unique_verts(node: &BMeshNode) -> &BTreeSet<usize> {
    &node.unique_verts
}

pub fn node_other_verts(node: &BMeshNode) -> &BTreeSet<usize> {
    &node.other_verts
}

pub fn node_faces(node: &BMeshNode) -> &BTreeSet<usize> {
    &node.faces
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Grid of triangles in the z=0 plane, `n` quads per side.
    fn grid_bmesh(n: usize, spacing: f32) -> BMesh {
        let mut bm = BMesh::new();
        for y in 0..=n {
            for x in 0..=n {
                bm.vert_create([x as f32 * spacing, y as f32 * spacing, 0.0]);
            }
        }
        let idx = |x: usize, y: usize| y * (n + 1) + x;
        for y in 0..n {
            for x in 0..n {
                bm.face_create([idx(x, y), idx(x + 1, y), idx(x + 1, y + 1)], BM_ELEM_SMOOTH);
                bm.face_create([idx(x, y), idx(x + 1, y + 1), idx(x, y + 1)], BM_ELEM_SMOOTH);
            }
        }
        bm
    }

    #[test]
    fn build_splits_and_owns() {
        let mut bm = grid_bmesh(10, 1.0); // 200 faces
        let tree = Tree::from_bmesh_with_limit(&mut bm, 40);
        let leaves: Vec<&BMeshNode> = tree.nodes.iter().filter(|n| n.is_leaf()).collect();
        assert!(leaves.len() > 1);
        let total_faces: usize = leaves.iter().map(|n| n.faces.len()).sum();
        assert_eq!(total_faces, 200);
        for node in &leaves {
            assert!(node.faces.len() <= 40);
            assert!(!node.bounds.is_empty());
        }
        // Every vert claimed by exactly one leaf as unique.
        let unique_total: usize = leaves.iter().map(|n| n.unique_verts.len()).sum();
        assert_eq!(unique_total, 121);
    }

    #[test]
    fn raycast_and_detail() {
        let mut bm = grid_bmesh(2, 1.0);
        let tree = Tree::from_bmesh(&mut bm);
        let mut depth = f32::MAX;
        let hit = node_raycast_bmesh(
            &bm,
            &tree.nodes[0],
            [0.5, 0.5, 5.0],
            [0.0, 0.0, -1.0],
            &mut depth,
            false,
        )
        .expect("hit");
        assert!((hit.depth - 5.0).abs() < 1e-5);
        assert!(hit.face_normal[2].abs() > 0.99);
        let mut depth = f32::MAX;
        let detail = raycast_node_detail_bmesh(
            &bm,
            &tree.nodes[0],
            [0.5, 0.5, 5.0],
            [0.0, 0.0, -1.0],
            &mut depth,
        )
        .expect("detail");
        assert!((detail - 2.0f32.sqrt()).abs() < 1e-5);
    }

    #[test]
    fn subdivide_long_edges() {
        let mut bm = grid_bmesh(1, 4.0); // 2 faces, edges up to ~5.66
        let mut tree = Tree::from_bmesh(&mut bm);
        Tree::mark_topology_update(&mut tree.nodes[0]);
        let mut log = BMLog::default();
        let modified = bmesh_update_topology(
            &mut bm,
            &mut tree,
            &mut log,
            PBVH_SUBDIVIDE,
            0.0,
            1.0,
            [2.0, 2.0, 0.0],
            None,
            100.0,
            false,
            false,
        );
        assert!(modified);
        assert!(bm.alive_face_count() > 2);
        // No alive face references a dead vertex.
        for f in bm.faces.iter().filter(|f| f.alive) {
            for v in f.v {
                assert!(bm.verts[v].alive);
            }
        }
    }

    #[test]
    fn collapse_short_edges() {
        let mut bm = grid_bmesh(4, 0.1); // tiny edges
        let mut tree = Tree::from_bmesh(&mut bm);
        Tree::mark_topology_update(&mut tree.nodes[0]);
        let faces_before = bm.alive_face_count();
        let mut log = BMLog::default();
        let modified = bmesh_update_topology(
            &mut bm,
            &mut tree,
            &mut log,
            PBVH_COLLAPSE,
            0.2,
            0.0,
            [0.2, 0.2, 0.0],
            None,
            100.0,
            false,
            false,
        );
        assert!(modified);
        assert!(bm.alive_face_count() < faces_before);
        for f in bm.faces.iter().filter(|f| f.alive) {
            assert_ne!(f.v[0], f.v[1]);
            assert_ne!(f.v[1], f.v[2]);
            assert_ne!(f.v[2], f.v[0]);
            for v in f.v {
                assert!(bm.verts[v].alive);
            }
        }
    }

    #[test]
    fn save_orig_snapshot() {
        let mut bm = grid_bmesh(1, 1.0);
        let mut tree = Tree::from_bmesh(&mut bm);
        node_save_orig(&bm, None, &mut tree.nodes[0], false);
        assert_eq!(tree.nodes[0].orig_tris.len(), 2);
        assert_eq!(tree.nodes[0].orig_positions.len(), 4);
        // Second save is a no-op.
        node_save_orig(&bm, None, &mut tree.nodes[0], false);
        assert_eq!(tree.nodes[0].orig_tris.len(), 2);
    }

    #[test]
    fn deleted_vert_chain() {
        let mut map = HashMap::new();
        map.insert(1, Some(2));
        map.insert(2, Some(3));
        map.insert(4, None);
        assert_eq!(bm_vert_hash_lookup_chain(&map, 1), Some(3));
        assert_eq!(bm_vert_hash_lookup_chain(&map, 4), None);
        assert_eq!(bm_vert_hash_lookup_chain(&map, 9), Some(9));
    }
}
