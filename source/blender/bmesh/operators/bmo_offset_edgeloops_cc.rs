//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_offset_edgeloops.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Simple edge offset (topology only; actual offset is done afterwards by
//! edge-slide): boundary verts are those touched by both tagged (input)
//! and untagged edges. Untagged edges at boundary verts are split at the
//! vert, creating new verts; faces around a boundary vert are then split
//! by connecting the new verts flanking it, forming the offset loop.
//! `use_cap_endpoint` controls capping at chain endpoints (verts with a
//! single tagged edge); without it endpoint caps are joined away.
//! Omissions: the >4-gon walk-back split path (`bm_face_split_walk_back`)
//! is approximated by the same flank-connect split, loop custom-data
//! interpolation on splits, and slot plumbing. Self-contained index mesh;
//! new verts start coincident with their source (upstream OFFSET = 0).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_offset_edgeloops.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 278;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};
pub type Vec3 = [f32; 3];

#[derive(Clone, Debug)]
pub struct Face { pub verts: Vec<usize>, pub alive: bool }
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub vert_alive: Vec<bool>,
    pub edges: Vec<[usize; 2]>,
    pub edge_alive: Vec<bool>,
    pub faces: Vec<Face>,
}
impl Mesh {
    pub fn add_vert(&mut self, co: Vec3) -> usize {
        self.verts.push(co);
        self.vert_alive.push(true);
        self.verts.len() - 1
    }
    pub fn add_edge(&mut self, a: usize, b: usize) -> usize {
        if let Some(e) = self.edges.iter().position(|&e| e == [a, b] || e == [b, a]) {
            if self.edge_alive[e] { return e; }
        }
        self.edges.push([a, b]);
        self.edge_alive.push(true);
        self.edges.len() - 1
    }
    fn edges_of_vert(&self, v: usize) -> Vec<usize> {
        self.edges.iter().enumerate()
            .filter(|(i, e)| self.edge_alive[*i] && e.contains(&v))
            .map(|(i, _)| i).collect()
    }
}

/// Slots: `edges`, `use_cap_endpoint`. Out: `edges.out`.
#[derive(Clone, Debug)]
pub struct OffsetEdgeloopsParams {
    pub edges: Vec<usize>,
    pub use_cap_endpoint: bool,
}

