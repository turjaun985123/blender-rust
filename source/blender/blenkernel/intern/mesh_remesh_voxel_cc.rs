// Voxel remeshing and attribute reprojection. The voxel remesher here
// builds a signed-distance grid over the mesh (sign from ray parity)
// and extracts the isosurface with marching tetrahedra; upstream uses
// OpenVDB level sets. Quadriflow remeshing is unavailable without the
// library and reports failure, as in a build without it.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_remesh_voxel.cc";
pub const ORIGINAL_LINES: usize = 755;
pub const STATUS: &str = "written-partial: OpenVDB level-set/volume-to-mesh replaced by signed-distance grid + marching tetrahedra (adaptivity/relax-disoriented ignored); Quadriflow unavailable (returns None); BMesh pole fixing simplified to vertex-collapse + smoothing without edgenet face filling";

pub type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale3(a: Vec3, s: f32) -> Vec3 {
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
fn midpoint(a: Vec3, b: Vec3) -> Vec3 {
    scale3(add(a, b), 0.5)
}
fn dist(a: Vec3, b: Vec3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttrValues {
    Float(Vec<f32>),
    Float2(Vec<[f32; 2]>),
    Float3(Vec<Vec3>),
    Float4(Vec<[f32; 4]>),
    Int(Vec<i32>),
    Bool(Vec<bool>),
    SingleFloat(f32),
}

impl AttrValues {
    pub fn is_single(&self) -> bool {
        matches!(self, AttrValues::SingleFloat(_))
    }
    fn gather(&self, indices: &[i32]) -> AttrValues {
        match self {
            AttrValues::Float(v) => {
                AttrValues::Float(indices.iter().map(|&i| v[i as usize]).collect())
            }
            AttrValues::Float2(v) => {
                AttrValues::Float2(indices.iter().map(|&i| v[i as usize]).collect())
            }
            AttrValues::Float3(v) => {
                AttrValues::Float3(indices.iter().map(|&i| v[i as usize]).collect())
            }
            AttrValues::Float4(v) => {
                AttrValues::Float4(indices.iter().map(|&i| v[i as usize]).collect())
            }
            AttrValues::Int(v) => {
                AttrValues::Int(indices.iter().map(|&i| v[i as usize]).collect())
            }
            AttrValues::Bool(v) => {
                AttrValues::Bool(indices.iter().map(|&i| v[i as usize]).collect())
            }
            AttrValues::SingleFloat(f) => AttrValues::SingleFloat(*f),
        }
    }
    fn sample_bary(&self, tris: &[[i32; 3]], tri_indices: &[i32], bary: &[Vec3], corner_verts: Option<&[i32]>) -> AttrValues {
        // Index of the k-th source element of a triangle corner.
        let src_index = |tri: [i32; 3], k: usize| -> usize {
            match corner_verts {
                Some(cv) => cv[tri[k] as usize] as usize,
                None => tri[k] as usize,
            }
        };
        match self {
            AttrValues::Float(v) => AttrValues::Float(
                tri_indices
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| {
                        let tri = tris[t as usize];
                        bary[i][0] * v[src_index(tri, 0)]
                            + bary[i][1] * v[src_index(tri, 1)]
                            + bary[i][2] * v[src_index(tri, 2)]
                    })
                    .collect(),
            ),
            AttrValues::Float2(v) => AttrValues::Float2(
                tri_indices
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| {
                        let tri = tris[t as usize];
                        let mut out = [0.0; 2];
                        for k in 0..3 {
                            out[0] += bary[i][k] * v[src_index(tri, k)][0];
                            out[1] += bary[i][k] * v[src_index(tri, k)][1];
                        }
                        out
                    })
                    .collect(),
            ),
            AttrValues::Float3(v) => AttrValues::Float3(
                tri_indices
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| {
                        let tri = tris[t as usize];
                        let mut out = [0.0; 3];
                        for k in 0..3 {
                            for c in 0..3 {
                                out[c] += bary[i][k] * v[src_index(tri, k)][c];
                            }
                        }
                        out
                    })
                    .collect(),
            ),
            AttrValues::Float4(v) => AttrValues::Float4(
                tri_indices
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| {
                        let tri = tris[t as usize];
                        let mut out = [0.0; 4];
                        for k in 0..3 {
                            for c in 0..4 {
                                out[c] += bary[i][k] * v[src_index(tri, k)][c];
                            }
                        }
                        out
                    })
                    .collect(),
            ),
            // Discrete types take the dominant corner.
            AttrValues::Int(v) => AttrValues::Int(
                tri_indices
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| {
                        let tri = tris[t as usize];
                        let k = dominant(bary[i]);
                        v[src_index(tri, k)]
                    })
                    .collect(),
            ),
            AttrValues::Bool(v) => AttrValues::Bool(
                tri_indices
                    .iter()
                    .enumerate()
                    .map(|(i, &t)| {
                        let tri = tris[t as usize];
                        v[src_index(tri, dominant(bary[i]))]
                    })
                    .collect(),
            ),
            AttrValues::SingleFloat(f) => AttrValues::SingleFloat(*f),
        }
    }
}

