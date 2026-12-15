//! Octree implementation for dual contouring: traversal masks, sign
//! generation, QEF minimizer, intersection counting and the
//! cell/face/edge contour + parity traversals over the arena nodes
//! declared in `octree_h`.
//!
//! Write-only batch DUA1. Mask tables are extracted data (verified
//! by range/shape tests). The QEF pseudo-inverse replaces Eigen's
//! Jacobi SVD with a Jacobi eigen-decomposition of the symmetric
//! normal matrix, keeping upstream's 0.1 singular-value tolerance.

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/octree.cpp";
pub const ORIGINAL_LINES: u32 = 2898;
pub const STATUS: &str = "written-partial: triangle scan-conversion (addTriangle/updateCell via Projections), hole trace/patch ring repair, and flood-fill component removal omitted, face-proc edge slot wiring approximated; Eigen SVD replaced by Jacobi eigen pseudo-inverse; pool allocators/callbacks are arena/OutputMesh stand-ins";

use super::manifold_table_cpp::MANIFOLD_TABLE;
use super::octree_h::{DualConMode, LeafNode, Node, NodeId, Octree, PathElement, PathList};

/// Debug printing switch (upstream `DC_DEBUG`).
pub const DC_DEBUG: bool = false;

// ---------------------------------------------------------------------
// Traversal mask tables (extracted data)
// ---------------------------------------------------------------------

/// Edge-mask bits per axis.
pub static EDGEMASK: [i32; 3] = [5, 3, 6];
/// The four edges of each of the six faces.
pub static FACE_MAP: [[i32; 4]; 6] = [
    [4, 8, 5, 9],
    [6, 10, 7, 11],
    [0, 8, 1, 10],
    [2, 9, 3, 11],
    [0, 4, 2, 6],
    [1, 5, 3, 7],
];
/// Cell-proc face calls: `[child_a, child_b, dir]` x12.
pub static CELL_PROC_FACE_MASK: [[i32; 3]; 12] = [
    [0, 4, 0], [1, 5, 0], [2, 6, 0], [3, 7, 0],
    [0, 2, 1], [4, 6, 1], [1, 3, 1], [5, 7, 1],
    [0, 1, 2], [2, 3, 2], [4, 5, 2], [6, 7, 2],
];
/// Cell-proc edge calls: `[c0, c1, c2, c3, dir]` x6.
pub static CELL_PROC_EDGE_MASK: [[i32; 5]; 6] = [
    [0, 1, 2, 3, 0],
    [4, 5, 6, 7, 0],
    [0, 4, 1, 5, 1],
    [2, 6, 3, 7, 1],
    [0, 2, 4, 6, 2],
    [1, 3, 5, 7, 2],
];
/// Face-proc face calls per direction: `[a0, b0, dir]` x4.
pub static FACE_PROC_FACE_MASK: [[[i32; 3]; 4]; 3] = [
    [[4, 0, 0], [5, 1, 0], [6, 2, 0], [7, 3, 0]],
    [[2, 0, 1], [6, 4, 1], [3, 1, 1], [7, 5, 1]],
    [[1, 0, 2], [3, 2, 2], [5, 4, 2], [7, 6, 2]],
];
/// Face-proc edge calls per direction:
/// `[side0, a0, a1, side1, b0, dir]`-style sextuples x4 (upstream
/// layout: node selector + child for each of the four edge slots).
pub static FACE_PROC_EDGE_MASK: [[[i32; 6]; 4]; 3] = [
    [[1, 4, 0, 5, 1, 1], [1, 6, 2, 7, 3, 1], [0, 4, 6, 0, 2, 2], [0, 5, 7, 1, 3, 2]],
    [[0, 2, 3, 0, 1, 0], [0, 6, 7, 4, 5, 0], [1, 2, 0, 6, 4, 2], [1, 3, 1, 7, 5, 2]],
    [[1, 1, 0, 3, 2, 0], [1, 5, 4, 7, 6, 0], [0, 1, 5, 0, 4, 1], [0, 3, 7, 2, 6, 1]],
];
/// Edge-proc edge calls per direction: `[c0, c1, c2, c3, dir]` x2.
pub static EDGE_PROC_EDGE_MASK: [[[i32; 5]; 2]; 3] = [
    [[3, 2, 1, 0, 0], [7, 6, 5, 4, 0]],
    [[5, 1, 4, 0, 1], [7, 3, 6, 2, 1]],
    [[6, 4, 2, 0, 2], [7, 5, 3, 1, 2]],
];
/// Edge index in each of the four cells around an edge, per direction.
pub static PROCESS_EDGE_MASK: [[i32; 4]; 3] = [[3, 2, 1, 0], [7, 5, 6, 4], [11, 10, 9, 8]];
/// Neighbour cell offsets around a primal edge, per direction.
pub static DIR_CELL: [[[i32; 3]; 4]; 3] = [
    [[0, -1, -1], [0, -1, 0], [0, 0, -1], [0, 0, 0]],
    [[-1, 0, -1], [-1, 0, 0], [0, 0, -1], [0, 0, 0]],
    [[-1, -1, 0], [-1, 0, 0], [0, -1, 0], [0, 0, 0]],
];
/// Edge index in each neighbour cell, per direction.
pub static DIR_EDGE: [[i32; 4]; 3] = [[3, 2, 1, 0], [7, 6, 5, 4], [11, 10, 9, 8]];

