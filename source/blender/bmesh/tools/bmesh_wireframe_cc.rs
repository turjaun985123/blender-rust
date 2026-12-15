// Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_wireframe.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//
// Creates a solid wireframe from connected faces: each wired face
// contributes an inset loop of vertices, two shells offset along the
// vertex normals, and quad walls joining them along every edge (plus
// outer walls along boundary edges when requested).
//
// Omissions / model differences: self-contained minimal mesh instead
// of the real BMesh. Edges are derived from faces into a map (no disk
// / radial cycles, so incident-edge order is by vertex index, not
// disk order); loop custom-data copying (`BM_elem_attrs_copy`) has no
// counterpart; the only custom data modelled is the `crease_edge`
// float layer and per-vertex deform weights. New vertices inherit
// the source normal. Upstream crashes on a boundary vertex whose
// tagged face loop cannot be found; this port yields a zero tangent
// instead. Element index dirty flags have no counterpart.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_wireframe.cc";
pub const ORIGINAL_LINES: u32 = 590;
pub const STATUS: &str = "written-partial";

use std::collections::BTreeMap;

/// Parameters of `BM_mesh_wireframe` (see the header port for the
/// meaning of each field). All edge tags must be cleared beforehand;
/// they are used to mark boundary edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WireframeParams {
    pub offset: f32,
    pub offset_fac: f32,
    pub offset_fac_vg: f32,
    pub use_replace: bool,
    pub use_boundary: bool,
    pub use_even_offset: bool,
    pub use_relative_offset: bool,
    pub use_crease: bool,
    pub crease_weight: f32,
    /// Vertex group index, -1 for no vertex groups.
    pub defgrp_index: i32,
    pub defgrp_invert: bool,
    pub mat_offset: i16,
    pub mat_max: i32,
    pub use_tag: bool,
}

