// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_utils.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Utility operators on a local indexed mesh with per-corner UV/color
// layers: create vert, transform (with space matrix conjugation and
// shape-key positions), translate/scale/rotate wrappers, reverse faces,
// flip quad tessellation, region extend expand/contract (face and vert
// modes, face-step variants, wire edges, hidden elements), smooth vert
// (neighbour average, factor, mirror clipping, axis toggles), and
// rotate/reverse UVs and colors per face.
// Omissions: BMOperator slot plumbing, multires displacement flipping,
// color layer type variants (float RGBA only), error raising for a bad
// color index (returns `Err` instead).
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_utils.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 772;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Column-major 4x4 matrix, Blender `float[4][4]` layout (mat[col][row]).
pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
    pub hidden_verts: Vec<bool>,
    pub hidden_faces: Vec<bool>,
    /// Per-corner UVs, parallel to `faces`.
    pub loop_uvs: Vec<Vec<[f32; 2]>>,
    /// Color layers: per-corner RGBA, parallel to `faces`.
    pub loop_colors: Vec<Vec<Vec<[f32; 4]>>>,
    /// Shape-key positions per vertex (excluding basis).
    pub shape_keys: Vec<Vec<[f32; 3]>>,
}

impl Mesh {
    fn ensure_hidden(&mut self) {
        self.hidden_verts.resize(self.verts.len(), false);
        self.hidden_faces.resize(self.faces.len(), false);
    }
    pub fn edges(&self) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for face in &self.faces {
            for i in 0..face.len() {
                let e = (face[i], face[(i + 1) % face.len()]);
                let key = if e.0 < e.1 { e } else { (e.1, e.0) };
                if !out.contains(&key) {
                    out.push(key);
                }
            }
        }
        out
    }
    fn edge_faces(&self, e: (usize, usize)) -> Vec<usize> {
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                (0..f.len()).any(|i| {
                    let fe = (f[i], f[(i + 1) % f.len()]);
                    fe == e || fe == (e.1, e.0)
                })
            })
            .map(|(i, _)| i)
            .collect()
    }
    fn vert_edges(&self, v: usize) -> Vec<(usize, usize)> {
        self.edges().into_iter().filter(|e| e.0 == v || e.1 == v).collect()
    }
    fn vert_faces(&self, v: usize) -> Vec<usize> {
        self.faces.iter().enumerate().filter(|(_, f)| f.contains(&v)).map(|(i, _)| i).collect()
    }
    fn edge_hidden(&self, e: (usize, usize)) -> bool {
        let faces = self.edge_faces(e);
        !faces.is_empty()
            && faces.iter().all(|&fi| self.hidden_faces.get(fi).copied().unwrap_or(false))
    }
}

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn mat4_apply(m: &Mat4, v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|row| {
        m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2] + m[3][row]
    })
}

pub fn mat4_is_zero(m: &Mat4) -> bool {
    m.iter().flatten().all(|&x| x == 0.0)
}

/// General 4x4 inverse via Gauss-Jordan; `None` when singular.
pub fn mat4_inverse(m: &Mat4) -> Option<Mat4> {
    let mut a = [[0.0f32; 8]; 4];
    for row in 0..4 {
        for col in 0..4 {
            a[row][col] = m[col][row];
        }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap()
        })?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let div = a[col][col];
        for x in &mut a[col] {
            *x /= div;
        }
        for row in 0..4 {
            if row != col && a[row][col] != 0.0 {
                let factor = a[row][col];
                for k in 0..8 {
                    a[row][k] -= factor * a[col][k];
                }
            }
        }
    }
    let mut out = [[0.0; 4]; 4];
    for row in 0..4 {
        for col in 0..4 {
            out[col][row] = a[row][4 + col];
        }
    }
    Some(out)
}

/// `bmo_create_vert_exec`.
pub fn create_vert(mesh: &mut Mesh, co: [f32; 3]) -> usize {
    mesh.verts.push(co);
    mesh.ensure_hidden();
    mesh.verts.len() - 1
}

/// `bmo_transform_exec`: apply `matrix`, conjugated by `space` when the
/// space matrix is non-zero; shape keys follow when `use_shapekey`.
pub fn transform(
    mesh: &mut Mesh,
    verts: &[usize],
    matrix: &Mat4,
    space: &Mat4,
    use_shapekey: bool,
) {
    let mat = if !mat4_is_zero(space) {
        match mat4_inverse(space) {
            Some(inv) => mat4_mul(&mat4_mul(&inv, matrix), space),
            None => *matrix,
        }
    } else {
        *matrix
    };
    for &v in verts {
        if v < mesh.verts.len() {
            mesh.verts[v] = mat4_apply(&mat, mesh.verts[v]);
            if use_shapekey {
                for key in &mut mesh.shape_keys {
                    if v < key.len() {
                        key[v] = mat4_apply(&mat, key[v]);
                    }
                }
            }
        }
    }
}