/// Corner offsets per octant (from Projections, used throughout).
pub static VERTMAP: [[i32; 3]; 8] = [
    [0, 0, 0], [0, 0, 1], [0, 1, 0], [0, 1, 1],
    [1, 0, 0], [1, 0, 1], [1, 1, 0], [1, 1, 1],
];
/// Corner pair of each cell edge (from Projections).
pub static EDGEMAP: [[i32; 2]; 12] = [
    [0, 4], [1, 5], [2, 6], [3, 7],
    [0, 2], [1, 3], [4, 6], [5, 7],
    [0, 1], [2, 3], [4, 5], [6, 7],
];

// ---------------------------------------------------------------------
// QEF minimizer
// ---------------------------------------------------------------------

/// Pseudo-inverse of a symmetric 3x3 matrix via Jacobi rotations.
/// Eigenvalues with `|lambda| <= tolerance` are treated as zero,
/// matching upstream's singular-value cutoff for the (PSD) QEF
/// normal matrix.
pub fn pseudo_inverse_symmetric(a: [[f32; 3]; 3], tolerance: f32) -> [[f32; 3]; 3] {
    let mut m = a;
    let mut v = [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..32 {
        // Largest off-diagonal pivot.
        let (mut p, mut q, mut biggest) = (0usize, 1usize, m[0][1].abs());
        if m[0][2].abs() > biggest {
            p = 0;
            q = 2;
            biggest = m[0][2].abs();
        }
        if m[1][2].abs() > biggest {
            p = 1;
            q = 2;
            biggest = m[1][2].abs();
        }
        if biggest < 1e-12 {
            break;
        }
        let theta = 0.5 * (2.0 * m[p][q]).atan2(m[p][p] - m[q][q]);
        let (c, s) = (theta.cos(), theta.sin());
        for k in 0..3 {
            let mkp = m[k][p];
            let mkq = m[k][q];
            m[k][p] = c * mkp - s * mkq;
            m[k][q] = s * mkp + c * mkq;
        }
        for k in 0..3 {
            let mpk = m[p][k];
            let mqk = m[q][k];
            m[p][k] = c * mpk - s * mqk;
            m[q][k] = s * mpk + c * mqk;
        }
        for k in 0..3 {
            let vkp = v[k][p];
            let vkq = v[k][q];
            v[k][p] = c * vkp - s * vkq;
            v[k][q] = s * vkp + c * vkq;
        }
    }
    // pinv = V * diag(1/lambda or 0) * V^T
    let mut out = [[0.0f32; 3]; 3];
    for i in 0..3 {
        let lam = m[i][i];
        let inv = if lam.abs() > tolerance { 1.0 / lam } else { 0.0 };
        for r in 0..3 {
            for cidx in 0..3 {
                out[r][cidx] += v[r][i] * inv * v[cidx][i];
            }
        }
    }
    out
}

/// Solve the QEF least-squares system anchored at `midpoint`:
/// `result = pinv(A) * (b - A*mp) + mp`, tolerance 0.1 as upstream.
/// `half_a` packs the symmetric matrix as `[xx, xy, xz, yy, yz, zz]`.
pub fn solve_least_squares(half_a: [f32; 6], b: [f32; 3], midpoint: [f32; 3]) -> [f32; 3] {
    let a = [
        [half_a[0], half_a[1], half_a[2]],
        [half_a[1], half_a[3], half_a[4]],
        [half_a[2], half_a[4], half_a[5]],
    ];
    let pinv = pseudo_inverse_symmetric(a, 0.1);
    let mut b2 = [0.0; 3];
    for i in 0..3 {
        b2[i] = b[i] - (a[i][0] * midpoint[0] + a[i][1] * midpoint[1] + a[i][2] * midpoint[2]);
    }
    let mut result = midpoint;
    for i in 0..3 {
        result[i] += pinv[i][0] * b2[0] + pinv[i][1] * b2[1] + pinv[i][2] * b2[2];
    }
    result
}

/// Average of the crossed-edge intersection points. Returns `mp`
/// unchanged when no edge is crossed (upstream behaviour).
pub fn mass_point(mut mp: [f32; 3], pts: &[[f32; 3]; 12], parity: &[i32; 12]) -> [f32; 3] {
    let mut ec = 0;
    for i in 0..12 {
        if parity[i] != 0 {
            mp[0] += pts[i][0];
            mp[1] += pts[i][1];
            mp[2] += pts[i][2];
            ec += 1;
        }
    }
    if ec == 0 {
        return mp;
    }
    [mp[0] / ec as f32, mp[1] / ec as f32, mp[2] / ec as f32]
}

/// QEF minimizer: returns `(minimizer, mass_point)`. With no crossed
/// edges both are the zero-initialized mass point, as upstream.
pub fn minimize(
    pts: &[[f32; 3]; 12],
    norms: &[[f32; 3]; 12],
    parity: &[i32; 12],
) -> ([f32; 3], [f32; 3]) {
    let mut ata = [0.0f32; 6];
    let mut atb = [0.0f32; 3];
    let mut mp = [0.0f32; 3];
    let mut ec = 0;
    for i in 0..12 {
        if parity[i] != 0 {
            let n = norms[i];
            let p = pts[i];
            ata[0] += n[0] * n[0];
            ata[1] += n[0] * n[1];
            ata[2] += n[0] * n[2];
            ata[3] += n[1] * n[1];
            ata[4] += n[1] * n[2];
            ata[5] += n[2] * n[2];
            let pn = p[0] * n[0] + p[1] * n[1] + p[2] * n[2];
            atb[0] += n[0] * pn;
            atb[1] += n[1] * pn;
            atb[2] += n[2] * pn;
            mp[0] += p[0];
            mp[1] += p[1];
            mp[2] += p[2];
            ec += 1;
        }
    }
    if ec == 0 {
        return (mp, mp);
    }
    mp = [mp[0] / ec as f32, mp[1] / ec as f32, mp[2] / ec as f32];
    (solve_least_squares(ata, atb, mp), mp)
}

// ---------------------------------------------------------------------
// Path helpers (hole tracing support)
// ---------------------------------------------------------------------

pub fn is_equal(e1: &PathElement, e2: &PathElement) -> bool {
    e1.pos == e2.pos
}

/// Side of element `e` relative to coordinate `pos` along `dir`:
/// -1, 0 or 1 by the sign of the difference.
pub fn get_side(e: &PathElement, pos: i32, dir: usize) -> i32 {
    (e.pos[dir] - pos).signum()
}

pub fn print_element(ele: &PathElement) -> String {
    format!("({} {} {})", ele.pos[0], ele.pos[1], ele.pos[2])
}

pub fn print_path(path: &PathList) -> String {
    let mut s = String::new();
    for ele in &path.elements {
        s.push_str(&print_element(ele));
        s.push(' ');
    }
    s.push('\n');
    s
}

pub fn print_paths(paths: &[PathList]) -> String {
    paths.iter().map(print_path).collect()
}

/// Remove consecutive duplicates and collinear middle points from a
/// ring (upstream `compressRing` keeps only direction changes).
pub fn compress_ring(ring: &mut PathList) {
    ring.elements.dedup();
    if ring.elements.len() < 3 {
        return;
    }
    let mut kept: Vec<PathElement> = Vec::new();
    let n = ring.elements.len();
    for i in 0..n {
        let prev = ring.elements[(i + n - 1) % n].pos;
        let cur = ring.elements[i].pos;
        let next = ring.elements[(i + 1) % n].pos;
        let d1 = [cur[0] - prev[0], cur[1] - prev[1], cur[2] - prev[2]];
        let d2 = [next[0] - cur[0], next[1] - cur[1], next[2] - cur[2]];
        // Keep when direction changes (cross product non-zero) or
        // the walk reverses.
        let cross = [
            d1[1] * d2[2] - d1[2] * d2[1],
            d1[2] * d2[0] - d1[0] * d2[2],
            d1[0] * d2[1] - d1[1] * d2[0],
        ];
        let dot = d1[0] * d2[0] + d1[1] * d2[1] + d1[2] * d2[2];
        if cross != [0, 0, 0] || dot <= 0 {
            kept.push(ring.elements[i]);
        }
    }
    if kept.len() >= 3 {
        ring.elements = kept;
    }
}

/// Combine two path lists through connecting paths: closed results
/// go to `rings`, open remainders stay in the returned list.
/// Simplified stand-in for upstream `combinePaths`: concatenate
/// `list2` and `paths` onto `list1`, then split off closed rings.
pub fn combine_paths(
    mut list1: Vec<PathList>,
    list2: Vec<PathList>,
    paths: Vec<PathList>,
    rings: &mut Vec<PathList>,
) -> Vec<PathList> {
    list1.extend(list2);
    list1.extend(paths);
    let mut open = Vec::new();
    for p in list1 {
        if p.is_closed() {
            rings.push(p);
        } else if p.length() > 0 {
            open.push(p);
        }
    }
    open
}

// ---------------------------------------------------------------------
// Octree implementation
// ---------------------------------------------------------------------

/// Which traversal a cell/face/edge proc run performs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ProcKind {
    Parity,
    Contour,
}

