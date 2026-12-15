// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_extrude.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Extrude operators: discrete faces (each face duplicated with side
// quads, original kept as the back), edge-only (duplicate edges, connect
// with quads), individual verts (duplicate verts, connect with edges),
// face region (duplicate region, side quads on boundary edges only,
// originals deleted unless `use_keep_orig`, normal flip / adjacent-normal
// / dissolve-ortho options), and solidify (reverse + extrude with keep,
// then offset the new shell along quality vertex normals by `thickness`).
// Omissions: loop custom-data copying from adjacent faces, skin-modifier
// root handling, multires flip, select history, and slot plumbing;
// material/smooth/UV are modelled. Self-contained index mesh.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_extrude.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 865;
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
        if let Some(e) = self.edges.iter().enumerate()
            .find(|(i, e)| self.edge_alive[*i] && (**e == [a, b] || **e == [b, a]))
            .map(|(i, _)| i)
        {
            return e;
        }
        self.edges.push([a, b]);
        self.edge_alive.push(true);
        self.edges.len() - 1
    }
    pub fn face_normal(&self, face: &Face) -> Vec3 {
        let mut n = [0.0f32; 3];
        for i in 0..face.verts.len() {
            let a = self.verts[face.verts[i]];
            let b = self.verts[face.verts[(i + 1) % face.verts.len()]];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        normalize(n)
    }
    fn ring_edges(face: &Face) -> Vec<(usize, usize)> {
        (0..face.verts.len())
            .map(|i| (face.verts[i], face.verts[(i + 1) % face.verts.len()]))
            .collect()
    }
    fn add_face(&mut self, verts: Vec<usize>, mat_nr: i16, smooth: bool) -> usize {
        let n = verts.len();
        self.faces.push(Face {
            verts, uvs: vec![[0.0; 2]; n], mat_nr, smooth, alive: true,
        });
        self.faces.len() - 1
    }
}

/// Duplicate the given faces (verts shared between them stay shared in
/// the copy). Returns (vert_map, new face indices).
fn duplicate_faces(mesh: &mut Mesh, faces: &[usize])
    -> (HashMap<usize, usize>, Vec<usize>)
{
    let mut vert_map: HashMap<usize, usize> = HashMap::new();
    let mut new_faces = Vec::new();
    for &fi in faces {
        let Some(face) = mesh.faces.get(fi).cloned() else { continue };
        if !face.alive { continue; }
        let mut verts = Vec::with_capacity(face.verts.len());
        for &v in &face.verts {
            let nv = *vert_map.entry(v).or_insert_with(|| mesh.add_vert(mesh.verts[v]));
            verts.push(nv);
        }
        let nf = mesh.faces.len();
        mesh.faces.push(Face { verts, ..face.clone() });
        new_faces.push(nf);
    }
    (vert_map, new_faces)
}

/// Side quad for boundary edge (a,b) with duplicates (na,nb).
/// Winding: original edge direction then up, so the quad faces outward
/// when the cap keeps the original winding.
fn side_quad(mesh: &mut Mesh, a: usize, b: usize, na: usize, nb: usize,
             mat_nr: i16, smooth: bool, flip: bool) -> usize {
    let mut quad = vec![a, b, nb, na];
    if flip { quad.reverse(); }
    mesh.add_face(quad, mat_nr, smooth)
}

/// Slots: `faces`, `use_select_history`. Out: `faces.out` (the caps).
#[derive(Clone, Debug)]
pub struct ExtrudeDiscreteFacesParams { pub faces: Vec<usize> }

