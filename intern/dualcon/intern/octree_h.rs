//! Octree declarations for dual contouring: node types, path lists and
//! the `Octree` state plus its inline operators (sign/edge-parity
//! accessors, leaf location, child insertion, edge-intersection fill).
//!
//! Conversion notes (write-only batch DUA1): upstream stores nodes in
//! size-classed pool allocators with flexible-array children and raw
//! pointers. Here nodes live in one arena (`Vec<Node>`) addressed by
//! `NodeId`, children are compact and octant-ordered, and a leaf's
//! variable-length intersection array is a `Vec` of
//! `[offset, nx, ny, nz]` records. Bit meanings, octant numbering
//! (`x` = bit 2, `y` = bit 1, `z` = bit 0) and table semantics match
//! the original; constants are verified in the tests below.

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/octree.h";
pub const ORIGINAL_LINES: u32 = 1390;
pub const STATUS: &str = "written-partial: pool-allocator/flexible-array layout replaced by arena stand-ins; ModelReader/Cubes/output-callback types are stand-ins (bodies in octree_cpp); MEM alloc funcs omitted";

/// Floats per primary-edge intersection: offset + normal xyz.
pub const EDGE_FLOATS: usize = 4;
/// Grid resolution exponent (Projections.h upstream): the root cell
/// spans `1 << GRID_DIMENSION` integer units per axis.
pub const GRID_DIMENSION: i32 = 20;

/// Vertex placement mode (stand-in for `DualConMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DualConMode {
    Centroid,
    MassPoint,
    SharpFeatures,
}

/// Flag bits (stand-in for `DualConFlags`).
pub const DUALCON_FLOOD_FILL: u32 = 1;

/// Arena handle for a node.
pub type NodeId = usize;

// Internal-node child tables (built once upstream in `buildTable`).

const fn build_num_children() -> [i32; 256] {
    let mut t = [0; 256];
    let mut i = 0;
    while i < 256 {
        t[i] = (i as u32).count_ones() as i32;
        i += 1;
    }
    t
}

/// `childrenCountTable[mask][j]` = compact slot of octant `j`: the
/// number of present children with octant index below `j`.
const fn build_children_count() -> [[i32; 8]; 256] {
    let mut t = [[0; 8]; 256];
    let mut i = 0;
    while i < 256 {
        let mut count = 0;
        let mut j = 0;
        while j < 8 {
            t[i][j] = count;
            count += ((i >> j) & 1) as i32;
            j += 1;
        }
        i += 1;
    }
    t
}

/// `childrenIndexTable[mask][slot]` = octant stored at compact `slot`.
const fn build_children_index() -> [[i32; 8]; 256] {
    let mut t = [[0; 8]; 256];
    let mut i = 0;
    while i < 256 {
        let mut count = 0;
        let mut j = 0;
        while j < 8 {
            t[i][count] = j as i32;
            count += ((i >> j) & 1) as usize;
            j += 1;
        }
        i += 1;
    }
    t
}

pub static NUM_CHILDREN_TABLE: [i32; 256] = build_num_children();
pub static CHILDREN_COUNT_TABLE: [[i32; 8]; 256] = build_children_count();
pub static CHILDREN_INDEX_TABLE: [[i32; 8]; 256] = build_children_index();

/// Internal octree node: two octant bitfields plus compact children.
#[derive(Clone, Debug, Default)]
pub struct InternalNode {
    /// Bit N set when child octant N exists.
    pub has_child_bitfield: u8,
    /// Bit N set when child octant N is a leaf.
    pub child_is_leaf_bitfield: u8,
    /// Present children only, in increasing octant order.
    pub children: Vec<NodeId>,
}