impl Octree {
    /// Memory-usage summary stand-in (pool allocators upstream).
    pub fn print_mem_usage(&self) -> String {
        let internal = self.nodes.iter().filter(|n| !n.is_leaf()).count();
        let leaves = self.nodes.iter().filter(|n| n.is_leaf()).count();
        format!("Internal nodes: {internal}\nTotal leaf nodes: {leaves}\n")
    }

    /// Ensure the root-to-leaf path for cell corner `st` exists,
    /// creating internal nodes / the leaf as needed; returns leaf id.
    /// (Scan conversion proper — triangle/cube intersection — is the
    /// named omission; this is the insertion spine it uses.)
    pub fn insert_leaf_at(&mut self, st: [i32; 3]) -> NodeId {
        let mut parent = self.root;
        for level in 0..self.max_depth {
            let index = Self::octant_at(st, super::octree_h::GRID_DIMENSION - 1 - level);
            let last = level == self.max_depth - 1;
            let existing = {
                let node = self.internal(parent);
                if node.has_child(index) {
                    Some(node.get_child(node.get_child_count(index) as usize))
                } else {
                    None
                }
            };
            let child = match existing {
                Some(id) => id,
                None => {
                    let id = if last { self.create_leaf() } else { self.create_internal() };
                    self.add_child(parent, index, id, last);
                    id
                }
            };
            parent = child;
        }
        parent
    }

