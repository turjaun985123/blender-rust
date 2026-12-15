//! Mesh evaluation helpers: face centers/areas/angles, mesh centers
//! (median, surface, volume), signed volume, displacement-grid flip,
//! hide/select flush between domains, selection ops and relative deform.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_evaluate.cc";
pub const ORIGINAL_LINES: usize = 931;
pub const STATUS: &str = "written-partial: attribute storage represented as plain bool slices / Option<Vec<bool>> on a local Mesh (single-value attribute compression not modelled); parallel flush loops are sequential; BMesh selection counts in count-selected are not applicable here";

use std::collections::HashMap;

pub type Vec3 = [f32; 3];

/// AttrDomain values verified against BKE_attribute_enums.hh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum AttrDomain {
    Point = 0,
    Edge = 1,
    Face = 2,
    Corner = 3,
    Curve = 4,
    Instance = 5,
}

/// MSelect types verified against DNA_meshdata_types.h.
pub const ME_VSEL: i32 = 0;
pub const ME_ESEL: i32 = 1;
pub const ME_FSEL: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MSelect {
    pub index: i32,
    pub kind: i32,
}

/// Local mesh: geometry plus the hide/select bool attributes this file
/// flushes between domains. `None` attribute means "absent" (all false).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub hide_vert: Option<Vec<bool>>,
    pub hide_edge: Option<Vec<bool>>,
    pub hide_poly: Option<Vec<bool>>,
    pub select_vert: Option<Vec<bool>>,
    pub select_edge: Option<Vec<bool>>,
    pub select_poly: Option<Vec<bool>>,
    pub act_face: i32,
    pub mselect: Vec<MSelect>,
}

impl Mesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn face_verts(&self, face: usize) -> &[i32] {
        let start = self.face_offsets[face] as usize;
        let end = self.face_offsets[face + 1] as usize;
        &self.corner_verts[start..end]
    }
    fn domain_size(&self, domain: AttrDomain) -> usize {
        match domain {
            AttrDomain::Point => self.positions.len(),
            AttrDomain::Edge => self.edges.len(),
            AttrDomain::Face => self.faces_num(),
            AttrDomain::Corner => self.corner_verts.len(),
            _ => 0,
        }
    }
    fn hide(&self, domain: AttrDomain) -> Option<&Vec<bool>> {
        match domain {
            AttrDomain::Point => self.hide_vert.as_ref(),
            AttrDomain::Edge => self.hide_edge.as_ref(),
            AttrDomain::Face => self.hide_poly.as_ref(),
            _ => None,
        }
    }
    fn select(&self, domain: AttrDomain) -> Option<&Vec<bool>> {
        match domain {
            AttrDomain::Point => self.select_vert.as_ref(),
            AttrDomain::Edge => self.select_edge.as_ref(),
            AttrDomain::Face => self.select_poly.as_ref(),
            _ => None,
        }
    }
    fn select_mut(&mut self, domain: AttrDomain) -> &mut Option<Vec<bool>> {
        match domain {
            AttrDomain::Point => &mut self.select_vert,
            AttrDomain::Edge => &mut self.select_edge,
            _ => &mut self.select_poly,
        }
    }
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize(a: Vec3) -> Vec3 {
    let len = dot(a, a).sqrt();
    if len == 0.0 { [0.0; 3] } else { scale(a, 1.0 / len) }
}
fn is_finite(v: Vec3) -> bool {
    v.iter().all(|c| c.is_finite())
}