impl InternalNode {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_child_leaf(&self, index: usize) -> bool {
        (self.child_is_leaf_bitfield >> index) & 1 != 0
    }
    pub fn has_child(&self, index: usize) -> bool {
        (self.has_child_bitfield >> index) & 1 != 0
    }
    /// Child at compact slot `count` (not octant index).
    pub fn get_child(&self, count: usize) -> NodeId {
        self.children[count]
    }
    pub fn get_num_children(&self) -> i32 {
        NUM_CHILDREN_TABLE[self.has_child_bitfield as usize]
    }
    /// Compact slot that octant `index` occupies (or would occupy).
    pub fn get_child_count(&self, index: usize) -> i32 {
        CHILDREN_COUNT_TABLE[self.has_child_bitfield as usize][index]
    }
    /// Octant index of the child at compact slot `count`.
    pub fn get_child_index(&self, count: usize) -> i32 {
        CHILDREN_INDEX_TABLE[self.has_child_bitfield as usize][count]
    }
    /// Expand to per-octant `(children, is_leaf)` arrays.
    pub fn fill_children(&self) -> ([Option<NodeId>; 8], [bool; 8]) {
        let mut children = [None; 8];
        let mut leaf = [false; 8];
        let mut count = 0;
        for i in 0..8 {
            if self.has_child(i) {
                children[i] = Some(self.get_child(count));
                leaf[i] = self.is_child_leaf(i);
                count += 1;
            }
        }
        (children, leaf)
    }
    pub fn set_child(&mut self, count: usize, child: NodeId) {
        self.children[count] = child;
    }
    /// Record `child` (already at compact slot `count`) as the
    /// internal child for octant `index`.
    pub fn set_internal_child(&mut self, index: usize, count: usize, child: NodeId) {
        self.set_child(count, child);
        self.has_child_bitfield |= 1 << index;
        self.child_is_leaf_bitfield &= !(1 << index);
    }
    pub fn set_leaf_child(&mut self, index: usize, count: usize, child: NodeId) {
        self.set_child(count, child);
        self.has_child_bitfield |= 1 << index;
        self.child_is_leaf_bitfield |= 1 << index;
    }
}

/// Leaf cell. Bit layout mirrors the original: 12 edge-parity bits,
/// 3 primary-edge-intersection bits, an in-process bit, 8 corner
/// signs, minimizer/flood-fill state and intersection records.
#[derive(Clone, Debug, Default)]
pub struct LeafNode {
    /// Bit per cell edge: set when the surface crosses that edge.
    pub edge_parity: u16,
    /// Bit per axis: a primary-edge intersection is stored.
    pub primary_edge_intersections: u8,
    /// Flood-fill in-process marker.
    pub in_process: bool,
    /// Bit per corner: inside/outside sign.
    pub signs: u8,
    pub minimizer_index: i32,
    /// Per-edge flood-fill process bits.
    pub flood_fill: u16,
    /// One `[offset, nx, ny, nz]` per stored primary edge, axis order.
    pub edge_intersections: Vec<[f32; EDGE_FLOATS]>,
}

