//! Rust port of upstream `source/blender/bmesh/operators/bmo_create.cc`.
//! Status: written-partial (written, unverified; no build run).
//! Contextual create (F-key): 2 verts -> edge; edge ring + one free vert
//! -> two edges then fill; edgenet/edgeloop cycle fill; dissolve shared
//! faces; vertex-cloud ngon sorted radially. Omissions: upstream
//! sub-operators (edgenet_prepare/fill, dissolve_faces, edgeloop_fill)
//! are reduced to cycle extraction / pairwise face merge here, and
//! attribute copying is not modelled. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_create.cc";
pub const ORIGINAL_LINES: u32 = 299;
pub const STATUS: &str = "written-partial";
use std::collections::{HashMap, HashSet};
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct VertId(pub usize);
pub type EdgeKey = (VertId, VertId);
pub fn edge_key(a: VertId, b: VertId) -> EdgeKey { if a <= b { (a,b) } else { (b,a) } }
#[derive(Clone, Debug)]
pub struct Face { pub verts: Vec<VertId>, pub mat_nr: i16, pub smooth: bool }
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub coords: Vec<[f32;3]>, pub edges: HashSet<EdgeKey>,
    pub faces: Vec<Face> }
impl Mesh {
    pub fn edge_create_no_double(&mut self, a: VertId, b: VertId) -> EdgeKey {
        let k = edge_key(a, b); self.edges.insert(k); k
    }
    pub fn face_exists(&self, verts: &[VertId]) -> bool {
        let mut key = verts.to_vec(); key.sort();
        self.faces.iter().any(|f| { let mut k = f.verts.clone(); k.sort(); k == key })
    }
}
#[derive(Clone, Default, Debug)]
pub struct GeomInput { pub verts: Vec<VertId>, pub edges: Vec<EdgeKey>,
    pub faces: Vec<usize> }
#[derive(Clone, Default, Debug)]
pub struct CreateOutput { pub edges_out: Vec<EdgeKey>, pub faces_out: Vec<usize> }