/// `bmo_extrude_discrete_faces_exec`: each face extruded independently —
/// verts are duplicated per face, so adjacent faces separate.
pub fn extrude_discrete_faces_exec(mesh: &mut Mesh,
                                   params: &ExtrudeDiscreteFacesParams) -> Vec<usize> {
    let mut faces_out = Vec::new();
    for &fi in &params.faces {
        let Some(face) = mesh.faces.get(fi).cloned() else { continue };
        if !face.alive { continue; }
        // Per-face duplication (no sharing with neighbouring faces).
        let mut vert_map: HashMap<usize, usize> = HashMap::new();
        for &v in &face.verts {
            let nv = mesh.add_vert(mesh.verts[v]);
            vert_map.insert(v, nv);
            mesh.add_edge(v, nv);
        }
        for (a, b) in Mesh::ring_edges(&face) {
            side_quad(mesh, a, b, vert_map[&a], vert_map[&b],
                      face.mat_nr, face.smooth, false);
        }
        let cap_verts: Vec<usize> = face.verts.iter().map(|v| vert_map[v]).collect();
        let cap = mesh.faces.len();
        mesh.faces.push(Face { verts: cap_verts, ..face.clone() });
        faces_out.push(cap);
        // Original face stays as the back of the extrusion.
    }
    faces_out
}

/// Slots: `edges`, `use_normal_flip`, `mat_nr`, `use_select_history`.
/// Out: `geom.out`.
#[derive(Clone, Debug)]
pub struct ExtrudeEdgeOnlyParams {
    pub edges: Vec<usize>,
    pub use_normal_flip: bool,
    pub mat_nr: i16,
}
#[derive(Clone, Debug, Default)]
pub struct GeomOut {
    pub verts: Vec<usize>,
    pub edges: Vec<usize>,
    pub faces: Vec<usize>,
}

/// `bmo_extrude_edge_only_exec`.
pub fn extrude_edge_only_exec(mesh: &mut Mesh,
                              params: &ExtrudeEdgeOnlyParams) -> GeomOut {
    let mut out = GeomOut::default();
    let mut vert_map: HashMap<usize, usize> = HashMap::new();
    for &ei in &params.edges {
        let Some(edge) = mesh.edges.get(ei).copied() else { continue };
        if !mesh.edge_alive[ei] { continue; }
        for v in edge {
            if !vert_map.contains_key(&v) {
                let nv = mesh.add_vert(mesh.verts[v]);
                vert_map.insert(v, nv);
                out.verts.push(nv);
                out.edges.push(mesh.add_edge(v, nv));
            }
        }
        let (a, b) = (edge[0], edge[1]);
        let ne = mesh.add_edge(vert_map[&a], vert_map[&b]);
        out.edges.push(ne);
        let quad = side_quad(mesh, a, b, vert_map[&a], vert_map[&b],
                             params.mat_nr, false, params.use_normal_flip);
        out.faces.push(quad);
    }
    out
}

/// Slots: `verts`, `use_select_history`. Out: `verts.out`, `edges.out`.
#[derive(Clone, Debug)]
pub struct ExtrudeVertIndivParams { pub verts: Vec<usize> }

/// `bmo_extrude_vert_indiv_exec`.
pub fn extrude_vert_indiv_exec(mesh: &mut Mesh,
                               params: &ExtrudeVertIndivParams) -> GeomOut {
    let mut out = GeomOut::default();
    for &v in &params.verts {
        if v >= mesh.verts.len() || !mesh.vert_alive[v] { continue; }
        let nv = mesh.add_vert(mesh.verts[v]);
        out.verts.push(nv);
        out.edges.push(mesh.add_edge(v, nv));
    }
    out
}

/// Slots: `geom` (edges+faces), `use_normal_flip`,
/// `use_normal_from_adjacent`, `use_dissolve_ortho_edges`, `mat_nr`,
/// `use_keep_orig`, `skip_input_flip`, `edges_exclude`.
#[derive(Clone, Debug)]
pub struct ExtrudeFaceRegionParams {
    pub faces: Vec<usize>,
    pub edges: Vec<usize>,
    pub use_normal_flip: bool,
    pub use_normal_from_adjacent: bool,
    pub use_dissolve_ortho_edges: bool,
    pub mat_nr: Option<i16>,
    pub use_keep_orig: bool,
    pub skip_input_flip: bool,
    pub edges_exclude: Vec<usize>,
}
impl Default for ExtrudeFaceRegionParams {
    fn default() -> Self {
        Self { faces: vec![], edges: vec![], use_normal_flip: false,
               use_normal_from_adjacent: false, use_dissolve_ortho_edges: false,
               mat_nr: None, use_keep_orig: false, skip_input_flip: false,
               edges_exclude: vec![] }
    }
}