impl LeafNode {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn get_sign(&self, index: usize) -> i32 {
        ((self.signs >> index) & 1) as i32
    }
    pub fn set_sign(&mut self, index: usize) {
        self.signs |= 1 << index;
    }
    pub fn set_sign_value(&mut self, index: usize, sign: i32) {
        self.signs &= !(1 << index);
        self.signs |= ((sign & 1) as u8) << index;
    }
    pub fn get_sign_mask(&self) -> usize {
        self.signs as usize
    }
    pub fn set_in_process(&mut self, eind: usize) {
        debug_assert!(eind <= 11);
        self.flood_fill |= 1 << eind;
    }
    pub fn set_out_process(&mut self, eind: usize) {
        debug_assert!(eind <= 11);
        self.flood_fill &= !(1 << eind);
    }
    pub fn is_in_process(&self, eind: usize) -> i32 {
        debug_assert!(eind <= 11);
        ((self.flood_fill >> eind) & 1) as i32
    }
    /// Derive corner signs from edge parity via a 4096-entry table,
    /// flipping all signs when corner 0 disagrees with `start`.
    pub fn generate_signs(&mut self, table: &[u8], start: i32) {
        self.signs = table[self.edge_parity as usize & 0xfff];
        if (start ^ self.signs as i32) & 1 != 0 {
            self.signs = !self.signs;
        }
    }
    pub fn get_edge_parity(&self, index: usize) -> i32 {
        debug_assert!(index <= 11);
        ((self.edge_parity >> index) & 1) as i32
    }
    /// Odd/even crossed-edge count on a face (see `FACE_MAP`).
    pub fn get_face_parity(&self, face_edges: [usize; 4]) -> i32 {
        self.get_face_edge_num(face_edges) & 1
    }
    pub fn get_face_edge_num(&self, face_edges: [usize; 4]) -> i32 {
        face_edges.iter().map(|&e| self.get_edge_parity(e)).sum()
    }
    pub fn flip_edge(&mut self, index: usize) {
        debug_assert!(index <= 11);
        self.edge_parity ^= 1 << index;
    }
    pub fn set_edge(&mut self, index: usize) {
        debug_assert!(index <= 11);
        self.edge_parity |= 1 << index;
    }
    pub fn reset_edge(&mut self, index: usize) {
        debug_assert!(index <= 11);
        self.edge_parity &= !(1 << index);
    }
    /// Primary-edge mask implied by parity bits 0, 4 and 8.
    pub fn primal_edges_mask_from_parity(&self) -> i32 {
        (((self.edge_parity & 0x001) >> 0)
            | ((self.edge_parity & 0x010) >> 3)
            | ((self.edge_parity & 0x100) >> 6)) as i32
    }
    pub fn create_primal_edges_mask(&mut self) {
        self.primary_edge_intersections = self.primal_edges_mask_from_parity() as u8;
    }
    pub fn set_stored_edges_parity(&mut self, pindex: usize) {
        debug_assert!(pindex <= 2);
        self.primary_edge_intersections |= 1 << pindex;
    }
    pub fn get_stored_edges_parity(&self, pindex: usize) -> i32 {
        debug_assert!(pindex <= 2);
        ((self.primary_edge_intersections >> pindex) & 1) as i32
    }
    pub fn get_primal_edges_mask(&self) -> i32 {
        self.primary_edge_intersections as i32
    }
    pub fn num_stored_edges(&self) -> i32 {
        self.primary_edge_intersections.count_ones() as i32
    }
    /// Compact slot of primary edge `index`: stored axes below it.
    /// Matches `edgeCountTable` upstream.
    pub fn get_edge_count(&self, index: usize) -> i32 {
        let mask = self.primary_edge_intersections as i32;
        (0..index).map(|j| (mask >> j) & 1).sum()
    }
    pub fn set_edge_offset(&mut self, pt: f32, count: usize) {
        self.edge_intersections[count] = [pt, 0.0, 0.0, 0.0];
    }
    pub fn get_edge_offset(&self, count: usize) -> f32 {
        self.edge_intersections[count][0]
    }
    pub fn set_edge_offset_normal(&mut self, pt: f32, a: f32, b: f32, c: f32, count: usize) {
        self.edge_intersections[count] = [pt, a, b, c];
    }
    /// Returns `(offset, normal)`.
    pub fn get_edge_offset_normal(&self, count: usize) -> (f32, [f32; 3]) {
        let r = self.edge_intersections[count];
        (r[0], [r[1], r[2], r[3]])
    }
    pub fn set_edge_offsets_normals(&mut self, pt: &[f32], a: &[f32], b: &[f32], c: &[f32], len: usize) {
        self.edge_intersections.resize(len, [0.0; EDGE_FLOATS]);
        for i in 0..len {
            self.edge_intersections[i] = [pt[i], a[i], b[i], c[i]];
        }
    }
    pub fn set_minimizer_index(&mut self, index: i32) {
        self.minimizer_index = index;
    }
    pub fn get_minimizer_index(&self) -> i32 {
        self.minimizer_index
    }
    /// Minimizer vertex for cell edge `eind` via the manifold table:
    /// `minimizer_index + component - 1`; `None` if uncrossed
    /// (upstream asserts the component is non-zero).
    pub fn minimizer_index_for_edge(&self, eind: usize) -> Option<i32> {
        let add = super::manifold_table_cpp::MANIFOLD_TABLE[self.get_sign_mask()].pairs[eind][0];
        if add == 0 {
            None
        } else {
            Some(self.minimizer_index + add - 1)
        }
    }
    /// Both component vertices for `eind`; second is `-1` when the
    /// edge belongs to a single component.
    pub fn minimizer_indices_for_edge(&self, eind: usize) -> [i32; 2] {
        let add = super::manifold_table_cpp::MANIFOLD_TABLE[self.get_sign_mask()].pairs[eind];
        [
            self.minimizer_index + add[0] - 1,
            if add[0] == add[1] { -1 } else { self.minimizer_index + add[1] - 1 },
        ]
    }
    /// Flip edge parity; when a primary edge (0, 4, 8) becomes
    /// crossed with no stored record, insert one with offset `alpha`
    /// at its axis-ordered slot (upstream reallocates the leaf from
    /// a bigger size class; here the `Vec` grows).
    pub fn flip_edge_with_alpha(&mut self, index: usize, alpha: f32) {
        self.flip_edge(index);
        if index & 3 == 0 {
            let ind = index / 4;
            if self.get_edge_parity(index) != 0 && self.get_stored_edges_parity(ind) == 0 {
                let count = self.get_edge_count(ind) as usize;
                self.set_stored_edges_parity(ind);
                self.edge_intersections.insert(count, [alpha, 0.0, 0.0, 0.0]);
            }
        }
    }
    /// Intersection point/normal for primary edge `index` of the cell
    /// at integer corner `st` with side `len`.
    pub fn edge_intersection_by_index(&self, index: usize, st: [i32; 3], len: i32) -> ([f32; 3], [f32; 3]) {
        let rec = self.edge_intersections[self.get_edge_count(index) as usize];
        let mut pt = [st[0] as f32, st[1] as f32, st[2] as f32];
        pt[index] += rec[0] * len as f32;
        (pt, [rec[1], rec[2], rec[3]])
    }
    pub fn edge_offset_normal_by_index(&self, index: usize) -> (f32, [f32; 3]) {
        self.get_edge_offset_normal(self.get_edge_count(index) as usize)
    }
    pub fn print_info(&self) -> String {
        let mut s = String::from("Sign mask: ");
        for i in 0..8 {
            s.push_str(&format!("{} ", self.get_sign(i)));
        }
        s.push('\n');
        s
    }
}

