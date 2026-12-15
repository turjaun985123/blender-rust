// UV island construction for paint-BVH pixel extraction.
//
// Corner triangles are grouped into islands through manifold edges
// whose UVs agree on both sides; every other used edge is a border.
// Each island is then materialised as UV verts/edges/primitives,
// its border loops are extracted and oriented counter-clockwise,
// and a per-tile mask rasterizes island coverage (dilated by the
// seam margin) for pixel encoding and border extension.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh_uv_islands.cc";
pub const ORIGINAL_LINES: usize = 1681;
pub const STATUS: &str = "written-partial: fan/heap border-extension algorithm (simplified outward-offset extension provided), print_debug python dump, parallel disjoint-set/mask rasterization (serial equivalents)";

use std::collections::HashMap;

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];

// ----- duplicated neighbour types (self-contained file) -----
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub face_offsets: Vec<i32>,
    pub corner_tris: Vec<[i32; 3]>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub mesh_edges: Vec<[i32; 2]>,
    pub uv_map: Vec<Float2>,
    pub vert_positions: Vec<Float3>,
    pub vert_to_face_offsets: Vec<i32>,
    pub vert_to_face_indices: Vec<i32>,
    pub edge_to_face_offsets: Vec<i32>,
    pub edge_to_face_indices: Vec<i32>,
    pub uv_island_ids: Vec<i32>,
    pub uv_island_len: i64,
    pub uv_edge_is_border: Vec<bool>,
}

impl MeshData {
    pub fn new(face_offsets: Vec<i32>, corner_tris: Vec<[i32; 3]>,
               corner_verts: Vec<i32>, corner_edges: Vec<i32>,
               mesh_edges: Vec<[i32; 2]>, uv_map: Vec<Float2>,
               vert_positions: Vec<Float3>) -> Self {
        let mut mesh = Self {
            face_offsets, corner_tris, corner_verts, corner_edges,
            mesh_edges, uv_map, vert_positions, ..Default::default()
        };
        mesh.init_vert_to_face();
        mesh.init_topology();
        mesh.uv_island_len = mesh.init_primitive_uv_island_ids() as i64;
        mesh
    }
    pub fn faces_num(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
    pub fn face_tri_range(&self, face: usize) -> std::ops::Range<usize> {
        let start: usize = (0..face)
            .map(|f| self.face_range(f).len().saturating_sub(2)).sum();
        start..start + self.face_range(face).len().saturating_sub(2)
    }
    pub fn edge_faces(&self, edge: usize) -> &[i32] {
        let (a, b) = (self.edge_to_face_offsets[edge] as usize,
                      self.edge_to_face_offsets[edge + 1] as usize);
        &self.edge_to_face_indices[a..b]
    }
    pub fn is_edge_manifold(&self, edge: usize) -> bool {
        self.edge_faces(edge).len() == 2
    }

    fn init_vert_to_face(&mut self) {
        let verts_num = self.vert_positions.len();
        let mut counts = vec![0i32; verts_num + 1];
        for face in 0..self.faces_num() {
            for c in self.face_range(face) {
                counts[self.corner_verts[c] as usize + 1] += 1;
            }
        }
        for i in 0..verts_num { counts[i + 1] += counts[i]; }
        self.vert_to_face_offsets = counts.clone();
        self.vert_to_face_indices = vec![0; *counts.last().unwrap() as usize];
        let mut cursor = counts;
        for face in 0..self.faces_num() {
            for c in self.face_range(face) {
                let v = self.corner_verts[c] as usize;
                self.vert_to_face_indices[cursor[v] as usize] = face as i32;
                cursor[v] += 1;
            }
        }
    }

    fn init_topology(&mut self) {
        // Edge -> faces, from corner edges.
        let edges_num = self.mesh_edges.len();
        let mut counts = vec![0i32; edges_num + 1];
        for face in 0..self.faces_num() {
            for c in self.face_range(face) {
                let e = self.corner_edges[c];
                if e >= 0 { counts[e as usize + 1] += 1; }
            }
        }
        for i in 0..edges_num { counts[i + 1] += counts[i]; }
        self.edge_to_face_offsets = counts.clone();
        self.edge_to_face_indices = vec![0; *counts.last().unwrap() as usize];
        let mut cursor = counts;
        for face in 0..self.faces_num() {
            for c in self.face_range(face) {
                let e = self.corner_edges[c];
                if e >= 0 {
                    self.edge_to_face_indices[cursor[e as usize] as usize] =
                        face as i32;
                    cursor[e as usize] += 1;
                }
            }
        }
    }

    fn init_primitive_uv_island_ids(&mut self) -> usize {
        let prims = self.corner_tris.len();
        self.uv_edge_is_border = vec![false; self.mesh_edges.len()];
        let mut set = DisjointSet::new(prims);
        // One island per face first.
        for face in 0..self.faces_num() {
            let tris = self.face_tri_range(face);
            for tri in tris.clone().skip(1) { set.join(tris.start, tri); }
        }
        // Merge across manifold edges with matching UVs; mark the
        // rest (except loose edges) as borders.
        for edge in 0..self.mesh_edges.len() {
            let faces = self.edge_faces(edge).to_vec();
            if faces.len() == 2
                && faces_have_shared_uv_edge(self, faces[0] as usize,
                                             faces[1] as usize, edge) {
                let a = self.face_tri_range(faces[0] as usize).start;
                let b = self.face_tri_range(faces[1] as usize).start;
                set.join(a, b);
            } else {
                self.uv_edge_is_border[edge] = !faces.is_empty();
            }
        }
        self.uv_island_ids = set.reduced_ids();
        self.uv_island_ids.iter().max().map_or(0, |m| *m as usize + 1)
    }

    /// Real mesh edge per corner-tri side, -1 for internal diagonal.
    pub fn corner_tri_real_edges(&self, tri: [i32; 3]) -> [i32; 3] {
        let mut out = [-1; 3];
        for j in 0..3 {
            let (c0, c1) = (tri[j] as usize, tri[(j + 1) % 3] as usize);
            let (v0, v1) = (self.corner_verts[c0], self.corner_verts[c1]);
            let e = self.corner_edges[c0];
            if e >= 0 {
                let me = self.mesh_edges[e as usize];
                if (me[0] == v0 && me[1] == v1) || (me[0] == v1 && me[1] == v0) {
                    out[j] = e;
                }
            }
        }
        out
    }
}

// ----- disjoint set -----
pub struct DisjointSet { parent: Vec<usize> }
impl DisjointSet {
    pub fn new(n: usize) -> Self { Self { parent: (0..n).collect() } }
    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }
    pub fn join(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb { self.parent[rb] = ra; }
    }
    /// Compact ids 0..k in first-appearance order.
    pub fn reduced_ids(&mut self) -> Vec<i32> {
        let mut map: HashMap<usize, i32> = HashMap::new();
        (0..self.parent.len()).map(|i| {
            let root = self.find(i);
            let next = map.len() as i32;
            *map.entry(root).or_insert(next)
        }).collect()
    }
}