/// Newell normal (unnormalized area-weighted direction, then normalized).
pub fn face_normal_calc(positions: &[Vec3], face_verts: &[i32]) -> Vec3 {
    let mut normal = [0.0f32; 3];
    for i in 0..face_verts.len() {
        let a = positions[face_verts[i] as usize];
        let b = positions[face_verts[(i + 1) % face_verts.len()] as usize];
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize(normal)
}

pub fn face_center_calc(positions: &[Vec3], face_verts: &[i32]) -> Vec3 {
    if face_verts.is_empty() {
        return [0.0; 3];
    }
    let w = 1.0 / face_verts.len() as f32;
    let mut center = [0.0f32; 3];
    for &vert in face_verts {
        center = add(center, scale(positions[vert as usize], w));
    }
    center
}

fn tri_area(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let cr = cross(sub(b, a), sub(c, a));
    0.5 * dot(cr, cr).sqrt()
}

pub fn face_area_calc(positions: &[Vec3], face_verts: &[i32]) -> f32 {
    if face_verts.len() < 3 {
        return 0.0;
    }
    if face_verts.len() == 3 {
        return tri_area(
            positions[face_verts[0] as usize],
            positions[face_verts[1] as usize],
            positions[face_verts[2] as usize],
        );
    }
    // Fan triangulation around the first vertex, signed by face normal so
    // concave-but-planar faces keep the correct total.
    let normal = face_normal_calc(positions, face_verts);
    let mut area = 0.0f32;
    for i in 2..face_verts.len() {
        let a = positions[face_verts[0] as usize];
        let b = positions[face_verts[i - 1] as usize];
        let c = positions[face_verts[i] as usize];
        area += 0.5 * dot(cross(sub(b, a), sub(c, a)), normal);
    }
    area.abs()
}

pub fn mesh_calc_area(mesh: &Mesh) -> f32 {
    (0..mesh.faces_num())
        .map(|face| face_area_calc(&mesh.positions, mesh.face_verts(face)))
        .sum()
}

/// Signed 6x tetrahedron volume of (origin, a, b, c).
fn tetra_volume_6x(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    dot(a, cross(b, c))
}

/// Returns (6x signed volume, volume-weighted centroid accumulator)
/// relative to `reference_center` for numeric stability far from origin.
fn face_volume_centroid(
    positions: &[Vec3],
    face_verts: &[i32],
    reference_center: Vec3,
) -> (f32, Vec3) {
    if face_verts.len() < 3 {
        return (0.0, [0.0; 3]);
    }
    let pivot = sub(positions[face_verts[0] as usize], reference_center);
    let mut step = sub(positions[face_verts[1] as usize], reference_center);
    let mut total = 0.0f32;
    let mut cent = [0.0f32; 3];
    for &vert in &face_verts[2..] {
        let next = sub(positions[vert as usize], reference_center);
        let vol = tetra_volume_6x(pivot, step, next);
        total += vol;
        cent = add(cent, scale(add(add(pivot, step), next), vol));
        step = next;
    }
    (total, cent)
}

/// Signed area + centroid of one face (fan around first vertex).
fn face_area_centroid(positions: &[Vec3], face_verts: &[i32]) -> (f32, Vec3) {
    if face_verts.len() < 3 {
        return (0.0, [0.0; 3]);
    }
    let normal = face_normal_calc(positions, face_verts);
    let a = positions[face_verts[0] as usize];
    let mut b = positions[face_verts[1] as usize];
    let mut total = 0.0f32;
    let mut cent = [0.0f32; 3];
    for &vert in &face_verts[2..] {
        let c = positions[vert as usize];
        let area = 0.5 * dot(cross(sub(b, a), sub(c, a)), normal);
        total += area;
        let tri_cent = scale(add(add(a, b), c), 1.0 / 3.0);
        cent = add(cent, scale(tri_cent, area));
        b = c;
    }
    if total != 0.0 {
        cent = scale(cent, 1.0 / total);
    }
    (total, cent)
}

/// Interior angle at each face corner, in radians.
pub fn face_angles_calc(positions: &[Vec3], face_verts: &[i32], angles: &mut [f32]) {
    let n = face_verts.len();
    if n < 3 || angles.len() < n {
        return;
    }
    let mut i_this = n - 1;
    let mut nor_prev = normalize(sub(
        positions[face_verts[i_this - 1] as usize],
        positions[face_verts[i_this] as usize],
    ));
    let mut i_next = 0usize;
    while i_next < n {
        let nor_next = normalize(sub(
            positions[face_verts[i_this] as usize],
            positions[face_verts[i_next] as usize],
        ));
        angles[i_this] = dot(nor_prev, nor_next).clamp(-1.0, 1.0).acos();
        nor_prev = nor_next;
        i_this = i_next;
        i_next += 1;
    }
}

pub fn mesh_center_median(mesh: &Mesh) -> (bool, Vec3) {
    let mut center = [0.0f32; 3];
    for pos in &mesh.positions {
        center = add(center, *pos);
    }
    if !mesh.positions.is_empty() {
        center = scale(center, 1.0 / mesh.positions.len() as f32);
    }
    (!mesh.positions.is_empty(), center)
}

pub fn mesh_center_median_from_faces(mesh: &Mesh) -> (bool, Vec3) {
    let mut center = [0.0f32; 3];
    let mut total = 0usize;
    for face in 0..mesh.faces_num() {
        for &vert in mesh.face_verts(face) {
            center = add(center, mesh.positions[vert as usize]);
            total += 1;
        }
    }
    if mesh.faces_num() != 0 && total != 0 {
        center = scale(center, 1.0 / total as f32);
    }
    (mesh.faces_num() != 0, center)
}

pub fn mesh_center_of_surface(mesh: &Mesh) -> (bool, Vec3) {
    let mut center = [0.0f32; 3];
    let mut total_area = 0.0f32;
    for face in 0..mesh.faces_num() {
        let (area, cent) = face_area_centroid(&mesh.positions, mesh.face_verts(face));
        center = add(center, scale(cent, area));
        total_area += area;
    }
    if mesh.faces_num() != 0 {
        center = scale(center, 1.0 / total_area);
    }
    if !is_finite(center) {
        return mesh_center_median(mesh);
    }
    (mesh.faces_num() != 0, center)
}

pub fn mesh_center_of_volume(mesh: &Mesh) -> (bool, Vec3) {
    let (init_ok, init_cent) = mesh_center_median_from_faces(mesh);
    let mut center = [0.0f32; 3];
    let mut total_volume = 0.0f32;
    for face in 0..mesh.faces_num() {
        let (vol, cent) =
            face_volume_centroid(&mesh.positions, mesh.face_verts(face), init_cent);
        center = add(center, cent);
        total_volume += vol;
    }
    if total_volume != 0.0 {
        center = scale(center, 0.25 / total_volume);
    }
    if !is_finite(center) {
        return (init_ok, init_cent);
    }
    (mesh.faces_num() != 0, add(center, init_cent))
}

fn center_centroid_ex(
    positions: &[Vec3],
    corner_tris: &[[i32; 3]],
    corner_verts: &[i32],
) -> Option<Vec3> {
    if corner_tris.is_empty() {
        return None;
    }
    let mut center = [0.0f32; 3];
    let mut weight = 0.0f32;
    for tri in corner_tris {
        let vs: [Vec3; 3] = [
            positions[corner_verts[tri[0] as usize] as usize],
            positions[corner_verts[tri[1] as usize] as usize],
            positions[corner_verts[tri[2] as usize] as usize],
        ];
        let area = tri_area(vs[0], vs[1], vs[2]);
        for v in vs {
            center = add(center, scale(v, area));
        }
        weight += area;
    }
    if weight == 0.0 {
        return None;
    }
    Some(scale(center, 1.0 / (3.0 * weight)))
}

/// Volume (absolute) and volume centroid from corner triangles.
/// Returns `(volume, center)`; either is `None`-equivalent zero when the
/// triangle set is empty or degenerate, matching upstream early-outs.
pub fn mesh_calc_volume(
    positions: &[Vec3],
    corner_tris: &[[i32; 3]],
    corner_verts: &[i32],
) -> (f32, Vec3) {
    let Some(center) = center_centroid_ex(positions, corner_tris, corner_verts) else {
        return (0.0, [0.0; 3]);
    };
    let mut total_vol = 0.0f32;
    let mut accum = [0.0f32; 3];
    for tri in corner_tris {
        let vs: [Vec3; 3] = [
            positions[corner_verts[tri[0] as usize] as usize],
            positions[corner_verts[tri[1] as usize] as usize],
            positions[corner_verts[tri[2] as usize] as usize],
        ];
        // Signed tetrahedron volume (center, v1, v2, v3).
        let vol = dot(sub(vs[0], center), cross(sub(vs[1], center), sub(vs[2], center))) / 6.0;
        total_vol += vol;
        for v in vs {
            accum = add(accum, scale(v, vol));
        }
    }
    let center_out = if total_vol != 0.0 {
        scale(accum, (1.0 / 3.0) / total_vol)
    } else {
        [0.0; 3]
    };
    (total_vol.abs(), center_out)
}

/// Flip a multires displacement grid (transpose + x/y swap, optional z
/// negation for the loop convention).
pub fn mesh_mdisp_flip(disps: &mut [Vec3], use_loop_mdisp_flip: bool) {
    if disps.is_empty() {
        return;
    }
    let sides = (disps.len() as f64).sqrt() as usize;
    if sides * sides != disps.len() {
        return;
    }
    for x in 0..sides {
        for y in 0..x {
            let a = y * sides + x;
            let b = x * sides + y;
            disps.swap(a, b);
            disps[a].swap(0, 1);
            disps[b].swap(0, 1);
            if use_loop_mdisp_flip {
                disps[a][2] *= -1.0;
                disps[b][2] *= -1.0;
            }
        }
        let d = x * sides + x;
        disps[d].swap(0, 1);
        if use_loop_mdisp_flip {
            disps[d][2] *= -1.0;
        }
    }
}

pub fn mesh_edge_hide_from_vert(edges: &[[i32; 2]], hide_vert: &[bool], hide_edge: &mut [bool]) {
    for (i, edge) in edges.iter().enumerate() {
        if i < hide_edge.len() {
            hide_edge[i] = hide_vert[edge[0] as usize] || hide_vert[edge[1] as usize];
        }
    }
}

pub fn mesh_face_hide_from_vert(mesh: &Mesh, hide_vert: &[bool], hide_poly: &mut [bool]) {
    for face in 0..mesh.faces_num().min(hide_poly.len()) {
        hide_poly[face] = mesh.face_verts(face).iter().any(|&v| hide_vert[v as usize]);
    }
}

fn any_true(values: &Option<Vec<bool>>) -> bool {
    values.as_ref().is_some_and(|v| v.iter().any(|&b| b))
}

pub fn mesh_hide_vert_flush(mesh: &mut Mesh) {
    if !any_true(&mesh.hide_vert) {
        mesh.hide_edge = None;
        mesh.hide_poly = None;
        return;
    }
    let hide_vert = mesh.hide_vert.clone().unwrap_or_default();
    let mut hide_edge = vec![false; mesh.edges.len()];
    mesh_edge_hide_from_vert(&mesh.edges, &hide_vert, &mut hide_edge);
    let mut hide_poly = vec![false; mesh.faces_num()];
    mesh_face_hide_from_vert(mesh, &hide_vert, &mut hide_poly);
    mesh.hide_edge = Some(hide_edge);
    mesh.hide_poly = Some(hide_poly);
}

pub fn mesh_hide_face_flush(mesh: &mut Mesh) {
    if !any_true(&mesh.hide_poly) {
        mesh.hide_vert = None;
        mesh.hide_edge = None;
        return;
    }
    let hide_poly = mesh.hide_poly.clone().unwrap_or_default();
    let vert_existed = mesh.hide_vert.is_some();
    let edge_existed = mesh.hide_edge.is_some();
    let mut hide_vert = mesh.hide_vert.take().unwrap_or_else(|| vec![false; mesh.positions.len()]);
    let mut hide_edge = mesh.hide_edge.take().unwrap_or_else(|| vec![false; mesh.edges.len()]);
    hide_vert.resize(mesh.positions.len(), false);
    hide_edge.resize(mesh.edges.len(), false);
    if !vert_existed {
        // Loose / faceless verts start visible.
        let mut in_face = vec![false; mesh.positions.len()];
        for &v in &mesh.corner_verts {
            in_face[v as usize] = true;
        }
        for (i, used) in in_face.iter().enumerate() {
            if !used {
                hide_vert[i] = false;
            }
        }
    }
    if !edge_existed {
        let mut in_face = vec![false; mesh.edges.len()];
        for &e in &mesh.corner_edges {
            if e >= 0 && (e as usize) < in_face.len() {
                in_face[e as usize] = true;
            }
        }
        for (i, used) in in_face.iter().enumerate() {
            if !used {
                hide_edge[i] = false;
            }
        }
    }
    // Hidden faces hide their elements; visible faces then unhide theirs,
    // so elements shared with a visible face end up visible.
    for pass_hidden in [true, false] {
        for face in 0..mesh.faces_num() {
            if hide_poly.get(face).copied().unwrap_or(false) != pass_hidden {
                continue;
            }
            let start = mesh.face_offsets[face] as usize;
            let end = mesh.face_offsets[face + 1] as usize;
            for corner in start..end {
                hide_vert[mesh.corner_verts[corner] as usize] = pass_hidden;
                let edge = mesh.corner_edges[corner];
                if edge >= 0 && (edge as usize) < hide_edge.len() {
                    hide_edge[edge as usize] = pass_hidden;
                }
            }
        }
    }
    mesh.hide_vert = Some(hide_vert);
    mesh.hide_edge = Some(hide_edge);
}

/// Domain interpolation of a bool attribute, following generic attribute
/// conversion rules: face->vert/edge is "any incident face", vert->edge is
/// "both endpoints", vert->face is "all corners", edge->vert is "any
/// incident edge", edge->face is "all corner edges".
fn interpolate_bool(mesh: &Mesh, src_domain: AttrDomain, src: &[bool], dst_domain: AttrDomain) -> Vec<bool> {
    let size = mesh.domain_size(dst_domain);
    let get = |i: usize| src.get(i).copied().unwrap_or(false);
    match (src_domain, dst_domain) {
        (AttrDomain::Face, AttrDomain::Point) => {
            let mut out = vec![false; size];
            for face in 0..mesh.faces_num() {
                if get(face) {
                    for &v in mesh.face_verts(face) {
                        out[v as usize] = true;
                    }
                }
            }
            out
        }
        (AttrDomain::Face, AttrDomain::Edge) => {
            let mut out = vec![false; size];
            for face in 0..mesh.faces_num() {
                if get(face) {
                    let start = mesh.face_offsets[face] as usize;
                    let end = mesh.face_offsets[face + 1] as usize;
                    for corner in start..end {
                        let e = mesh.corner_edges[corner];
                        if e >= 0 && (e as usize) < size {
                            out[e as usize] = true;
                        }
                    }
                }
            }
            out
        }
        (AttrDomain::Point, AttrDomain::Edge) => mesh
            .edges
            .iter()
            .map(|e| get(e[0] as usize) && get(e[1] as usize))
            .collect(),
        (AttrDomain::Point, AttrDomain::Face) => (0..mesh.faces_num())
            .map(|face| mesh.face_verts(face).iter().all(|&v| get(v as usize)))
            .collect(),
        (AttrDomain::Edge, AttrDomain::Point) => {
            let mut out = vec![false; size];
            for (i, e) in mesh.edges.iter().enumerate() {
                if get(i) {
                    out[e[0] as usize] = true;
                    out[e[1] as usize] = true;
                }
            }
            out
        }
        (AttrDomain::Edge, AttrDomain::Face) => (0..mesh.faces_num())
            .map(|face| {
                let start = mesh.face_offsets[face] as usize;
                let end = mesh.face_offsets[face + 1] as usize;
                (start..end).all(|corner| {
                    let e = mesh.corner_edges[corner];
                    e >= 0 && get(e as usize)
                })
            })
            .collect(),
        _ => vec![false; size],
    }
}

fn flush_select_from(mesh: &mut Mesh, src_domain: AttrDomain) {
    if !any_true(&mesh.select(src_domain).cloned()) {
        // Absent or all-false source removes the other domains' selection.
        for domain in [AttrDomain::Point, AttrDomain::Edge, AttrDomain::Face] {
            if domain != src_domain {
                *mesh.select_mut(domain) = None;
            }
        }
        return;
    }
    let src = mesh.select(src_domain).cloned().unwrap_or_default();
    for domain in [AttrDomain::Point, AttrDomain::Edge, AttrDomain::Face] {
        if domain == src_domain {
            continue;
        }
        let mut values = interpolate_bool(mesh, src_domain, &src, domain);
        // Hidden elements keep their previous selection state.
        if let Some(hide) = mesh.hide(domain).cloned() {
            if let Some(old) = mesh.select(domain).cloned() {
                for i in 0..values.len().min(hide.len()) {
                    if hide[i] {
                        values[i] = old.get(i).copied().unwrap_or(false);
                    }
                }
            }
        }
        *mesh.select_mut(domain) = Some(values);
    }
}

pub fn mesh_select_face_flush(mesh: &mut Mesh) {
    flush_select_from(mesh, AttrDomain::Face);
}
pub fn mesh_select_vert_flush(mesh: &mut Mesh) {
    flush_select_from(mesh, AttrDomain::Point);
}
pub fn mesh_select_edge_flush(mesh: &mut Mesh) {
    flush_select_from(mesh, AttrDomain::Edge);
}

pub fn mesh_select_attr_name(domain: AttrDomain) -> &'static str {
    match domain {
        AttrDomain::Point => ".select_vert",
        AttrDomain::Edge => ".select_edge",
        AttrDomain::Face => ".select_poly",
        _ => "",
    }
}

