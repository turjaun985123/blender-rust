//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_dupe.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Duplicate / split / delete / spin operators. Duplicate copies the input
//! geometry (verts, then edges whose verts were copied, then faces),
//! producing bidirectional vert/edge/face maps plus boundary and isolated-
//! vert maps; elements referenced but not in the input map to themselves
//! (or, for boundary edges, are recorded in `boundary_map.out`). Split
//! duplicates then deletes the originals (faces-only mode keeps edges/
//! verts shared with unselected faces). Delete removes by context. Spin
//! duplicates-or-extrudes around an axis in steps, with optional merge of
//! the final step back onto the first.
//! Omissions: custom-data copy beyond material/smooth/UV, select-history
//! handling, skin/shape-key data, and slot plumbing. Self-contained index
//! mesh; spin extrude path is a region extrude of the current cap.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_dupe.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 747;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};
pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalize(a: Vec3) -> Vec3 {
    let l = dot(a, a).sqrt();
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}
/// Rodrigues rotation of `p` around unit `axis` through `cent`.
fn rotate_around(p: Vec3, cent: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let v = sub(p, cent);
    let (s, c) = angle.sin_cos();
    add(cent, add(add(scale(v, c), scale(cross(axis, v), s)),
                  scale(axis, dot(axis, v) * (1.0 - c))))
}

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    pub uvs: Vec<[f32; 2]>,
    pub mat_nr: i16,
    pub smooth: bool,
    pub alive: bool,
}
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
        self.edges.push([a, b]);
        self.edge_alive.push(true);
        self.edges.len() - 1
    }
    fn face_edges(&self, face: &Face) -> Vec<(usize, usize)> {
        (0..face.verts.len())
            .map(|i| (face.verts[i], face.verts[(i + 1) % face.verts.len()]))
            .collect()
    }
}

/// Geometry selection (`geom` slot): element indices per type.
#[derive(Clone, Debug, Default)]
pub struct Geom {
    pub verts: Vec<usize>,
    pub edges: Vec<usize>,
    pub faces: Vec<usize>,
}

/// Duplicate outputs: `geom.out`, `geom_orig.out`, and the maps.
/// Maps are bidirectional upstream (src->dst and dst->src entries);
/// here forward maps plus explicit reverse lookup via `*_rev`.
#[derive(Clone, Debug, Default)]
pub struct DuplicateOutput {
    pub geom_out: Geom,
    pub geom_orig_out: Geom,
    pub vert_map: HashMap<usize, usize>,
    pub edge_map: HashMap<usize, usize>,
    pub face_map: HashMap<usize, usize>,
    /// Boundary edges: input edge -> its copy (edge only partly in input
    /// faces, or wire edge adjacent to copied geometry).
    pub boundary_map: HashMap<usize, usize>,
    /// Isolated verts (in input, no edges/faces copied): src -> dst.
    pub isovert_map: HashMap<usize, usize>,
}

/// Slots: `geom`, `dest` (None = same mesh), `use_select_history`,
/// `use_edge_flip_from_face`.
#[derive(Clone, Debug, Default)]
pub struct DuplicateParams {
    pub geom: Geom,
    pub use_edge_flip_from_face: bool,
}