/// A node is either internal or a leaf (upstream: a union).
#[derive(Clone, Debug)]
pub enum Node {
    Internal(InternalNode),
    Leaf(LeafNode),
}

impl Node {
    pub fn is_leaf(&self) -> bool {
        matches!(self, Node::Leaf(_))
    }
    pub fn as_internal(&self) -> Option<&InternalNode> {
        match self {
            Node::Internal(n) => Some(n),
            Node::Leaf(_) => None,
        }
    }
    pub fn as_internal_mut(&mut self) -> Option<&mut InternalNode> {
        match self {
            Node::Internal(n) => Some(n),
            Node::Leaf(_) => None,
        }
    }
    pub fn as_leaf(&self) -> Option<&LeafNode> {
        match self {
            Node::Leaf(n) => Some(n),
            Node::Internal(_) => None,
        }
    }
    pub fn as_leaf_mut(&mut self) -> Option<&mut LeafNode> {
        match self {
            Node::Leaf(n) => Some(n),
            Node::Internal(_) => None,
        }
    }
}

/// One cell position on a traced open-cycle path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathElement {
    pub pos: [i32; 3],
}

/// Ordered path of cells (upstream: linked list with head/tail).
#[derive(Clone, Debug, Default)]
pub struct PathList {
    pub elements: Vec<PathElement>,
}

impl PathList {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn length(&self) -> i32 {
        self.elements.len() as i32
    }
    pub fn head(&self) -> Option<&PathElement> {
        self.elements.first()
    }
    pub fn tail(&self) -> Option<&PathElement> {
        self.elements.last()
    }
    pub fn push_back(&mut self, pos: [i32; 3]) {
        self.elements.push(PathElement { pos });
    }
    pub fn push_front(&mut self, pos: [i32; 3]) {
        self.elements.insert(0, PathElement { pos });
    }
    pub fn append(&mut self, other: &mut PathList) {
        self.elements.append(&mut other.elements);
    }
    pub fn is_closed(&self) -> bool {
        self.elements.len() > 1 && self.head() == self.tail()
    }
}

/// Output mesh stand-in for the alloc/add-vert/add-quad callbacks.
#[derive(Clone, Debug, Default)]
pub struct OutputMesh {
    pub verts: Vec<[f32; 3]>,
    pub quads: Vec<[i32; 4]>,
}

/// Octree state. Bodies upstream in octree.cpp (scan conversion,
/// tracing/patching, signs, flood fill, contour traversal, minimizer
/// generation) live in `octree_cpp`; header inline operators are here.
#[derive(Clone, Debug)]
pub struct Octree {
    pub nodes: Vec<Node>,
    pub root: NodeId,
    /// Grid extent per axis: `1 << GRID_DIMENSION`.
    pub dimen: i32,
    pub mindimen: i32,
    pub minshift: i32,
    pub max_depth: i32,
    /// Lower corner of the model bounding box and its size.
    pub origin: [f32; 3],
    pub range: f32,
    pub node_count: i32,
    pub node_space: i32,
    pub node_counts: [i32; 9],
    pub actual_quads: i32,
    pub actual_verts: i32,
    pub ring_list: Vec<PathList>,
    pub max_triangle_per_cell: i32,
    /// 0 = OFF, 1 = PLY, 2 = VOL.
    pub out_type: i32,
    pub use_flood_fill: bool,
    pub thresh: f32,
    pub use_manifold: bool,
    pub hermite_num: f32,
    pub mode: DualConMode,
    pub output_mesh: OutputMesh,
    /// `numEdgeTable[mask]` = popcount; `edgeCountTable[mask][axis]`
    /// = stored axes below `axis`. Built by `build_table`.
    pub num_edge_table: [i32; 8],
    pub edge_count_table: [[i32; 3]; 8],
}