pub fn mesh_hide_attr_name(domain: AttrDomain) -> &'static str {
    match domain {
        AttrDomain::Point => ".hide_vert",
        AttrDomain::Edge => ".hide_edge",
        AttrDomain::Face => ".hide_poly",
        _ => "",
    }
}

pub fn mesh_select_all(mesh: &mut Mesh) -> bool {
    let mut changed = false;
    for domain in [AttrDomain::Point, AttrDomain::Edge, AttrDomain::Face] {
        let size = mesh.domain_size(domain);
        if size == 0 {
            continue;
        }
        let hide = mesh.hide(domain).cloned().unwrap_or_else(|| vec![false; size]);
        let old = mesh.select(domain).cloned().unwrap_or_else(|| vec![false; size]);
        let mut values = vec![false; size];
        for i in 0..size {
            let hidden = hide.get(i).copied().unwrap_or(false);
            values[i] = !hidden;
            if !hidden && !old.get(i).copied().unwrap_or(false) {
                changed = true;
            }
        }
        *mesh.select_mut(domain) = Some(values);
    }
    changed
}

pub fn mesh_deselect_all(mesh: &mut Mesh) -> bool {
    let mut changed = false;
    for domain in [AttrDomain::Point, AttrDomain::Edge, AttrDomain::Face] {
        if any_true(&mesh.select(domain).cloned()) {
            changed = true;
        }
        *mesh.select_mut(domain) = None;
    }
    if changed {
        mesh.mselect.clear();
    }
    changed
}