fn dominant(bary: Vec3) -> usize {
    if bary[0] >= bary[1] && bary[0] >= bary[2] {
        0
    } else if bary[1] >= bary[2] {
        1
    } else {
        2
    }
}

#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String,
    pub domain: AttrDomain,
    pub values: AttrValues,
}

#[derive(Clone, Debug, Default)]
pub struct RemeshMesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub attributes: Vec<Attribute>,
    pub vertex_group_names: Vec<String>,
    pub active_color_attribute: Option<String>,
    pub default_color_attribute: Option<String>,
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
}

impl RemeshMesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
    pub fn corner_tris(&self) -> Vec<[i32; 3]> {
        let mut tris = Vec::new();
        for face in 0..self.faces_num() {
            let start = self.face_offsets[face];
            let size = self.face_offsets[face + 1] - start;
            for i in 1..size - 1 {
                tris.push([start, start + i, start + i + 1]);
            }
        }
        tris
    }
    pub fn tri_faces(&self) -> Vec<i32> {
        let mut out = Vec::new();
        for face in 0..self.faces_num() {
            let size = (self.face_offsets[face + 1] - self.face_offsets[face]) as usize;
            for _ in 0..size.saturating_sub(2) {
                out.push(face as i32);
            }
        }
        out
    }
    fn tri_positions(&self, tri: [i32; 3]) -> [Vec3; 3] {
        [
            self.positions[self.corner_verts[tri[0] as usize] as usize],
            self.positions[self.corner_verts[tri[1] as usize] as usize],
            self.positions[self.corner_verts[tri[2] as usize] as usize],
        ]
    }
}

pub fn calc_edges(mesh: &mut RemeshMesh) {
    let mut map: HashMap<(i32, i32), i32> = HashMap::new();
    let mut edges: Vec<[i32; 2]> = Vec::new();
    mesh.corner_edges = vec![-1; mesh.corner_verts.len()];
    for face in 0..mesh.faces_num() {
        let range = mesh.face_range(face);
        let size = range.len();
        for i in 0..size {
            let corner = range.start + i;
            let next = range.start + (i + 1) % size;
            let a = mesh.corner_verts[corner];
            let b = mesh.corner_verts[next];
            let key = if a < b { (a, b) } else { (b, a) };
            let index = *map.entry(key).or_insert_with(|| {
                edges.push([a, b]);
                edges.len() as i32 - 1
            });
            mesh.corner_edges[corner] = index;
        }
    }
    mesh.edges = edges;
}

/* Quadriflow (unavailable) ------------------------------------------- */

#[allow(clippy::too_many_arguments)]
pub fn mesh_remesh_quadriflow(
    _mesh: &RemeshMesh,
    _target_faces: i32,
    _seed: i32,
    _preserve_sharp: bool,
    _preserve_boundary: bool,
    _adaptive_scale: bool,
) -> Option<RemeshMesh> {
    None
}

/* Voxel remesh --------------------------------------------------------- */