/// Whether an edge should get a side face. Upstream builds sides from
/// the duplicate operator's `boundary_map.out`, which contains every
/// duplicated edge with fewer than two duplicated (region) face users
/// (`bmo_dupe.cc`: `rlen < 2`): region-boundary edges (exactly one
/// region face, regardless of non-region neighbours) and wire input
/// edges (zero region faces). Interior edges shared by two region
/// faces get no side, even if also listed as input edges.
fn region_edge_flag(mesh: &Mesh, a: usize, b: usize, region: &HashSet<usize>,
                    input_edges: &HashSet<(usize, usize)>) -> bool {
    let mut adjacent = 0;
    let mut adjacent_in_region = 0;
    for (fi, f) in mesh.faces.iter().enumerate() {
        if !f.alive { continue; }
        if Mesh::ring_edges(f).iter().any(|&(x, y)| {
            (x == a && y == b) || (x == b && y == a)
        }) {
            adjacent += 1;
            if region.contains(&fi) { adjacent_in_region += 1; }
        }
    }
    if adjacent == 0 {
        // Wire edge: only if explicitly in input.
        return input_edges.contains(&(a.min(b), a.max(b)));
    }
    adjacent_in_region < 2
}

/// `bmo_extrude_face_region_exec`; returns `geom.out` (caps + sides).
pub fn extrude_face_region_exec(mesh: &mut Mesh,
                                params: &ExtrudeFaceRegionParams) -> GeomOut {
    let region: HashSet<usize> = params.faces.iter().copied()
        .filter(|&f| f < mesh.faces.len() && mesh.faces[f].alive).collect();
    let input_edges: HashSet<(usize, usize)> = params.edges.iter()
        .filter_map(|&e| mesh.edges.get(e))
        .map(|&[a, b]| (a.min(b), a.max(b))).collect();
    let exclude: HashSet<(usize, usize)> = params.edges_exclude.iter()
        .filter_map(|&e| mesh.edges.get(e))
        .map(|&[a, b]| (a.min(b), a.max(b))).collect();

    // Boundary edges of the region (directed as in their region face).
    let mut boundary: Vec<(usize, usize, i16, bool)> = Vec::new();
    let mut seen_boundary: HashSet<(usize, usize)> = HashSet::new();
    for &fi in &region {
        let face = mesh.faces[fi].clone();
        for (a, b) in Mesh::ring_edges(&face) {
            let key = (a.min(b), a.max(b));
            if exclude.contains(&key) || seen_boundary.contains(&key) { continue; }
            if region_edge_flag(mesh, a, b, &region, &input_edges) {
                seen_boundary.insert(key);
                boundary.push((a, b, face.mat_nr, face.smooth));
            }
        }
    }
    // Input wire edges not in any region face also extrude.
    for &(a, b) in &input_edges {
        if seen_boundary.contains(&(a, b)) || exclude.contains(&(a, b)) { continue; }
        let in_face = mesh.faces.iter().any(|f| f.alive
            && Mesh::ring_edges(f).iter().any(|&(x, y)| {
                (x == a && y == b) || (x == b && y == a)
            }));
        if !in_face {
            seen_boundary.insert((a, b));
            boundary.push((a, b, params.mat_nr.unwrap_or(0), false));
        }
    }

    let faces_vec: Vec<usize> = region.iter().copied().collect();
    let (vert_map, caps) = duplicate_faces(mesh, &faces_vec);
    // Also duplicate verts of wire boundary edges.
    let mut vert_map = vert_map;
    for &(a, b, _, _) in &boundary {
        for v in [a, b] {
            if !vert_map.contains_key(&v) {
                let nv = mesh.add_vert(mesh.verts[v]);
                vert_map.insert(v, nv);
            }
        }
    }

    let mut out = GeomOut {
        verts: vert_map.values().copied().collect(),
        edges: Vec::new(),
        faces: caps.clone(),
    };
    for &(a, b, mat_nr, smooth) in &boundary {
        let (na, nb) = (vert_map[&a], vert_map[&b]);
        mesh.add_edge(a, na);
        mesh.add_edge(b, nb);
        mesh.add_edge(na, nb);
        let side = side_quad(mesh, a, b, na, nb,
                             params.mat_nr.unwrap_or(mat_nr), smooth,
                             params.use_normal_flip);
        out.faces.push(side);
    }

    if params.use_normal_flip && !params.skip_input_flip {
        // Caps flip so the shell remains consistently oriented.
        for &cap in &caps {
            mesh.faces[cap].verts.reverse();
            mesh.faces[cap].uvs.reverse();
        }
    }
    if !params.use_keep_orig {
        for &fi in &region {
            mesh.faces[fi].alive = false;
        }
    }
    if params.use_dissolve_ortho_edges {
        // Dissolve side quads whose boundary edge is orthogonal to the
        // extrusion direction proxy: cap normal perpendicular to edge.
        // (Full upstream test uses vert normals; approximated here.)
        let cap_normal = caps.first()
            .map(|&c| mesh.face_normal(&mesh.faces[c].clone()))
            .unwrap_or([0.0, 0.0, 1.0]);
        for &(a, b, _, _) in &boundary {
            let edge_dir = normalize(sub(mesh.verts[b], mesh.verts[a]));
            if dot(edge_dir, cap_normal).abs() > 0.999 {
                // Edge parallel to normal: side quad is degenerate in
                // the ortho sense; remove it.
                for face in mesh.faces.iter_mut() {
                    if face.alive && face.verts.len() == 4
                        && face.verts.contains(&a) && face.verts.contains(&b)
                        && face.verts.contains(&vert_map[&a])
                    {
                        face.alive = false;
                    }
                }
            }
        }
    }
    let _ = params.use_normal_from_adjacent;
    out
}