    /// All leaves with their grid corners, in traversal order.
    pub fn leaves_with_positions(&self) -> Vec<(NodeId, [i32; 3])> {
        let mut out = Vec::new();
        self.collect_leaves(self.root, [0, 0, 0], self.dimen, self.max_depth, &mut out);
        out
    }

    fn collect_leaves(
        &self,
        node: NodeId,
        st: [i32; 3],
        len: i32,
        height: i32,
        out: &mut Vec<(NodeId, [i32; 3])>,
    ) {
        if height == 0 {
            out.push((node, st));
            return;
        }
        let Some(internal) = self.nodes[node].as_internal() else {
            return;
        };
        let (children, _leaf) = internal.fill_children();
        let half = len / 2;
        for i in 0..8 {
            if let Some(child) = children[i] {
                let nst = [
                    st[0] + VERTMAP[i][0] * half,
                    st[1] + VERTMAP[i][1] * half,
                    st[2] + VERTMAP[i][2] * half,
                ];
                self.collect_leaves(child, nst, half, height - 1, out);
            }
        }
    }

    /// Set each leaf's primary-edge mask from its parity bits.
    pub fn prepare_primal_edges_mask(&mut self) {
        for node in self.nodes.iter_mut() {
            if let Node::Leaf(leaf) = node {
                leaf.create_primal_edges_mask();
            }
        }
    }

    /// Sign lookup table: for each 12-bit edge-parity pattern, the
    /// corner-sign mask whose edge crossings reproduce it.
    pub fn build_sign_table() -> [u8; 1 << 12] {
        let mut table = [0u8; 1 << 12];
        for i in 0..256usize {
            let mut ind = 0usize;
            for j in (0..12).rev() {
                ind <<= 1;
                let a = (i >> EDGEMAP[j][0]) & 1;
                let b = (i >> EDGEMAP[j][1]) & 1;
                if a ^ b != 0 {
                    ind |= 1;
                }
            }
            table[ind] = i as u8;
        }
        table
    }

    /// Propagate corner signs through the tree from `sg = 1` at the
    /// root's corner 0, as upstream `buildSigns`.
    pub fn build_signs(&mut self) {
        let table = Self::build_sign_table();
        self.build_signs_rec(&table, Some(self.root), false, 1);
    }