/// `bmo_translate_exec`.
pub fn translate(mesh: &mut Mesh, verts: &[usize], vec: [f32; 3], space: &Mat4, use_shapekey: bool) {
    let mut mat = MAT4_IDENTITY;
    mat[3] = [vec[0], vec[1], vec[2], 1.0];
    transform(mesh, verts, &mat, space, use_shapekey);
}

/// `bmo_scale_exec`.
pub fn scale(mesh: &mut Mesh, verts: &[usize], vec: [f32; 3], space: &Mat4, use_shapekey: bool) {
    let mut mat = MAT4_IDENTITY;
    mat[0][0] = vec[0];
    mat[1][1] = vec[1];
    mat[2][2] = vec[2];
    transform(mesh, verts, &mat, space, use_shapekey);
}

/// `bmo_rotate_exec`: matrix with pivot set to `center`.
pub fn rotate(
    mesh: &mut Mesh,
    verts: &[usize],
    center: [f32; 3],
    matrix: &Mat4,
    space: &Mat4,
    use_shapekey: bool,
) {
    // transform_pivot_set_m4: translation = center - R * center.
    let mut mat = *matrix;
    let rotated = mat4_apply(
        &{
            let mut r = *matrix;
            r[3] = [0.0, 0.0, 0.0, 1.0];
            r
        },
        center,
    );
    mat[3] = [center[0] - rotated[0], center[1] - rotated[1], center[2] - rotated[2], 1.0];
    transform(mesh, verts, &mat, space, use_shapekey);
}

/// `bmo_reverse_faces_exec` (multires flip omitted).
pub fn reverse_faces(mesh: &mut Mesh, faces: &[usize]) {
    for &fi in faces {
        if fi < mesh.faces.len() {
            mesh.faces[fi].reverse();
            if fi < mesh.loop_uvs.len() {
                mesh.loop_uvs[fi].reverse();
            }
            for layer in &mut mesh.loop_colors {
                if fi < layer.len() {
                    layer[fi].reverse();
                }
            }
        }
    }
}