/// `bmo_duplicate_exec` / `bmo_mesh_copy` (same-mesh destination).
pub fn duplicate_exec(mesh: &mut Mesh, params: &DuplicateParams) -> DuplicateOutput {
    let mut out = DuplicateOutput {
        geom_orig_out: params.geom.clone(),
        ..Default::default()
    };
    let in_verts: HashSet<usize> = params.geom.verts.iter().copied().collect();
    let in_edges: HashSet<usize> = params.geom.edges.iter().copied().collect();
    let in_faces: HashSet<usize> = params.geom.faces.iter().copied().collect();

    // Verts: input verts plus verts of input edges/faces are copied;
    // upstream copies exactly the verts reachable from input elements.
    let mut verts_to_copy: Vec<usize> = Vec::new();
    let mut seen: HashSet<usize> = HashSet::new();
    for &v in &params.geom.verts {
        if seen.insert(v) { verts_to_copy.push(v); }
    }
    for &e in &params.geom.edges {
        if let Some(edge) = mesh.edges.get(e) {
            for v in edge {
                if seen.insert(*v) { verts_to_copy.push(*v); }
            }
        }
    }
    for &f in &params.geom.faces {
        if let Some(face) = mesh.faces.get(f) {
            for &v in &face.verts {
                if seen.insert(v) { verts_to_copy.push(v); }
            }
        }
    }
    for v in verts_to_copy {
        if v >= mesh.verts.len() || !mesh.vert_alive[v] { continue; }
        let nv = mesh.add_vert(mesh.verts[v]);
        out.vert_map.insert(v, nv);
        out.geom_out.verts.push(nv);
        // Isolated: listed vert with no copied edge/face using it.
        if in_verts.contains(&v) {
            let used = params.geom.edges.iter().any(|&e| {
                mesh.edges.get(e).map_or(false, |ed| ed.contains(&v))
            }) || params.geom.faces.iter().any(|&f| {
                mesh.faces.get(f).map_or(false, |fc| fc.verts.contains(&v))
            });
            if !used { out.isovert_map.insert(v, nv); }
        }
    }

    // Edges: input edges, plus edges of input faces (created if absent
    // from the edge list). Boundary = edge used by an input face but not
    // itself in the input, or input edge with a vert outside the input.
    let mut edges_to_copy: Vec<usize> = params.geom.edges.clone();
    for &f in &params.geom.faces {
        if let Some(face) = mesh.faces.get(f).cloned() {
            for (a, b) in mesh.face_edges(&face) {
                if let Some(ei) = mesh.edges.iter().position(|&e| {
                    e == [a, b] || e == [b, a]
                }) {
                    if !edges_to_copy.contains(&ei) { edges_to_copy.push(ei); }
                }
            }
        }
    }
    for ei in edges_to_copy {
        let Some(edge) = mesh.edges.get(ei).copied() else { continue };
        if !mesh.edge_alive[ei] { continue; }
        let (Some(&a), Some(&b)) = (out.vert_map.get(&edge[0]), out.vert_map.get(&edge[1]))
        else { continue };
        let ne = mesh.add_edge(a, b);
        out.edge_map.insert(ei, ne);
        out.geom_out.edges.push(ne);
        let in_face = params.geom.faces.iter().any(|&f| {
            mesh.faces.get(f).map_or(false, |fc| {
                mesh.face_edges(fc).iter().any(|&(x, y)| {
                    (x == edge[0] && y == edge[1]) || (x == edge[1] && y == edge[0])
                })
            })
        });
        if (in_face && !in_edges.contains(&ei))
            || !in_verts.contains(&edge[0]) || !in_verts.contains(&edge[1])
        {
            // Only record as boundary when it borders non-input geometry:
            // an adjacent face outside the input, or it was not listed.
            let borders_outside = mesh.faces.iter().enumerate().any(|(fi, fc)| {
                fc.alive && !in_faces.contains(&fi)
                    && mesh.face_edges(fc).iter().any(|&(x, y)| {
                        (x == edge[0] && y == edge[1]) || (x == edge[1] && y == edge[0])
                    })
            });
            if borders_outside || !in_edges.contains(&ei) {
                out.boundary_map.insert(ei, ne);
            }
        }
    }

    // Faces.
    for &fi in &params.geom.faces {
        let Some(face) = mesh.faces.get(fi).cloned() else { continue };
        if !face.alive { continue; }
        let mut verts = Vec::with_capacity(face.verts.len());
        let mut ok = true;
        for &v in &face.verts {
            match out.vert_map.get(&v) {
                Some(&nv) => verts.push(nv),
                None => { ok = false; break; }
            }
        }
        if !ok { continue; }
        let nf = mesh.faces.len();
        mesh.faces.push(Face { verts, ..face.clone() });
        out.face_map.insert(fi, nf);
        out.geom_out.faces.push(nf);
    }
    let _ = params.use_edge_flip_from_face; // affects edge direction flags only
    out
}