pub fn mesh_select_invert(mesh: &mut Mesh, domain: AttrDomain) -> bool {
    let size = mesh.domain_size(domain);
    if size == 0 {
        return false;
    }
    let hide = mesh.hide(domain).cloned().unwrap_or_else(|| vec![false; size]);
    let mut values = mesh.select(domain).cloned().unwrap_or_else(|| vec![false; size]);
    values.resize(size, false);
    let mut any_visible = false;
    for i in 0..size {
        if !hide.get(i).copied().unwrap_or(false) {
            values[i] = !values[i];
            any_visible = true;
        }
    }
    // Collapse all-false back to an absent attribute.
    *mesh.select_mut(domain) = if values.iter().any(|&b| b) { Some(values) } else { None };
    any_visible
}

pub fn mesh_active_face_get(mesh: &Mesh, is_sloppy: bool, is_selected: bool) -> Option<i32> {
    let select_poly = mesh.select_poly.clone().unwrap_or_default();
    let selected = |face: i32| select_poly.get(face as usize).copied().unwrap_or(false);
    let act = mesh.act_face;
    if act >= 0 && (act as usize) < mesh.faces_num() && (!is_selected || selected(act)) {
        return Some(act);
    }
    if !is_sloppy {
        return None;
    }
    let hide_poly = mesh.hide_poly.clone().unwrap_or_default();
    for elem in mesh.mselect.iter().rev() {
        if elem.kind != ME_FSEL || elem.index < 0 || (elem.index as usize) >= mesh.faces_num() {
            continue;
        }
        if hide_poly.get(elem.index as usize).copied().unwrap_or(false)
            || (is_selected && !selected(elem.index))
        {
            continue;
        }
        return Some(elem.index);
    }
    (0..mesh.faces_num() as i32).find(|&face| selected(face))
}