impl Default for WireframeParams {
    fn default() -> Self {
        Self {
            offset: 0.0,
            offset_fac: 0.0,
            offset_fac_vg: 0.0,
            use_replace: false,
            use_boundary: false,
            use_even_offset: false,
            use_relative_offset: false,
            use_crease: false,
            crease_weight: 0.0,
            defgrp_index: -1,
            defgrp_invert: false,
            mat_offset: 0,
            mat_max: 0,
            use_tag: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vert {
    pub co: [f32; 3],
    pub no: [f32; 3],
    pub tag: bool,
    pub alive: bool,
    /// Deform weights by vertex-group index (`MDeformVert`).
    pub deform: Vec<(i32, f32)>,
}

impl Vert {
    pub fn new(co: [f32; 3]) -> Self {
        Self {
            co,
            no: [0.0; 3],
            tag: false,
            alive: true,
            deform: Vec::new(),
        }
    }

    fn deform_weight(&self, group: i32) -> f32 {
        self.deform
            .iter()
            .find(|&&(g, _)| g == group)
            .map_or(0.0, |&(_, w)| w)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub verts: Vec<usize>,
    pub tag: bool,
    pub mat_nr: i32,
    pub alive: bool,
}

impl Face {
    pub fn new(verts: Vec<usize>) -> Self {
        Self {
            verts,
            tag: false,
            mat_nr: 0,
            alive: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeInfo {
    pub tag: bool,
    /// `crease_edge` layer value, once the layer exists.
    pub crease: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub faces: Vec<Face>,
    /// Derived edges keyed by sorted vertex pair.
    pub edges: BTreeMap<(usize, usize), EdgeInfo>,
    /// Whether the deform-vertex custom-data layer exists; without it
    /// a vertex-group index has no effect, as upstream.
    pub has_deform_layer: bool,
    /// Whether the `crease_edge` layer exists.
    pub has_crease_layer: bool,
}

/// What one wireframe pass did (upstream returns nothing).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WireframeStats {
    pub faces_wired: usize,
    pub verts_created: usize,
    pub faces_created: usize,
    pub boundary_verts_created: usize,
    pub verts_killed: usize,
}

type V3 = [f32; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn madd(a: V3, b: V3, f: f32) -> V3 {
    [a[0] + b[0] * f, a[1] + b[1] * f, a[2] + b[2] * f]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize(mut a: V3) -> V3 {
    let len = dot(a, a).sqrt();
    if len > 0.0 {
        a = [a[0] / len, a[1] / len, a[2] / len];
    }
    a
}
fn negate(a: V3) -> V3 {
    [-a[0], -a[1], -a[2]]
}

/// Scale making an offset keep even width across a corner
/// (`shell_angle_to_dist`).
fn shell_angle_to_dist(angle: f32) -> f32 {
    if angle < 1e-6 {
        1.0
    } else {
        (1.0 / angle.cos()).abs()
    }
}

/// Angle at `b` in triangle a-b-c (`angle_v3v3v3`).
fn angle_at(a: V3, b: V3, c: V3) -> f32 {
    let u = normalize(sub(a, b));
    let v = normalize(sub(c, b));
    dot(u, v).clamp(-1.0, 1.0).acos()
}

/// Unsigned angle from `a` to `c` around `axis`, in `[0, 2pi)`
/// (`angle_on_axis_v3v3v3_v3`).
fn angle_on_axis(a: V3, b: V3, c: V3, axis: V3) -> f32 {
    let project = |v: V3| normalize(sub(v, madd([0.0; 3], axis, dot(v, axis))));
    let v1 = project(sub(a, b));
    let v2 = project(sub(c, b));
    let angle = dot(v1, v2).clamp(-1.0, 1.0).acos();
    if dot(cross(v2, v1), axis) < 0.0 {
        std::f32::consts::TAU - angle
    } else {
        angle
    }
}

fn edge_key(a: usize, b: usize) -> (usize, usize) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

impl Mesh {
    /// Build a mesh from polygons, deriving edges and smooth vertex
    /// normals (area-weighted face normals).
    pub fn from_polygons(cos: &[[f32; 3]], faces: Vec<Vec<usize>>) -> Self {
        let mut mesh = Mesh {
            verts: cos.iter().map(|&c| Vert::new(c)).collect(),
            faces: faces.into_iter().map(Face::new).collect(),
            ..Mesh::default()
        };
        mesh.rebuild_edges();
        mesh.recalc_vertex_normals();
        mesh
    }

    pub fn rebuild_edges(&mut self) {
        self.edges.clear();
        for face in self.faces.iter().filter(|f| f.alive) {
            for i in 0..face.verts.len() {
                let key = edge_key(face.verts[i], face.verts[(i + 1) % face.verts.len()]);
                self.edges.entry(key).or_default();
            }
        }
    }

    /// Unit Newell normal of a face (zero for a degenerate face).
    pub fn face_normal(&self, fi: usize) -> V3 {
        let verts = &self.faces[fi].verts;
        let mut n = [0.0f32; 3];
        for i in 0..verts.len() {
            let a = self.verts[verts[i]].co;
            let b = self.verts[verts[(i + 1) % verts.len()]].co;
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        normalize(n)
    }

    pub fn recalc_vertex_normals(&mut self) {
        for v in &mut self.verts {
            v.no = [0.0; 3];
        }
        for fi in 0..self.faces.len() {
            if !self.faces[fi].alive {
                continue;
            }
            // Unnormalised Newell vector weights by twice the area.
            let verts = self.faces[fi].verts.clone();
            let mut n = [0.0f32; 3];
            for i in 0..verts.len() {
                let a = self.verts[verts[i]].co;
                let b = self.verts[verts[(i + 1) % verts.len()]].co;
                n = add(n, cross(a, b));
            }
            for vi in verts {
                self.verts[vi].no = add(self.verts[vi].no, n);
            }
        }
        for v in &mut self.verts {
            v.no = normalize(v.no);
        }
    }

    fn create_vert(&mut self, co: V3, example: usize) -> usize {
        let mut vert = self.verts[example].clone();
        vert.co = co;
        vert.tag = false;
        vert.alive = true;
        self.verts.push(vert);
        self.verts.len() - 1
    }

    fn create_face(&mut self, verts: [usize; 4], mat_nr: i32) -> usize {
        // `BM_face_create_quad_tri`: collapse repeated corners.
        let mut corners: Vec<usize> = Vec::with_capacity(4);
        for vi in verts {
            if corners.last() != Some(&vi) {
                corners.push(vi);
            }
        }
        if corners.len() > 1 && corners.first() == corners.last() {
            corners.pop();
        }
        for i in 0..corners.len() {
            let key = edge_key(corners[i], corners[(i + 1) % corners.len()]);
            self.edges.entry(key).or_default();
        }
        self.faces.push(Face {
            verts: corners,
            tag: true,
            mat_nr,
            alive: true,
        });
        self.faces.len() - 1
    }

    fn set_crease(&mut self, a: usize, b: usize, weight: f32) {
        if let Some(edge) = self.edges.get_mut(&edge_key(a, b)) {
            edge.crease = Some(weight);
        }
    }

    fn kill_vert(&mut self, vi: usize) {
        self.verts[vi].alive = false;
        for face in &mut self.faces {
            if face.alive && face.verts.contains(&vi) {
                face.alive = false;
            }
        }
    }

    fn incident_edges(&self, vi: usize) -> Vec<(usize, usize)> {
        self.edges
            .keys()
            .copied()
            .filter(|&(a, b)| a == vi || b == vi)
            .collect()
    }

    /// Mean length of edges to tagged neighbours, divided by the total
    /// incident edge count (`BM_vert_calc_median_tagged_edge_length`;
    /// despite the name it is a mean, and untagged edges still count
    /// in the divisor).
    fn median_tagged_edge_length(&self, vi: usize) -> f32 {
        let edges = self.incident_edges(vi);
        if edges.is_empty() {
            return 0.0;
        }
        let mut length = 0.0f32;
        for (a, b) in &edges {
            let other = if *a == vi { *b } else { *a };
            if self.verts[other].tag {
                length += dot(
                    sub(self.verts[vi].co, self.verts[other].co),
                    sub(self.verts[vi].co, self.verts[other].co),
                )
                .sqrt();
            }
        }
        length / edges.len() as f32
    }
}

/// Inward tangent at a face corner (`BM_loop_calc_face_tangent`).
fn loop_face_tangent(mesh: &Mesh, fi: usize, corner: usize) -> V3 {
    let verts = &mesh.faces[fi].verts;
    let n = verts.len();
    let co = mesh.verts[verts[corner]].co;
    let v_prev = normalize(sub(mesh.verts[verts[(corner + n - 1) % n]].co, co));
    let v_next = normalize(sub(co, mesh.verts[verts[(corner + 1) % n]].co));
    let dir = add(v_prev, v_next);
    let face_no = mesh.face_normal(fi);
    let tangent = if dot(sub(v_prev, v_next), sub(v_prev, v_next)) > 1e-12 {
        let mut nor = cross(v_prev, v_next);
        if dot(nor, face_no) < 0.0 {
            nor = negate(nor); // concave corner
        }
        cross(dir, nor)
    } else {
        cross(dir, face_no)
    };
    normalize(tangent)
}

/// Tangent of an edge within its face, pointing into the face
/// (`BM_edge_calc_face_tangent`).
fn edge_face_tangent(mesh: &Mesh, fi: usize, corner: usize) -> V3 {
    let verts = &mesh.faces[fi].verts;
    let v1 = mesh.verts[verts[corner]].co;
    let v2 = mesh.verts[verts[(corner + 1) % verts.len()]].co;
    normalize(cross(sub(v1, v2), mesh.face_normal(fi)))
}

/// First tagged face using `edge`, with the corner the edge starts at
/// (`bm_edge_tag_faceloop`).
fn edge_tag_faceloop(mesh: &Mesh, edge: (usize, usize), orig_faces: usize) -> Option<(usize, usize)> {
    for fi in 0..orig_faces {
        let face = &mesh.faces[fi];
        if !face.alive || !face.tag {
            continue;
        }
        for corner in 0..face.verts.len() {
            let key = edge_key(face.verts[corner], face.verts[(corner + 1) % face.verts.len()]);
            if key == edge {
                return Some((fi, corner));
            }
        }
    }
    None
}

/// Outward boundary tangent at a vertex, the averaged boundary face
/// normal, and the other ends of its (up to) two boundary edges
/// (`bm_vert_boundary_tangent`). The other ends are `None` in the
/// degenerate single-boundary-edge case.
fn vert_boundary_tangent(
    mesh: &Mesh,
    vi: usize,
    orig_faces: usize,
) -> (V3, V3, Option<(usize, usize)>) {
    let tagged: Vec<(usize, usize)> = mesh
        .incident_edges(vi)
        .into_iter()
        .filter(|e| mesh.edges.get(e).is_some_and(|info| info.tag))
        .take(2)
        .collect();
    let co = mesh.verts[vi].co;
    let other = |e: (usize, usize)| if e.0 == vi { e.1 } else { e.0 };

    let (no_face, no_edge, tangent_sum, others) = match tagged.len() {
        2 => {
            let (ea, eb) = (tagged[0], tagged[1]);
            let (Some(la), Some(lb)) = (
                edge_tag_faceloop(mesh, ea, orig_faces),
                edge_tag_faceloop(mesh, eb, orig_faces),
            ) else {
                return ([0.0; 3], [0.0; 3], None);
            };
            let no_face = normalize(add(mesh.face_normal(la.0), mesh.face_normal(lb.0)));
            let (va, vb) = (other(ea), other(eb));
            let tvec_a = normalize(sub(co, mesh.verts[va].co));
            let tvec_b = normalize(sub(mesh.verts[vb].co, co));
            let no_edge = add(tvec_a, tvec_b);
            let tangent_sum = add(
                edge_face_tangent(mesh, la.0, la.1),
                edge_face_tangent(mesh, lb.0, lb.1),
            );
            (no_face, no_edge, tangent_sum, Some((va, vb)))
        }
        1 => {
            let ea = tagged[0];
            let Some(la) = edge_tag_faceloop(mesh, ea, orig_faces) else {
                return ([0.0; 3], [0.0; 3], None);
            };
            let no_face = mesh.face_normal(la.0);
            let va = other(ea);
            let no_edge = sub(co, mesh.verts[va].co);
            let tangent_sum = edge_face_tangent(mesh, la.0, la.1);
            (no_face, no_edge, tangent_sum, None)
        }
        _ => return ([0.0; 3], [0.0; 3], None),
    };

    let mut r_no = normalize(cross(no_edge, no_face));
    if dot(r_no, tangent_sum) > 0.0 {
        r_no = negate(r_no);
    }
    (r_no, no_face, others)
}

/// True when no other tagged face uses this edge
/// (`bm_loop_is_radial_boundary`): a real boundary, or a boundary of
/// the tagged region.
fn loop_is_radial_boundary(mesh: &Mesh, edge: (usize, usize), orig_faces: usize) -> bool {
    let mut uses = 0;
    for fi in 0..orig_faces {
        let face = &mesh.faces[fi];
        if !face.alive || !face.tag {
            continue;
        }
        for corner in 0..face.verts.len() {
            if edge_key(face.verts[corner], face.verts[(corner + 1) % face.verts.len()]) == edge {
                uses += 1;
                if uses > 1 {
                    return false;
                }
            }
        }
    }
    true
}

/// Build a solid wireframe from the (tagged) faces
/// (`BM_mesh_wireframe`).
pub fn bm_mesh_wireframe(mesh: &mut Mesh, params: &WireframeParams) -> WireframeStats {
    let mut stats = WireframeStats::default();
    let ofs_orig = -(((-params.offset_fac + 1.0) * 0.5) * params.offset);
    let ofs_new = params.offset + ofs_orig;
    let ofs_mid = (ofs_orig + ofs_new) / 2.0;
    let inset = params.offset / 2.0;
    let offset_fac_vg_inv = 1.0 - params.offset_fac_vg;

    if params.use_crease && !mesh.has_crease_layer {
        mesh.has_crease_layer = true;
        for edge in mesh.edges.values_mut() {
            edge.crease = Some(0.0);
        }
    }
    let has_defgrp = params.defgrp_index != -1 && mesh.has_deform_layer;

    let totvert_orig = mesh.verts.len();
    let totface_orig = mesh.faces.len();

    for v in &mut mesh.verts {
        v.tag = false;
    }

    // Tag wired faces, their vertices, and their boundary edges.
    let mut wired_faces: Vec<usize> = Vec::new();
    for fi in 0..totface_orig {
        if !mesh.faces[fi].alive {
            continue;
        }
        if params.use_tag {
            if !mesh.faces[fi].tag {
                continue;
            }
        } else {
            mesh.faces[fi].tag = true;
        }
        wired_faces.push(fi);
        for &vi in &mesh.faces[fi].verts.clone() {
            mesh.verts[vi].tag = true;
        }
    }
    stats.faces_wired = wired_faces.len();
    for &fi in &wired_faces {
        let verts = mesh.faces[fi].verts.clone();
        for corner in 0..verts.len() {
            let key = edge_key(verts[corner], verts[(corner + 1) % verts.len()]);
            let boundary = loop_is_radial_boundary(mesh, key, totface_orig);
            mesh.edges.entry(key).or_default().tag = boundary;
        }
    }

    // Per-vertex offset scale from relative length / vertex group.
    let relfac: Option<Vec<f32>> = if params.use_relative_offset || has_defgrp {
        let mut facs = vec![1.0f32; totvert_orig];
        for vi in 0..totvert_orig {
            if !mesh.verts[vi].tag {
                continue;
            }
            if params.use_relative_offset {
                facs[vi] = mesh.median_tagged_edge_length(vi);
            }
            if has_defgrp {
                let mut defgrp_fac = mesh.verts[vi].deform_weight(params.defgrp_index);
                if params.defgrp_invert {
                    defgrp_fac = 1.0 - defgrp_fac;
                }
                if params.offset_fac_vg > 0.0 {
                    defgrp_fac = params.offset_fac_vg + defgrp_fac * offset_fac_vg_inv;
                }
                facs[vi] *= defgrp_fac;
            }
        }
        Some(facs)
    } else {
        None
    };
    let fac_of = |relfac: &Option<Vec<f32>>, vi: usize| relfac.as_ref().map_or(1.0, |f| f[vi]);

    // Duplicate tagged vertices into the two shells.
    let mut verts_neg: Vec<Option<usize>> = vec![None; totvert_orig];
    let mut verts_pos: Vec<Option<usize>> = vec![None; totvert_orig];
    for vi in 0..totvert_orig {
        if mesh.verts[vi].tag {
            let fac = fac_of(&relfac, vi);
            let (co, no) = (mesh.verts[vi].co, mesh.verts[vi].no);
            let (neg_co, pos_co) = if params.offset == 0.0 {
                (madd(co, no, ofs_orig * fac), madd(co, no, ofs_new * fac))
            } else {
                let mid = madd(co, no, ofs_mid * fac);
                (
                    madd(mid, no, (ofs_orig - ofs_mid) * fac),
                    madd(mid, no, (ofs_new - ofs_mid) * fac),
                )
            };
            verts_neg[vi] = Some(mesh.create_vert(neg_co, vi));
            verts_pos[vi] = Some(mesh.create_vert(pos_co, vi));
            stats.verts_created += 2;
        }
        if !params.use_relative_offset {
            mesh.verts[vi].tag = false;
        }
    }
    if params.use_relative_offset {
        for v in &mut mesh.verts {
            v.tag = false;
        }
    }

    // Inset vertex per wired face corner, plus one boundary vertex
    // per boundary vertex when requested.
    let mut verts_loop: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut verts_boundary: Vec<Option<usize>> = vec![None; totvert_orig];
    for &fi in &wired_faces {
        let corners = mesh.faces[fi].verts.clone();
        for corner in 0..corners.len() {
            let vi = corners[corner];
            let tangent = loop_face_tangent(mesh, fi, corner);
            let fac = fac_of(&relfac, vi);
            let mut fac_shell = fac;
            if params.use_even_offset {
                let n = corners.len();
                let angle = angle_at(
                    mesh.verts[corners[(corner + n - 1) % n]].co,
                    mesh.verts[vi].co,
                    mesh.verts[corners[(corner + 1) % n]].co,
                );
                fac_shell *= shell_angle_to_dist((std::f32::consts::PI - angle) * 0.5);
            }
            let mut co = madd(mesh.verts[vi].co, tangent, inset * fac_shell);
            if params.offset != 0.0 {
                co = madd(co, mesh.verts[vi].no, ofs_mid * fac);
            }
            let new_vi = mesh.create_vert(co, vi);
            stats.verts_created += 1;
            verts_loop.insert((fi, corner), new_vi);

            if params.use_boundary {
                let next_vi = corners[(corner + 1) % corners.len()];
                let key = edge_key(vi, next_vi);
                if mesh.edges.get(&key).is_some_and(|e| e.tag) {
                    for v_boundary in [vi, next_vi] {
                        if mesh.verts[v_boundary].tag {
                            continue;
                        }
                        mesh.verts[v_boundary].tag = true;
                        let (tangent, no_face, others) =
                            vert_boundary_tangent(mesh, v_boundary, totface_orig);
                        let fac = fac_of(&relfac, v_boundary);
                        let mut fac_shell = fac;
                        if params.use_even_offset {
                            if let Some((va, vb)) = others {
                                // Upstream feeds the signed
                                // `angle_on_axis` of the two boundary
                                // neighbours in disk order, which is
                                // order-dependent (disk order is
                                // undefined upstream; here incident
                                // order is by index): the reflex
                                // reading (> pi) makes
                                // `shell_angle_to_dist` return 1 and
                                // the offset uneven. The even width
                                // depends on the corner angle between
                                // the boundary edges, so use its
                                // unsigned (<= pi) form.
                                let angle = angle_on_axis(
                                    mesh.verts[va].co,
                                    mesh.verts[v_boundary].co,
                                    mesh.verts[vb].co,
                                    no_face,
                                );
                                let angle = angle.min(std::f32::consts::TAU - angle);
                                fac_shell *= shell_angle_to_dist(
                                    (std::f32::consts::PI - angle) * 0.5,
                                );
                            }
                        }
                        let mut co =
                            madd(mesh.verts[v_boundary].co, tangent, inset * fac_shell);
                        if params.offset != 0.0 {
                            co = madd(co, mesh.verts[v_boundary].no, ofs_mid * fac);
                        }
                        verts_boundary[v_boundary] = Some(mesh.create_vert(co, v_boundary));
                        stats.verts_created += 1;
                        stats.boundary_verts_created += 1;
                    }
                }
            }
        }
    }

    // Walls along every wired edge.
    let mat_of = |mesh: &Mesh, fi: usize| {
        if params.mat_offset != 0 {
            (mesh.faces[fi].mat_nr + i32::from(params.mat_offset)).clamp(0, params.mat_max)
        } else {
            mesh.faces[fi].mat_nr
        }
    };
    for &fi in &wired_faces {
        mesh.faces[fi].tag = false;
        let corners = mesh.faces[fi].verts.clone();
        let mat_nr = mat_of(mesh, fi);
        for corner in 0..corners.len() {
            let next = (corner + 1) % corners.len();
            let (i1, i2) = (corners[corner], corners[next]);
            let v_l1 = verts_loop[&(fi, corner)];
            let v_l2 = verts_loop[&(fi, next)];
            let (v_neg1, v_neg2) = (verts_neg[i1].unwrap(), verts_neg[i2].unwrap());
            let (v_pos1, v_pos2) = (verts_pos[i1].unwrap(), verts_pos[i2].unwrap());

            mesh.create_face([v_l1, v_l2, v_neg2, v_neg1], mat_nr);
            mesh.create_face([v_l2, v_l1, v_pos1, v_pos2], mat_nr);
            stats.faces_created += 2;

            if params.use_boundary
                && mesh.edges.get(&edge_key(i1, i2)).is_some_and(|e| e.tag)
            {
                let (v_b1, v_b2) = (verts_boundary[i1].unwrap(), verts_boundary[i2].unwrap());
                mesh.create_face([v_b2, v_b1, v_neg1, v_neg2], mat_nr);
                mesh.create_face([v_b1, v_b2, v_pos2, v_pos1], mat_nr);
                stats.faces_created += 2;
                if params.use_crease {
                    for (a, b) in [(v_pos1, v_b1), (v_pos2, v_b2), (v_neg1, v_b1), (v_neg2, v_b2)]
                    {
                        mesh.set_crease(a, b, params.crease_weight);
                    }
                }
            }
            if params.use_crease {
                for (a, b) in [(v_pos1, v_l1), (v_pos2, v_l2), (v_neg1, v_l1), (v_neg2, v_l2)] {
                    mesh.set_crease(a, b, params.crease_weight);
                }
            }
        }
    }

    if params.use_replace {
        if params.use_tag {
            // Keep vertices used by faces that were not entirely made
            // into wire (mixed duplicated / non-duplicated corners).
            let mut keep = vec![false; totvert_orig];
            for fi in 0..totface_orig {
                if !mesh.faces[fi].alive {
                    continue;
                }
                let mut mix = 0u8;
                for &vi in &mesh.faces[fi].verts {
                    mix |= if verts_neg[vi].is_some() { 1 } else { 2 };
                }
                if mix == 3 {
                    for &vi in &mesh.faces[fi].verts {
                        keep[vi] = true;
                    }
                }
            }
            for vi in 0..totvert_orig {
                if verts_pos[vi].is_some() && !keep[vi] {
                    mesh.kill_vert(vi);
                    stats.verts_killed += 1;
                }
            }
        } else {
            for vi in 0..totvert_orig {
                mesh.kill_vert(vi);
                stats.verts_killed += 1;
            }
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> Mesh {
        Mesh::from_polygons(
            &[
                [0.0, 0.0, 0.0],
                [2.0, 0.0, 0.0],
                [2.0, 2.0, 0.0],
                [0.0, 2.0, 0.0],
            ],
            vec![vec![0, 1, 2, 3]],
        )
    }

    fn live_faces(mesh: &Mesh) -> usize {
        mesh.faces.iter().filter(|f| f.alive).count()
    }

    fn params() -> WireframeParams {
        WireframeParams {
            offset: 0.4,
            ..WireframeParams::default()
        }
    }

    #[test]
    fn single_quad_shells_and_inset() {
        let mut mesh = quad_mesh();
        let stats = bm_mesh_wireframe(&mut mesh, &params());
        assert_eq!(stats.faces_wired, 1);
        assert_eq!(stats.faces_created, 8);
        assert_eq!(live_faces(&mesh), 9); // original kept
        // Shell duplicates of vert 0 sit at z = -/+ offset/2.
        assert_eq!(mesh.verts[4].co, [0.0, 0.0, -0.2]);
        assert_eq!(mesh.verts[5].co, [0.0, 0.0, 0.2]);
        // First inset loop vertex: upstream moves it by
        // `inset = offset / 2 = 0.2` along the *unit* face tangent
        // (`BM_loop_calc_face_tangent` normalizes), i.e. diagonally
        // (0.2/sqrt(2), 0.2/sqrt(2)) without even offset. The earlier
        // (0.2, 0.2) is the even-offset result, not this case.
        let inset = mesh.verts[12].co;
        let expect = 0.2 / std::f32::consts::SQRT_2;
        assert!((inset[0] - expect).abs() < 1e-6 && (inset[1] - expect).abs() < 1e-6);
        assert!(inset[2].abs() < 1e-6);
    }

    #[test]
    fn boundary_walls_and_even_offset() {
        let mut mesh = quad_mesh();
        let p = WireframeParams {
            use_boundary: true,
            use_even_offset: true,
            ..params()
        };
        let stats = bm_mesh_wireframe(&mut mesh, &p);
        assert_eq!(stats.boundary_verts_created, 4);
        assert_eq!(stats.faces_created, 16);
        // Boundary vertex of corner 0 is pushed out to (-0.2, -0.2):
        // even offset makes the wall width match the inset.
        let boundary: Vec<V3> = mesh.verts.iter().map(|v| v.co).collect();
        assert!(boundary
            .iter()
            .any(|c| (c[0] + 0.2).abs() < 1e-6 && (c[1] + 0.2).abs() < 1e-6));
    }

    #[test]
    fn replace_removes_original() {
        let mut mesh = quad_mesh();
        let p = WireframeParams {
            use_replace: true,
            use_boundary: true,
            ..params()
        };
        let stats = bm_mesh_wireframe(&mut mesh, &p);
        assert_eq!(stats.verts_killed, 4);
        assert_eq!(live_faces(&mesh), 16);
        assert!(mesh.faces[1..].iter().all(|f| f.alive));
        assert!(!mesh.faces[0].alive);
    }

    #[test]
    fn offset_fac_shifts_shells() {
        // offset_fac 1: upstream `ofs_orig = -((1 - offset_fac) / 2)
        // * offset = 0` and `ofs_new = offset`, so the original
        // surface sits on the neg shell and the pos shell is fully
        // outside (+offset). (offset_fac -1 is the inside case the
        // earlier -0.4/0.0 expectation described.)
        let mut mesh = quad_mesh();
        let p = WireframeParams {
            offset_fac: 1.0,
            ..params()
        };
        bm_mesh_wireframe(&mut mesh, &p);
        assert_eq!(mesh.verts[4].co[2], 0.0);
        assert_eq!(mesh.verts[5].co[2], 0.4);
    }

    #[test]
    fn closed_cube_has_no_boundary() {
        let cos = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ];
        let faces = vec![
            vec![0, 3, 2, 1],
            vec![4, 5, 6, 7],
            vec![0, 1, 5, 4],
            vec![1, 2, 6, 5],
            vec![2, 3, 7, 6],
            vec![3, 0, 4, 7],
        ];
        let mut mesh = Mesh::from_polygons(&cos, faces);
        let p = WireframeParams {
            offset: 0.1,
            use_boundary: true,
            use_replace: true,
            ..WireframeParams::default()
        };
        let stats = bm_mesh_wireframe(&mut mesh, &p);
        assert_eq!(stats.boundary_verts_created, 0);
        assert_eq!(stats.faces_created, 48);
        assert_eq!(live_faces(&mesh), 48);
    }

    #[test]
    fn tagged_replace_keeps_mixed_face_verts() {
        // Two quads sharing an edge; wire only the first and replace.
        // The shared verts belong to the unwired quad too, so the
        // unwired quad (a mixed face) keeps them alive.
        let cos = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
        ];
        let mut mesh = Mesh::from_polygons(&cos, vec![vec![0, 1, 2, 3], vec![1, 4, 5, 2]]);
        mesh.faces[0].tag = true;
        let p = WireframeParams {
            offset: 0.2,
            use_tag: true,
            use_replace: true,
            ..WireframeParams::default()
        };
        let stats = bm_mesh_wireframe(&mut mesh, &p);
        assert_eq!(stats.faces_wired, 1);
        assert_eq!(stats.verts_killed, 2); // verts 0 and 3 only
        assert!(mesh.verts[1].alive && mesh.verts[2].alive);
        assert!(mesh.faces[1].alive); // unwired quad survives
        assert!(!mesh.faces[0].alive); // wired quad replaced
    }

    #[test]
    fn vertex_group_and_relative_scale_offset() {
        let mut mesh = quad_mesh();
        mesh.has_deform_layer = true;
        for v in &mut mesh.verts {
            v.deform = vec![(0, 0.5)];
        }
        let p = WireframeParams {
            defgrp_index: 0,
            ..params()
        };
        bm_mesh_wireframe(&mut mesh, &p);
        assert_eq!(mesh.verts[4].co[2], -0.1); // half thickness

        // Relative: mean tagged edge length 2 scales offset by 2.
        let mut mesh = quad_mesh();
        let p = WireframeParams {
            use_relative_offset: true,
            ..params()
        };
        bm_mesh_wireframe(&mut mesh, &p);
        assert_eq!(mesh.verts[4].co[2], -0.4);
    }

    #[test]
    fn crease_and_material_offset() {
        let mut mesh = quad_mesh();
        mesh.faces[0].mat_nr = 1;
        let p = WireframeParams {
            use_crease: true,
            crease_weight: 0.75,
            mat_offset: 5,
            mat_max: 3,
            ..params()
        };
        bm_mesh_wireframe(&mut mesh, &p);
        assert!(mesh.has_crease_layer);
        let creased = mesh
            .edges
            .values()
            .filter(|e| e.crease == Some(0.75))
            .count();
        assert_eq!(creased, 8); // 4 corners x neg/pos shell edges
        assert!(mesh.faces[1..].iter().all(|f| f.mat_nr == 3));
    }
}
