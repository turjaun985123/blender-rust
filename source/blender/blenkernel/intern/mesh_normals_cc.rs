// Mesh normal calculation: face normals (Newell), angle-weighted vertex
// normals, split corner normals grouped into smooth fans around each
// vertex, sharp-edge tagging from angle, and the tangent-space
// (lnor-space) encoding of custom split normals as short pairs.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_normals.cc";
pub const ORIGINAL_LINES: usize = 1841;
pub const STATUS: &str = "written-partial: Mesh attribute storage / runtime caches modeled as plain structs; BMesh-pointer lnor space array variant and threading omitted; corner fan traversal via union-find over corners instead of explicit fan walking (same grouping)";

pub type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn normalize(v: Vec3) -> Vec3 {
    let len = dot(v, v).sqrt();
    if len == 0.0 {
        [0.0, 0.0, 0.0]
    } else {
        scale(v, 1.0 / len)
    }
}
fn safe_acos(x: f32) -> f32 {
    x.clamp(-1.0, 1.0).acos()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshNormalDomain {
    Point,
    Face,
    Corner,
}

/// Cache slot for computed normals, with dirty tracking.
#[derive(Clone, Debug, Default)]
pub struct NormalsCache {
    data: Option<Vec<Vec3>>,
    dirty: bool,
}

impl NormalsCache {
    pub fn new() -> Self {
        NormalsCache { data: None, dirty: true }
    }
    pub fn is_dirty(&self) -> bool {
        self.dirty || self.data.is_none()
    }
    pub fn tag_dirty(&mut self) {
        self.dirty = true;
    }
    pub fn ensure_vector_size(&mut self, size: usize) -> &mut Vec<Vec3> {
        let data = self.data.get_or_insert_with(Vec::new);
        data.resize(size, [0.0; 3]);
        self.dirty = false;
        self.data.as_mut().unwrap()
    }
    pub fn store_vector(&mut self, data: Vec<Vec3>) {
        self.data = Some(data);
        self.dirty = false;
    }
    pub fn get_span(&self) -> &[Vec3] {
        self.data.as_deref().unwrap_or(&[])
    }
    pub fn ensure<F: FnOnce(&mut NormalsCache)>(&mut self, f: F) -> &[Vec3] {
        if self.is_dirty() {
            f(self);
            self.dirty = false;
        }
        self.get_span()
    }
}

/* Face / vertex normals ---------------------------------------------- */

fn normal_calc_ngon(positions: &[Vec3], face_verts: &[i32]) -> Vec3 {
    let mut normal = [0.0f32; 3];
    if face_verts.is_empty() {
        return [0.0, 0.0, 1.0];
    }
    let mut prev = positions[face_verts[face_verts.len() - 1] as usize];
    for &vert in face_verts {
        let curr = positions[vert as usize];
        normal[0] += (prev[1] - curr[1]) * (prev[2] + curr[2]);
        normal[1] += (prev[2] - curr[2]) * (prev[0] + curr[0]);
        normal[2] += (prev[0] - curr[0]) * (prev[1] + curr[1]);
        prev = curr;
    }
    let normal = normalize(normal);
    if normal == [0.0, 0.0, 0.0] {
        [0.0, 0.0, 1.0]
    } else {
        normal
    }
}

pub fn face_normal_calc(positions: &[Vec3], face_verts: &[i32]) -> Vec3 {
    let normal = match face_verts.len() {
        3 => normalize(cross(
            sub(positions[face_verts[1] as usize], positions[face_verts[0] as usize]),
            sub(positions[face_verts[2] as usize], positions[face_verts[0] as usize]),
        )),
        4 => {
            // Average of the two diagonal triangle normals, weighted by
            // area (equivalent to the quad normal used upstream).
            let p: Vec<Vec3> = face_verts.iter().map(|&v| positions[v as usize]).collect();
            normalize(add(
                cross(sub(p[1], p[0]), sub(p[3], p[0])),
                cross(sub(p[2], p[1]), sub(p[0], p[1])),
            ))
        }
        _ => normal_calc_ngon(positions, face_verts),
    };
    if normal == [0.0, 0.0, 0.0] {
        [0.0, 0.0, 1.0]
    } else {
        normal
    }
}

pub fn normals_calc_faces(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
) -> Vec<Vec3> {
    let faces_num = face_offsets.len().saturating_sub(1);
    (0..faces_num)
        .map(|face| {
            let range = face_offsets[face] as usize..face_offsets[face + 1] as usize;
            normal_calc_ngon(positions, &corner_verts[range])
        })
        .collect()
}

/// Grouped span helper (offsets + indices).
#[derive(Clone, Debug, Default)]
pub struct GroupedSpan {
    pub offsets: Vec<i32>,
    pub indices: Vec<i32>,
}

impl GroupedSpan {
    pub fn group(&self, i: usize) -> &[i32] {
        &self.indices[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }
}

pub fn build_vert_to_face_map(
    face_offsets: &[i32],
    corner_verts: &[i32],
    verts_num: usize,
) -> GroupedSpan {
    let mut offsets = vec![0i32; verts_num + 1];
    for &v in corner_verts {
        if v >= 0 && (v as usize) < verts_num {
            offsets[v as usize + 1] += 1;
        }
    }
    for i in 0..verts_num {
        offsets[i + 1] += offsets[i];
    }
    let mut indices = vec![0i32; corner_verts.len()];
    let mut cursor = offsets.clone();
    for face in 0..face_offsets.len().saturating_sub(1) {
        for corner in face_offsets[face]..face_offsets[face + 1] {
            let vert = corner_verts[corner as usize];
            if vert >= 0 && (vert as usize) < verts_num {
                indices[cursor[vert as usize] as usize] = face as i32;
                cursor[vert as usize] += 1;
            }
        }
    }
    GroupedSpan { offsets, indices }
}

fn face_find_corner_from_vert(
    face_offsets: &[i32],
    corner_verts: &[i32],
    face: usize,
    vert: i32,
) -> Option<usize> {
    (face_offsets[face] as usize..face_offsets[face + 1] as usize)
        .find(|&corner| corner_verts[corner] == vert)
}

fn face_corner_prev_next(face_offsets: &[i32], face: usize, corner: usize) -> (usize, usize) {
    let start = face_offsets[face] as usize;
    let size = (face_offsets[face + 1] - face_offsets[face]) as usize;
    let local = corner - start;
    (
        start + (local + size - 1) % size,
        start + (local + 1) % size,
    )
}

/// Angle-weighted vertex normals from face normals. Loose vertices get
/// the normalized position as a fallback direction.
pub fn normals_calc_verts(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
    vert_to_face: &GroupedSpan,
    face_normals: &[Vec3],
) -> Vec<Vec3> {
    let mut vert_normals = vec![[0.0f32; 3]; positions.len()];
    for vert in 0..positions.len() {
        let faces = vert_to_face.group(vert);
        if faces.is_empty() {
            vert_normals[vert] = normalize(positions[vert]);
            continue;
        }
        let mut sum = [0.0f32; 3];
        for &face in faces {
            let Some(corner) =
                face_find_corner_from_vert(face_offsets, corner_verts, face as usize, vert as i32)
            else {
                continue;
            };
            let (prev, next) = face_corner_prev_next(face_offsets, face as usize, corner);
            let dir_prev = normalize(sub(
                positions[corner_verts[prev] as usize],
                positions[vert],
            ));
            let dir_next = normalize(sub(
                positions[corner_verts[next] as usize],
                positions[vert],
            ));
            let factor = safe_acos(dot(dir_prev, dir_next));
            sum = add(sum, scale(face_normals[face as usize], factor));
        }
        vert_normals[vert] = normalize(sum);
    }
    vert_normals
}

pub fn mix_normals_corner_to_vert(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
    vert_to_face: &GroupedSpan,
    corner_normals: &[Vec3],
) -> Vec<Vec3> {
    let mut vert_normals = vec![[0.0f32; 3]; positions.len()];
    for vert in 0..positions.len() {
        let faces = vert_to_face.group(vert);
        if faces.is_empty() {
            vert_normals[vert] = normalize(positions[vert]);
            continue;
        }
        let mut sum = [0.0f32; 3];
        for &face in faces {
            let Some(corner) =
                face_find_corner_from_vert(face_offsets, corner_verts, face as usize, vert as i32)
            else {
                continue;
            };
            let (prev, next) = face_corner_prev_next(face_offsets, face as usize, corner);
            let dir_prev = normalize(sub(
                positions[corner_verts[prev] as usize],
                positions[vert],
            ));
            let dir_next = normalize(sub(
                positions[corner_verts[next] as usize],
                positions[vert],
            ));
            let factor = safe_acos(dot(dir_prev, dir_next));
            sum = add(sum, scale(corner_normals[corner], factor));
        }
        vert_normals[vert] = normalize(sum);
    }
    vert_normals
}

pub fn mix_normals_vert_to_face(
    face_offsets: &[i32],
    corner_verts: &[i32],
    vert_normals: &[Vec3],
) -> Vec<Vec3> {
    let faces_num = face_offsets.len().saturating_sub(1);
    (0..faces_num)
        .map(|face| {
            let mut sum = [0.0f32; 3];
            for corner in face_offsets[face]..face_offsets[face + 1] {
                sum = add(sum, vert_normals[corner_verts[corner as usize] as usize]);
            }
            normalize(sum)
        })
        .collect()
}

pub fn mix_normals_corner_to_face(
    face_offsets: &[i32],
    corner_normals: &[Vec3],
) -> Vec<Vec3> {
    let faces_num = face_offsets.len().saturating_sub(1);
    (0..faces_num)
        .map(|face| {
            let mut sum = [0.0f32; 3];
            for corner in face_offsets[face]..face_offsets[face + 1] {
                sum = add(sum, corner_normals[corner as usize]);
            }
            normalize(sum)
        })
        .collect()
}

/* Normal domain decision ---------------------------------------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomNormalKind {
    Float3,
    Short2,
}

/// Decide which domain normals naturally live on, given custom normal
/// storage and sharp flags.
pub fn normals_domain(
    faces_num: usize,
    custom: Option<(AttrDomain, CustomNormalKind)>,
    sharp_faces: &[bool],
    sharp_edges: &[bool],
) -> MeshNormalDomain {
    if faces_num == 0 {
        return MeshNormalDomain::Point;
    }
    if let Some((domain, _)) = custom {
        match domain {
            AttrDomain::Point => return MeshNormalDomain::Point,
            AttrDomain::Face => return MeshNormalDomain::Face,
            AttrDomain::Corner => return MeshNormalDomain::Corner,
            AttrDomain::Edge => {}
        }
    }
    let all_true = |flags: &[bool]| !flags.is_empty() && flags.iter().all(|&f| f);
    let all_false = |flags: &[bool]| flags.iter().all(|&f| !f);
    if all_true(sharp_faces) || all_true(sharp_edges) {
        return MeshNormalDomain::Face;
    }
    if all_false(sharp_edges) && all_false(sharp_faces) {
        return MeshNormalDomain::Point;
    }
    MeshNormalDomain::Corner
}

/* Lnor space (custom split normal encoding) --------------------------- */

pub const LNOR_SPACE_TRIGO_THRESHOLD: f32 = 1.0 - 1e-4;
pub const MLNOR_SPACE_IS_SINGLE: i32 = 1;

#[derive(Clone, Copy, Debug, Default)]
pub struct CornerNormalSpace {
    pub vec_lnor: Vec3,
    pub vec_ref: Vec3,
    pub vec_ortho: Vec3,
    pub ref_alpha: f32,
    pub ref_beta: f32,
}

pub fn corner_fan_space_define(
    lnor: Vec3,
    vec_ref: Vec3,
    vec_other: Vec3,
    edge_vectors: &[Vec3],
) -> CornerNormalSpace {
    let mut space = CornerNormalSpace::default();
    let dtp_ref = dot(vec_ref, lnor);
    let dtp_other = dot(vec_other, lnor);
    if dtp_ref.abs() >= LNOR_SPACE_TRIGO_THRESHOLD
        || dtp_other.abs() >= LNOR_SPACE_TRIGO_THRESHOLD
    {
        space.ref_alpha = 0.0;
        space.ref_beta = 0.0;
        space.vec_lnor = lnor;
        return space;
    }
    space.vec_lnor = lnor;
    if !edge_vectors.is_empty() {
        let alpha: f32 = edge_vectors
            .iter()
            .map(|vec| safe_acos(dot(*vec, lnor)))
            .sum();
        space.ref_alpha = alpha / edge_vectors.len() as f32;
    } else {
        space.ref_alpha =
            (safe_acos(dot(vec_ref, lnor)) + safe_acos(dot(vec_other, lnor))) / 2.0;
    }
    space.vec_ref = normalize(sub(vec_ref, scale(lnor, dtp_ref)));
    space.vec_ortho = normalize(cross(lnor, space.vec_ref));
    let other_proj = normalize(sub(vec_other, scale(lnor, dtp_other)));
    let dtp = dot(space.vec_ref, other_proj);
    if dtp < LNOR_SPACE_TRIGO_THRESHOLD {
        let beta = safe_acos(dtp);
        space.ref_beta = if dot(space.vec_ortho, other_proj) < 0.0 {
            2.0 * std::f32::consts::PI - beta
        } else {
            beta
        };
    } else {
        space.ref_beta = 2.0 * std::f32::consts::PI;
    }
    space
}

fn unit_short_to_float(val: i16) -> f32 {
    val as f32 / i16::MAX as f32
}
fn unit_float_to_short(val: f32) -> i16 {
    (val * i16::MAX as f32 + 0.5).floor() as i16
}

pub fn corner_space_custom_data_to_normal(
    space: &CornerNormalSpace,
    clnor_data: [i16; 2],
) -> Vec3 {
    if clnor_data[0] == 0 || space.ref_alpha == 0.0 || space.ref_beta == 0.0 {
        return space.vec_lnor;
    }
    let pi2 = 2.0 * std::f32::consts::PI;
    let alphafac = unit_short_to_float(clnor_data[0]);
    let alpha = if alphafac > 0.0 {
        space.ref_alpha
    } else {
        pi2 - space.ref_alpha
    } * alphafac;
    let betafac = unit_short_to_float(clnor_data[1]);
    let mut custom = scale(space.vec_lnor, alpha.cos());
    if betafac == 0.0 {
        custom = add(custom, scale(space.vec_ref, alpha.sin()));
    } else {
        let beta = if betafac > 0.0 {
            space.ref_beta
        } else {
            pi2 - space.ref_beta
        } * betafac;
        custom = add(
            custom,
            scale(space.vec_ref, alpha.sin() * beta.cos()),
        );
        custom = add(
            custom,
            scale(space.vec_ortho, alpha.sin() * beta.sin()),
        );
    }
    custom
}

pub fn corner_space_custom_normal_to_data(
    space: &CornerNormalSpace,
    custom_lnor: Vec3,
) -> [i16; 2] {
    if custom_lnor == [0.0, 0.0, 0.0]
        || (0..3).all(|i| (space.vec_lnor[i] - custom_lnor[i]).abs() <= 1e-4)
    {
        return [0, 0];
    }
    let pi2 = 2.0 * std::f32::consts::PI;
    let cos_alpha = dot(space.vec_lnor, custom_lnor);
    let alpha = safe_acos(cos_alpha);
    let mut data = [0i16; 2];
    data[0] = if alpha > space.ref_alpha {
        unit_float_to_short(-(pi2 - alpha) / (pi2 - space.ref_alpha))
    } else {
        unit_float_to_short(alpha / space.ref_alpha)
    };
    let vec = normalize(add(custom_lnor, scale(space.vec_lnor, -cos_alpha)));
    let cos_beta = dot(space.vec_ref, vec);
    if cos_beta < LNOR_SPACE_TRIGO_THRESHOLD {
        let mut beta = safe_acos(cos_beta);
        if dot(space.vec_ortho, vec) < 0.0 {
            beta = pi2 - beta;
        }
        data[1] = if beta > space.ref_beta {
            unit_float_to_short(-(pi2 - beta) / (pi2 - space.ref_beta))
        } else {
            unit_float_to_short(beta / space.ref_beta)
        };
    } else {
        data[1] = 0;
    }
    data
}

/// Array of fan spaces plus the space index per corner.
#[derive(Clone, Debug, Default)]
pub struct CornerNormalSpaceArray {
    pub spaces: Vec<CornerNormalSpace>,
    pub corner_space_indices: Vec<i32>,
    pub corners_by_space: Vec<Vec<i32>>,
    pub create_corners_by_space: bool,
}

impl CornerNormalSpaceArray {
    pub fn init(&mut self, corners_num: usize) {
        self.spaces.clear();
        self.corner_space_indices = vec![-1; corners_num];
        self.corners_by_space.clear();
    }
    pub fn clear(&mut self) {
        self.spaces.clear();
        self.corner_space_indices.clear();
        self.corners_by_space.clear();
    }
    pub fn create_space(&mut self, space: CornerNormalSpace) -> usize {
        self.spaces.push(space);
        if self.create_corners_by_space {
            self.corners_by_space.push(Vec::new());
        }
        self.spaces.len() - 1
    }
    pub fn add_loop(&mut self, space_index: usize, corner: usize) {
        if corner >= self.corner_space_indices.len() {
            self.corner_space_indices.resize(corner + 1, -1);
        }
        self.corner_space_indices[corner] = space_index as i32;
        if self.create_corners_by_space {
            while self.corners_by_space.len() <= space_index {
                self.corners_by_space.push(Vec::new());
            }
            self.corners_by_space[space_index].push(corner as i32);
        }
    }
}

/* Sharp edges from angle ---------------------------------------------- */

/// Tag edges sharp where the angle between face normals exceeds
/// `split_angle`. Only angle-caused sharpness is written; edges already
/// sharp for other reasons (flat face, non-manifold, flipped winding)
/// are left as they were, and non-manifold edges get cleared.
#[allow(clippy::too_many_arguments)]
pub fn edges_sharp_from_angle_set(
    face_offsets: &[i32],
    corner_verts: &[i32],
    corner_edges: &[i32],
    face_normals: &[Vec3],
    sharp_faces: &[bool],
    split_angle: f32,
    sharp_edges: &mut [bool],
) {
    if split_angle >= std::f32::consts::PI {
        return;
    }
    let split_cos = split_angle.cos();
    const UNSET: i32 = i32::MIN;
    const INVALID: i32 = -1;
    // edge -> [first corner, second corner or UNSET/INVALID]
    let mut edge_to_corners = vec![[0i32, 0i32]; sharp_edges.len()];
    let face_is_smooth = |face: usize| sharp_faces.is_empty() || !sharp_faces[face];
    let faces_num = face_offsets.len().saturating_sub(1);
    // corner -> face
    let mut corner_to_face = vec![0i32; corner_verts.len()];
    for face in 0..faces_num {
        for corner in face_offsets[face]..face_offsets[face + 1] {
            corner_to_face[corner as usize] = face as i32;
        }
    }
    for face in 0..faces_num {
        for corner in face_offsets[face]..face_offsets[face + 1] {
            let vert = corner_verts[corner as usize];
            let edge = corner_edges[corner as usize];
            if edge < 0 || (edge as usize) >= sharp_edges.len() {
                continue;
            }
            let e2l = &mut edge_to_corners[edge as usize];
            if e2l[0] == 0 && e2l[1] == 0 {
                e2l[0] = corner;
                e2l[1] = if face_is_smooth(face) { UNSET } else { INVALID };
            } else if e2l[1] == UNSET {
                let first_face = corner_to_face[e2l[0] as usize] as usize;
                let angle_sharp =
                    dot(face_normals[first_face], face_normals[face]) < split_cos;
                if !face_is_smooth(face)
                    || sharp_edges[edge as usize]
                    || vert == corner_verts[e2l[0] as usize]
                    || angle_sharp
                {
                    e2l[1] = INVALID;
                    if angle_sharp {
                        sharp_edges[edge as usize] = true;
                    }
                } else {
                    e2l[1] = corner;
                }
            } else if e2l[1] != UNSET && e2l[1] != INVALID {
                e2l[1] = INVALID;
                sharp_edges[edge as usize] = false;
            }
        }
    }
}

/* Corner normals -------------------------------------------------------- */

/// Group corners into smooth fans: corners at one vertex connect across
/// an edge when the edge is manifold, not sharp, neither face is sharp,
/// and winding agrees. Returns fan id per corner (-1 for none) and the
/// fans themselves.
#[allow(clippy::too_many_arguments)]
pub fn calc_corner_fans(
    face_offsets: &[i32],
    corner_verts: &[i32],
    corner_edges: &[i32],
    sharp_edges: &[bool],
    sharp_faces: &[bool],
) -> (Vec<i32>, Vec<Vec<i32>>) {
    let corners_num = corner_verts.len();
    let faces_num = face_offsets.len().saturating_sub(1);
    let mut corner_to_face = vec![-1i32; corners_num];
    for face in 0..faces_num {
        for corner in face_offsets[face]..face_offsets[face + 1] {
            corner_to_face[corner as usize] = face as i32;
        }
    }
    // Edge users: (corner, winding towards its vertex). A corner's edge
    // leads to the next corner; the previous corner's edge leads into it.
    let mut edge_users: std::collections::HashMap<i32, Vec<(i32, bool)>> =
        std::collections::HashMap::new();
    for face in 0..faces_num {
        let range = face_offsets[face] as usize..face_offsets[face + 1] as usize;
        let size = range.len();
        for i in 0..size {
            let corner = range.start + i;
            let prev = range.start + (i + size - 1) % size;
            // Edge of prev corner arrives at this vertex (towards).
            edge_users
                .entry(corner_edges[prev])
                .or_default()
                .push((corner as i32, true));
            // Edge of this corner leaves the vertex (away).
            edge_users
                .entry(corner_edges[corner])
                .or_default()
                .push((corner as i32, false));
        }
    }

    // Union-find over corners.
    let mut parent: Vec<i32> = (0..corners_num as i32).collect();
    fn find(parent: &mut [i32], mut x: i32) -> i32 {
        while parent[x as usize] != x {
            parent[x as usize] = parent[parent[x as usize] as usize];
            x = parent[x as usize];
        }
        x
    }
    for (edge, users) in &edge_users {
        if *edge < 0 {
            continue;
        }
        if !sharp_edges.is_empty()
            && (*edge as usize) < sharp_edges.len()
            && sharp_edges[*edge as usize]
        {
            continue;
        }
        // Group users by vertex: only corners at the same vertex of this
        // edge can join a fan across it.
        let mut by_vert: std::collections::HashMap<i32, Vec<(i32, bool)>> =
            std::collections::HashMap::new();
        for &(corner, towards) in users {
            by_vert
                .entry(corner_verts[corner as usize])
                .or_default()
                .push((corner, towards));
        }
        for group in by_vert.values() {
            if group.len() != 2 {
                continue; // boundary or non-manifold: fan breaks
            }
            let (c1, w1) = group[0];
            let (c2, w2) = group[1];
            if w1 == w2 {
                continue; // flipped winding
            }
            let f1 = corner_to_face[c1 as usize] as usize;
            let f2 = corner_to_face[c2 as usize] as usize;
            if (!sharp_faces.is_empty() && sharp_faces[f1])
                || (!sharp_faces.is_empty() && sharp_faces[f2])
            {
                continue;
            }
            let r1 = find(&mut parent, c1);
            let r2 = find(&mut parent, c2);
            if r1 != r2 {
                parent[r1 as usize] = r2;
            }
        }
    }

    let mut fan_of_corner = vec![-1i32; corners_num];
    let mut fans: Vec<Vec<i32>> = Vec::new();
    let mut root_to_fan: std::collections::HashMap<i32, usize> = std::collections::HashMap::new();
    for corner in 0..corners_num {
        if corner_to_face[corner] < 0 {
            continue;
        }
        let root = find(&mut parent, corner as i32);
        let fan = *root_to_fan.entry(root).or_insert_with(|| {
            fans.push(Vec::new());
            fans.len() - 1
        });
        fan_of_corner[corner] = fan as i32;
        fans[fan].push(corner as i32);
    }
    (fan_of_corner, fans)
}

/// Split corner normals. When `custom_normals` (short2 encoded) are
/// given, each fan's average custom data re-orients its normal. When
/// `fan_spaces` is given, the lnor space of every fan is recorded.
#[allow(clippy::too_many_arguments)]
pub fn normals_calc_corners(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
    corner_edges: &[i32],
    face_normals: &[Vec3],
    sharp_edges: &[bool],
    sharp_faces: &[bool],
    custom_normals: &[[i16; 2]],
    fan_spaces: Option<&mut CornerNormalSpaceArray>,
) -> Vec<Vec3> {
    let corners_num = corner_verts.len();
    let mut corner_normals = vec![[0.0f32; 3]; corners_num];
    if corners_num == 0 {
        return corner_normals;
    }
    let faces_num = face_offsets.len().saturating_sub(1);
    let mut corner_to_face = vec![-1i32; corners_num];
    for face in 0..faces_num {
        for corner in face_offsets[face]..face_offsets[face + 1] {
            corner_to_face[corner as usize] = face as i32;
        }
    }
    let (_fan_of, fans) = calc_corner_fans(
        face_offsets,
        corner_verts,
        corner_edges,
        sharp_edges,
        sharp_faces,
    );
    let mut fan_spaces = fan_spaces;
    if let Some(spaces) = fan_spaces.as_deref_mut() {
        spaces.init(corners_num);
    }

    for fan in &fans {
        // Angle-weighted average of face normals over the fan.
        let mut fan_normal = if fan.len() == 1 {
            face_normals[corner_to_face[fan[0] as usize] as usize]
        } else {
            let mut sum = [0.0f32; 3];
            for &corner in fan {
                let face = corner_to_face[corner as usize] as usize;
                let (prev, next) =
                    face_corner_prev_next(face_offsets, face, corner as usize);
                let vert_pos = positions[corner_verts[corner as usize] as usize];
                let dir_prev = normalize(sub(
                    positions[corner_verts[prev] as usize],
                    vert_pos,
                ));
                let dir_next = normalize(sub(
                    positions[corner_verts[next] as usize],
                    vert_pos,
                ));
                let factor = safe_acos(dot(dir_prev, dir_next));
                sum = add(sum, scale(face_normals[face], factor));
            }
            normalize(sum)
        };

        if !custom_normals.is_empty() || fan_spaces.is_some() {
            // Edge directions around the fan for the lnor space.
            let mut edge_dirs: Vec<Vec3> = Vec::new();
            for &corner in fan {
                let face = corner_to_face[corner as usize] as usize;
                let (_prev, next) =
                    face_corner_prev_next(face_offsets, face, corner as usize);
                let vert_pos = positions[corner_verts[corner as usize] as usize];
                edge_dirs.push(normalize(sub(
                    positions[corner_verts[next] as usize],
                    vert_pos,
                )));
            }
            let first_face = corner_to_face[fan[0] as usize] as usize;
            let (prev_first, _next_first) =
                face_corner_prev_next(face_offsets, first_face, fan[0] as usize);
            let vert_pos = positions[corner_verts[fan[0] as usize] as usize];
            let dir_prev_first = normalize(sub(
                positions[corner_verts[prev_first] as usize],
                vert_pos,
            ));
            let space = corner_fan_space_define(
                fan_normal,
                edge_dirs[0],
                dir_prev_first,
                if fan.len() > 1 { &edge_dirs } else { &[] },
            );
            if !custom_normals.is_empty() {
                let mut avg = [0i32; 2];
                for &corner in fan {
                    avg[0] += custom_normals[corner as usize][0] as i32;
                    avg[1] += custom_normals[corner as usize][1] as i32;
                }
                avg[0] /= fan.len() as i32;
                avg[1] /= fan.len() as i32;
                fan_normal = corner_space_custom_data_to_normal(
                    &space,
                    [avg[0] as i16, avg[1] as i16],
                );
            }
            if let Some(spaces) = fan_spaces.as_deref_mut() {
                let index = spaces.create_space(space);
                for &corner in fan {
                    spaces.add_loop(index, corner as usize);
                }
            }
        }

        for &corner in fan {
            corner_normals[corner as usize] = fan_normal;
        }
    }
    corner_normals
}

/* Setting custom normals ---------------------------------------------- */

/// Encode desired corner (or vertex) normals into short2 custom data,
/// adding sharp edges where one fan would need two different normals.
/// Returns (clnor data, updated sharp edges).
#[allow(clippy::too_many_arguments)]
pub fn normals_corner_custom_set(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
    corner_edges: &[i32],
    vert_normals: &[Vec3],
    face_normals: &[Vec3],
    sharp_faces: &[bool],
    sharp_edges_in: &[bool],
    custom_normals_in: &[Vec3],
    use_vertices: bool,
) -> (Vec<[i16; 2]>, Vec<bool>) {
    let corners_num = corner_verts.len();
    let mut sharp_edges = sharp_edges_in.to_vec();
    if sharp_edges.is_empty() {
        let edges_num = corner_edges.iter().max().map(|m| *m as usize + 1).unwrap_or(0);
        sharp_edges = vec![false; edges_num];
    }
    let mut custom: Vec<Vec3> = custom_normals_in.to_vec();
    let mut clnors = vec![[0i16; 2]; corners_num];

    // Two passes: first split fans whose corners disagree, then encode.
    for pass in 0..2 {
        let mut spaces = CornerNormalSpaceArray {
            create_corners_by_space: true,
            ..Default::default()
        };
        let auto_normals = normals_calc_corners(
            positions,
            face_offsets,
            corner_verts,
            corner_edges,
            face_normals,
            &sharp_edges,
            sharp_faces,
            &clnors,
            Some(&mut spaces),
        );
        if pass == 0 {
            // Zero desired normals take the automatic value.
            if use_vertices {
                for i in 0..positions.len() {
                    if custom.get(i) == Some(&[0.0, 0.0, 0.0]) {
                        custom[i] = vert_normals[i];
                    }
                }
            } else {
                for i in 0..corners_num {
                    if custom.get(i) == Some(&[0.0, 0.0, 0.0]) {
                        custom[i] = auto_normals[i];
                    }
                }
            }
            if use_vertices {
                continue;
            }
            // Split fans with disagreeing desired normals.
            let mut changed = false;
            for fan in &spaces.corners_by_space {
                if fan.len() < 2 {
                    continue;
                }
                let mut reference: Option<Vec3> = None;
                for &corner in fan.iter().rev() {
                    let nor = custom[corner as usize];
                    match reference {
                        None => reference = Some(nor),
                        Some(reference_nor) => {
                            if dot(reference_nor, nor) < LNOR_SPACE_TRIGO_THRESHOLD {
                                let edge = corner_edges[corner as usize];
                                if edge >= 0 && (edge as usize) < sharp_edges.len() {
                                    sharp_edges[edge as usize] = true;
                                    changed = true;
                                }
                                reference = Some(nor);
                            }
                        }
                    }
                }
            }
            if !changed {
                // Encode with the spaces we already have.
                encode_custom(&spaces, corner_verts, &custom, use_vertices, &mut clnors);
                return (clnors, sharp_edges);
            }
        } else {
            encode_custom(&spaces, corner_verts, &custom, use_vertices, &mut clnors);
        }
    }
    (clnors, sharp_edges)
}

fn encode_custom(
    spaces: &CornerNormalSpaceArray,
    corner_verts: &[i32],
    custom: &[Vec3],
    use_vertices: bool,
    clnors: &mut [[i16; 2]],
) {
    for (space_index, fan) in spaces.corners_by_space.iter().enumerate() {
        if fan.is_empty() {
            continue;
        }
        let space = &spaces.spaces[space_index];
        if fan.len() < 2 {
            let corner = fan[0] as usize;
            let index = if use_vertices {
                corner_verts[corner] as usize
            } else {
                corner
            };
            clnors[corner] = corner_space_custom_normal_to_data(space, custom[index]);
        } else {
            let mut avg = [0.0f32; 3];
            for &corner in fan {
                let index = if use_vertices {
                    corner_verts[corner as usize] as usize
                } else {
                    corner as usize
                };
                avg = add(avg, custom[index]);
            }
            avg = scale(avg, 1.0 / fan.len() as f32);
            let data = corner_space_custom_normal_to_data(space, avg);
            for &corner in fan {
                clnors[corner as usize] = data;
            }
        }
    }
}

pub fn normalize_vecs(normals: &mut [Vec3]) {
    for normal in normals.iter_mut() {
        *normal = normalize(*normal);
    }
}

/* Join info ------------------------------------------------------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalJoinOutput {
    None,
    CornerFan,
    Free,
}

/// Tracks what kind of custom normals a joined mesh needs.
#[derive(Clone, Debug)]
pub struct NormalJoinInfo {
    pub result_domain: Option<AttrDomain>,
    pub result_type: NormalJoinOutput,
}

impl Default for NormalJoinInfo {
    fn default() -> Self {
        NormalJoinInfo {
            result_domain: None,
            result_type: NormalJoinOutput::None,
        }
    }
}

impl NormalJoinInfo {
    fn add_domain(&mut self, domain: AttrDomain) {
        match self.result_domain {
            Some(existing) if existing != domain => {
                self.result_domain = Some(AttrDomain::Corner);
            }
            None => self.result_domain = Some(domain),
            _ => {}
        }
    }
    pub fn add_no_custom_normals(&mut self, domain: MeshNormalDomain) {
        self.add_domain(match domain {
            MeshNormalDomain::Point => AttrDomain::Point,
            MeshNormalDomain::Face => AttrDomain::Face,
            MeshNormalDomain::Corner => AttrDomain::Corner,
        });
    }
    pub fn add_corner_fan_normals(&mut self) {
        self.add_domain(AttrDomain::Corner);
        if self.result_type == NormalJoinOutput::None {
            self.result_type = NormalJoinOutput::CornerFan;
        }
    }
    pub fn add_free_normals(&mut self, domain: AttrDomain) {
        self.add_domain(domain);
        self.result_type = NormalJoinOutput::Free;
    }
    pub fn add_mesh(
        &mut self,
        custom: Option<(AttrDomain, CustomNormalKind)>,
        mesh_domain: MeshNormalDomain,
    ) {
        match custom {
            None => self.add_no_custom_normals(mesh_domain),
            Some((domain, CustomNormalKind::Float3)) => {
                if domain == AttrDomain::Edge {
                    self.add_no_custom_normals(mesh_domain);
                } else {
                    self.add_free_normals(domain);
                }
            }
            Some((AttrDomain::Corner, CustomNormalKind::Short2)) => {
                self.add_corner_fan_normals();
            }
            Some(_) => {}
        }
    }
}

pub fn is_corner_fan_normals(domain: AttrDomain, kind: CustomNormalKind) -> bool {
    domain == AttrDomain::Corner && kind == CustomNormalKind::Short2
}

#[cfg(test)]
mod tests {
    use super::*;

    // Two quads forming an L: floor quad + wall quad sharing an edge.
    // Winding is consistent (shared edge traversed in opposite directions),
    // so with the floor normal at +Z the wall normal is -X:
    // cross((0,0,1), (0,1,1)) = (-1,0,0). The previous +X expectations were
    // provably wrong for this fixture; `normal_calc_ngon` matches upstream
    // Newell (`add_newell_cross_v3_v3v3`) exactly.
    fn l_mesh() -> (Vec<Vec3>, Vec<i32>, Vec<i32>, Vec<i32>) {
        let positions = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
        ];
        let offsets = vec![0, 4, 8];
        let corner_verts = vec![0, 1, 2, 3, 1, 4, 5, 2];
        // edges: 0:0-1 1:1-2 2:2-3 3:3-0 4:1-4 5:4-5 6:5-2
        let corner_edges = vec![0, 1, 2, 3, 4, 5, 6, 1];
        (positions, offsets, corner_verts, corner_edges)
    }

    #[test]
    fn face_and_vert_normals() {
        let (positions, offsets, cv, _ce) = l_mesh();
        let face_normals = normals_calc_faces(&positions, &offsets, &cv);
        assert!((face_normals[0][2] - 1.0).abs() < 1e-6);
        assert!((face_normals[1][0] + 1.0).abs() < 1e-6);
        let v2f = build_vert_to_face_map(&offsets, &cv, positions.len());
        let vert_normals = normals_calc_verts(&positions, &offsets, &cv, &v2f, &face_normals);
        // Shared vertex 1 averages floor and wall.
        assert!(vert_normals[1][0] < -0.3 && vert_normals[1][2] > 0.3);
    }

    #[test]
    fn corner_normals_split_on_sharp_edge() {
        let (positions, offsets, cv, ce) = l_mesh();
        let face_normals = normals_calc_faces(&positions, &offsets, &cv);
        let smooth = normals_calc_corners(
            &positions, &offsets, &cv, &ce, &face_normals, &[], &[], &[], None,
        );
        // Corner 1 (floor at vert 1) and corner 4 (wall at vert 1) share.
        assert_eq!(smooth[1], smooth[4]);
        let mut sharp = vec![false; 7];
        sharp[1] = true;
        let split = normals_calc_corners(
            &positions, &offsets, &cv, &ce, &face_normals, &sharp, &[], &[], None,
        );
        assert!((split[1][2] - 1.0).abs() < 1e-6);
        assert!((split[4][0] + 1.0).abs() < 1e-6);
    }

    #[test]
    fn sharp_from_angle() {
        let (positions, offsets, cv, ce) = l_mesh();
        let face_normals = normals_calc_faces(&positions, &offsets, &cv);
        let mut sharp = vec![false; 7];
        edges_sharp_from_angle_set(
            &offsets,
            &cv,
            &ce,
            &face_normals,
            &[],
            0.5, // ~28 degrees; the L bend is 90
            &mut sharp,
        );
        assert!(sharp[1]);
        assert!(!sharp[0]);
    }

    #[test]
    fn lnor_space_round_trip() {
        let lnor = normalize([0.2, 0.3, 1.0]);
        let space = corner_fan_space_define(
            lnor,
            normalize([1.0, 0.0, 0.2]),
            normalize([0.0, 1.0, 0.2]),
            &[],
        );
        let desired = normalize([0.5, 0.1, 1.0]);
        let data = corner_space_custom_normal_to_data(&space, desired);
        let back = corner_space_custom_data_to_normal(&space, data);
        assert!(dot(normalize(back), desired) > 0.999, "{back:?} vs {desired:?}");
        // Zero data means automatic normal.
        assert_eq!(corner_space_custom_data_to_normal(&space, [0, 0]), lnor);
    }

    #[test]
    fn domain_and_join_info() {
        assert_eq!(
            normals_domain(2, None, &[false, false], &[false]),
            MeshNormalDomain::Point
        );
        assert_eq!(
            normals_domain(2, None, &[true, true], &[]),
            MeshNormalDomain::Face
        );
        assert_eq!(
            normals_domain(2, None, &[true, false], &[]),
            MeshNormalDomain::Corner
        );
        let mut join = NormalJoinInfo::default();
        join.add_mesh(None, MeshNormalDomain::Point);
        join.add_mesh(
            Some((AttrDomain::Corner, CustomNormalKind::Short2)),
            MeshNormalDomain::Corner,
        );
        assert_eq!(join.result_domain, Some(AttrDomain::Corner));
        assert_eq!(join.result_type, NormalJoinOutput::CornerFan);
    }
}