/// Map `point` from the source triangle frame to the destination frame
/// (barycentric + normal offset), the kernel behind relative deform.
fn transform_point_by_tri(
    point: Vec3,
    src: [Vec3; 3],
    dst: [Vec3; 3],
) -> Vec3 {
    let u = sub(src[1], src[0]);
    let v = sub(src[2], src[0]);
    let n = cross(u, v);
    let w = sub(point, src[0]);
    // Solve w = a*u + b*v + c*n via the Gram system.
    let gram = [
        [dot(u, u), dot(u, v), dot(u, n)],
        [dot(v, u), dot(v, v), dot(v, n)],
        [dot(n, u), dot(n, v), dot(n, n)],
    ];
    let rhs = [dot(w, u), dot(w, v), dot(w, n)];
    let det = gram[0][0] * (gram[1][1] * gram[2][2] - gram[1][2] * gram[2][1])
        - gram[0][1] * (gram[1][0] * gram[2][2] - gram[1][2] * gram[2][0])
        + gram[0][2] * (gram[1][0] * gram[2][1] - gram[1][1] * gram[2][0]);
    if det.abs() < 1e-20 {
        return dst[0];
    }
    let solve = |col: usize| -> f32 {
        let mut m = gram;
        for row in 0..3 {
            m[row][col] = rhs[row];
        }
        (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))
            / det
    };
    let (a, b, c) = (solve(0), solve(1), solve(2));
    let du = sub(dst[1], dst[0]);
    let dv = sub(dst[2], dst[0]);
    let dn = cross(du, dv);
    add(dst[0], add(add(scale(du, a), scale(dv, b)), scale(dn, c)))
}