impl Octree {
    /// Constructor arithmetic mirrors upstream: dimension from
    /// `GRID_DIMENSION`, leaf size from `depth`, manifold off (all-
    /// quad output judged as good), root an empty internal node.
    /// `origin`/`range` stand in for the reader's bounding box.
    pub fn new(
        origin: [f32; 3],
        range: f32,
        flags: u32,
        mode: DualConMode,
        depth: i32,
        threshold: f32,
        sharpness: f32,
    ) -> Self {
        let dimen = 1 << GRID_DIMENSION;
        let mut tree = Self {
            nodes: vec![Node::Internal(InternalNode::new())],
            root: 0,
            dimen,
            mindimen: dimen >> depth,
            minshift: GRID_DIMENSION - depth,
            max_depth: depth,
            origin,
            range,
            node_count: 0,
            node_space: 0,
            node_counts: [0; 9],
            actual_quads: 0,
            actual_verts: 0,
            ring_list: Vec::new(),
            max_triangle_per_cell: 0,
            out_type: 0,
            use_flood_fill: flags & DUALCON_FLOOD_FILL != 0,
            thresh: threshold,
            use_manifold: false,
            hermite_num: sharpness,
            mode,
            output_mesh: OutputMesh::default(),
            num_edge_table: [0; 8],
            edge_count_table: [[0; 3]; 8],
        };
        tree.build_table();
        tree
    }

    /// Per-octree edge tables (internal-node tables are const-built
    /// above; same values as upstream `buildTable`).
    pub fn build_table(&mut self) {
        for i in 0..8 {
            self.num_edge_table[i] = 0;
            let mut count = 0;
            for j in 0..3 {
                self.num_edge_table[i] += ((i >> j) & 1) as i32;
                self.edge_count_table[i][j] = count;
                count += ((i >> j) & 1) as i32;
            }
        }
    }

    pub fn get_edge_count(&self, leaf: &LeafNode, index: usize) -> i32 {
        self.edge_count_table[leaf.get_primal_edges_mask() as usize][index]
    }
    pub fn get_num_edges(&self, leaf: &LeafNode) -> i32 {
        self.num_edge_table[leaf.get_primal_edges_mask() as usize]
    }
    pub fn get_num_edges2(&self, leaf: &LeafNode) -> i32 {
        self.num_edge_table[leaf.primal_edges_mask_from_parity() as usize]
    }

    pub fn create_internal(&mut self) -> NodeId {
        self.nodes.push(Node::Internal(InternalNode::new()));
        self.nodes.len() - 1
    }
    pub fn create_leaf(&mut self) -> NodeId {
        self.nodes.push(Node::Leaf(LeafNode::new()));
        self.nodes.len() - 1
    }
    pub fn internal(&self, id: NodeId) -> &InternalNode {
        self.nodes[id].as_internal().expect("internal node")
    }
    pub fn internal_mut(&mut self, id: NodeId) -> &mut InternalNode {
        self.nodes[id].as_internal_mut().expect("internal node")
    }
    pub fn leaf(&self, id: NodeId) -> &LeafNode {
        self.nodes[id].as_leaf().expect("leaf node")
    }
    pub fn leaf_mut(&mut self, id: NodeId) -> &mut LeafNode {
        self.nodes[id].as_leaf_mut().expect("leaf node")
    }