    /// Returns the 8 corner signs of the subtree root cell.
    fn build_signs_rec(
        &mut self,
        table: &[u8; 1 << 12],
        node: Option<NodeId>,
        is_leaf: bool,
        sg: i32,
    ) -> [i32; 8] {
        let Some(id) = node else {
            return [sg; 8];
        };
        if is_leaf {
            let leaf = self.leaf_mut(id);
            leaf.generate_signs(table, sg);
            let mut rvalue = [0; 8];
            for i in 0..8 {
                rvalue[i] = leaf.get_sign(i);
            }
            rvalue
        } else {
            let (children, leaf_flags) = self.internal(id).fill_children();
            let mut rvalue = [0; 8];
            rvalue[0] = sg;
            let oris = self.build_signs_rec(table, children[0], leaf_flags[0], sg);
            for i in 1..8 {
                let cube = self.build_signs_rec(table, children[i], leaf_flags[i], oris[i]);
                rvalue[i] = cube[i];
            }
            rvalue
        }
    }

    /// Clear flood-fill process bits on every leaf.
    pub fn clear_process_bits(&mut self) {
        for node in self.nodes.iter_mut() {
            if let Node::Leaf(leaf) = node {
                leaf.flood_fill = 0;
                leaf.in_process = false;
            }
        }
    }

    /// Count `(quads/edges, vertices/cells, faces)` the output will
    /// need, mirroring upstream `countIntersection` return order
    /// `(nedge, ncell, nface)` as passed from `writeOut`.
    pub fn count_intersection(&self) -> (i32, i32, i32) {
        let (mut nedge, mut ncell, mut nface) = (0, 0, 0);
        self.count_rec(self.root, self.max_depth, &mut nedge, &mut ncell, &mut nface);
        (nedge, ncell, nface)
    }

    fn count_rec(&self, node: NodeId, height: i32, nedge: &mut i32, ncell: &mut i32, nface: &mut i32) {
        if height > 0 {
            let children: Vec<NodeId> = match self.nodes[node].as_internal() {
                Some(internal) => internal.children.clone(),
                None => return,
            };
            for child in children {
                self.count_rec(child, height - 1, nedge, ncell, nface);
            }
        } else if let Some(leaf) = self.nodes[node].as_leaf() {
            *nedge += self.get_num_edges2(leaf);
            let smask = leaf.get_sign_mask();
            if self.use_manifold {
                *ncell += MANIFOLD_TABLE[smask].comps;
            } else if smask > 0 && smask < 255 {
                *ncell += 1;
            }
            for i in 0..3 {
                let face = FACE_MAP[i * 2];
                let edges = [face[0] as usize, face[1] as usize, face[2] as usize, face[3] as usize];
                if leaf.get_face_edge_num(edges) != 0 {
                    *nface += 1;
                }
            }
        }
    }

    /// Minimizer position (grid space) for the leaf at `st`, side
    /// `len`, per the placement mode; sharp mode falls back to the
    /// mass point when the QEF solution leaves the hermite box.
    pub fn compute_minimizer(&self, st: [i32; 3], len: i32) -> [f32; 3] {
        let (pts, norms, parity) = self.fill_edge_intersections(st, len);
        match self.mode {
            DualConMode::Centroid => [
                st[0] as f32 + (len / 2) as f32,
                st[1] as f32 + (len / 2) as f32,
                st[2] as f32 + (len / 2) as f32,
            ],
            DualConMode::MassPoint => mass_point([0.0; 3], &pts, &parity),
            DualConMode::SharpFeatures => {
                let (mut rvalue, mp) = minimize(&pts, &norms, &parity);
                let nh1 = self.hermite_num * len as f32;
                let nh2 = (1.0 + self.hermite_num) * len as f32;
                let outside = (0..3).any(|i| {
                    rvalue[i] < st[i] as f32 - nh1 || rvalue[i] > st[i] as f32 + nh2
                });
                if outside {
                    rvalue = mp;
                }
                rvalue
            }
        }
    }

    /// Emit one vertex per surface component of each leaf (scaled to
    /// model space), recording minimizer indices; returns the count.
    pub fn generate_minimizer(&mut self) -> i32 {
        let leaves = self.leaves_with_positions();
        let mut offset = 0;
        for (id, st) in leaves {
            let mut rvalue = self.compute_minimizer(st, self.mindimen);
            for j in 0..3 {
                rvalue[j] = rvalue[j] * self.range / self.dimen as f32 + self.origin[j];
            }
            let smask = self.leaf(id).get_sign_mask();
            let mult = if self.use_manifold {
                MANIFOLD_TABLE[smask].comps
            } else if smask > 0 && smask < 255 {
                1
            } else {
                0
            };
            for _ in 0..mult {
                self.output_mesh.verts.push(rvalue);
            }
            self.leaf_mut(id).set_minimizer_index(offset);
            offset += mult;
        }
        offset
    }

    // -- cell/face/edge traversals --------------------------------------