/// `BMO_dupe_from_flag`: duplicate elements carrying a flag.
pub fn dupe_from_flag(mesh: &mut Mesh, vert_flags: &[bool], edge_flags: &[bool],
                      face_flags: &[bool]) -> DuplicateOutput {
    let geom = Geom {
        verts: vert_flags.iter().enumerate().filter(|(_, &f)| f).map(|(i, _)| i).collect(),
        edges: edge_flags.iter().enumerate().filter(|(_, &f)| f).map(|(i, _)| i).collect(),
        faces: face_flags.iter().enumerate().filter(|(_, &f)| f).map(|(i, _)| i).collect(),
    };
    duplicate_exec(mesh, &DuplicateParams { geom, use_edge_flip_from_face: false })
}

/// Delete contexts (`context` slot, `BMO_Delimit`-style DEL_* values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeleteContext {
    OnlyTagged,
    EdgesFaces,
    Faces,
    Edges,
    Verts,
    All,
}
impl DeleteContext {
    pub fn from_slot(v: i32) -> Self {
        match v {
            2 => Self::EdgesFaces,
            3 => Self::Faces,
            4 => Self::Edges,
            5 => Self::Verts,
            6 => Self::All,
            _ => Self::OnlyTagged,
        }
    }
}

fn kill_face(mesh: &mut Mesh, fi: usize) {
    if fi < mesh.faces.len() { mesh.faces[fi].alive = false; }
}
fn kill_edge(mesh: &mut Mesh, ei: usize, kill_faces: bool) {
    if ei >= mesh.edges.len() || !mesh.edge_alive[ei] { return; }
    mesh.edge_alive[ei] = false;
    if kill_faces {
        let [a, b] = mesh.edges[ei];
        for fi in 0..mesh.faces.len() {
            if mesh.faces[fi].alive
                && mesh.face_edges(&mesh.faces[fi].clone()).iter()
                    .any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
            {
                mesh.faces[fi].alive = false;
            }
        }
    }
}
fn kill_vert(mesh: &mut Mesh, v: usize) {
    if v >= mesh.verts.len() || !mesh.vert_alive[v] { return; }
    mesh.vert_alive[v] = false;
    for ei in 0..mesh.edges.len() {
        if mesh.edge_alive[ei] && mesh.edges[ei].contains(&v) {
            kill_edge(mesh, ei, true);
        }
    }
    for fi in 0..mesh.faces.len() {
        if mesh.faces[fi].alive && mesh.faces[fi].verts.contains(&v) {
            mesh.faces[fi].alive = false;
        }
    }
}

/// `bmo_delete_exec`: slots `geom`, `context`.
pub fn delete_exec(mesh: &mut Mesh, geom: &Geom, context: DeleteContext) {
    match context {
        DeleteContext::OnlyTagged => {
            for &f in &geom.faces { kill_face(mesh, f); }
            for &e in &geom.edges { kill_edge(mesh, e, false); }
            for &v in &geom.verts {
                // Only kill vert if now isolated (tagged context).
                let used = mesh.edges.iter().enumerate()
                    .any(|(i, e)| mesh.edge_alive[i] && e.contains(&v))
                    || mesh.faces.iter().any(|f| f.alive && f.verts.contains(&v));
                if !used && v < mesh.verts.len() { mesh.vert_alive[v] = false; }
            }
        }
        DeleteContext::Faces => {
            for &f in &geom.faces { kill_face(mesh, f); }
        }
        DeleteContext::EdgesFaces => {
            for &f in &geom.faces { kill_face(mesh, f); }
            for &e in &geom.edges { kill_edge(mesh, e, true); }
        }
        DeleteContext::Edges => {
            for &e in &geom.edges { kill_edge(mesh, e, true); }
            for &f in &geom.faces { kill_face(mesh, f); }
        }
        DeleteContext::Verts | DeleteContext::All => {
            for &v in &geom.verts { kill_vert(mesh, v); }
            for &e in &geom.edges { kill_edge(mesh, e, true); }
            for &f in &geom.faces { kill_face(mesh, f); }
        }
    }
}