/// `bmo_offset_edgeloops_exec`; returns `edges.out` (new offset edges).
pub fn offset_edgeloops_exec(mesh: &mut Mesh,
                             params: &OffsetEdgeloopsParams) -> Vec<usize> {
    let tagged: HashSet<usize> = params.edges.iter().copied()
        .filter(|&e| e < mesh.edges.len() && mesh.edge_alive[e]).collect();
    if tagged.is_empty() { return Vec::new(); }

    // Boundary verts: mixed tagged/untagged incident edges.
    let mut boundary: Vec<usize> = Vec::new();
    let mut seen: HashSet<usize> = HashSet::new();
    for &ei in &tagged {
        for v in mesh.edges[ei] {
            if !seen.insert(v) { continue; }
            let incident = mesh.edges_of_vert(v);
            let has_tagged = incident.iter().any(|e| tagged.contains(e));
            let has_untagged = incident.iter().any(|e| !tagged.contains(e));
            if has_tagged && has_untagged { boundary.push(v); }
        }
    }
    if boundary.is_empty() { return Vec::new(); }
    let boundary_set: HashSet<usize> = boundary.iter().copied().collect();
    // Endpoints: exactly one tagged edge.
    let endpoints: HashSet<usize> = boundary.iter().copied().filter(|&v| {
        mesh.edges_of_vert(v).iter().filter(|e| tagged.contains(e)).count() == 1
    }).collect();

    // Split untagged edges at boundary verts. New vert sits at the
    // boundary vert (OFFSET = 0); faces using the edge gain the new vert
    // next to the boundary vert. Remember splits per (vert, other vert).
    let orig_vert_count = mesh.verts.len();
    let mut split_vert: HashMap<(usize, usize), usize> = HashMap::new();
    let mut faces_touched: HashSet<usize> = HashSet::new();
    for &v in &boundary {
        for ei in mesh.edges_of_vert(v) {
            if tagged.contains(&ei) { continue; }
            let [a, b] = mesh.edges[ei];
            let other = if a == v { b } else { a };
            if split_vert.contains_key(&(v, other)) { continue; }
            let nv = mesh.add_vert(mesh.verts[v]);
            split_vert.insert((v, other), nv);
            // Rewire edge v-other to nv-other, add stub v-nv.
            mesh.edges[ei] = if a == v { [nv, b] } else { [a, nv] };
            mesh.add_edge(v, nv);
            // Insert nv into faces along edge v->other / other->v.
            for (fi, face) in mesh.faces.iter_mut().enumerate() {
                if !face.alive { continue; }
                let ring = face.verts.clone();
                for i in 0..ring.len() {
                    let (x, y) = (ring[i], ring[(i + 1) % ring.len()]);
                    if (x == v && y == other) || (x == other && y == v) {
                        let insert_at = if x == v { i + 1 } else { i + 1 };
                        face.verts.insert(insert_at % (ring.len() + 1), nv);
                        // Inserting at wrap position: if i is last, nv
                        // belongs at end (between other and v) — the
                        // modulo above puts it at index len, correct.
                        faces_touched.insert(fi);
                        break;
                    }
                }
            }
        }
    }
    let is_new = |v: usize| v >= orig_vert_count;

    // Split touched faces at boundary verts flanked by new verts:
    // ring [..., prev_new, v, next_new, ...] -> cap triangle +
    // main face with v removed (new edge prev_new-next_new).
    let mut edges_out = Vec::new();
    let touched: Vec<usize> = faces_touched.into_iter().collect();
    for fi in touched {
        // A face may need several splits (two boundary verts); loop
        // until no flanked boundary vert remains in any piece.
        let mut pieces = vec![fi];
        let mut guard = 0;
        while let Some(piece) = pieces.pop() {
            guard += 1;
            if guard > 64 { break; }
            let ring = mesh.faces[piece].verts.clone();
            let n = ring.len();
            if n < 4 { continue; }
            let mut split_at: Option<usize> = None;
            for i in 0..n {
                let v = ring[i];
                if !boundary_set.contains(&v) || is_new(v) { continue; }
                let prev = ring[(i + n - 1) % n];
                let next = ring[(i + 1) % n];
                if is_new(prev) && is_new(next) {
                    split_at = Some(i);
                    break;
                }
            }
            let Some(i) = split_at else { continue };
            let v = ring[i];
            let prev = ring[(i + n - 1) % n];
            let next = ring[(i + 1) % n];
            let cap = !endpoints.contains(&v) || params.use_cap_endpoint;
            // Main face: ring without v.
            let main: Vec<usize> = ring.iter().enumerate()
                .filter(|&(j, _)| j != i).map(|(_, &x)| x).collect();
            mesh.faces[piece].verts = main;
            if cap && n > 3 {
                let cap_face = mesh.faces.len();
                mesh.faces.push(Face { verts: vec![prev, v, next], alive: true });
                let _ = cap_face;
            }
            let e = mesh.add_edge(prev, next);
            if !edges_out.contains(&e) { edges_out.push(e); }
            pieces.push(piece);
        }
    }

    if !params.use_cap_endpoint {
        // Join away endpoint split verts that ended up as edge pairs:
        // a new vert with exactly two live edges, one to an endpoint,
        // is merged into that endpoint in faces/edges.
        let mut merge: HashMap<usize, usize> = HashMap::new();
        for (&(v, _), &nv) in &split_vert {
            if endpoints.contains(&v) && mesh.edges_of_vert(nv).len() <= 2 {
                merge.insert(nv, v);
            }
        }
        if !merge.is_empty() {
            for face in mesh.faces.iter_mut() {
                for x in face.verts.iter_mut() {
                    if let Some(&t) = merge.get(x) { *x = t; }
                }
                face.verts.dedup();
                if face.verts.len() > 1
                    && face.verts.first() == face.verts.last() {
                    face.verts.pop();
                }
                if face.verts.len() < 3 { face.alive = false; }
            }
            for (i, e) in mesh.edges.iter_mut().enumerate() {
                for x in e.iter_mut() {
                    if let Some(&t) = merge.get(x) { *x = t; }
                }
                if e[0] == e[1] { mesh.edge_alive[i] = false; }
            }
            for (&nv, _) in &merge { mesh.vert_alive[nv] = false; }
            edges_out.retain(|&e| mesh.edge_alive[e]);
        }
    }
    edges_out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid_3x2() -> (Mesh, Vec<usize>) {
        // 4x3 verts, 3x2 quads. Tagged: middle horizontal edge row.
        let mut mesh = Mesh::default();
        for y in 0..3 {
            for x in 0..4 {
                mesh.add_vert([x as f32, y as f32, 0.0]);
            }
        }
        let idx = |x: usize, y: usize| y * 4 + x;
        let mut tagged = Vec::new();
        for y in 0..3 {
            for x in 0..3 {
                let e = mesh.add_edge(idx(x, y), idx(x + 1, y));
                if y == 1 { tagged.push(e); }
            }
        }
        for y in 0..2 {
            for x in 0..4 {
                mesh.add_edge(idx(x, y), idx(x, y + 1));
            }
        }
        for y in 0..2 {
            for x in 0..3 {
                mesh.faces.push(Face {
                    verts: vec![idx(x, y), idx(x + 1, y), idx(x + 1, y + 1), idx(x, y + 1)],
                    alive: true,
                });
            }
        }
        (mesh, tagged)
    }
    #[test]
    fn offset_creates_parallel_loop_edges() {
        let (mut mesh, tagged) = grid_3x2();
        let faces_before = mesh.faces.len();
        let out = offset_edgeloops_exec(&mut mesh, &OffsetEdgeloopsParams {
            edges: tagged, use_cap_endpoint: true,
        });
        assert!(!out.is_empty(), "expected new offset edges");
        assert!(mesh.faces.len() > faces_before);
        assert!(mesh.faces.iter().filter(|f| f.alive)
            .all(|f| f.verts.len() >= 3));
    }
    #[test]
    fn no_boundary_verts_noop() {
        // Isolated tagged edge: both verts only have tagged edges.
        let mut mesh = Mesh::default();
        mesh.add_vert([0.0, 0.0, 0.0]);
        mesh.add_vert([1.0, 0.0, 0.0]);
        let e = mesh.add_edge(0, 1);
        let out = offset_edgeloops_exec(&mut mesh, &OffsetEdgeloopsParams {
            edges: vec![e], use_cap_endpoint: true,
        });
        assert!(out.is_empty());
    }
    #[test]
    fn uncapped_endpoints_still_offset() {
        let (mut mesh, tagged) = grid_3x2();
        let out = offset_edgeloops_exec(&mut mesh, &OffsetEdgeloopsParams {
            edges: tagged, use_cap_endpoint: false,
        });
        assert!(!out.is_empty());
    }
}