    /// Insert `child` under `parent` at octant `index`, keeping
    /// children compact and octant-ordered; returns the parent id
    /// (upstream reallocates the parent and returns its pointer).
    pub fn add_child(&mut self, parent: NodeId, index: usize, child: NodeId, a_leaf: bool) -> NodeId {
        let count = self.internal(parent).get_child_count(index) as usize;
        let node = self.internal_mut(parent);
        node.children.insert(count, child);
        if a_leaf {
            node.set_leaf_child(index, count, child);
        } else {
            node.set_internal_child(index, count, child);
        }
        parent
    }
    pub fn add_leaf_child(&mut self, parent: NodeId, index: usize, leaf: NodeId) -> NodeId {
        self.add_child(parent, index, leaf, true)
    }
    pub fn add_internal_child(&mut self, parent: NodeId, index: usize, node: NodeId) -> NodeId {
        self.add_child(parent, index, node, false)
    }

    /// Octant of grid position `st` at bit level `i`.
    pub fn octant_at(st: [i32; 3], i: i32) -> usize {
        ((((st[0] >> i) & 1) << 2) | (((st[1] >> i) & 1) << 1) | ((st[2] >> i) & 1)) as usize
    }

    /// Leaf containing `st`, or `None` if a level is absent
    /// (upstream `locateLeafCheck`; `locateLeaf` assumes presence).
    pub fn locate_leaf_check(&self, st: [i32; 3]) -> Option<NodeId> {
        let mut node = self.root;
        let mut i = GRID_DIMENSION - 1;
        while i > GRID_DIMENSION - self.max_depth - 1 {
            let index = Self::octant_at(st, i);
            let internal = self.nodes[node].as_internal()?;
            if !internal.has_child(index) {
                return None;
            }
            node = internal.get_child(internal.get_child_count(index) as usize);
            i -= 1;
        }
        Some(node)
    }
    pub fn locate_leaf(&self, st: [i32; 3]) -> NodeId {
        self.locate_leaf_check(st).expect("leaf exists")
    }

    /// Leaf below `parent`, whose cell side is `len`.
    pub fn locate_leaf_below(&self, parent: NodeId, len: i32, st: [i32; 3]) -> Option<NodeId> {
        let mut node = parent;
        let mut i = len / 2;
        while i >= self.mindimen {
            let index = (((st[0] & i != 0) as usize) << 2)
                | (((st[1] & i != 0) as usize) << 1)
                | ((st[2] & i != 0) as usize);
            let internal = self.nodes[node].as_internal()?;
            if !internal.has_child(index) {
                return None;
            }
            node = internal.get_child(internal.get_child_count(index) as usize);
            i >>= 1;
        }
        Some(node)
    }

    /// Parent of the cell of side `len` at `st`, plus the child's
    /// compact slot in that parent.
    pub fn locate_parent(&self, len: i32, st: [i32; 3]) -> Option<(NodeId, usize)> {
        let mut node = self.root;
        let mut pre = None;
        let mut index = 0usize;
        let mut i = self.dimen / 2;
        while i >= len {
            index = (((st[0] & i != 0) as usize) << 2)
                | (((st[1] & i != 0) as usize) << 1)
                | ((st[2] & i != 0) as usize);
            pre = Some(node);
            let internal = self.nodes[node].as_internal()?;
            if !internal.has_child(index) {
                return None;
            }
            node = internal.get_child(internal.get_child_count(index) as usize);
            i >>= 1;
        }
        let parent = pre?;
        let count = self.internal(parent).get_child_count(index) as usize;
        Some((parent, count))
    }

    /// Corner sign of a node `height` levels above the leaves,
    /// descending into octant `index` (or the mirrored first child
    /// when that octant is absent), as upstream `getSign`.
    pub fn get_sign_node(&self, node: NodeId, height: i32, index: usize) -> i32 {
        if height == 0 {
            return self.leaf(node).get_sign(index);
        }
        let internal = self.internal(node);
        if internal.has_child(index) {
            let child = internal.get_child(internal.get_child_count(index) as usize);
            self.get_sign_node(child, height - 1, index)
        } else {
            let child = internal.get_child(0);
            let mirrored = 7 - internal.get_child_index(0) as usize;
            self.get_sign_node(child, height - 1, mirrored)
        }
    }

    pub fn print_info_at(&self, st: [i32; 3]) -> String {
        let mut s = format!(
            "INFO AT: {} {} {}\n",
            st[0] >> self.minshift,
            st[1] >> self.minshift,
            st[2] >> self.minshift
        );
        match self.locate_leaf_check(st) {
            Some(id) => s.push_str(&self.leaf(id).print_info()),
            None => s.push_str("Leaf not exists!\n"),
        }
        s
    }