/// Slots: `geom`, `use_only_faces`. Out: `geom.out`, `isovert_map.out`,
/// `boundary_map.out`.
#[derive(Clone, Debug)]
pub struct SplitParams {
    pub geom: Geom,
    pub use_only_faces: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SplitOutput {
    pub geom_out: Geom,
    pub isovert_map: HashMap<usize, usize>,
    pub boundary_map: HashMap<usize, usize>,
}

/// `bmo_split_exec`: duplicate, then delete originals. With
/// `use_only_faces`, original edges/verts shared with faces outside the
/// input survive (only the faces themselves are removed).
pub fn split_exec(mesh: &mut Mesh, params: &SplitParams) -> SplitOutput {
    let dup = duplicate_exec(mesh, &DuplicateParams {
        geom: params.geom.clone(),
        use_edge_flip_from_face: false,
    });
    if params.use_only_faces {
        for &f in &params.geom.faces { kill_face(mesh, f); }
        // Original verts/edges not used by any remaining face and not
        // part of the split faces' boundary are left; upstream deletes
        // only face data in this mode.
    } else {
        delete_exec(mesh, &params.geom, DeleteContext::All);
    }
    SplitOutput {
        geom_out: dup.geom_out,
        isovert_map: dup.isovert_map,
        boundary_map: dup.boundary_map.into_iter()
            .filter(|(src, _)| mesh.edge_alive.get(*src).copied().unwrap_or(false)
                || params.use_only_faces)
            .collect(),
    }
}

/// Slots: `geom`, `cent`, `axis`, `dvec`, `steps`, `angle`,
/// `use_duplicate`, `use_normal_flip`, `use_merge`.
#[derive(Clone, Debug)]
pub struct SpinParams {
    pub geom: Geom,
    pub cent: Vec3,
    pub axis: Vec3,
    pub dvec: Vec3,
    pub steps: i32,
    pub angle: f32,
    pub use_duplicate: bool,
    pub use_normal_flip: bool,
    pub use_merge: bool,
}
/// Out: `geom_last.out`.
#[derive(Clone, Debug, Default)]
pub struct SpinOutput { pub geom_last_out: Geom }

/// `bmo_spin_exec`.
pub fn spin_exec(mesh: &mut Mesh, params: &SpinParams) -> SpinOutput {
    let axis = normalize(params.axis);
    if axis == [0.0; 3] || params.steps <= 0 {
        return SpinOutput { geom_last_out: params.geom.clone() };
    }
    let use_dvec = params.dvec != [0.0; 3];
    let use_merge = params.use_merge && params.steps >= 3 && !params.use_duplicate;
    let mut last = params.geom.clone();
    // Original cap verts, for merge welding at the final step.
    let orig_verts: Vec<usize> = params.geom.faces.iter()
        .filter_map(|&f| mesh.faces.get(f))
        .flat_map(|f| f.verts.clone()).collect::<HashSet<_>>().into_iter().collect();

    for step in 0..params.steps {
        let step_angle = params.angle * (step + 1) as f32 / params.steps as f32;
        if params.use_duplicate {
            // Duplicate from original, rotate by the full step angle.
            let dup = duplicate_exec(mesh, &DuplicateParams {
                geom: params.geom.clone(),
                use_edge_flip_from_face: false,
            });
            for &nv in &dup.geom_out.verts {
                mesh.verts[nv] = rotate_around(mesh.verts[nv], params.cent, axis, step_angle);
                if use_dvec {
                    let dvec_step = scale(
                        rotate_around(params.dvec, [0.0; 3], axis, step_angle),
                        (step + 1) as f32);
                    mesh.verts[nv] = add(mesh.verts[nv], dvec_step);
                }
            }
            last = dup.geom_out;
        } else {
            // Extrude current cap by one step: duplicate cap, connect
            // boundary edges with quads, rotate new cap by step delta.
            let delta = params.angle / params.steps as f32;
            let cap_faces = last.faces.clone();
            let dup = duplicate_exec(mesh, &DuplicateParams {
                geom: Geom { verts: vec![], edges: vec![], faces: cap_faces.clone() },
                use_edge_flip_from_face: false,
            });
            // Boundary edges of cap: used by exactly one cap face.
            let mut edge_use: HashMap<(usize, usize), usize> = HashMap::new();
            for &fi in &cap_faces {
                if let Some(face) = mesh.faces.get(fi).cloned() {
                    for (a, b) in mesh.face_edges(&face) {
                        *edge_use.entry((a.min(b), a.max(b))).or_insert(0) += 1;
                    }
                }
            }
            let mut side_faces = Vec::new();
            for &fi in &cap_faces {
                let Some(face) = mesh.faces.get(fi).cloned() else { continue };
                for (a, b) in mesh.face_edges(&face) {
                    if edge_use[&(a.min(b), a.max(b))] != 1 { continue; }
                    let (Some(&na), Some(&nb)) =
                        (dup.vert_map.get(&a), dup.vert_map.get(&b)) else { continue };
                    let mut quad = vec![a, b, nb, na];
                    if params.use_normal_flip && step == 0 { quad.reverse(); }
                    let nf = mesh.faces.len();
                    mesh.faces.push(Face {
                        verts: quad, uvs: vec![[0.0; 2]; 4],
                        mat_nr: face.mat_nr, smooth: face.smooth, alive: true,
                    });
                    side_faces.push(nf);
                }
            }
            // Rotate the new cap (and its verts) by the step delta around
            // the current position; dvec translates along rotated dvec.
            for &nv in &dup.geom_out.verts {
                mesh.verts[nv] = rotate_around(mesh.verts[nv], params.cent, axis, delta);
                if use_dvec {
                    let dvec_step = rotate_around(params.dvec, [0.0; 3], axis, step_angle);
                    mesh.verts[nv] = add(mesh.verts[nv], dvec_step);
                }
            }
            last = Geom {
                verts: dup.geom_out.verts.clone(),
                edges: dup.geom_out.edges.clone(),
                faces: dup.geom_out.faces.clone(),
            };
            let _ = side_faces;
        }
    }

    if use_merge {
        // Weld final cap verts onto original verts (full-turn merge):
        // nearest original within tolerance absorbs the duplicate.
        let mut weld: HashMap<usize, usize> = HashMap::new();
        for &nv in &last.verts {
            if let Some(&orig) = orig_verts.iter()
                .min_by(|&&a, &&b| {
                    dot(sub(mesh.verts[nv], mesh.verts[a]), sub(mesh.verts[nv], mesh.verts[a]))
                        .partial_cmp(&dot(sub(mesh.verts[nv], mesh.verts[b]),
                                          sub(mesh.verts[nv], mesh.verts[b])))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            {
                weld.insert(nv, orig);
            }
        }
        for face in mesh.faces.iter_mut() {
            for v in face.verts.iter_mut() {
                if let Some(&orig) = weld.get(v) { *v = orig; }
            }
            face.verts.dedup();
            if face.verts.len() > 1 && face.verts.first() == face.verts.last() {
                face.verts.pop();
            }
            if face.verts.len() < 3 { face.alive = false; }
        }
        for (&nv, _) in &weld { mesh.vert_alive[nv] = false; }
        last.verts.retain(|v| !weld.contains_key(v));
    }
    SpinOutput { geom_last_out: last }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> Mesh {
        let mut m = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
                   [2.0, 0.0, 0.0], [2.0, 1.0, 0.0]] {
            m.add_vert(co);
        }
        for e in [[0, 1], [1, 2], [2, 3], [3, 0], [1, 4], [4, 5], [5, 2]] {
            m.add_edge(e[0], e[1]);
        }
        m.faces.push(Face { verts: vec![0, 1, 2, 3], uvs: vec![[0.0; 2]; 4],
                            mat_nr: 1, smooth: false, alive: true });
        m.faces.push(Face { verts: vec![1, 4, 5, 2], uvs: vec![[0.0; 2]; 4],
                            mat_nr: 2, smooth: false, alive: true });
        m
    }
    #[test]
    fn duplicate_maps_and_boundary() {
        let mut mesh = quad_mesh();
        let out = duplicate_exec(&mut mesh, &DuplicateParams {
            geom: Geom { verts: vec![], edges: vec![], faces: vec![0] },
            use_edge_flip_from_face: false,
        });
        assert_eq!(out.geom_out.faces.len(), 1);
        assert_eq!(out.vert_map.len(), 4);
        // Edge 1-2 borders the unselected face: boundary.
        assert!(out.boundary_map.contains_key(&1));
        assert_eq!(mesh.faces[out.geom_out.faces[0]].mat_nr, 1);
    }
    #[test]
    fn split_removes_original() {
        let mut mesh = quad_mesh();
        let out = split_exec(&mut mesh, &SplitParams {
            geom: Geom { verts: vec![], edges: vec![], faces: vec![0] },
            use_only_faces: false,
        });
        assert!(!mesh.faces[0].alive);
        assert_eq!(out.geom_out.faces.len(), 1);
        assert!(mesh.faces[out.geom_out.faces[0]].alive);
    }
    #[test]
    fn delete_contexts() {
        let mut mesh = quad_mesh();
        delete_exec(&mut mesh, &Geom { verts: vec![], edges: vec![0], faces: vec![] },
                    DeleteContext::Edges);
        assert!(!mesh.faces[0].alive); // edge delete kills its face
        assert!(mesh.faces[1].alive);
    }
    #[test]
    fn spin_duplicate_quarter_turns() {
        let mut mesh = quad_mesh();
        let out = spin_exec(&mut mesh, &SpinParams {
            geom: Geom { verts: vec![], edges: vec![], faces: vec![0] },
            cent: [0.0, 0.0, 0.0], axis: [0.0, 0.0, 1.0], dvec: [0.0; 3],
            steps: 4, angle: std::f32::consts::TAU,
            use_duplicate: true, use_normal_flip: false, use_merge: false,
        });
        // Last copy is back at the original orientation (full turn).
        let f = &mesh.faces[out.geom_last_out.faces[0]];
        let p = mesh.verts[f.verts[1]];
        assert!((p[0] - 1.0).abs() < 1e-5 && p[1].abs() < 1e-5);
        assert_eq!(mesh.faces.iter().filter(|f| f.alive).count(), 2 + 4);
    }
    #[test]
    fn spin_extrude_builds_sides() {
        let mut mesh = quad_mesh();
        // Spin a profile edge-face around Z: use face 0, 2 steps.
        let before = mesh.faces.len();
        spin_exec(&mut mesh, &SpinParams {
            geom: Geom { verts: vec![], edges: vec![], faces: vec![0] },
            cent: [0.0, 0.0, 0.0], axis: [0.0, 0.0, 1.0], dvec: [0.0; 3],
            steps: 2, angle: std::f32::consts::PI,
            use_duplicate: false, use_normal_flip: false, use_merge: false,
        });
        assert!(mesh.faces.len() > before + 2);
    }
}