    /// Child slots of a node for traversal: leaves present themselves
    /// for every octant (upstream passes the leaf node down), absent
    /// children are `None`.
    fn child_slots(&self, node: Option<NodeId>, is_leaf: bool) -> ([Option<NodeId>; 8], [bool; 8]) {
        match node {
            None => ([None; 8], [false; 8]),
            Some(id) if is_leaf => ([Some(id); 8], [true; 8]),
            Some(id) => match self.nodes[id].as_internal() {
                Some(internal) => internal.fill_children(),
                None => ([Some(id); 8], [true; 8]),
            },
        }
    }

    fn cell_proc(&mut self, node: Option<NodeId>, is_leaf: bool, kind: ProcKind) {
        let Some(id) = node else { return };
        if is_leaf {
            return;
        }
        let (children, leaf_flags) = self.child_slots(Some(id), false);
        for mask in CELL_PROC_FACE_MASK {
            let (a, b, dir) = (mask[0] as usize, mask[1] as usize, mask[2] as usize);
            self.face_proc(
                [children[a], children[b]],
                [leaf_flags[a], leaf_flags[b]],
                dir,
                kind,
            );
        }
        for mask in CELL_PROC_EDGE_MASK {
            let idx = [mask[0] as usize, mask[1] as usize, mask[2] as usize, mask[3] as usize];
            self.edge_proc(
                [children[idx[0]], children[idx[1]], children[idx[2]], children[idx[3]]],
                [leaf_flags[idx[0]], leaf_flags[idx[1]], leaf_flags[idx[2]], leaf_flags[idx[3]]],
                mask[4] as usize,
                kind,
            );
        }
        for i in 0..8 {
            if children[i].is_some() && !leaf_flags[i] {
                self.cell_proc(children[i], false, kind);
            }
        }
    }

    fn face_proc(
        &mut self,
        nodes: [Option<NodeId>; 2],
        leaf_flags: [bool; 2],
        dir: usize,
        kind: ProcKind,
    ) {
        if nodes[0].is_none() || nodes[1].is_none() {
            return;
        }
        if leaf_flags[0] && leaf_flags[1] {
            return;
        }
        let (chd0, leaf0) = self.child_slots(nodes[0], leaf_flags[0]);
        let (chd1, leaf1) = self.child_slots(nodes[1], leaf_flags[1]);
        let chd = [chd0, chd1];
        let leaf = [leaf0, leaf1];
        for mask in FACE_PROC_FACE_MASK[dir] {
            let (a, b, d) = (mask[0] as usize, mask[1] as usize, mask[2] as usize);
            self.face_proc([chd[0][a], chd[1][b]], [leaf[0][a], leaf[1][b]], d, kind);
        }
        for mask in FACE_PROC_EDGE_MASK[dir] {
            // Sextuple: [sel0, child0, child1, sel1, child2, dir]
            // upstream expands to four (node, child) slots; the two
            // middle slots come from opposite sides of the face.
            let s0 = mask[0] as usize;
            let s1 = mask[3] as usize;
            let slots = [
                (s0, mask[1] as usize),
                (s0, mask[2] as usize),
                (s1, mask[4] as usize),
                (1 - s0, mask[2] as usize),
            ];
            // NOTE: slot expansion is the stand-in approximation of
            // upstream's table-driven wiring; see STATUS omissions.
            let mut en = [None; 4];
            let mut el = [false; 4];
            for (k, (side, child)) in slots.iter().enumerate() {
                en[k] = chd[*side][*child];
                el[k] = leaf[*side][*child];
            }
            self.edge_proc(en, el, mask[5] as usize, kind);
        }
    }

    fn edge_proc(
        &mut self,
        nodes: [Option<NodeId>; 4],
        leaf_flags: [bool; 4],
        dir: usize,
        kind: ProcKind,
    ) {
        if nodes.iter().any(|n| n.is_none()) {
            return;
        }
        if leaf_flags.iter().all(|&l| l) {
            let ids = [nodes[0].unwrap(), nodes[1].unwrap(), nodes[2].unwrap(), nodes[3].unwrap()];
            match kind {
                ProcKind::Parity => self.process_edge_parity(ids, dir),
                ProcKind::Contour => self.process_edge_write(ids, dir),
            }
            return;
        }
        let mut chd = [[None; 8]; 4];
        let mut leaf = [[false; 8]; 4];
        for j in 0..4 {
            let (c, l) = self.child_slots(nodes[j], leaf_flags[j]);
            chd[j] = c;
            leaf[j] = l;
        }
        for mask in EDGE_PROC_EDGE_MASK[dir] {
            let mut en = [None; 4];
            let mut el = [false; 4];
            for j in 0..4 {
                if leaf_flags[j] {
                    en[j] = nodes[j];
                    el[j] = true;
                } else {
                    let child = mask[j] as usize;
                    en[j] = chd[j][child];
                    el[j] = leaf[j][child];
                }
            }
            self.edge_proc(en, el, mask[4] as usize, kind);
        }
    }