    /// Mark the four cells sharing the primal edge in direction
    /// `dir` from `st` in-process (flood fill), via octree_cpp tables.
    pub fn set_in_process_all(&mut self, st: [i32; 3], dir: usize) {
        for i in 0..4 {
            let nst = [
                st[0] + super::octree_cpp::DIR_CELL[dir][i][0] * self.mindimen,
                st[1] + super::octree_cpp::DIR_CELL[dir][i][1] * self.mindimen,
                st[2] + super::octree_cpp::DIR_CELL[dir][i][2] * self.mindimen,
            ];
            let eind = super::octree_cpp::DIR_EDGE[dir][i] as usize;
            if let Some(id) = self.locate_leaf_check(nst) {
                if let Some(leaf) = self.nodes[id].as_leaf_mut() {
                    leaf.set_in_process(eind);
                }
            }
        }
    }

    /// Flip parity of the four edges around the primal edge in
    /// direction `dir` from `st`.
    pub fn flip_parity_all(&mut self, st: [i32; 3], dir: usize) {
        for i in 0..4 {
            let nst = [
                st[0] + super::octree_cpp::DIR_CELL[dir][i][0] * self.mindimen,
                st[1] + super::octree_cpp::DIR_CELL[dir][i][1] * self.mindimen,
                st[2] + super::octree_cpp::DIR_CELL[dir][i][2] * self.mindimen,
            ];
            let eind = super::octree_cpp::DIR_EDGE[dir][i] as usize;
            if let Some(id) = self.locate_leaf_check(nst) {
                if let Some(leaf) = self.nodes[id].as_leaf_mut() {
                    leaf.flip_edge(eind);
                }
            }
        }
    }

    /// Stored primary-edge intersection of the leaf at `st` along
    /// axis `index` as a grid-space point; `None` when absent.
    pub fn edge_intersection_at(&self, st: [i32; 3], index: usize, check: bool) -> Option<[f32; 3]> {
        let id = if check {
            self.locate_leaf_check(st)?
        } else {
            self.locate_leaf(st)
        };
        let leaf = self.nodes[id].as_leaf()?;
        if leaf.get_stored_edges_parity(index) == 0 {
            return None;
        }
        let off = leaf.get_edge_offset(leaf.get_edge_count(index) as usize);
        let mut pt = [st[0] as f32, st[1] as f32, st[2] as f32];
        pt[index] += off * self.mindimen as f32;
        Some(pt)
    }