/// Deform `dst` positions relative to the src->org triangle frames,
/// averaging contributions per vertex; untouched verts keep `org`.
pub fn mesh_calc_relative_deform(
    face_offsets: &[i32],
    corner_verts: &[i32],
    src: &[Vec3],
    dst: &[Vec3],
    org: &[Vec3],
) -> Vec<Vec3> {
    let totvert = org.len();
    let mut accum = vec![[0.0f32; 3]; totvert];
    let mut counts = vec![0i32; totvert];
    for face in 0..face_offsets.len().saturating_sub(1) {
        let start = face_offsets[face] as usize;
        let end = face_offsets[face + 1] as usize;
        let size = end - start;
        if size == 0 {
            continue;
        }
        let face_verts = &corner_verts[start..end];
        for j in 0..size {
            let v_prev = face_verts[(size + j - 1) % size] as usize;
            let v_curr = face_verts[j] as usize;
            let v_next = face_verts[(j + 1) % size] as usize;
            let mapped = transform_point_by_tri(
                dst[v_curr],
                [org[v_prev], org[v_curr], org[v_next]],
                [src[v_prev], src[v_curr], src[v_next]],
            );
            accum[v_curr] = add(accum[v_curr], mapped);
            counts[v_curr] += 1;
        }
    }
    let mut out = org.to_vec();
    for i in 0..totvert {
        if counts[i] != 0 {
            out[i] = scale(accum[i], 1.0 / counts[i] as f32);
        }
    }
    out
}

