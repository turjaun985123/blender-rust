//! Rust port of upstream `source/blender/bmesh/operators/bmo_beautify.cc`.
//! Status: written (written, unverified; no build run).
//! Thin operator wrapper: mark input triangles, keep rotatable manifold
//! edges whose two faces are both marked, delegate the iterative edge
//! rotation to `BeautifyFill` (upstream `BM_mesh_beautify_fill`, in
//! bmesh_tools), report new edges/faces. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_beautify.cc";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";
use std::collections::HashSet;
pub const ELE_NEW: u16 = 1;
pub const FACE_MARK: u16 = 2;
/// Restrict flags forwarded to the fill (symbolic values).
pub const VERT_RESTRICT_TAG: u16 = 1 << 0;
/// Prevents rotation flipping face direction.
pub const EDGE_RESTRICT_DEGENERATE: u16 = 1 << 1;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct EdgeId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct FaceId(pub usize);
#[derive(Clone, Debug)]
pub struct Face { pub verts: Vec<usize>, pub tool_flags: u16 }
#[derive(Clone, Debug)]
pub struct Edge { pub verts: [usize; 2], pub faces: Vec<FaceId>, pub tagged: bool }
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub edges: Vec<Edge>, pub faces: Vec<Face> }
impl Mesh {
    /// `BM_edge_rotate_check` in this model: manifold edge shared by
    /// exactly two triangles forming a quad (4 distinct verts).
    pub fn edge_rotate_check(&self, e: EdgeId) -> bool {
        let edge = &self.edges[e.0];
        if edge.faces.len() != 2 { return false; }
        let (a, b) = (&self.faces[edge.faces[0].0], &self.faces[edge.faces[1].0]);
        if a.verts.len() != 3 || b.verts.len() != 3 { return false; }
        let mut vs: Vec<usize> = a.verts.iter().chain(&b.verts).copied().collect();
        vs.sort_unstable(); vs.dedup();
        vs.len() == 4 && edge.verts.iter().all(|v| vs.contains(v))
    }
}
pub trait BeautifyFill {
    /// Rotate `edges` until no improvement; flag created geometry
    /// `ELE_NEW` (faces also keep `FACE_MARK`). Returns new geom ids.
    fn beautify_fill(&mut self, mesh: &mut Mesh, edges: &[EdgeId],
        restrict_flags: u16, method: i16) -> (Vec<EdgeId>, Vec<FaceId>);
}
#[derive(Clone, Copy, Debug)]
pub struct BeautifyParams { pub use_restrict_tag: bool, pub method: i16 }
pub struct BeautifyOutput { pub edges: Vec<EdgeId>, pub faces: Vec<FaceId>,
    pub candidate_edges: Vec<EdgeId> }

pub fn beautify_fill_exec<F: BeautifyFill>(mesh: &mut Mesh, filler: &mut F,
    params: BeautifyParams, faces_in: &[FaceId], edges_in: &[EdgeId]) -> BeautifyOutput {
    for &f in faces_in {
        if mesh.faces[f.0].verts.len() == 3 { mesh.faces[f.0].tool_flags |= FACE_MARK; }
    }
    for e in &mut mesh.edges { e.tagged = false; }
    let candidates: Vec<EdgeId> = edges_in.iter().copied().filter(|&e| {
        mesh.edge_rotate_check(e) && mesh.edges[e.0].faces.iter()
            .all(|f| mesh.faces[f.0].tool_flags & FACE_MARK != 0)
    }).collect();
    let flags = (if params.use_restrict_tag { VERT_RESTRICT_TAG } else { 0 })
        | EDGE_RESTRICT_DEGENERATE;
    let (edges, faces) = filler.beautify_fill(mesh, &candidates, flags, params.method);
    BeautifyOutput { edges, faces, candidate_edges: candidates }
}
/// Reference filler: flips each candidate diagonal once if the other
/// diagonal is shorter (method ignored). Real beautify scoring lives in
/// bmesh_tools upstream; this keeps the wrapper testable end-to-end.
pub struct ShortestDiagonalFill { pub coords: Vec<[f32; 3]> }
impl BeautifyFill for ShortestDiagonalFill {
    fn beautify_fill(&mut self, mesh: &mut Mesh, edges: &[EdgeId],
        _flags: u16, _method: i16) -> (Vec<EdgeId>, Vec<FaceId>) {
        let mut out_e = Vec::new(); let mut out_f = Vec::new();
        let seen: HashSet<EdgeId> = edges.iter().copied().collect();
        for &e in &seen {
            if !mesh.edge_rotate_check(e) { continue; }
            let fids = mesh.edges[e.0].faces.clone();
            let others: Vec<usize> = fids.iter()
                .flat_map(|f| mesh.faces[f.0].verts.iter().copied())
                .filter(|v| !mesh.edges[e.0].verts.contains(v)).collect();
            if others.len() != 2 { continue; }
            let d = |a: usize, b: usize| { let (p, q) = (self.coords[a], self.coords[b]);
                (p[0]-q[0]).powi(2) + (p[1]-q[1]).powi(2) + (p[2]-q[2]).powi(2) };
            if d(others[0], others[1]) < d(mesh.edges[e.0].verts[0], mesh.edges[e.0].verts[1]) {
                mesh.edges[e.0].verts = [others[0], others[1]];
                for (i, &f) in fids.iter().enumerate() {
                    mesh.faces[f.0].verts = vec![others[0], others[1],
                        mesh.edges[e.0].verts[i % 2]];
                    mesh.faces[f.0].tool_flags |= ELE_NEW;
                    out_f.push(f);
                }
                out_e.push(e);
            }
        }
        (out_e, out_f)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn only_marked_triangle_pairs_are_candidates() {
        let mut m = Mesh {
            edges: vec![Edge { verts: [0, 2], faces: vec![FaceId(0), FaceId(1)], tagged: true }],
            faces: vec![Face { verts: vec![0,1,2], tool_flags: 0 },
                        Face { verts: vec![0,2,3], tool_flags: 0 }] };
        let mut fill = ShortestDiagonalFill {
            coords: vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]] };
        let out = beautify_fill_exec(&mut m, &mut fill,
            BeautifyParams { use_restrict_tag: false, method: 0 },
            &[FaceId(0)], &[EdgeId(0)]);
        assert!(out.candidate_edges.is_empty()); // face 1 unmarked
        let out = beautify_fill_exec(&mut m, &mut fill,
            BeautifyParams { use_restrict_tag: true, method: 0 },
            &[FaceId(0), FaceId(1)], &[EdgeId(0)]);
        assert_eq!(out.candidate_edges, vec![EdgeId(0)]);
    }
}