    /// Fill all 12 edge intersection points/normals of the leaf at
    /// `st` (side `len`) from its own primary records and those of
    /// face- and edge-adjacent neighbours; `parity[e]` marks filled
    /// edges. Neighbour mapping matches upstream.
    pub fn fill_edge_intersections(
        &self,
        st: [i32; 3],
        len: i32,
    ) -> ([[f32; 3]; 12], [[f32; 3]; 12], [i32; 12]) {
        let mut pts = [[0.0; 3]; 12];
        let mut norms = [[0.0; 3]; 12];
        let mut parity = [0; 12];
        let Some(id) = self.locate_leaf_check(st) else {
            return (pts, norms, parity);
        };
        let leaf = self.leaf(id).clone();
        let pmask = [0usize, 4, 8];
        for i in 0..3 {
            if leaf.get_stored_edges_parity(i) != 0 {
                let (pt, nm) = leaf.edge_intersection_by_index(i, st, len);
                pts[pmask[i]] = pt;
                norms[pmask[i]] = nm;
                parity[pmask[i]] = 1;
            }
        }
        let fmask = [[6usize, 10], [2, 9], [1, 5]];
        let femask = [[1usize, 2], [0, 2], [0, 1]];
        for i in 0..3 {
            let mut nst = st;
            nst[i] += len;
            let Some(nid) = self.locate_leaf_check(nst) else { continue };
            let Some(node) = self.nodes[nid].as_leaf() else { continue };
            for k in 0..2 {
                if node.get_stored_edges_parity(femask[i][k]) != 0 {
                    let (pt, nm) = node.edge_intersection_by_index(femask[i][k], nst, len);
                    pts[fmask[i][k]] = pt;
                    norms[fmask[i][k]] = nm;
                    parity[fmask[i][k]] = 1;
                }
            }
        }
        let emask = [3usize, 7, 11];
        let eemask = [0usize, 1, 2];
        for i in 0..3 {
            let mut nst = [st[0] + len, st[1] + len, st[2] + len];
            nst[i] -= len;
            let Some(nid) = self.locate_leaf_check(nst) else { continue };
            let Some(node) = self.nodes[nid].as_leaf() else { continue };
            if node.get_stored_edges_parity(eemask[i]) != 0 {
                let (pt, nm) = node.edge_intersection_by_index(eemask[i], nst, len);
                pts[emask[i]] = pt;
                norms[emask[i]] = nm;
                parity[emask[i]] = 1;
            }
        }
        (pts, norms, parity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_tables() {
        assert_eq!(NUM_CHILDREN_TABLE[0], 0);
        assert_eq!(NUM_CHILDREN_TABLE[0xff], 8);
        assert_eq!(NUM_CHILDREN_TABLE[0b1010_0101], 4);
        let mask = (1 << 1) | (1 << 3) | (1 << 6);
        assert_eq!(CHILDREN_COUNT_TABLE[mask][1], 0);
        assert_eq!(CHILDREN_COUNT_TABLE[mask][3], 1);
        assert_eq!(CHILDREN_COUNT_TABLE[mask][6], 2);
        assert_eq!(CHILDREN_INDEX_TABLE[mask][2], 6);
    }

    #[test]
    fn internal_node_children() {
        let mut n = InternalNode::new();
        n.children = vec![10, 20];
        n.set_leaf_child(2, 0, 10);
        n.set_internal_child(5, 1, 20);
        assert_eq!(n.get_num_children(), 2);
        assert!(n.has_child(2) && n.is_child_leaf(2));
        assert!(n.has_child(5) && !n.is_child_leaf(5));
        assert_eq!(n.get_child_count(5), 1);
        assert_eq!(n.get_child_index(1), 5);
        let (children, leaf) = n.fill_children();
        assert_eq!(children[2], Some(10));
        assert_eq!(children[0], None);
        assert!(leaf[2] && !leaf[5]);
    }

    #[test]
    fn leaf_parity_signs_and_offsets() {
        let mut leaf = LeafNode::new();
        leaf.set_edge(0);
        leaf.set_edge(4);
        leaf.create_primal_edges_mask();
        assert_eq!(leaf.get_primal_edges_mask(), 0b011);
        assert_eq!(leaf.get_edge_count(1), 1);
        leaf.edge_intersections = vec![[0.25, 1.0, 0.0, 0.0], [0.5, 0.0, 1.0, 0.0]];
        let (pt, nm) = leaf.edge_intersection_by_index(1, [10, 20, 30], 8);
        assert_eq!(pt, [10.0, 24.0, 30.0]);
        assert_eq!(nm, [0.0, 1.0, 0.0]);
        leaf.flip_edge_with_alpha(8, 0.75);
        assert_eq!(leaf.get_primal_edges_mask(), 0b111);
        assert_eq!(leaf.edge_intersections.len(), 3);
        assert_eq!(leaf.edge_intersections[2][0], 0.75);
        leaf.set_sign_value(3, 1);
        assert_eq!(leaf.get_sign(3), 1);
        leaf.set_sign_value(3, 0);
        assert_eq!(leaf.get_sign_mask(), 0);
    }

    #[test]
    fn octree_geometry_and_location() {
        let mut tree = Octree::new(
            [0.0; 3],
            2.0,
            DUALCON_FLOOD_FILL,
            DualConMode::SharpFeatures,
            4,
            0.0,
            1.0,
        );
        assert_eq!(tree.dimen, 1 << 20);
        assert_eq!(tree.mindimen, 1 << 16);
        assert_eq!(tree.minshift, 16);
        assert!(tree.use_flood_fill);
        assert!(!tree.use_manifold);
        assert_eq!(tree.num_edge_table[0b101], 2);
        assert_eq!(tree.edge_count_table[0b101][2], 1);
        let st = [tree.mindimen, 0, 0];
        let mut parent = tree.root;
        for level in 0..tree.max_depth {
            let index = Octree::octant_at(st, GRID_DIMENSION - 1 - level);
            let last = level == tree.max_depth - 1;
            let child = if last { tree.create_leaf() } else { tree.create_internal() };
            tree.add_child(parent, index, child, last);
            parent = child;
        }
        assert_eq!(tree.locate_leaf_check(st), Some(parent));
        assert_eq!(tree.locate_leaf_check([0, 0, 0]), None);
        let (par, slot) = tree.locate_parent(tree.mindimen, st).unwrap();
        assert_eq!(tree.internal(par).get_child(slot), parent);
    }
}