/// Selection counts per domain (vert, edge, face) from bool attributes.
pub fn mesh_count_selected_items(mesh: &Mesh) -> [i32; 3] {
    let count = |values: &Option<Vec<bool>>| {
        values.as_ref().map_or(0, |v| v.iter().filter(|&&b| b).count() as i32)
    };
    [count(&mesh.select_vert), count(&mesh.select_edge), count(&mesh.select_poly)]
}

/// Group corner indices by vertex (helper for callers flushing data).
pub fn vert_to_corners(mesh: &Mesh) -> HashMap<i32, Vec<usize>> {
    let mut map: HashMap<i32, Vec<usize>> = HashMap::new();
    for (corner, &vert) in mesh.corner_verts.iter().enumerate() {
        map.entry(vert).or_default().push(corner);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_cube() -> Mesh {
        // 8 corners, 6 outward quads.
        let positions = vec![
            [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0],
        ];
        let quads: [[i32; 4]; 6] = [
            [0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4],
            [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7],
        ];
        let mut mesh = Mesh { positions, act_face: -1, ..Default::default() };
        mesh.face_offsets.push(0);
        for quad in quads {
            for i in 0..4 {
                let a = quad[i];
                let b = quad[(i + 1) % 4];
                let edge = match mesh.edges.iter().position(|e| *e == [a, b] || *e == [b, a]) {
                    Some(idx) => idx as i32,
                    None => {
                        mesh.edges.push([a, b]);
                        (mesh.edges.len() - 1) as i32
                    }
                };
                mesh.corner_verts.push(a);
                mesh.corner_edges.push(edge);
            }
            mesh.face_offsets.push(mesh.corner_verts.len() as i32);
        }
        mesh
    }

    #[test]
    fn cube_area_centers_and_volume() {
        let mesh = unit_cube();
        assert!((mesh_calc_area(&mesh) - 6.0).abs() < 1e-5);
        let (ok, center) = mesh_center_of_volume(&mesh);
        assert!(ok);
        assert!(center.iter().all(|c| (c - 0.5).abs() < 1e-5));
        let (_, surf) = mesh_center_of_surface(&mesh);
        assert!(surf.iter().all(|c| (c - 0.5).abs() < 1e-5));
        let (_, median) = mesh_center_median(&mesh);
        assert!(median.iter().all(|c| (c - 0.5).abs() < 1e-5));
    }

    #[test]
    fn face_angles_of_square() {
        let positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        let mut angles = [0.0f32; 4];
        face_angles_calc(&positions, &[0, 1, 2, 3], &mut angles);
        for angle in angles {
            assert!((angle - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        }
    }

    #[test]
    fn hide_and_select_flush() {
        let mut mesh = unit_cube();
        mesh.hide_vert = Some({
            let mut v = vec![false; 8];
            v[0] = true;
            v
        });
        mesh_hide_vert_flush(&mut mesh);
        // Faces touching vert 0: bottom, front, left.
        let hide_poly = mesh.hide_poly.clone().unwrap();
        assert_eq!(hide_poly.iter().filter(|&&b| b).count(), 3);

        let mut mesh = unit_cube();
        mesh.select_poly = Some(vec![true, false, false, false, false, false]);
        mesh_select_face_flush(&mut mesh);
        assert_eq!(mesh_count_selected_items(&mesh), [4, 4, 1]);
        assert!(mesh_select_all(&mut mesh));
        assert_eq!(mesh_count_selected_items(&mesh), [8, 12, 6]);
        assert!(mesh_deselect_all(&mut mesh));
        assert_eq!(mesh_count_selected_items(&mesh), [0, 0, 0]);
    }

    #[test]
    fn active_face_sloppy_fallback() {
        let mut mesh = unit_cube();
        mesh.act_face = -1;
        mesh.mselect = vec![MSelect { index: 3, kind: ME_FSEL }];
        mesh.select_poly = Some(vec![false, false, true, false, false, false]);
        assert_eq!(mesh_active_face_get(&mesh, false, false), None);
        assert_eq!(mesh_active_face_get(&mesh, true, false), Some(3));
        assert_eq!(mesh_active_face_get(&mesh, true, true), Some(2));
    }

    #[test]
    fn relative_deform_identity() {
        let mesh = unit_cube();
        let out = mesh_calc_relative_deform(
            &mesh.face_offsets,
            &mesh.corner_verts,
            &mesh.positions,
            &mesh.positions,
            &mesh.positions,
        );
        for (a, b) in out.iter().zip(&mesh.positions) {
            for axis in 0..3 {
                assert!((a[axis] - b[axis]).abs() < 1e-4);
            }
        }
    }
}