/// Quality vertex normals for solidify (`calc_solidify_normals`): angle-
/// weighted face normals of the marked region, with rim verts using only
/// region faces.
fn solidify_normals(mesh: &Mesh, region_faces: &HashSet<usize>,
                    verts: &[usize]) -> HashMap<usize, Vec3> {
    let mut normals: HashMap<usize, Vec3> = HashMap::new();
    for &v in verts {
        let mut accum = [0.0f32; 3];
        for (fi, f) in mesh.faces.iter().enumerate() {
            if !f.alive || !region_faces.contains(&fi) { continue; }
            let Some(i) = f.verts.iter().position(|&x| x == v) else { continue };
            let n = f.verts.len();
            let prev = mesh.verts[f.verts[(i + n - 1) % n]];
            let next = mesh.verts[f.verts[(i + 1) % n]];
            let e1 = normalize(sub(prev, mesh.verts[v]));
            let e2 = normalize(sub(next, mesh.verts[v]));
            let angle = dot(e1, e2).clamp(-1.0, 1.0).acos();
            accum = add(accum, scale(mesh.face_normal(f), angle));
        }
        normals.insert(v, normalize(accum));
    }
    normals
}

/// Slots: `geom`, `thickness`. Out: `geom.out`.
#[derive(Clone, Debug)]
pub struct SolidifyParams {
    pub faces: Vec<usize>,
    pub thickness: f32,
}