fn closest_point_tri(p: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3 {
    let ab = sub(v1, v0);
    let ac = sub(v2, v0);
    let ap = sub(p, v0);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return v0;
    }
    let bp = sub(p, v1);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return v1;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(v0, scale3(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, v2);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return v2;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(v0, scale3(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / (d4 - d3 + d5 - d6);
        return add(v1, scale3(sub(v2, v1), w));
    }
    let denom = 1.0 / (va + vb + vc);
    add(
        v0,
        add(scale3(ab, vb * denom), scale3(ac, vc * denom)),
    )
}

fn ray_tri_t(origin: Vec3, direction: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    let e1 = sub(v1, v0);
    let e2 = sub(v2, v0);
    let pvec = cross(direction, e2);
    let det = dot(e1, pvec);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = sub(origin, v0);
    let u = dot(tvec, pvec) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = cross(tvec, e1);
    let v = dot(direction, qvec) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, qvec) * inv;
    if t > 1e-9 {
        Some(t)
    } else {
        None
    }
}

/// Signed distance: magnitude from the closest triangle, sign from ray
/// parity (odd crossings = inside = negative). The rays use generic
/// non-axis-aligned directions and vote: an axis-aligned ray from a grid
/// point lying in a face/edge plane (the common case when the voxel size
/// divides the bounds, e.g. 0.25 over a unit cube) grazes edges and
/// miscounts crossings, flipping the sign and pushing the extracted
/// surface a full voxel out.
fn signed_distance(mesh: &RemeshMesh, tris: &[[i32; 3]], p: Vec3) -> f32 {
    const RAY_DIRS: [Vec3; 3] = [
        [1.0, 0.317_837_24, 0.113_429_71],
        [0.211_318_47, 1.0, 0.419_273_85],
        [0.523_914_62, 0.131_726_38, 1.0],
    ];
    let mut best = f32::MAX;
    let mut crossings = [0usize; 3];
    for tri in tris {
        let [v0, v1, v2] = mesh.tri_positions(*tri);
        let d = dist(p, closest_point_tri(p, v0, v1, v2));
        if d < best {
            best = d;
        }
        for (i, dir) in RAY_DIRS.iter().enumerate() {
            if ray_tri_t(p, *dir, v0, v1, v2).is_some() {
                crossings[i] += 1;
            }
        }
    }
    let inside_votes = crossings.iter().filter(|&&c| c % 2 == 1).count();
    if inside_votes >= 2 {
        -best
    } else {
        best
    }
}

/// Voxel remesh at the given voxel size. Returns None for a degenerate
/// voxel size or empty result, with the reason in `error` when given.
pub fn mesh_remesh_voxel(
    mesh: &RemeshMesh,
    voxel_size: f32,
    _adaptivity: f32,
    isovalue: f32,
    error: Option<&mut String>,
) -> Option<RemeshMesh> {
    if voxel_size <= 0.0 || !voxel_size.is_finite() || voxel_size.powi(3) < 3e-15 {
        if let Some(error) = error {
            *error = format!("Voxel size of {voxel_size} too small to be solved");
        }
        return None;
    }
    if mesh.positions.is_empty() || mesh.faces_num() == 0 {
        return None;
    }
    let tris = mesh.corner_tris();
    let mut min = mesh.positions[0];
    let mut max = mesh.positions[0];
    for p in &mesh.positions {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    // Pad by two voxels so the surface is enclosed.
    let pad = voxel_size * 2.0;
    for i in 0..3 {
        min[i] -= pad;
        max[i] += pad;
    }
    let dims = [
        ((max[0] - min[0]) / voxel_size).ceil() as usize + 1,
        ((max[1] - min[1]) / voxel_size).ceil() as usize + 1,
        ((max[2] - min[2]) / voxel_size).ceil() as usize + 1,
    ];
    if dims.iter().any(|&d| d < 2 || d > 512) {
        if let Some(error) = error {
            *error = "Voxel grid too large".to_string();
        }
        return None;
    }
    let grid_pos = |x: usize, y: usize, z: usize| -> Vec3 {
        [
            min[0] + x as f32 * voxel_size,
            min[1] + y as f32 * voxel_size,
            min[2] + z as f32 * voxel_size,
        ]
    };
    let index = |x: usize, y: usize, z: usize| (z * dims[1] + y) * dims[0] + x;
    let mut field = vec![0.0f32; dims[0] * dims[1] * dims[2]];
    for z in 0..dims[2] {
        for y in 0..dims[1] {
            for x in 0..dims[0] {
                field[index(x, y, z)] =
                    signed_distance(mesh, &tris, grid_pos(x, y, z)) - isovalue;
            }
        }
    }

    // Marching tetrahedra: each cube split into 6 tetrahedra.
    let mut out = RemeshMesh {
        face_offsets: vec![0],
        ..Default::default()
    };
    let mut vert_map: HashMap<(usize, usize), i32> = HashMap::new();
    let mut edge_vert = |out: &mut RemeshMesh,
                         a: (usize, Vec3, f32),
                         b: (usize, Vec3, f32)|
     -> i32 {
        let key = if a.0 < b.0 { (a.0, b.0) } else { (b.0, a.0) };
        if let Some(&existing) = vert_map.get(&key) {
            return existing;
        }
        let t = if (a.2 - b.2).abs() < 1e-12 {
            0.5
        } else {
            a.2 / (a.2 - b.2)
        };
        let pos = add(a.1, scale3(sub(b.1, a.1), t));
        let index = out.positions.len() as i32;
        out.positions.push(pos);
        vert_map.insert(key, index);
        index
    };

    // Cube corner offsets and the 6 tetrahedra around the main diagonal.
    let corners: [(usize, usize, usize); 8] = [
        (0, 0, 0),
        (1, 0, 0),
        (1, 1, 0),
        (0, 1, 0),
        (0, 0, 1),
        (1, 0, 1),
        (1, 1, 1),
        (0, 1, 1),
    ];
    let tets: [[usize; 4]; 6] = [
        [0, 1, 2, 6],
        [0, 2, 3, 6],
        [0, 3, 7, 6],
        [0, 7, 4, 6],
        [0, 4, 5, 6],
        [0, 5, 1, 6],
    ];
    for z in 0..dims[2] - 1 {
        for y in 0..dims[1] - 1 {
            for x in 0..dims[0] - 1 {
                let cube: Vec<(usize, Vec3, f32)> = corners
                    .iter()
                    .map(|&(dx, dy, dz)| {
                        let idx = index(x + dx, y + dy, z + dz);
                        (idx, grid_pos(x + dx, y + dy, z + dz), field[idx])
                    })
                    .collect();
                for tet in &tets {
                    let verts: Vec<(usize, Vec3, f32)> =
                        tet.iter().map(|&c| cube[c]).collect();
                    let inside: Vec<usize> =
                        (0..4).filter(|&i| verts[i].2 < 0.0).collect();
                    let outside: Vec<usize> =
                        (0..4).filter(|&i| verts[i].2 >= 0.0).collect();
                    let mut emit = |out: &mut RemeshMesh, tri: [i32; 3]| {
                        out.corner_verts.extend_from_slice(&tri);
                        out.face_offsets.push(out.corner_verts.len() as i32);
                    };
                    match inside.len() {
                        1 => {
                            let a = verts[inside[0]];
                            let tri = [
                                edge_vert(&mut out, a, verts[outside[0]]),
                                edge_vert(&mut out, a, verts[outside[1]]),
                                edge_vert(&mut out, a, verts[outside[2]]),
                            ];
                            emit(&mut out, tri);
                        }
                        3 => {
                            let a = verts[outside[0]];
                            let tri = [
                                edge_vert(&mut out, a, verts[inside[0]]),
                                edge_vert(&mut out, a, verts[inside[2]]),
                                edge_vert(&mut out, a, verts[inside[1]]),
                            ];
                            emit(&mut out, tri);
                        }
                        2 => {
                            let (a, b) = (verts[inside[0]], verts[inside[1]]);
                            let (c, d) = (verts[outside[0]], verts[outside[1]]);
                            let ac = edge_vert(&mut out, a, c);
                            let ad = edge_vert(&mut out, a, d);
                            let bc = edge_vert(&mut out, b, c);
                            let bd = edge_vert(&mut out, b, d);
                            emit(&mut out, [ac, bc, bd]);
                            emit(&mut out, [ac, bd, ad]);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    if out.positions.is_empty() || out.faces_num() == 0 {
        return None;
    }
    calc_edges(&mut out);
    Some(out)
}

/* Attribute reprojection ---------------------------------------------- */

pub fn calc_edge_centers(positions: &[Vec3], edges: &[[i32; 2]]) -> Vec<Vec3> {
    edges
        .iter()
        .map(|e| midpoint(positions[e[0] as usize], positions[e[1] as usize]))
        .collect()
}

pub fn calc_face_centers(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
) -> Vec<Vec3> {
    let faces_num = face_offsets.len().saturating_sub(1);
    (0..faces_num)
        .map(|face| {
            let range = face_offsets[face] as usize..face_offsets[face + 1] as usize;
            let mut sum = [0.0f32; 3];
            for corner in range.clone() {
                sum = add(sum, positions[corner_verts[corner] as usize]);
            }
            scale3(sum, 1.0 / range.len().max(1) as f32)
        })
        .collect()
}

fn interp_weights_tri(v0: Vec3, v1: Vec3, v2: Vec3, p: Vec3) -> Vec3 {
    let e0 = sub(v1, v0);
    let e1 = sub(v2, v0);
    let e2 = sub(p, v0);
    let d00 = dot(e0, e0);
    let d01 = dot(e0, e1);
    let d11 = dot(e1, e1);
    let d20 = dot(e2, e0);
    let d21 = dot(e2, e1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < 1e-20 {
        return [1.0, 0.0, 0.0];
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    [1.0 - v - w, v, w]
}

/// Nearest source triangle (and barycentric coords) per query point.
pub fn find_nearest_tris(
    src: &RemeshMesh,
    query_positions: &[Vec3],
) -> (Vec<i32>, Vec<Vec3>) {
    let tris = src.corner_tris();
    let mut tri_indices = Vec::with_capacity(query_positions.len());
    let mut bary_coords = Vec::with_capacity(query_positions.len());
    for &p in query_positions {
        let mut best: Option<(i32, Vec3, f32)> = None;
        for (i, tri) in tris.iter().enumerate() {
            let [v0, v1, v2] = src.tri_positions(*tri);
            let closest = closest_point_tri(p, v0, v1, v2);
            let d = dist(p, closest);
            if best.as_ref().map(|b| d < b.2).unwrap_or(true) {
                best = Some((i as i32, closest, d));
            }
        }
        let (tri_index, closest, _) = best.unwrap_or((0, p, 0.0));
        tri_indices.push(tri_index);
        let [v0, v1, v2] = src.tri_positions(tris[tri_index as usize]);
        bary_coords.push(interp_weights_tri(v0, v1, v2, closest));
    }
    (tri_indices, bary_coords)
}

pub fn find_nearest_faces(src: &RemeshMesh, dst: &RemeshMesh) -> Vec<i32> {
    let centers = calc_face_centers(&dst.positions, &dst.face_offsets, &dst.corner_verts);
    let (tri_indices, _) = find_nearest_tris(src, &centers);
    let tri_faces = src.tri_faces();
    tri_indices
        .iter()
        .map(|&t| tri_faces[t as usize])
        .collect()
}

pub fn find_nearest_edges(src: &RemeshMesh, dst: &RemeshMesh) -> Vec<i32> {
    let centers = calc_edge_centers(&dst.positions, &dst.edges);
    let (tri_indices, _) = find_nearest_tris(src, &centers);
    let tri_faces = src.tri_faces();
    centers
        .iter()
        .enumerate()
        .map(|(i, &center)| {
            let face = tri_faces[tri_indices[i] as usize] as usize;
            let mut best: Option<(i32, f32)> = None;
            for corner in src.face_range(face) {
                let edge = src.corner_edges[corner];
                if edge < 0 {
                    continue;
                }
                let e = src.edges[edge as usize];
                let src_center = midpoint(
                    src.positions[e[0] as usize],
                    src.positions[e[1] as usize],
                );
                let d = dist(center, src_center);
                if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                    best = Some((edge, d));
                }
            }
            best.map(|(edge, _)| edge).unwrap_or(0)
        })
        .collect()
}

/// Transfer attributes from `src` onto the remeshed `dst` by sampling
/// the nearest source surface point for every destination element.
pub fn mesh_remesh_reproject_attributes(src: &RemeshMesh, dst: &mut RemeshMesh) {
    assert!(src.faces_num() > 0);
    let mut point_attrs: Vec<Attribute> = Vec::new();
    let mut edge_attrs: Vec<Attribute> = Vec::new();
    let mut face_attrs: Vec<Attribute> = Vec::new();
    let mut corner_attrs: Vec<Attribute> = Vec::new();
    for attr in &src.attributes {
        if matches!(
            attr.name.as_str(),
            "position" | ".edge_verts" | ".corner_vert" | ".corner_edge"
        ) {
            continue;
        }
        if attr.values.is_single() {
            dst.attributes.push(attr.clone());
            continue;
        }
        match attr.domain {
            AttrDomain::Point => point_attrs.push(attr.clone()),
            AttrDomain::Edge => edge_attrs.push(attr.clone()),
            AttrDomain::Face => face_attrs.push(attr.clone()),
            AttrDomain::Corner => corner_attrs.push(attr.clone()),
        }
    }
    if point_attrs.is_empty()
        && edge_attrs.is_empty()
        && face_attrs.is_empty()
        && corner_attrs.is_empty()
    {
        return;
    }
    let src_tris = src.corner_tris();

    if !point_attrs.is_empty() || !corner_attrs.is_empty() {
        let (tri_indices, bary) = find_nearest_tris(src, &dst.positions);
        if !point_attrs.is_empty() {
            dst.vertex_group_names = src.vertex_group_names.clone();
            for attr in point_attrs {
                let values = attr.values.sample_bary(
                    &src_tris,
                    &tri_indices,
                    &bary,
                    Some(&src.corner_verts),
                );
                dst.attributes.push(Attribute { values, ..attr });
            }
        }
        for attr in corner_attrs {
            // Sample at destination vertices, then adapt point -> corner.
            let point_values =
                attr.values.sample_bary(&src_tris, &tri_indices, &bary, None);
            let corner_indices = dst.corner_verts.clone();
            let values = point_values.gather(&corner_indices);
            dst.attributes.push(Attribute { values, ..attr });
        }
    }
    if !edge_attrs.is_empty() {
        let map = find_nearest_edges(src, dst);
        for attr in edge_attrs {
            let values = attr.values.gather(&map);
            dst.attributes.push(Attribute { values, ..attr });
        }
    }
    if !face_attrs.is_empty() {
        let map = find_nearest_faces(src, dst);
        for attr in face_attrs {
            let values = attr.values.gather(&map);
            dst.attributes.push(Attribute { values, ..attr });
        }
    }
    dst.active_color_attribute = src.active_color_attribute.clone();
    dst.default_color_attribute = src.default_color_attribute.clone();
    dst.active_uv_map = src.active_uv_map.clone();
    dst.default_uv_map = src.default_uv_map.clone();
}

/* Pole fixing ------------------------------------------------------------ */

/// Merge 3-edge poles sharing a face, delete faces whose verts are all
/// poles, then smooth. Simplified BMesh-free version.
pub fn mesh_remesh_voxel_fix_poles(mesh: &RemeshMesh) -> RemeshMesh {
    let mut out = mesh.clone();
    // Vertex edge counts.
    let edge_counts = |m: &RemeshMesh| -> Vec<usize> {
        let mut counts = vec![0usize; m.positions.len()];
        for edge in &m.edges {
            counts[edge[0] as usize] += 1;
            counts[edge[1] as usize] += 1;
        }
        counts
    };
    let counts = edge_counts(&out);
    let edge_exists = |m: &RemeshMesh, a: i32, b: i32| {
        m.edges
            .iter()
            .any(|e| (e[0] == a && e[1] == b) || (e[0] == b && e[1] == a))
    };

    // Find pole pairs to collapse: two 3-edge verts in one face, not
    // already connected by an edge.
    let mut collapse: HashMap<i32, i32> = HashMap::new(); // removed -> kept
    for face in 0..out.faces_num() {
        let poles: Vec<i32> = out
            .face_range(face)
            .map(|corner| out.corner_verts[corner])
            .filter(|&v| counts[v as usize] == 3)
            .collect();
        if poles.len() >= 2 {
            // Upstream keeps the first pole as v1 and overwrites v2 with
            // each later pole, so the pair is (first, last).
            let (v1, v2) = (poles[0], poles[poles.len() - 1]);
            if v1 != v2 && !edge_exists(&out, v1, v2) && !collapse.contains_key(&v2) {
                collapse.insert(v2, v1);
            }
        }
    }
    // Faces with all-pole verts get deleted (their verts tagged).
    let mut delete_verts: std::collections::HashSet<i32> = std::collections::HashSet::new();
    for face in 0..out.faces_num() {
        let verts: Vec<i32> = out
            .face_range(face)
            .map(|corner| out.corner_verts[corner])
            .collect();
        if verts.iter().all(|&v| counts[v as usize] == 3) {
            delete_verts.extend(verts);
        }
    }

    if !collapse.is_empty() || !delete_verts.is_empty() {
        // Move kept pole verts to the pair midpoint.
        for (&removed, &kept) in &collapse {
            out.positions[kept as usize] =
                midpoint(out.positions[kept as usize], out.positions[removed as usize]);
        }
        let resolve = |mut v: i32| -> i32 {
            while let Some(&kept) = collapse.get(&v) {
                v = kept;
            }
            v
        };
        // Rebuild faces, dropping deleted/degenate ones, remapping verts.
        let mut new_offsets = vec![0i32];
        let mut new_corner_verts: Vec<i32> = Vec::new();
        for face in 0..out.faces_num() {
            let verts: Vec<i32> = out
                .face_range(face)
                .map(|corner| resolve(out.corner_verts[corner]))
                .collect();
            if verts.iter().any(|v| delete_verts.contains(v)) {
                continue;
            }
            let mut dedup: Vec<i32> = Vec::new();
            for v in verts {
                if dedup.last() != Some(&v) {
                    dedup.push(v);
                }
            }
            if dedup.len() > 1 && dedup.first() == dedup.last() {
                dedup.pop();
            }
            if dedup.len() < 3 {
                continue;
            }
            new_corner_verts.extend_from_slice(&dedup);
            new_offsets.push(new_corner_verts.len() as i32);
        }
        out.face_offsets = new_offsets;
        out.corner_verts = new_corner_verts;
        // Drop removed/deleted vertices and reindex.
        let removed: std::collections::HashSet<i32> = collapse
            .keys()
            .copied()
            .chain(delete_verts.iter().copied())
            .collect();
        let mut remap = vec![-1i32; out.positions.len()];
        let mut positions = Vec::new();
        for (i, &pos) in out.positions.iter().enumerate() {
            if !removed.contains(&(i as i32)) {
                remap[i] = positions.len() as i32;
                positions.push(pos);
            }
        }
        out.positions = positions;
        for vert in out.corner_verts.iter_mut() {
            *vert = remap[*vert as usize];
        }
        out.attributes.clear();
        calc_edges(&mut out);
    }

    // Smooth: four rounds of moving halfway to the neighbour average.
    for _ in 0..4 {
        let mut sums = vec![[0.0f32; 3]; out.positions.len()];
        let mut counts = vec![0usize; out.positions.len()];
        for edge in &out.edges {
            sums[edge[0] as usize] = add(sums[edge[0] as usize], out.positions[edge[1] as usize]);
            sums[edge[1] as usize] = add(sums[edge[1] as usize], out.positions[edge[0] as usize]);
            counts[edge[0] as usize] += 1;
            counts[edge[1] as usize] += 1;
        }
        for i in 0..out.positions.len() {
            if counts[i] > 0 {
                let avg = scale3(sums[i], 1.0 / counts[i] as f32);
                out.positions[i] = midpoint(out.positions[i], avg);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube_mesh() -> RemeshMesh {
        // Unit cube, outward faces.
        let positions = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ];
        let faces: Vec<Vec<i32>> = vec![
            vec![0, 3, 2, 1],
            vec![4, 5, 6, 7],
            vec![0, 1, 5, 4],
            vec![1, 2, 6, 5],
            vec![2, 3, 7, 6],
            vec![3, 0, 4, 7],
        ];
        let mut mesh = RemeshMesh {
            positions,
            face_offsets: vec![0],
            ..Default::default()
        };
        for face in faces {
            mesh.corner_verts.extend_from_slice(&face);
            mesh.face_offsets.push(mesh.corner_verts.len() as i32);
        }
        calc_edges(&mut mesh);
        mesh
    }

    #[test]
    fn voxel_remesh_cube() {
        let mesh = cube_mesh();
        let out = mesh_remesh_voxel(&mesh, 0.25, 0.0, 0.0, None).expect("remesh");
        assert!(out.positions.len() > 8);
        assert!(out.faces_num() > 6);
        // Surface stays near the unit cube.
        for p in &out.positions {
            for i in 0..3 {
                assert!(p[i] > -0.3 && p[i] < 1.3, "{p:?}");
            }
        }
        let mut error = String::new();
        assert!(mesh_remesh_voxel(&mesh, 0.0, 0.0, 0.0, Some(&mut error)).is_none());
        assert!(!error.is_empty());
    }

    #[test]
    fn reproject_attributes() {
        let mut src = cube_mesh();
        src.attributes.push(Attribute {
            name: "weight".into(),
            domain: AttrDomain::Point,
            values: AttrValues::Float(vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]),
        });
        src.attributes.push(Attribute {
            name: "material_index".into(),
            domain: AttrDomain::Face,
            values: AttrValues::Int(vec![0, 1, 2, 3, 4, 5]),
        });
        let mut dst = mesh_remesh_voxel(&src, 0.34, 0.0, 0.0, None).expect("remesh");
        mesh_remesh_reproject_attributes(&src, &mut dst);
        let weight = dst
            .attributes
            .iter()
            .find(|a| a.name == "weight")
            .expect("weight transferred");
        if let AttrValues::Float(values) = &weight.values {
            assert_eq!(values.len(), dst.positions.len());
            assert!(values.iter().all(|v| v.is_finite()));
        } else {
            panic!("wrong type");
        }
        assert!(dst.attributes.iter().any(|a| a.name == "material_index"));
    }

    #[test]
    fn fix_poles_smooths_and_keeps_mesh() {
        // A plain cube cannot be the fixture: every cube vertex is a
        // 3-edge pole and every face is all-pole, so upstream fix_poles
        // deletes all of them and returns an empty mesh. Use a 3x3 quad
        // grid instead: boundary verts are 3-poles, interior verts are
        // degree 4, and the corner faces each hold two diagonal poles
        // that collapse (4 poles removed), keeping all 9 faces.
        let mut mesh = RemeshMesh { face_offsets: vec![0], ..Default::default() };
        for y in 0..4 {
            for x in 0..4 {
                mesh.positions.push([x as f32, y as f32, 0.0]);
            }
        }
        for y in 0..3i32 {
            for x in 0..3i32 {
                let v = y * 4 + x;
                mesh.corner_verts.extend_from_slice(&[v, v + 1, v + 5, v + 4]);
                mesh.face_offsets.push(mesh.corner_verts.len() as i32);
            }
        }
        calc_edges(&mut mesh);
        let out = mesh_remesh_voxel_fix_poles(&mesh);
        assert_eq!(out.faces_num(), 9);
        assert_eq!(out.positions.len(), 12);
        assert!(out.positions.iter().all(|p| p.iter().all(|v| v.is_finite())));
    }
}