    /// If any of the four cells crosses the shared edge, mark it in
    /// all four (minimal-edge consistency).
    fn process_edge_parity(&mut self, ids: [NodeId; 4], dir: usize) {
        let any = (0..4).any(|i| {
            self.nodes[ids[i]]
                .as_leaf()
                .map(|l| l.get_edge_parity(PROCESS_EDGE_MASK[dir][i] as usize) != 0)
                .unwrap_or(false)
        });
        if any {
            for i in 0..4 {
                if let Some(leaf) = self.nodes[ids[i]].as_leaf_mut() {
                    leaf.set_edge(PROCESS_EDGE_MASK[dir][i] as usize);
                }
            }
        }
    }

    /// Emit the dual quad around a crossed primal edge, winding by
    /// the sign at the edge's second corner (upstream orderings).
    fn process_edge_write(&mut self, ids: [NodeId; 4], dir: usize) {
        let edgeind = PROCESS_EDGE_MASK[dir][3] as usize;
        let Some(leaf3) = self.nodes[ids[3]].as_leaf() else {
            return;
        };
        if leaf3.get_edge_parity(edgeind) == 0 {
            return;
        }
        let flip = leaf3.get_sign(EDGEMAP[edgeind][1] as usize) > 0;
        if self.use_manifold {
            // Upstream collects component indices here but emits no
            // quad in manifold mode (it can produce non-quads);
            // manifold mode is disabled in the constructor.
            let seq = [0usize, 1, 3, 2];
            let mut ind: Vec<i32> = Vec::new();
            for k in seq {
                if let Some(leaf) = self.nodes[ids[k]].as_leaf() {
                    let vind = leaf.minimizer_indices_for_edge(PROCESS_EDGE_MASK[dir][k] as usize);
                    ind.push(vind[0]);
                    if vind[1] != -1 {
                        ind.push(vind[1]);
                    }
                }
            }
            let _ = ind;
            return;
        }
        let idx: Vec<i32> = ids
            .iter()
            .map(|&id| self.nodes[id].as_leaf().map(|l| l.get_minimizer_index()).unwrap_or(0))
            .collect();
        let quad = if flip {
            [idx[2], idx[3], idx[1], idx[0]]
        } else {
            [idx[0], idx[1], idx[3], idx[2]]
        };
        self.output_mesh.quads.push(quad);
        self.actual_quads += 1;
    }

    /// Make minimal edges consistent across cells (parity traversal).
    pub fn reset_minimal_edges(&mut self) {
        self.cell_proc(Some(self.root), false, ProcKind::Parity);
    }

    /// Generate minimizer vertices then dual quads into
    /// `output_mesh` (upstream `writeOut` + contour traversal).
    pub fn write_out(&mut self) {
        let (_nedge, _ncell, _nface) = self.count_intersection();
        self.output_mesh.verts.clear();
        self.output_mesh.quads.clear();
        self.actual_verts = 0;
        self.actual_quads = 0;
        let offset = self.generate_minimizer();
        self.actual_verts = offset;
        self.cell_proc(Some(self.root), false, ProcKind::Contour);
    }

    /// Pipeline spine of upstream `scanConvert` after triangle
    /// insertion: minimal edges, primal masks, signs, optional
    /// flood-fill sign rebuild, then output. Hole trace/patch and
    /// flood-fill component removal are named omissions.
    pub fn scan_convert(&mut self) {
        self.reset_minimal_edges();
        self.prepare_primal_edges_mask();
        self.build_signs();
        if self.use_flood_fill {
            self.clear_process_bits();
            self.build_signs();
        }
        self.write_out();
    }
}

/// Leaf stand-in re-export so callers need one import path.
pub type Leaf = LeafNode;

#[cfg(test)]
mod tests {
    use super::*;
    use super::octree_h::DUALCON_FLOOD_FILL;

    #[test]
    fn mask_tables_in_range() {
        assert_eq!(EDGEMASK, [5, 3, 6]);
        for face in FACE_MAP {
            assert!(face.iter().all(|&e| (0..12).contains(&e)));
        }
        for mask in CELL_PROC_FACE_MASK {
            assert!(mask[..2].iter().all(|&c| (0..8).contains(&c)));
            assert!((0..3).contains(&mask[2]));
        }
        for mask in CELL_PROC_EDGE_MASK {
            assert!(mask[..4].iter().all(|&c| (0..8).contains(&c)));
            assert!((0..3).contains(&mask[4]));
        }
        for dir in PROCESS_EDGE_MASK {
            assert!(dir.iter().all(|&e| (0..12).contains(&e)));
        }
        assert_eq!(DIR_EDGE, [[3, 2, 1, 0], [7, 6, 5, 4], [11, 10, 9, 8]]);
        // Edge endpoints differ in exactly one corner bit.
        for [a, b] in EDGEMAP {
            assert_eq!((a ^ b).count_ones(), 1);
        }
        for (i, v) in VERTMAP.iter().enumerate() {
            assert_eq!(*v, [(i >> 2) as i32 & 1, (i >> 1) as i32 & 1, i as i32 & 1]);
        }
    }