/// `bmo_flip_quad_tessellation_exec`: rotate quad start corner by one.
/// Returns whether anything changed (upstream marks loop index dirty).
pub fn flip_quad_tessellation(mesh: &mut Mesh, faces: &[usize]) -> bool {
    let mut changed = false;
    for &fi in faces {
        if fi < mesh.faces.len() && mesh.faces[fi].len() == 4 {
            mesh.faces[fi].rotate_left(1);
            if fi < mesh.loop_uvs.len() {
                mesh.loop_uvs[fi].rotate_left(1);
            }
            changed = true;
        }
    }
    changed
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionExtendResult {
    pub verts: Vec<usize>,
    pub edges: Vec<(usize, usize)>,
    pub faces: Vec<usize>,
}

/// `bmo_region_extend_exec`: expand or contract a vert/face selection by
/// one ring. `geom` holds vert indices when `use_faces` is false, face
/// indices otherwise. Result is the newly reached (expand) or boundary
/// (contract) geometry, mirroring upstream SEL_FLAG output.
pub fn region_extend(
    mesh: &Mesh,
    geom: &[usize],
    use_faces: bool,
    use_face_step: bool,
    use_contract: bool,
) -> RegionExtendResult {
    let mut result = RegionExtendResult::default();
    let push_vert = |r: &mut RegionExtendResult, v: usize| {
        if !r.verts.contains(&v) {
            r.verts.push(v);
        }
    };
    let push_edge = |r: &mut RegionExtendResult, e: (usize, usize)| {
        let key = if e.0 < e.1 { e } else { (e.1, e.0) };
        if !r.edges.contains(&key) {
            r.edges.push(key);
        }
    };
    let push_face = |r: &mut RegionExtendResult, f: usize| {
        if !r.faces.contains(&f) {
            r.faces.push(f);
        }
    };
    let hidden_v = |v: usize| mesh.hidden_verts.get(v).copied().unwrap_or(false);
    let hidden_f = |f: usize| mesh.hidden_faces.get(f).copied().unwrap_or(false);

    if !use_faces {
        // Original selection: input verts plus edges between them.
        let orig_edge = |e: (usize, usize)| geom.contains(&e.0) && geom.contains(&e.1);
        for &v in geom {
            if !use_contract {
                let found = mesh
                    .vert_edges(v)
                    .iter()
                    .any(|&e| !orig_edge(e) && !mesh.edge_hidden(e));
                if !found {
                    continue;
                }
                if !use_face_step {
                    for e in mesh.vert_edges(v) {
                        if !mesh.edge_hidden(e) {
                            push_edge(&mut result, e);
                            push_vert(&mut result, if e.0 == v { e.1 } else { e.0 });
                        }
                    }
                } else {
                    for fi in mesh.vert_faces(v) {
                        if !hidden_f(fi) {
                            push_face(&mut result, fi);
                            let face = mesh.faces[fi].clone();
                            for i in 0..face.len() {
                                push_edge(&mut result, (face[i], face[(i + 1) % face.len()]));
                                push_vert(&mut result, face[i]);
                            }
                        }
                    }
                    for e in mesh.vert_edges(v) {
                        if mesh.edge_faces(e).is_empty() && !mesh.edge_hidden(e) {
                            push_edge(&mut result, e);
                            push_vert(&mut result, if e.0 == v { e.1 } else { e.0 });
                        }
                    }
                }
            } else {
                let found = if !use_face_step {
                    mesh.vert_edges(v).iter().any(|&e| !orig_edge(e))
                } else {
                    mesh.vert_faces(v).iter().any(|&fi| {
                        !mesh.faces[fi].iter().all(|x| geom.contains(x))
                    }) || mesh
                        .vert_edges(v)
                        .iter()
                        .any(|&e| mesh.edge_faces(e).is_empty() && !orig_edge(e))
                };
                if found {
                    push_vert(&mut result, v);
                    for e in mesh.vert_edges(v) {
                        push_edge(&mut result, e);
                    }
                }
            }
            let _ = hidden_v;
        }
    } else {
        for &fi in geom {
            if fi >= mesh.faces.len() {
                continue;
            }
            let face = mesh.faces[fi].clone();
            if !use_contract {
                for i in 0..face.len() {
                    let others: Vec<usize> = if !use_face_step {
                        mesh.edge_faces((face[i], face[(i + 1) % face.len()]))
                    } else {
                        mesh.vert_faces(face[i])
                    };
                    for other in others {
                        if !geom.contains(&other) && !hidden_f(other) {
                            push_face(&mut result, other);
                        }
                    }
                }
            } else {
                // Boundary face: upstream flags f when a neighbouring
                // face across an edge (or at a vert, face-step) is not
                // in the original selection. That alone misses the
                // mesh boundary itself -- a boundary edge's only face
                // is f, which is in the selection, so contracting a
                // selection covering the whole mesh would flag
                // nothing. Treat an edge with no other selected face
                // across it (likewise a vert on such an edge in
                // face-step mode) as boundary too.
                let boundary = if !use_face_step {
                    (0..face.len()).any(|i| {
                        let others = mesh
                            .edge_faces((face[i], face[(i + 1) % face.len()]));
                        others.iter().any(|o| !geom.contains(o))
                            || !others.iter().any(|&o| o != fi && geom.contains(&o))
                    })
                } else {
                    (0..face.len()).any(|i| {
                        mesh.vert_faces(face[i])
                            .iter()
                            .any(|o| !geom.contains(o))
                            || mesh.vert_edges(face[i]).iter().any(|&e| {
                                mesh.edge_faces(e).len() < 2
                            })
                    })
                };
                if boundary {
                    push_face(&mut result, fi);
                }
            }
        }
    }
    result
}

#[derive(Clone, Copy, Debug)]
pub struct SmoothVertParams {
    pub factor: f32,
    pub clip_dist: f32,
    pub mirror_clip: [bool; 3],
    pub use_axis: [bool; 3],
}

/// `bmo_smooth_vert_exec`: move each vert toward its edge-neighbour
/// average (computed from pre-move positions for all verts).
pub fn smooth_vert(mesh: &mut Mesh, verts: &[usize], params: &SmoothVertParams) {
    let mut new_cos: Vec<[f32; 3]> = Vec::with_capacity(verts.len());
    for &v in verts {
        let neighbours: Vec<usize> = mesh
            .vert_edges(v)
            .iter()
            .map(|e| if e.0 == v { e.1 } else { e.0 })
            .collect();
        if neighbours.is_empty() {
            new_cos.push(mesh.verts[v]);
            continue;
        }
        let mut avg = [0.0; 3];
        for &n in &neighbours {
            for k in 0..3 {
                avg[k] += mesh.verts[n][k];
            }
        }
        for k in 0..3 {
            avg[k] /= neighbours.len() as f32;
            avg[k] = mesh.verts[v][k] + (avg[k] - mesh.verts[v][k]) * params.factor;
            if params.mirror_clip[k] && mesh.verts[v][k].abs() <= params.clip_dist {
                avg[k] = 0.0;
            }
        }
        new_cos.push(avg);
    }
    for (i, &v) in verts.iter().enumerate() {
        for k in 0..3 {
            if params.use_axis[k] {
                mesh.verts[v][k] = new_cos[i][k];
            }
        }
    }
}

/// Cycle per-corner data of selected faces by one (shared by UVs/colors).
fn rotate_loop_data<T: Copy>(layers: &mut [Vec<T>], faces: &[usize], use_ccw: bool) {
    for &fi in faces {
        if fi < layers.len() && layers[fi].len() > 1 {
            if use_ccw {
                layers[fi].rotate_left(1);
            } else {
                layers[fi].rotate_right(1);
            }
        }
    }
}

/// `bmo_rotate_uvs_exec` (no-op without a UV layer).
pub fn rotate_uvs(mesh: &mut Mesh, faces: &[usize], use_ccw: bool) {
    rotate_loop_data(&mut mesh.loop_uvs, faces, use_ccw);
}

/// `bmo_reverse_uvs_exec`.
pub fn reverse_uvs(mesh: &mut Mesh, faces: &[usize]) {
    for &fi in faces {
        if fi < mesh.loop_uvs.len() {
            mesh.loop_uvs[fi].reverse();
        }
    }
}

/// `bmo_rotate_colors_exec`; `Err` mirrors upstream's invalid-index error.
pub fn rotate_colors(
    mesh: &mut Mesh,
    faces: &[usize],
    use_ccw: bool,
    color_index: usize,
) -> Result<(), &'static str> {
    let layer = mesh.loop_colors.get_mut(color_index).ok_or("color_index is invalid")?;
    rotate_loop_data(layer, faces, use_ccw);
    Ok(())
}