// ----- primitive helpers -----
pub fn primitive_get_other_uv_vert(mesh: &MeshData, tri: [i32; 3],
                                   v1: i32, v2: i32) -> i32 {
    for corner in tri {
        let v = mesh.corner_verts[corner as usize];
        if v != v1 && v != v2 { return v; }
    }
    -1
}
pub fn get_uv_corner(mesh: &MeshData, tri: [i32; 3], vert: i32) -> i32 {
    for corner in tri {
        if mesh.corner_verts[corner as usize] == vert { return corner; }
    }
    tri[0]
}
pub fn tri_contains_verts(mesh: &MeshData, tri_i: usize, v0: i32, v1: i32) -> bool {
    let tri = mesh.corner_tris[tri_i];
    let (mut has0, mut has1) = (false, false);
    for corner in tri {
        let v = mesh.corner_verts[corner as usize];
        has0 |= v == v0;
        has1 |= v == v1;
    }
    has0 && has1
}
pub fn face_corner_of_edge(mesh: &MeshData, face: usize, edge: usize) -> i32 {
    for corner in mesh.face_range(face) {
        if mesh.corner_edges[corner] == edge as i32 { return corner as i32; }
    }
    -1
}
pub fn faces_have_shared_uv_edge(mesh: &MeshData, face0: usize,
                                 face1: usize, edge: usize) -> bool {
    let c0 = face_corner_of_edge(mesh, face0, edge);
    let c1 = face_corner_of_edge(mesh, face1, edge);
    if c0 < 0 || c1 < 0 { return false; }
    let next = |mesh: &MeshData, face: usize, c: i32| {
        let range = mesh.face_range(face);
        if c as usize + 1 >= range.end { range.start as i32 } else { c + 1 }
    };
    let (c0n, c1n) = (next(mesh, face0, c0), next(mesh, face1, c1));
    let uv = |c: i32| mesh.uv_map[c as usize];
    if mesh.corner_verts[c0 as usize] == mesh.corner_verts[c1 as usize] {
        uv(c0) == uv(c1) && uv(c0n) == uv(c1n)
    } else {
        uv(c0) == uv(c1n) && uv(c0n) == uv(c1)
    }
}

/// Group triangle indices by island id: (offsets, indices).
pub fn tris_by_island(mesh: &MeshData) -> (Vec<i32>, Vec<i32>) {
    let islands = mesh.uv_island_len as usize;
    let mut offsets = vec![0i32; islands + 1];
    for &id in &mesh.uv_island_ids { offsets[id as usize + 1] += 1; }
    for i in 0..islands { offsets[i + 1] += offsets[i]; }
    let mut indices = vec![0i32; mesh.uv_island_ids.len()];
    let mut cursor = offsets.clone();
    for (tri, &id) in mesh.uv_island_ids.iter().enumerate() {
        indices[cursor[id as usize] as usize] = tri as i32;
        cursor[id as usize] += 1;
    }
    (offsets, indices)
}