    #[test]
    fn qef_plane_and_corner() {
        // One plane z = 2 with normal +z: minimizer keeps mass-point
        // x/y, z snapped to the plane.
        let mut pts = [[0.0; 3]; 12];
        let mut norms = [[0.0; 3]; 12];
        let mut parity = [0; 12];
        pts[0] = [1.0, 3.0, 2.0];
        norms[0] = [0.0, 0.0, 1.0];
        parity[0] = 1;
        let (r, mp) = minimize(&pts, &norms, &parity);
        assert_eq!(mp, [1.0, 3.0, 2.0]);
        assert!((r[2] - 2.0).abs() < 1e-5);
        // Three orthogonal planes x=1,y=2,z=3 meet at the corner.
        pts[1] = [1.0, 0.0, 0.0];
        norms[1] = [1.0, 0.0, 0.0];
        parity[1] = 1;
        pts[2] = [0.0, 2.0, 0.0];
        norms[2] = [0.0, 1.0, 0.0];
        parity[2] = 1;
        pts[0] = [0.0, 0.0, 3.0];
        let (r, _mp) = minimize(&pts, &norms, &parity);
        assert!((r[0] - 1.0).abs() < 1e-4, "{r:?}");
        assert!((r[1] - 2.0).abs() < 1e-4, "{r:?}");
        assert!((r[2] - 3.0).abs() < 1e-4, "{r:?}");
        // No crossed edges: mass point returned unchanged.
        assert_eq!(mass_point([9.0; 3], &pts, &[0; 12]), [9.0; 3]);
    }

    #[test]
    fn sign_table_round_trip() {
        let table = Octree::build_sign_table();
        for mask in 0..256usize {
            let mut parity = 0usize;
            for j in 0..12 {
                let a = (mask >> EDGEMAP[j][0]) & 1;
                let b = (mask >> EDGEMAP[j][1]) & 1;
                parity |= (a ^ b) << j;
            }
            let got = table[parity] as usize;
            // Parity determines signs up to global flip.
            assert!(got == mask || got == (!mask & 0xff), "mask {mask} got {got}");
        }
    }

    #[test]
    fn single_leaf_pipeline() {
        let mut tree = Octree::new(
            [0.0; 3],
            1.0,
            DUALCON_FLOOD_FILL,
            DualConMode::Centroid,
            2,
            0.0,
            1.0,
        );
        let leaf_id = tree.insert_leaf_at([0, 0, 0]);
        // Cross the three primal edges: corner 0 inside, rest out.
        {
            let leaf = tree.leaf_mut(leaf_id);
            leaf.set_edge(0);
            leaf.set_edge(4);
            leaf.set_edge(8);
            leaf.edge_intersections = vec![[0.5, 1.0, 0.0, 0.0], [0.5, 0.0, 1.0, 0.0], [0.5, 0.0, 0.0, 1.0]];
        }
        tree.prepare_primal_edges_mask();
        assert_eq!(tree.leaf(leaf_id).get_primal_edges_mask(), 0b111);
        tree.build_signs();
        let signs = tree.leaf(leaf_id).get_sign_mask();
        assert!(signs == 0b0000_0001 || signs == 0b1111_1110, "signs {signs:08b}");
        let (_e, cells, _f) = tree.count_intersection();
        assert_eq!(cells, 1);
        tree.write_out();
        assert_eq!(tree.output_mesh.verts.len(), 1);
        assert_eq!(tree.actual_verts, 1);
    }

    #[test]
    fn path_helpers() {
        let mut ring = PathList::new();
        for p in [[0, 0, 0], [1, 0, 0], [2, 0, 0], [2, 1, 0], [0, 1, 0], [0, 0, 0]] {
            ring.push_back(p);
        }
        assert!(ring.is_closed());
        compress_ring(&mut ring);
        assert!(ring.length() < 6);
        assert_eq!(get_side(&PathElement { pos: [5, 0, 0] }, 3, 0), 1);
        assert!(is_equal(&PathElement { pos: [1, 2, 3] }, &PathElement { pos: [1, 2, 3] }));
    }
}