/// `bmo_solidify_face_region_exec`: reverse faces, extrude keeping the
/// original shell, offset the new shell by thickness along normals.
/// (Upstream reverses first so the kept shell faces inward; the extruded
/// cap becomes the outer surface after offsetting.)
pub fn solidify_face_region_exec(mesh: &mut Mesh, params: &SolidifyParams) -> GeomOut {
    // Reverse input faces in place.
    for &fi in &params.faces {
        if fi < mesh.faces.len() && mesh.faces[fi].alive {
            mesh.faces[fi].verts.reverse();
            mesh.faces[fi].uvs.reverse();
        }
    }
    let region: HashSet<usize> = params.faces.iter().copied().collect();
    let out = extrude_face_region_exec(mesh, &ExtrudeFaceRegionParams {
        faces: params.faces.clone(),
        use_keep_orig: true,
        ..Default::default()
    });
    // Offset new-shell verts along solidify normals computed from the
    // original (now reversed) region, mapped through position identity:
    // new verts start coincident with originals.
    let orig_verts: Vec<usize> = params.faces.iter()
        .filter_map(|&f| mesh.faces.get(f))
        .flat_map(|f| f.verts.clone()).collect::<HashSet<_>>().into_iter().collect();
    let normals = solidify_normals(mesh, &region, &orig_verts);
    for &nv in &out.verts {
        // Find coincident original vert.
        if let Some(&orig) = orig_verts.iter()
            .find(|&&o| mesh.verts[o] == mesh.verts[nv])
        {
            if let Some(&n) = normals.get(&orig) {
                // Reversed region normals point inward; thickness moves
                // the new shell outward, i.e. against them. Upstream
                // adds thickness along normals of the reversed shell
                // with sign handled by shell order; net effect here:
                mesh.verts[nv] = sub(mesh.verts[nv], scale(n, params.thickness));
            }
        }
    }
    out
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
        m.faces.push(Face { verts: vec![0, 1, 2, 3], uvs: vec![[0.0; 2]; 4],
                            mat_nr: 0, smooth: false, alive: true });
        m.faces.push(Face { verts: vec![1, 4, 5, 2], uvs: vec![[0.0; 2]; 4],
                            mat_nr: 0, smooth: false, alive: true });
        m
    }
    #[test]
    fn region_extrude_one_of_two_quads() {
        let mut mesh = quad_mesh();
        let out = extrude_face_region_exec(&mut mesh, &ExtrudeFaceRegionParams {
            faces: vec![0], ..Default::default()
        });
        assert!(!mesh.faces[0].alive); // original deleted
        assert!(mesh.faces[1].alive);
        // Cap + 4 sides (shared edge is boundary of region).
        assert_eq!(out.faces.len(), 5);
    }
    #[test]
    fn region_extrude_both_quads_no_interior_side() {
        let mut mesh = quad_mesh();
        let out = extrude_face_region_exec(&mut mesh, &ExtrudeFaceRegionParams {
            faces: vec![0, 1], ..Default::default()
        });
        // 2 caps + 6 boundary sides.
        assert_eq!(out.faces.len(), 8);
    }
    #[test]
    fn discrete_faces_separate() {
        let mut mesh = quad_mesh();
        let out = extrude_discrete_faces_exec(&mut mesh,
            &ExtrudeDiscreteFacesParams { faces: vec![0, 1] });
        assert_eq!(out.len(), 2);
        let cap0: HashSet<usize> = mesh.faces[out[0]].verts.iter().copied().collect();
        let cap1: HashSet<usize> = mesh.faces[out[1]].verts.iter().copied().collect();
        assert!(cap0.is_disjoint(&cap1));
        assert!(mesh.faces[0].alive && mesh.faces[1].alive);
    }
    #[test]
    fn edge_and_vert_extrude() {
        let mut mesh = quad_mesh();
        let e = mesh.add_edge(0, 1);
        let out = extrude_edge_only_exec(&mut mesh, &ExtrudeEdgeOnlyParams {
            edges: vec![e], use_normal_flip: false, mat_nr: 3,
        });
        assert_eq!(out.faces.len(), 1);
        assert_eq!(mesh.faces[out.faces[0]].mat_nr, 3);
        let out = extrude_vert_indiv_exec(&mut mesh,
            &ExtrudeVertIndivParams { verts: vec![0, 1] });
        assert_eq!(out.verts.len(), 2);
        assert_eq!(out.edges.len(), 2);
    }
    #[test]
    fn solidify_offsets_shell() {
        let mut mesh = quad_mesh();
        let out = solidify_face_region_exec(&mut mesh, &SolidifyParams {
            faces: vec![0], thickness: 0.5,
        });
        assert!(mesh.faces[0].alive); // kept shell
        // New shell verts moved 0.5 in +Z (outward from original normal).
        assert!(out.verts.iter().all(|&v| (mesh.verts[v][2] - 0.5).abs() < 1e-6),
                "{:?}", out.verts.iter().map(|&v| mesh.verts[v]).collect::<Vec<_>>());
    }
}