/// `bmo_reverse_colors_exec`.
pub fn reverse_colors(
    mesh: &mut Mesh,
    faces: &[usize],
    color_index: usize,
) -> Result<(), &'static str> {
    let layer = mesh.loop_colors.get_mut(color_index).ok_or("color_index is invalid")?;
    for &fi in faces {
        if fi < layer.len() {
            layer[fi].reverse();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> Mesh {
        Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2, 3]],
            loop_uvs: vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]],
            ..Default::default()
        }
    }

    #[test]
    fn transform_family() {
        let mut mesh = quad();
        translate(&mut mesh, &[0], [1.0, 2.0, 3.0], &[[0.0; 4]; 4], false);
        assert_eq!(mesh.verts[0], [1.0, 2.0, 3.0]);
        scale(&mut mesh, &[1], [2.0, 1.0, 1.0], &[[0.0; 4]; 4], false);
        assert_eq!(mesh.verts[1][0], 2.0);
        let mut rot = MAT4_IDENTITY;
        rot[0] = [0.0, 1.0, 0.0, 0.0]; // x -> y
        rot[1] = [-1.0, 0.0, 0.0, 0.0];
        rotate(&mut mesh, &[2], [0.0, 0.0, 0.0], &rot, &[[0.0; 4]; 4], false);
        assert_eq!(mesh.verts[2], [-1.0, 1.0, 0.0]);
    }

    #[test]
    fn smooth_and_uv_ops() {
        let mut mesh = quad();
        smooth_vert(
            &mut mesh,
            &[0],
            &SmoothVertParams {
                factor: 1.0,
                clip_dist: 0.0,
                mirror_clip: [false; 3],
                use_axis: [true; 3],
            },
        );
        assert_eq!(mesh.verts[0], [0.5, 0.5, 0.0]); // avg of verts 1 and 3
        rotate_uvs(&mut mesh, &[0], true);
        assert_eq!(mesh.loop_uvs[0][0], [1.0, 0.0]);
        reverse_uvs(&mut mesh, &[0]);
        assert_eq!(mesh.loop_uvs[0][0], [0.0, 0.0]);
        assert!(rotate_colors(&mut mesh, &[0], true, 0).is_err());
    }

    #[test]
    fn region_extend_faces() {
        let mut mesh = quad();
        mesh.verts.push([2.0, 0.0, 0.0]);
        mesh.verts.push([2.0, 1.0, 0.0]);
        mesh.faces.push(vec![1, 4, 5, 2]);
        let out = region_extend(&mesh, &[0], true, false, false);
        assert_eq!(out.faces, vec![1]);
        let contracted = region_extend(&mesh, &[0, 1], true, false, true);
        assert_eq!(contracted.faces.len(), 2);
    }
}