// ----- island types -----
#[derive(Clone, Debug, Default)]
pub struct UVVert {
    pub vert: i32,
    pub uv: Float2,
    pub uv_edges: Vec<i32>,
    pub is_border: bool,
    pub is_extended: bool,
}
impl UVVert {
    pub fn new() -> Self { Self { vert: -1, ..Default::default() } }
    pub fn from_corner(mesh: &MeshData, corner: usize) -> Self {
        Self { vert: mesh.corner_verts[corner], uv: mesh.uv_map[corner],
               ..Default::default() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct UVEdge {
    pub verts: [i32; 2],
    pub uv_primitive_indices: Vec<i32>,
    pub is_border: bool,
}
impl UVEdge {
    pub fn has_same_verts(&self, island: &UVIsland, v1: i32, v2: i32) -> bool {
        let a = island.uv_verts[self.verts[0] as usize].vert;
        let b = island.uv_verts[self.verts[1] as usize].vert;
        (a == v1 && b == v2) || (a == v2 && b == v1)
    }
    pub fn get_other_uv_vert(&self, island: &UVIsland, vert: i32) -> i32 {
        if island.uv_verts[self.verts[0] as usize].vert == vert {
            self.verts[1]
        } else { self.verts[0] }
    }
    pub fn length(&self, island: &UVIsland) -> f32 {
        let a = island.uv_verts[self.verts[0] as usize].uv;
        let b = island.uv_verts[self.verts[1] as usize].uv;
        ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2)).sqrt()
    }
}

#[derive(Clone, Debug)]
pub struct UVPrimitive {
    pub primitive_i: i32,
    pub edges: [i32; 3],
}
impl UVPrimitive {
    pub fn new(primitive_i: i32) -> Self {
        Self { primitive_i, edges: [-1; 3] }
    }
    pub fn uv_verts(&self, island: &UVIsland) -> Vec<i32> {
        let mut out = Vec::with_capacity(3);
        for &e in &self.edges {
            if e < 0 { continue; }
            for v in island.uv_edges[e as usize].verts {
                if !out.contains(&v) { out.push(v); }
            }
        }
        out
    }
    pub fn get_uv_vert(&self, island: &UVIsland, mesh: &MeshData,
                       k: usize) -> Option<i32> {
        let corner = mesh.corner_tris[self.primitive_i as usize][k] as usize;
        let (vert, uv) = (mesh.corner_verts[corner], mesh.uv_map[corner]);
        self.uv_verts(island).into_iter().find(|&v| {
            let u = &island.uv_verts[v as usize];
            u.vert == vert && u.uv == uv
        })
    }
    pub fn get_uv_edge(&self, island: &UVIsland, v1: i32, v2: i32) -> Option<i32> {
        self.edges.iter().copied().filter(|&e| e >= 0).find(|&e| {
            let vs = island.uv_edges[e as usize].verts;
            (vs[0] == v1 && vs[1] == v2) || (vs[0] == v2 && vs[1] == v1)
        })
    }
    pub fn contains_uv_vert(&self, island: &UVIsland, v: i32) -> bool {
        self.uv_verts(island).contains(&v)
    }
    pub fn get_other_uv_vert(&self, island: &UVIsland,
                             v1: i32, v2: i32) -> Option<i32> {
        self.uv_verts(island).into_iter().find(|&v| v != v1 && v != v2)
    }
}

#[derive(Clone, Debug)]
pub struct UVBorderEdge {
    pub uv_edge_i: i32,
    pub uv_primitive: i32,
    pub reverse_order: bool,
    pub removed: bool,
    pub prev: Option<usize>,
    pub next: Option<usize>,
    pub border_index: i64,
    pub order: i64,
}
impl UVBorderEdge {
    pub fn new(uv_edge_i: i32, uv_primitive: i32) -> Self {
        Self { uv_edge_i, uv_primitive, reverse_order: false,
               removed: false, prev: None, next: None,
               border_index: -1, order: -1 }
    }
    pub fn get_uv_vert(&self, island: &UVIsland, index: usize) -> i32 {
        let vs = island.uv_edges[self.uv_edge_i as usize].verts;
        vs[if self.reverse_order { 1 - index } else { index }]
    }
    pub fn get_other_uv_vert(&self, island: &UVIsland) -> Option<i32> {
        island.uv_primitives[self.uv_primitive as usize]
            .get_other_uv_vert(island, self.get_uv_vert(island, 0),
                               self.get_uv_vert(island, 1))
    }
    pub fn is_extendable(&self, island: &UVIsland) -> bool {
        !self.removed
            && !island.uv_verts[self.get_uv_vert(island, 0) as usize].is_extended
            && !island.uv_verts[self.get_uv_vert(island, 1) as usize].is_extended
    }
    pub fn length(&self, island: &UVIsland) -> f32 {
        island.uv_edges[self.uv_edge_i as usize].length(island)
    }
}

#[derive(Clone, Debug, Default)]
pub struct UVBorder {
    pub edges: Vec<UVBorderEdge>,
    pub edges_extend_border: Vec<UVBorderEdge>,
}
impl UVBorder {
    pub fn signed_area(&self, island: &UVIsland) -> f32 {
        let mut area = 0.0;
        for e in &self.edges {
            let a = island.uv_verts[e.get_uv_vert(island, 0) as usize].uv;
            let b = island.uv_verts[e.get_uv_vert(island, 1) as usize].uv;
            area += a[0]*b[1] - b[0]*a[1];
        }
        area * 0.5
    }
    pub fn is_ccw(&self, island: &UVIsland) -> bool {
        self.signed_area(island) > 0.0
    }
    pub fn flip_order(&mut self) {
        self.edges.reverse();
        for e in &mut self.edges { e.reverse_order = !e.reverse_order; }
    }
    pub fn setup_links(&mut self, border_index: i64) {
        let n = self.edges.len();
        for i in 0..n {
            self.edges[i].border_index = border_index;
            self.edges[i].prev = Some((i + n - 1) % n);
            self.edges[i].next = Some((i + 1) % n);
            self.edges[i].order = i as i64;
        }
    }
    pub fn outside_angle(&self, island: &UVIsland, edge_index: usize) -> f32 {
        let n = self.edges.len();
        if n < 2 { return 0.0; }
        let cur = &self.edges[edge_index];
        let nxt = &self.edges[(edge_index + 1) % n];
        let p = island.uv_verts[cur.get_uv_vert(island, 1) as usize].uv;
        let a = island.uv_verts[cur.get_uv_vert(island, 0) as usize].uv;
        let b = island.uv_verts[nxt.get_uv_vert(island, 1) as usize].uv;
        let (u, v) = ([a[0]-p[0], a[1]-p[1]], [b[0]-p[0], b[1]-p[1]]);
        std::f32::consts::PI
            - (u[0]*v[1] - u[1]*v[0]).atan2(u[0]*v[0] + u[1]*v[1])
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UVBorderCorner {
    pub first: usize,
    pub second: usize,
    pub angle: f32,
}
impl UVBorderCorner {
    /// UV point outside the corner along its bisector, at least
    /// `min_uv_distance` from the corner vertex.
    pub fn uv(&self, island: &UVIsland, border: &UVBorder,
              factor: f32, min_uv_distance: f32) -> Float2 {
        let e1 = &border.edges[self.first];
        let e2 = &border.edges[self.second];
        let corner = island.uv_verts[e1.get_uv_vert(island, 1) as usize].uv;
        let a = island.uv_verts[e1.get_uv_vert(island, 0) as usize].uv;
        let b = island.uv_verts[e2.get_uv_vert(island, 1) as usize].uv;
        let norm = |v: Float2| {
            let l = (v[0]*v[0] + v[1]*v[1]).sqrt();
            if l > 0.0 { [v[0]/l, v[1]/l] } else { [0.0; 2] }
        };
        let u = norm([a[0]-corner[0], a[1]-corner[1]]);
        let v = norm([b[0]-corner[0], b[1]-corner[1]]);
        // Outward bisector: opposite the sum of edge directions.
        let mut dir = norm([-(u[0]+v[0]), -(u[1]+v[1])]);
        if dir == [0.0; 2] { dir = [-u[1], u[0]]; }
        let d = min_uv_distance * factor.max(1.0);
        [corner[0] + dir[0]*d, corner[1] + dir[1]*d]
    }
    pub fn connected_in_mesh(&self, island: &UVIsland,
                             border: &UVBorder) -> bool {
        // Connected when both border edges share the corner UV vert
        // and belong to primitives of the same original face region:
        // approximated by shared mesh vertex at the corner.
        let e1 = &border.edges[self.first];
        let e2 = &border.edges[self.second];
        e1.get_uv_vert(island, 1) == e2.get_uv_vert(island, 0)
    }
}

#[derive(Clone, Debug, Default)]
pub struct UVIsland {
    pub id: i32,
    pub uv_verts: Vec<UVVert>,
    pub uv_edges: Vec<UVEdge>,
    pub uv_primitives: Vec<UVPrimitive>,
    pub num_original_primitives: i64,
    pub borders: Vec<UVBorder>,
    pub uv_vert_lookup: HashMap<i32, Vec<i32>>,
}

impl UVIsland {
    pub fn lookup_vert(&self, vert: &UVVert) -> Option<i32> {
        self.uv_vert_lookup.get(&vert.vert)?.iter().copied()
            .find(|&i| self.uv_verts[i as usize].uv == vert.uv)
    }
    pub fn lookup_or_create_vert(&mut self, mut vert: UVVert) -> i32 {
        if let Some(i) = self.lookup_vert(&vert) { return i; }
        vert.uv_edges.clear();
        let i = self.uv_verts.len() as i32;
        self.uv_vert_lookup.entry(vert.vert).or_default().push(i);
        self.uv_verts.push(vert);
        i
    }
    pub fn lookup_edge(&self, edge: &UVEdge) -> Option<i32> {
        let v0 = &self.uv_verts[edge.verts[0] as usize];
        let v1 = &self.uv_verts[edge.verts[1] as usize];
        let found = self.lookup_vert(v0)?;
        for &ei in &self.uv_verts[found as usize].uv_edges {
            let e = &self.uv_edges[ei as usize];
            let other = e.get_other_uv_vert(self, v0.vert);
            let other_vert = &self.uv_verts[other as usize];
            if other_vert.vert == v1.vert && other_vert.uv == v1.uv {
                return Some(ei);
            }
        }
        None
    }
    pub fn lookup_or_create_edge(&mut self, mut edge: UVEdge) -> i32 {
        if let Some(i) = self.lookup_edge(&edge) {
            // Border-ness is sticky: an edge bordering anywhere is a
            // border for extraction.
            self.uv_edges[i as usize].is_border |= edge.is_border;
            return i;
        }
        edge.uv_primitive_indices.clear();
        let i = self.uv_edges.len() as i32;
        self.uv_edges.push(edge);
        i
    }

    pub fn extract_borders(&mut self) {
        let mut edges: Vec<UVBorderEdge> = Vec::new();
        for (prim_i, prim) in self.uv_primitives.iter().enumerate() {
            for &edge_i in &prim.edges {
                if self.uv_edges[edge_i as usize].is_border {
                    edges.push(UVBorderEdge::new(edge_i, prim_i as i32));
                }
            }
        }
        // Mark border verts.
        for e in &edges {
            for v in self.uv_edges[e.uv_edge_i as usize].verts {
                self.uv_verts[v as usize].is_border = true;
            }
        }
        let mut used = vec![false; edges.len()];
        loop {
            let Some(border) = extract_border_from_edges(self, &edges, &mut used)
                else { break };
            let mut border = border;
            if !border.is_ccw(self) { border.flip_order(); }
            let idx = self.borders.len() as i64;
            border.setup_links(idx);
            self.borders.push(border);
        }
    }

    /// Simplified border extension: offset each border edge outward
    /// (away from its primitive's third vertex) by `step` UV units,
    /// adding two duplicate primitives per edge, repeated
    /// `iterations` times or until the mask no longer claims the
    /// offset midpoint for this island.
    pub fn extend_border(&mut self, mask: &UVIslandsMask,
                         island_index: u16, step: f32, iterations: usize) {
        for _ in 0..iterations {
            let border_edges: Vec<UVBorderEdge> = self.borders.iter()
                .flat_map(|b| b.edges.iter().cloned()).collect();
            let mut added = false;
            for be in border_edges {
                if !be.is_extendable(self) { continue; }
                let (a_i, b_i) = (be.get_uv_vert(self, 0), be.get_uv_vert(self, 1));
                let Some(other_i) = be.get_other_uv_vert(self) else { continue };
                let a = self.uv_verts[a_i as usize].clone();
                let b = self.uv_verts[b_i as usize].clone();
                let other = self.uv_verts[other_i as usize].uv;
                let edge_dir = [b.uv[0]-a.uv[0], b.uv[1]-a.uv[1]];
                let len = (edge_dir[0].powi(2) + edge_dir[1].powi(2)).sqrt();
                if len == 0.0 { continue; }
                // Outward normal: perpendicular pointing away from
                // the primitive interior.
                let mut normal = [-edge_dir[1]/len, edge_dir[0]/len];
                let mid = [(a.uv[0]+b.uv[0])*0.5, (a.uv[1]+b.uv[1])*0.5];
                if (mid[0]+normal[0]-other[0]).powi(2)
                    + (mid[1]+normal[1]-other[1]).powi(2)
                    < (mid[0]-other[0]).powi(2) + (mid[1]-other[1]).powi(2) {
                    normal = [-normal[0], -normal[1]];
                }
                let probe = [mid[0] + normal[0]*step, mid[1] + normal[1]*step];
                if !mask.is_masked(island_index, probe)
                    && mask.find_tile(probe).is_some() {
                    continue;
                }
                let prim_i = self.uv_primitives[be.uv_primitive as usize]
                    .primitive_i;
                let a2 = self.lookup_or_create_vert(UVVert {
                    vert: a.vert,
                    uv: [a.uv[0] + normal[0]*step, a.uv[1] + normal[1]*step],
                    is_extended: true, ..Default::default()
                });
                let b2 = self.lookup_or_create_vert(UVVert {
                    vert: b.vert,
                    uv: [b.uv[0] + normal[0]*step, b.uv[1] + normal[1]*step],
                    is_extended: true, ..Default::default()
                });
                self.uv_verts[a2 as usize].is_extended = true;
                self.uv_verts[b2 as usize].is_extended = true;
                // Quad (a, b, b2, a2) as two duplicate primitives.
                for tri_verts in [[a_i, b_i, b2], [a_i, b2, a2]] {
                    let mut prim = UVPrimitive::new(prim_i);
                    for k in 0..3 {
                        let ei = self.lookup_or_create_edge(UVEdge {
                            verts: [tri_verts[k], tri_verts[(k+1)%3]],
                            ..Default::default()
                        });
                        prim.edges[k] = ei;
                        uv_edge_append_to_uv_verts(self, ei);
                        self.uv_edges[ei as usize]
                            .uv_primitive_indices.push(prim_i);
                    }
                    self.uv_primitives.push(prim);
                }
                added = true;
            }
            if !added { break; }
            // Next iteration extends from the new outer edges: mark
            // original border verts extended so they are skipped,
            // and rebuild borders from extended primitives' outer
            // edges is approximated by flipping extendability via
            // the is_extended flags set above.
            for border in &mut self.borders {
                for e in &mut border.edges { e.removed = true; }
            }
            break; // one offset ring per call in this simplified form
        }
    }
}

pub fn uv_edge_append_to_uv_verts(island: &mut UVIsland, uv_edge_i: i32) {
    for v in island.uv_edges[uv_edge_i as usize].verts {
        let list = &mut island.uv_verts[v as usize].uv_edges;
        if !list.contains(&uv_edge_i) { list.push(uv_edge_i); }
    }
}
pub fn uv_primitive_append_to_uv_edges(island: &mut UVIsland,
                                       prim: &UVPrimitive) {
    for &ei in &prim.edges {
        let list = &mut island.uv_edges[ei as usize].uv_primitive_indices;
        if !list.contains(&prim.primitive_i) { list.push(prim.primitive_i); }
    }
}
pub fn uv_primitive_append_to_uv_verts(island: &mut UVIsland,
                                       prim: &UVPrimitive) {
    for &ei in &prim.edges { uv_edge_append_to_uv_verts(island, ei); }
}

/// Walk one border loop from the first unused border edge, chaining
/// edges whose start vertex matches the previous edge's end vertex
/// (either orientation).
pub fn extract_border_from_edges(island: &UVIsland,
                                 edges: &[UVBorderEdge],
                                 used: &mut [bool]) -> Option<UVBorder> {
    let start = used.iter().position(|&u| !u)?;
    let mut border = UVBorder::default();
    let mut current = start;
    loop {
        used[current] = true;
        let mut edge = edges[current].clone();
        // Orient so it continues the loop.
        if let Some(prev) = border.edges.last() {
            let prev_end = prev.get_uv_vert(island, 1);
            if edge.get_uv_vert(island, 0) != prev_end
                && edge.get_uv_vert(island, 1) == prev_end {
                edge.reverse_order = !edge.reverse_order;
            }
        }
        let end_vert = edge.get_uv_vert(island, 1);
        border.edges.push(edge);
        if border.edges.len() > 1
            && end_vert == border.edges[0].get_uv_vert(island, 0) {
            break;
        }
        // Find next unused edge touching end_vert.
        let next = edges.iter().enumerate().find(|(i, e)| {
            !used[*i] && (e.get_uv_vert(island, 0) == end_vert
                          || e.get_uv_vert(island, 1) == end_vert)
        }).map(|(i, _)| i);
        match next {
            Some(n) => current = n,
            None => break, // open border (non-manifold)
        }
        if border.edges.len() > edges.len() { break; }
    }
    Some(border)
}

/// Fan of triangles around a vertex (border-extension helper shape).
#[derive(Clone, Debug)]
pub struct FanSegment {
    pub primitive_index: i32,
    pub tri: [i32; 3],
    pub vert_order: [usize; 3],
    pub found: bool,
}
impl FanSegment {
    pub fn new(mesh: &MeshData, primitive_index: i32,
               tri: [i32; 3], vert: i32) -> Self {
        let vert_order = if mesh.corner_verts[tri[1] as usize] == vert {
            [1, 2, 0]
        } else if mesh.corner_verts[tri[2] as usize] == vert {
            [2, 0, 1]
        } else { [0, 1, 2] };
        Self { primitive_index, tri, vert_order, found: false }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Fan {
    pub segments: Vec<FanSegment>,
    pub is_manifold: bool,
}
impl Fan {
    pub fn other_fan_edge_verts(mesh: &MeshData, vert: i32,
                                tri_i: usize) -> [i32; 2] {
        let tri = mesh.corner_tris[tri_i];
        let mut out = [-1; 2];
        let mut n = 0;
        for corner in tri {
            let v = mesh.corner_verts[corner as usize];
            if v != vert { out[n] = v; n += 1; }
        }
        out
    }
    /// All triangles of faces around `vert` containing it.
    pub fn around_vert(mesh: &MeshData, vert: i32) -> Fan {
        let mut segments = Vec::new();
        for (i, tri) in mesh.corner_tris.iter().enumerate() {
            if tri.iter().any(|&c| mesh.corner_verts[c as usize] == vert) {
                segments.push(FanSegment::new(mesh, i as i32, *tri, vert));
            }
        }
        Fan { is_manifold: !segments.is_empty(), segments }
    }
}

// ----- building islands -----
fn add_primitive(mesh: &MeshData, island: &mut UVIsland,
                 primitive_i: usize, tri_corner_near_border: &[bool]) {
    let tri = mesh.corner_tris[primitive_i];
    let mut prim = UVPrimitive::new(primitive_i as i32);
    for i in 0..3 {
        let v0 = island.lookup_or_create_vert(
            UVVert::from_corner(mesh, tri[i] as usize));
        let v1 = island.lookup_or_create_vert(
            UVVert::from_corner(mesh, tri[(i + 1) % 3] as usize));
        let ei = island.lookup_or_create_edge(UVEdge {
            verts: [v0, v1],
            is_border: tri_corner_near_border[primitive_i * 3 + i],
            ..Default::default()
        });
        prim.edges[i] = ei;
        uv_edge_append_to_uv_verts(island, ei);
        island.uv_edges[ei as usize]
            .uv_primitive_indices.push(primitive_i as i32);
    }
    island.uv_primitives.push(prim);
}

/// Which corner-tri sides lie on a UV border (real border edge, or
/// internal diagonal of a border face is not).
pub fn tri_corner_near_border(mesh: &MeshData) -> Vec<bool> {
    let mut out = vec![false; mesh.corner_tris.len() * 3];
    for (i, tri) in mesh.corner_tris.iter().enumerate() {
        let real = mesh.corner_tri_real_edges(*tri);
        for j in 0..3 {
            out[i * 3 + j] = real[j] >= 0
                && mesh.uv_edge_is_border[real[j] as usize];
        }
    }
    out
}

pub fn build_uv_islands(mesh: &MeshData,
                        mask: &UVIslandsMask,
                        extend_step: f32) -> Vec<UVIsland> {
    let (offsets, indices) = tris_by_island(mesh);
    let near_border = tri_corner_near_border(mesh);
    let mut islands = Vec::new();
    for id in 0..mesh.uv_island_len as usize {
        let mut island = UVIsland { id: id as i32, ..Default::default() };
        let (a, b) = (offsets[id] as usize, offsets[id + 1] as usize);
        for &tri in &indices[a..b] {
            add_primitive(mesh, &mut island, tri as usize, &near_border);
        }
        island.num_original_primitives = island.uv_primitives.len() as i64;
        island.extract_borders();
        if extend_step > 0.0 {
            island.extend_border(mask, id as u16, extend_step, 1);
        }
        islands.push(island);
    }
    islands
}

// ----- mask -----
#[derive(Clone, Debug)]
pub struct MaskTile {
    pub udim_offset: Float2,
    pub tile_resolution: [u16; 2],
    pub mask_resolution: [u16; 2],
    pub mask: Vec<u16>,
}
impl MaskTile {
    pub fn new(udim_offset: Float2, tile_resolution: [u16; 2]) -> Self {
        let mask_resolution = [(tile_resolution[0] >> 2).max(256),
                               (tile_resolution[1] >> 2).max(256)];
        Self { udim_offset, tile_resolution, mask_resolution,
               mask: vec![0xffff;
                   mask_resolution[0] as usize * mask_resolution[1] as usize] }
    }
    pub fn contains(&self, uv: Float2) -> bool {
        let local = [uv[0] - self.udim_offset[0], uv[1] - self.udim_offset[1]];
        (0.0..=1.0).contains(&local[0]) && (0.0..=1.0).contains(&local[1])
    }
    pub fn is_masked_xy(&self, island: u16, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.mask_resolution[0] as i32
            || y >= self.mask_resolution[1] as i32 { return false; }
        self.mask[y as usize * self.mask_resolution[0] as usize + x as usize]
            == island
    }
    pub fn is_masked(&self, island: u16, uv: Float2) -> bool {
        let local = [uv[0] - self.udim_offset[0], uv[1] - self.udim_offset[1]];
        if !(0.0..=1.0).contains(&local[0])
            || !(0.0..=1.0).contains(&local[1]) { return false; }
        let x = ((local[0] * self.mask_resolution[0] as f32) as i32)
            .clamp(0, self.mask_resolution[0] as i32 - 1);
        let y = ((local[1] * self.mask_resolution[1] as f32) as i32)
            .clamp(0, self.mask_resolution[1] as i32 - 1);
        self.is_masked_xy(island, x, y)
    }
    pub fn pixel_size_in_uv_space(&self) -> f32 {
        (1.0 / self.tile_resolution[0].max(1) as f32)
            .min(1.0 / self.tile_resolution[1].max(1) as f32)
    }
}

#[derive(Clone, Debug, Default)]
pub struct UVIslandsMask { pub tiles: Vec<MaskTile> }
impl UVIslandsMask {
    pub fn add_tile(&mut self, udim_offset: Float2, resolution: [u16; 2]) {
        self.tiles.push(MaskTile::new(udim_offset, resolution));
    }
    pub fn find_tile(&self, uv: Float2) -> Option<&MaskTile> {
        self.tiles.iter().find(|t| t.contains(uv))
    }
    pub fn is_masked(&self, island: u16, uv: Float2) -> bool {
        self.find_tile(uv).map_or(false, |t| t.is_masked(island, uv))
    }

    /// Rasterize every island's triangles into the tiles.
    pub fn add(&mut self, mesh: &MeshData) {
        let (offsets, indices) = tris_by_island(mesh);
        for tile in &mut self.tiles {
            for island in 0..mesh.uv_island_len as usize {
                let (a, b) = (offsets[island] as usize,
                              offsets[island + 1] as usize);
                for &tri_i in &indices[a..b] {
                    let tri = mesh.corner_tris[tri_i as usize];
                    let uvs = tri.map(|c| {
                        let uv = mesh.uv_map[c as usize];
                        [uv[0] - tile.udim_offset[0],
                         uv[1] - tile.udim_offset[1]]
                    });
                    rasterize_into_mask(tile, uvs, island as u16);
                }
            }
        }
    }

    pub fn dilate(&mut self, max_iterations: i32) {
        for tile in &mut self.tiles { dilate_tile(tile, max_iterations); }
    }
}

fn cross2(a: Float2, b: Float2) -> f32 { a[0]*b[1] - a[1]*b[0] }

/// Watertight edge-function rasterization into a mask tile.
fn rasterize_into_mask(tile: &mut MaskTile, uvs: [Float2; 3], island: u16) {
    let size = [tile.mask_resolution[0] as i32, tile.mask_resolution[1] as i32];
    let p = uvs.map(|uv| [uv[0] * size[0] as f32, uv[1] * size[1] as f32]);
    if !p.iter().all(|v| v[0].is_finite() && v[1].is_finite()) { return; }
    let mut lo = p[0]; let mut hi = p[0];
    for v in &p[1..] {
        lo = [lo[0].min(v[0]), lo[1].min(v[1])];
        hi = [hi[0].max(v[0]), hi[1].max(v[1])];
    }
    let (xmin, ymin) = ((lo[0].floor() as i32).clamp(0, size[0]),
                        (lo[1].floor() as i32).clamp(0, size[1]));
    let (xmax, ymax) = ((hi[0].ceil() as i32).clamp(0, size[0]),
                        (hi[1].ceil() as i32).clamp(0, size[1]));
    let mut edges = [([0.0; 3], false); 3];
    for i in 0..3 {
        let (mut a, mut b) = (p[i], p[(i + 1) % 3]);
        let c = p[(i + 2) % 3];
        if b[0] < a[0] || (b[0] == a[0] && b[1] < a[1]) {
            std::mem::swap(&mut a, &mut b);
        }
        let d = [b[0]-a[0], b[1]-a[1]];
        edges[i] = ([-d[1], d[0], cross2(a, d)],
                    cross2(d, [c[0]-a[0], c[1]-a[1]]) > 0.0);
    }
    for y in ymin..ymax {
        for x in xmin..xmax {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let inside = edges.iter().all(|(c, pos)| {
                (c[0]*px + c[1]*py + c[2] >= 0.0) == *pos
            });
            if inside {
                tile.mask[y as usize * size[0] as usize + x as usize] = island;
            }
        }
    }
}

fn dilate_x(prev: &[u16], mask: &mut [u16], res: [u16; 2]) -> bool {
    let (w, h) = (res[0] as usize, res[1] as usize);
    let mut changed = false;
    for y in 0..h {
        for x in 0..w {
            let o = y * w + x;
            let mut value = prev[o];
            if value == 0xffff {
                if x != 0 && prev[o - 1] != 0xffff {
                    value = prev[o - 1]; changed = true;
                } else if x + 1 < w && prev[o + 1] != 0xffff {
                    value = prev[o + 1]; changed = true;
                }
            }
            mask[o] = value;
        }
    }
    changed
}
fn dilate_y(prev: &[u16], mask: &mut [u16], res: [u16; 2]) -> bool {
    let (w, h) = (res[0] as usize, res[1] as usize);
    let mut changed = false;
    for y in 0..h {
        for x in 0..w {
            let o = y * w + x;
            let mut value = prev[o];
            if value == 0xffff {
                if y != 0 && prev[o - w] != 0xffff {
                    value = prev[o - w]; changed = true;
                } else if y + 1 < h && prev[o + w] != 0xffff {
                    value = prev[o + w]; changed = true;
                }
            }
            mask[o] = value;
        }
    }
    changed
}
fn dilate_tile(tile: &mut MaskTile, max_iterations: i32) {
    let mut scratch = vec![0xffff; tile.mask.len()];
    for _ in 0..max_iterations {
        let mut changed = dilate_x(&tile.mask.clone(), &mut scratch,
                                   tile.mask_resolution);
        changed |= dilate_y(&scratch.clone(), &mut tile.mask,
                            tile.mask_resolution);
        if !changed { break; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Two quads sharing an edge; UVs continuous or split by `seam`.
    fn two_quads(seam: bool) -> MeshData {
        // verts 0..5: quad A (0,1,2,3), quad B (1,4,5,2) sharing 1-2.
        let pos = vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],
                       [0.0,1.0,0.0],[2.0,0.0,0.0],[2.0,1.0,0.0]];
        // Seam: B's shared-edge UVs move off A's (0.5 -> 0.75). A
        // 0.5 shift would collapse B onto the line u == 1 (zero
        // area), whose border can never be CCW upstream either.
        let shift = if seam { 0.25 } else { 0.0 };
        let uv = vec![
            [0.0,0.0],[0.5,0.0],[0.5,1.0],[0.0,1.0],       // A corners
            [0.5+shift,0.0],[1.0,0.0],[1.0,1.0],[0.5+shift,1.0], // B
        ];
        MeshData::new(
            vec![0,4,8],
            vec![[0,1,2],[0,2,3],[4,5,6],[4,6,7]],
            vec![0,1,2,3, 1,4,5,2],
            vec![0,1,2,3, 4,5,6,1], // edge 1 = shared (1,2) both faces
            vec![[0,1],[1,2],[2,3],[3,0],[1,4],[4,5],[5,2]],
            uv, pos)
    }
    #[test]
    fn continuous_uv_one_island() {
        let mesh = two_quads(false);
        assert_eq!(mesh.uv_island_len, 1);
        assert!(!mesh.uv_edge_is_border[1]);
    }
    #[test]
    fn seam_splits_islands() {
        let mesh = two_quads(true);
        assert_eq!(mesh.uv_island_len, 2);
        assert!(mesh.uv_edge_is_border[1]);
    }
    #[test]
    fn build_islands_and_borders() {
        let mesh = two_quads(true);
        let mask = UVIslandsMask::default();
        let islands = build_uv_islands(&mesh, &mask, 0.0);
        assert_eq!(islands.len(), 2);
        for isl in &islands {
            assert_eq!(isl.uv_primitives.len(), 2);
            assert_eq!(isl.borders.len(), 1);
            assert!(isl.borders[0].is_ccw(isl));
            assert_eq!(isl.borders[0].edges.len(), 4);
        }
    }
    #[test]
    fn mask_rasterize_and_dilate() {
        let mesh = two_quads(false);
        let mut mask = UVIslandsMask::default();
        mask.add_tile([0.0,0.0], [1024,1024]);
        mask.add(&mesh);
        assert!(mask.is_masked(0, [0.25, 0.5]));
        assert!(mask.is_masked(0, [0.75, 0.5]));
        let before = mask.tiles[0].mask.iter()
            .filter(|&&v| v != 0xffff).count();
        mask.dilate(4);
        let after = mask.tiles[0].mask.iter()
            .filter(|&&v| v != 0xffff).count();
        assert!(after >= before);
    }
    #[test]
    fn disjoint_set_ids() {
        let mut set = DisjointSet::new(5);
        set.join(0, 2); set.join(2, 4); set.join(1, 3);
        assert_eq!(set.reduced_ids(), vec![0,1,0,1,0]);
    }
    #[test]
    fn border_extension_adds_primitives() {
        let mesh = two_quads(true);
        let mut mask = UVIslandsMask::default();
        mask.add_tile([0.0,0.0], [1024,1024]);
        mask.add(&mesh);
        mask.dilate(16);
        let islands = build_uv_islands(&mesh, &mask, 0.01);
        assert!(islands[0].uv_primitives.len()
                > islands[0].num_original_primitives as usize);
    }
}