/// Order verts of a simple cycle from an edge set, if one exists using
/// every edge exactly once (each vert degree 2, single component).
pub fn cycle_from_edges(edges: &[EdgeKey]) -> Option<Vec<VertId>> {
    if edges.len() < 3 { return None; }
    let mut adj: HashMap<VertId, Vec<VertId>> = HashMap::new();
    for &(a, b) in edges { adj.entry(a).or_default().push(b);
                           adj.entry(b).or_default().push(a); }
    if adj.values().any(|v| v.len() != 2) { return None; }
    let start = edges[0].0;
    let mut out = vec![start];
    let (mut prev, mut cur) = (None, start);
    loop {
        let next = adj[&cur].iter().copied().find(|v| Some(*v) != prev)?;
        if next == start { break; }
        out.push(next); prev = Some(cur); cur = next;
        if out.len() > edges.len() { return None; }
    }
    if out.len() == edges.len() { Some(out) } else { None }
}
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn cross(a:[f32;3],b:[f32;3])->[f32;3]{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
/// Sort a vertex cloud radially around its centroid in its best-fit
/// plane (Newell-style normal from centroid fan).
pub fn sort_radial_plane(coords: &[[f32;3]], verts: &mut [VertId]) {
    if verts.len() < 3 { return; }
    let mut c = [0.0f32;3];
    for v in verts.iter() { let p = coords[v.0];
        c = [c[0]+p[0], c[1]+p[1], c[2]+p[2]]; }
    let n = verts.len() as f32; c = [c[0]/n, c[1]/n, c[2]/n];
    // Plane normal: smallest principal axis approximated by fan cross sum
    // of the input order; fall back to +Z for degenerate clouds.
    let mut normal = [0.0f32;3];
    for i in 0..verts.len() {
        let cr = cross(sub(coords[verts[i].0], c),
                       sub(coords[verts[(i+1)%verts.len()].0], c));
        normal = [normal[0]+cr[0], normal[1]+cr[1], normal[2]+cr[2]];
    }
    if dot(normal, normal) < 1e-12 { normal = [0.,0.,1.]; }
    let nl = dot(normal, normal).sqrt();
    let normal = [normal[0]/nl, normal[1]/nl, normal[2]/nl];
    let axis = if normal[0].abs() < 0.9 { [1.,0.,0.] } else { [0.,1.,0.] };
    let u = cross(normal, axis); let ul = dot(u,u).sqrt().max(1e-12);
    let u = [u[0]/ul, u[1]/ul, u[2]/ul];
    let v = cross(normal, u);
    verts.sort_by(|a, b| {
        let ang = |p: VertId| { let d = sub(coords[p.0], c);
            dot(d, v).atan2(dot(d, u)) };
        ang(*a).partial_cmp(&ang(*b)).unwrap_or(std::cmp::Ordering::Equal)
    });
}

pub fn contextual_create_exec(mesh: &mut Mesh, input: &GeomInput,
    mat_nr: i16, use_smooth: bool) -> CreateOutput {
    let (totv, mut tote, totf) = (input.verts.len(), input.edges.len(), input.faces.len());
    let mut out = CreateOutput::default();
    let mut edges: Vec<EdgeKey> = input.edges.clone();
    // Two verts only: create the edge and finish.
    if totv == 2 && tote == 0 && totf == 0 {
        out.edges_out.push(mesh.edge_create_no_double(input.verts[0], input.verts[1]));
        return out;
    }
    // Edge path + one free vert: close the ring with two edges.
    if totf == 0 && totv >= 4 && totv == tote + 2 {
        let mut degree: HashMap<VertId, usize> = HashMap::new();
        for &(a, b) in &edges { *degree.entry(a).or_default() += 1;
                                *degree.entry(b).or_default() += 1; }
        let (mut free, mut ends, mut ok) = (None, Vec::new(), true);
        for &v in &input.verts {
            match degree.get(&v).copied().unwrap_or(0) {
                0 => if free.replace(v).is_some() { ok = false; },
                1 => ends.push(v),
                2 => {}
                _ => ok = false,
            }
        }
        if ok && ends.len() == 2 {
            if let Some(f) = free {
                for e in ends { edges.push(mesh.edge_create_no_double(f, e)); tote += 1; }
            }
        }
    }
    // Edgenet / edgeloop fill: a simple cycle becomes a face.
    if tote != 0 {
        if let Some(cycle) = cycle_from_edges(&edges) {
            if !mesh.face_exists(&cycle) {
                for i in 0..cycle.len() {
                    mesh.edge_create_no_double(cycle[i], cycle[(i+1)%cycle.len()]);
                }
                mesh.faces.push(Face { verts: cycle, mat_nr, smooth: use_smooth });
                out.faces_out.push(mesh.faces.len() - 1);
                return out;
            }
        }
    }
    // Dissolve: merge input faces sharing an edge, pairwise.
    if totf != 0 {
        let mut region: Vec<usize> = Vec::new();
        let mut used: HashSet<usize> = HashSet::new();
        for &fid in &input.faces {
            if used.contains(&fid) { continue; }
            let mut merged = mesh.faces[fid].verts.clone();
            for &other in &input.faces {
                if other == fid || used.contains(&other) { continue; }
                let shared: Vec<VertId> = mesh.faces[other].verts.iter().copied()
                    .filter(|v| merged.contains(v)).collect();
                if shared.len() == 2 {
                    // Splice: walk merged, insert other's non-shared run.
                    let o = &mesh.faces[other].verts;
                    let start = o.iter().position(|v| *v == shared[0]).unwrap();
                    let mut run = Vec::new(); let mut i = start;
                    loop { i = (i+1)%o.len(); if o[i] == shared[1] { break; }
                           run.push(o[i]); }
                    if let Some(p) = merged.iter().position(|v| *v == shared[0]) {
                        for (k, v) in run.iter().enumerate() {
                            merged.insert(p+1+k, *v);
                        }
                        used.insert(other);
                    }
                }
            }
            if merged.len() > mesh.faces[fid].verts.len() {
                mesh.faces[fid].verts = merged;
                region.push(fid); used.insert(fid);
            }
        }
        if !region.is_empty() { out.faces_out = region; return out; }
        if totf == 1 { return out; } // single face: do not fall through
    }
    // Vertex cloud: radial-sort and make an ngon.
    if totv > 2 {
        let mut verts = input.verts.clone();
        sort_radial_plane(&mesh.coords, &mut verts);
        if !mesh.face_exists(&verts) {
            for i in 0..verts.len() {
                mesh.edge_create_no_double(verts[i], verts[(i+1)%verts.len()]);
            }
            mesh.faces.push(Face { verts, mat_nr, smooth: use_smooth });
            out.faces_out.push(mesh.faces.len() - 1);
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn mesh4() -> Mesh { Mesh { coords: vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],
        edges: HashSet::new(), faces: vec![] } }
    #[test] fn edge_cycle_and_cloud() {
        let mut m = mesh4();
        let out = contextual_create_exec(&mut m, &GeomInput {
            verts: vec![VertId(0), VertId(1)], ..Default::default() }, 0, false);
        assert_eq!(out.edges_out.len(), 1);
        let mut m = mesh4();
        let out = contextual_create_exec(&mut m, &GeomInput {
            verts: (0..4).map(VertId).collect(),
            edges: vec![edge_key(VertId(0),VertId(1)), edge_key(VertId(1),VertId(2)),
                        edge_key(VertId(2),VertId(3))], faces: vec![] }, 2, true);
        // Path 0-1-2-3 has no free vert (totv != tote+2): cloud fill.
        assert_eq!(out.faces_out.len(), 1);
        assert_eq!(m.faces[0].mat_nr, 2);
        assert!(m.faces[0].smooth);
        // Free-vert special case: path of 3 edges over verts 0,1,2 plus
        // free vert 3 with a 4th vert present.
        let mut m = Mesh { coords: vec![[0.,0.,0.],[1.,0.,0.],[2.,0.,0.],[1.,1.,0.],[3.,0.,0.]],
            edges: HashSet::new(), faces: vec![] };
        let out = contextual_create_exec(&mut m, &GeomInput {
            verts: (0..5).map(VertId).collect(),
            edges: vec![edge_key(VertId(0),VertId(1)), edge_key(VertId(1),VertId(2)),
                        edge_key(VertId(2),VertId(4))], faces: vec![] }, 0, false);
        assert_eq!(out.faces_out.len(), 1);
        assert_eq!(m.faces[0].verts.len(), 5);
    }
}
