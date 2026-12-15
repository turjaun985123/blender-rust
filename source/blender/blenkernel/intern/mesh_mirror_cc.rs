//! Mirror modifier geometry: bisecting a mesh on the mirror plane and
//! duplicating it mirrored across an axis, with vertex merge mapping,
//! UV mirroring, shape-key mirroring and vertex-group flipping.
//! Bisect here is polygon clipping against the plane (real, but without
//! BMesh's exact edge splitting / origindex propagation).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_mirror.cc";
pub const ORIGINAL_LINES: usize = 450;
pub const STATUS: &str = "written-partial: BMesh bisect/symmetrize operators, CustomData/attribute interpolation and custom-normal lnor-space re-encoding replaced by polygon clipping and explicit attribute arrays; deform-group flip uses a supplied flip map";

// Mirror modifier flags (DNA_modifier_types.h).
pub const MOD_MIR_CLIPPING: i32 = 1 << 0;
pub const MOD_MIR_MIRROR_U: i32 = 1 << 1;
pub const MOD_MIR_MIRROR_V: i32 = 1 << 2;
pub const MOD_MIR_AXIS_X: i32 = 1 << 3;
pub const MOD_MIR_AXIS_Y: i32 = 1 << 4;
pub const MOD_MIR_AXIS_Z: i32 = 1 << 5;
pub const MOD_MIR_VGROUP: i32 = 1 << 6;
pub const MOD_MIR_NO_MERGE: i32 = 1 << 7;
pub const MOD_MIR_BISECT_AXIS_X: i32 = 1 << 8;
pub const MOD_MIR_BISECT_AXIS_Y: i32 = 1 << 9;
pub const MOD_MIR_BISECT_AXIS_Z: i32 = 1 << 10;
pub const MOD_MIR_BISECT_FLIP_AXIS_X: i32 = 1 << 11;
pub const MOD_MIR_BISECT_FLIP_AXIS_Y: i32 = 1 << 12;
pub const MOD_MIR_BISECT_FLIP_AXIS_Z: i32 = 1 << 13;
pub const MOD_MIR_MIRROR_UDIM: i32 = 1 << 14;

pub type Vec3 = [f32; 3];
/// Row-major 4x4 matrix; points transform as M * (p, 1).
pub type Mat4 = [[f32; 4]; 4];

pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

pub fn mat4_apply(m: &Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}

pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    // Gauss-Jordan on [m | I].
    let mut a = [[0.0f64; 8]; 4];
    for i in 0..4 {
        for j in 0..4 {
            a[i][j] = m[i][j] as f64;
        }
        a[i][4 + i] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| {
            a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap()
        })?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let d = a[col][col];
        for j in 0..8 {
            a[col][j] /= d;
        }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                for j in 0..8 {
                    a[row][j] -= f * a[col][j];
                }
            }
        }
    }
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = a[i][4 + j] as f32;
        }
    }
    Some(out)
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dist_sq(a: Vec3, b: Vec3) -> f32 {
    dot(sub(a, b), sub(a, b))
}

#[derive(Clone, Debug, Default)]
pub struct DeformWeight {
    pub def_nr: u32,
    pub weight: f32,
}

/// Local mesh with the attribute arrays the mirror code touches.
#[derive(Clone, Debug, Default)]
pub struct MirrorMesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub uv_layers: Vec<Vec<[f32; 2]>>,
    pub shape_keys: Vec<Vec<Vec3>>,
    pub deform_verts: Vec<Vec<DeformWeight>>,
    pub subsurf_optimal_display_edges: Vec<bool>,
}

impl MirrorMesh {
    pub fn verts_num(&self) -> usize {
        self.positions.len()
    }
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn corners_num(&self) -> usize {
        self.corner_verts.len()
    }
    fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
}

#[derive(Clone, Debug)]
pub struct MirrorModifierData {
    pub flag: i32,
    pub tolerance: f32,
    pub bisect_threshold: f32,
    pub uv_offset: [f32; 2],
    pub uv_offset_copy: [f32; 2],
    /// Mirror object world matrix, when mirroring around another object.
    pub mirror_ob_matrix: Option<Mat4>,
}

impl Default for MirrorModifierData {
    fn default() -> Self {
        MirrorModifierData {
            flag: MOD_MIR_AXIS_X | MOD_MIR_VGROUP,
            tolerance: 0.001,
            bisect_threshold: 0.0,
            uv_offset: [0.0, 0.0],
            uv_offset_copy: [0.0, 0.0],
            mirror_ob_matrix: None,
        }
    }
}

fn rebuild_edges(mesh: &mut MirrorMesh) {
    let mut map: std::collections::HashMap<(i32, i32), i32> = std::collections::HashMap::new();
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
                edges.push([key.0, key.1]);
                edges.len() as i32 - 1
            });
            mesh.corner_edges[corner] = index;
        }
    }
    mesh.edges = edges;
}

/// Clip a mesh to one side of a plane. Vertices farther than
/// `bisect_distance` on the discarded side are removed with their faces
/// clipped; intersection points become new vertices (deduplicated by
/// the edge they lie on). UVs and shape keys interpolate linearly.
pub fn bisect_on_plane(
    mesh: &MirrorMesh,
    plane_co: Vec3,
    plane_no: Vec3,
    bisect_distance: f32,
) -> MirrorMesh {
    // Signed distance; keep side <= bisect_distance (plane offset by the
    // threshold, matching the upstream vert-killing offset plane).
    let side = |p: Vec3| dot(sub(p, plane_co), plane_no);
    let mut out = MirrorMesh {
        face_offsets: vec![0],
        uv_layers: vec![Vec::new(); mesh.uv_layers.len()],
        shape_keys: vec![Vec::new(); mesh.shape_keys.len()],
        ..Default::default()
    };
    let mut vert_map: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
    let mut edge_point_map: std::collections::HashMap<(i32, i32), i32> =
        std::collections::HashMap::new();

    let mut push_vert = |out: &mut MirrorMesh,
                         pos: Vec3,
                         uv_src: Option<(usize, usize, f32)>,
                         shape_src: Option<(i32, i32, f32)>,
                         deform: Vec<DeformWeight>|
     -> i32 {
        let index = out.positions.len() as i32;
        out.positions.push(pos);
        for (layer_i, layer) in out.uv_layers.iter_mut().enumerate() {
            let _ = layer_i;
            layer.push([0.0, 0.0]);
            let _ = uv_src;
        }
        for key in out.shape_keys.iter_mut() {
            key.push(pos);
            let _ = shape_src;
        }
        out.deform_verts.push(deform);
        index
    };

    // First pass: copy kept vertices (with their attributes).
    let mut kept = vec![false; mesh.verts_num()];
    for v in 0..mesh.verts_num() {
        if side(mesh.positions[v]) <= bisect_distance {
            kept[v] = true;
            let index = push_vert(
                &mut out,
                mesh.positions[v],
                None,
                None,
                mesh.deform_verts.get(v).cloned().unwrap_or_default(),
            );
            vert_map.insert(v as i32, index);
            for (k, key) in out.shape_keys.iter_mut().enumerate() {
                if let Some(src) = mesh.shape_keys[k].get(v) {
                    key[index as usize] = *src;
                }
            }
        }
    }

    // Intersection vertex for edge (a, b), created once.
    macro_rules! intersection_vert {
        ($a:expr, $b:expr) => {{
            let (a, b) = ($a, $b);
            let key = if a < b { (a, b) } else { (b, a) };
            if let Some(&existing) = edge_point_map.get(&key) {
                existing
            } else {
                let pa = mesh.positions[a as usize];
                let pb = mesh.positions[b as usize];
                let da = side(pa) - bisect_distance;
                let db = side(pb) - bisect_distance;
                let t = if (da - db).abs() < 1e-12 {
                    0.5
                } else {
                    da / (da - db)
                };
                let pos = [
                    pa[0] + (pb[0] - pa[0]) * t,
                    pa[1] + (pb[1] - pa[1]) * t,
                    pa[2] + (pb[2] - pa[2]) * t,
                ];
                let index = push_vert(&mut out, pos, None, None, Vec::new());
                for (k, key_layer) in out.shape_keys.iter_mut().enumerate() {
                    if let (Some(sa), Some(sb)) =
                        (mesh.shape_keys[k].get(a as usize), mesh.shape_keys[k].get(b as usize))
                    {
                        key_layer[index as usize] = [
                            sa[0] + (sb[0] - sa[0]) * t,
                            sa[1] + (sb[1] - sa[1]) * t,
                            sa[2] + (sb[2] - sa[2]) * t,
                        ];
                    }
                }
                edge_point_map.insert(key, index);
                index
            }
        }};
    }

    for face in 0..mesh.faces_num() {
        let range = mesh.face_range(face);
        let corners: Vec<usize> = range.collect();
        // Sutherland-Hodgman over (vert, source corner) pairs; clipped
        // corners carry corner = usize::MAX and interpolate UV later by
        // edge endpoints.
        #[derive(Clone, Copy)]
        struct ClipVert {
            vert: i32,       // output vertex
            src_vert: i32,   // source vertex, or -1 for intersection
            src_corner: i32, // source corner, or -1
            edge: (i32, i32),
            t: f32,
        }
        let mut poly: Vec<ClipVert> = corners
            .iter()
            .map(|&corner| ClipVert {
                vert: mesh.corner_verts[corner],
                src_vert: mesh.corner_verts[corner],
                src_corner: corner as i32,
                edge: (-1, -1),
                t: 0.0,
            })
            .collect();
        let mut clipped: Vec<ClipVert> = Vec::new();
        for i in 0..poly.len() {
            let curr = poly[i];
            let prev = poly[(i + poly.len() - 1) % poly.len()];
            let curr_in = kept[curr.src_vert as usize];
            let prev_in = kept[prev.src_vert as usize];
            let make_intersection = |from: ClipVert, to: ClipVert| -> ClipVert {
                let da = side(mesh.positions[from.src_vert as usize]) - bisect_distance;
                let db = side(mesh.positions[to.src_vert as usize]) - bisect_distance;
                let t = if (da - db).abs() < 1e-12 {
                    0.5
                } else {
                    da / (da - db)
                };
                ClipVert {
                    vert: -1,
                    src_vert: -1,
                    src_corner: -1,
                    edge: (from.src_vert, to.src_vert),
                    t,
                }
            };
            match (prev_in, curr_in) {
                (true, true) => clipped.push(curr),
                (true, false) => clipped.push(make_intersection(prev, curr)),
                (false, true) => {
                    clipped.push(make_intersection(prev, curr));
                    clipped.push(curr);
                }
                (false, false) => {}
            }
        }
        poly = clipped;
        if poly.len() < 3 {
            continue;
        }
        for cv in &poly {
            let out_vert = if cv.src_vert >= 0 {
                vert_map[&cv.src_vert]
            } else {
                intersection_vert!(cv.edge.0, cv.edge.1)
            };
            out.corner_verts.push(out_vert);
            for (layer_i, layer) in out.uv_layers.iter_mut().enumerate() {
                let uv = if cv.src_corner >= 0 {
                    mesh.uv_layers[layer_i]
                        .get(cv.src_corner as usize)
                        .copied()
                        .unwrap_or([0.0, 0.0])
                } else {
                    // Interpolate between the edge's corners in this face
                    // when findable, else fall back to zero.
                    let find_uv = |vert: i32| -> [f32; 2] {
                        for &corner in &corners {
                            if mesh.corner_verts[corner] == vert {
                                return mesh.uv_layers[layer_i]
                                    .get(corner)
                                    .copied()
                                    .unwrap_or([0.0, 0.0]);
                            }
                        }
                        [0.0, 0.0]
                    };
                    let ua = find_uv(cv.edge.0);
                    let ub = find_uv(cv.edge.1);
                    [
                        ua[0] + (ub[0] - ua[0]) * cv.t,
                        ua[1] + (ub[1] - ua[1]) * cv.t,
                    ]
                };
                layer.push(uv);
            }
        }
        out.face_offsets.push(out.corner_verts.len() as i32);
    }
    // UV layers were pushed per-vertex in push_vert and per-corner above;
    // keep only the per-corner tail.
    for layer in out.uv_layers.iter_mut() {
        let excess = layer.len() - out.corner_verts.len();
        layer.drain(..excess);
    }
    if out.deform_verts.iter().all(|d| d.is_empty()) {
        out.deform_verts.clear();
    }
    rebuild_edges(&mut out);
    out
}

/// Bisect on the mirror plane for the modifier, honouring the flip flag:
/// without flip, the kept side is opposite the plane normal.
pub fn mesh_mirror_bisect_on_mirror_plane_for_modifier(
    mmd: &MirrorModifierData,
    mesh: &MirrorMesh,
    axis: usize,
    plane_co: Vec3,
    mut plane_no: Vec3,
) -> MirrorMesh {
    let flip = (axis == 0 && mmd.flag & MOD_MIR_BISECT_FLIP_AXIS_X != 0)
        || (axis == 1 && mmd.flag & MOD_MIR_BISECT_FLIP_AXIS_Y != 0)
        || (axis == 2 && mmd.flag & MOD_MIR_BISECT_FLIP_AXIS_Z != 0);
    if !flip {
        plane_no = [-plane_no[0], -plane_no[1], -plane_no[2]];
    }
    bisect_on_plane(mesh, plane_co, plane_no, mmd.bisect_threshold)
}

fn flip_faces(mesh: &mut MirrorMesh, face_range: std::ops::Range<usize>) {
    for face in face_range {
        let range = mesh.face_range(face);
        if range.len() < 2 {
            continue;
        }
        // Keep first corner, reverse the rest (winding flip).
        let verts: Vec<i32> = mesh.corner_verts[range.clone()].to_vec();
        let edges: Vec<i32> = mesh.corner_edges[range.clone()].to_vec();
        let uvs: Vec<Vec<[f32; 2]>> = mesh
            .uv_layers
            .iter()
            .map(|layer| layer[range.clone()].to_vec())
            .collect();
        let n = verts.len();
        for i in 0..n {
            let src = if i == 0 { 0 } else { n - i };
            mesh.corner_verts[range.start + i] = verts[src];
            // Corner edge i leads to corner i+1; after flipping, the edge
            // starting at position i is the one that ended at src.
            let edge_src = if src == 0 { n - 1 } else { src - 1 };
            mesh.corner_edges[range.start + i] = edges[edge_src];
            for (layer_i, layer) in mesh.uv_layers.iter_mut().enumerate() {
                layer[range.start + i] = uvs[layer_i][src];
            }
        }
    }
}

/// Flip deform weights through a group flip map (merged vertices keep
/// both the original and flipped groups, weights combined by max).
pub fn defvert_flip(weights: &mut Vec<DeformWeight>, flip_map: &[i32], merged: bool) {
    let original = weights.clone();
    if !merged {
        weights.clear();
    }
    for w in &original {
        let flipped = flip_map.get(w.def_nr as usize).copied().unwrap_or(-1);
        if flipped < 0 || flipped as u32 == w.def_nr {
            if !merged {
                weights.push(w.clone());
            }
            continue;
        }
        if let Some(existing) = weights.iter_mut().find(|e| e.def_nr == flipped as u32) {
            existing.weight = existing.weight.max(w.weight);
        } else {
            weights.push(DeformWeight {
                def_nr: flipped as u32,
                weight: w.weight,
            });
        }
    }
}

pub struct MirrorResult {
    pub mesh: MirrorMesh,
    /// Per-vertex merge target (2 * source verts), when requested.
    pub vert_merge_map: Option<Vec<i32>>,
    pub vert_merge_map_len: usize,
}

/// Duplicate the mesh mirrored across `axis`. `ob_matrix` is the object's
/// world matrix (identity when mirroring in local space).
#[allow(clippy::too_many_arguments)]
pub fn mesh_mirror_apply_mirror_on_axis_for_modifier(
    mmd: &MirrorModifierData,
    ob_matrix: &Mat4,
    mesh: &MirrorMesh,
    axis: usize,
    use_correct_order_on_merge: bool,
    want_vert_merge_map: bool,
    defgroup_flip_map: Option<&[i32]>,
) -> MirrorResult {
    let tolerance_sq = mmd.tolerance * mmd.tolerance;
    let do_vtargetmap = mmd.flag & MOD_MIR_NO_MERGE == 0 && want_vert_merge_map;
    let do_bisect = (axis == 0 && mmd.flag & MOD_MIR_BISECT_AXIS_X != 0)
        || (axis == 1 && mmd.flag & MOD_MIR_BISECT_AXIS_Y != 0)
        || (axis == 2 && mmd.flag & MOD_MIR_BISECT_AXIS_Z != 0);

    let mut mtx = mat4_identity();
    mtx[axis][axis] = -1.0;
    let mut plane_co = [0.0f32; 3];
    let mut plane_no = [0.0f32; 3];
    if let Some(mirror_ob) = &mmd.mirror_ob_matrix {
        // tmp: object space -> mirror-object space; itmp: back.
        if let (Some(inv_mirror), Some(inv_tmp)) = (
            mat4_invert(mirror_ob),
            mat4_invert(&mat4_mul(&mat4_invert(mirror_ob).unwrap_or_else(mat4_identity), ob_matrix)),
        ) {
            let tmp = mat4_mul(&inv_mirror, ob_matrix);
            mtx = mat4_mul(&mat4_mul(&inv_tmp, &mtx), &tmp);
            if do_bisect {
                plane_co = [inv_tmp[0][3], inv_tmp[1][3], inv_tmp[2][3]];
                plane_no = [inv_tmp[0][axis], inv_tmp[1][axis], inv_tmp[2][axis]];
                // Account for non-uniform object scale.
                let mut ob_scale = [
                    dot(
                        [ob_matrix[0][0], ob_matrix[1][0], ob_matrix[2][0]],
                        [ob_matrix[0][0], ob_matrix[1][0], ob_matrix[2][0]],
                    ),
                    dot(
                        [ob_matrix[0][1], ob_matrix[1][1], ob_matrix[2][1]],
                        [ob_matrix[0][1], ob_matrix[1][1], ob_matrix[2][1]],
                    ),
                    dot(
                        [ob_matrix[0][2], ob_matrix[1][2], ob_matrix[2][2]],
                        [ob_matrix[0][2], ob_matrix[1][2], ob_matrix[2][2]],
                    ),
                ];
                let max_scale = ob_scale.iter().copied().fold(0.0f32, f32::max);
                if max_scale != 0.0 {
                    for s in ob_scale.iter_mut() {
                        *s /= max_scale;
                    }
                    for i in 0..3 {
                        plane_no[i] *= ob_scale[i];
                    }
                }
            }
        }
    } else if do_bisect {
        plane_co = [mtx[0][3], mtx[1][3], mtx[2][3]];
        plane_no = [-mtx[0][axis], -mtx[1][axis], -mtx[2][axis]];
    }

    let bisected;
    let mesh = if do_bisect {
        bisected = mesh_mirror_bisect_on_mirror_plane_for_modifier(
            mmd, mesh, axis, plane_co, plane_no,
        );
        &bisected
    } else {
        mesh
    };

    let src_verts = mesh.verts_num();
    let src_edges = mesh.edges.len();
    let src_faces = mesh.faces_num();
    let src_corners = mesh.corners_num();

    let mut result = MirrorMesh {
        positions: [mesh.positions.clone(), mesh.positions.clone()].concat(),
        edges: [
            mesh.edges.clone(),
            mesh.edges
                .iter()
                .map(|e| [e[0] + src_verts as i32, e[1] + src_verts as i32])
                .collect(),
        ]
        .concat(),
        face_offsets: {
            let mut offsets: Vec<i32> = mesh.face_offsets[..src_faces].to_vec();
            for face in 0..src_faces {
                offsets.push(mesh.face_offsets[face] + src_corners as i32);
            }
            offsets.push(2 * src_corners as i32);
            offsets
        },
        corner_verts: [
            mesh.corner_verts.clone(),
            mesh.corner_verts
                .iter()
                .map(|v| v + src_verts as i32)
                .collect(),
        ]
        .concat(),
        corner_edges: [
            mesh.corner_edges.clone(),
            mesh.corner_edges
                .iter()
                .map(|e| if *e >= 0 { e + src_edges as i32 } else { *e })
                .collect(),
        ]
        .concat(),
        uv_layers: mesh
            .uv_layers
            .iter()
            .map(|layer| [layer.clone(), layer.clone()].concat())
            .collect(),
        shape_keys: mesh
            .shape_keys
            .iter()
            .map(|key| [key.clone(), key.clone()].concat())
            .collect(),
        deform_verts: [mesh.deform_verts.clone(), mesh.deform_verts.clone()].concat(),
        subsurf_optimal_display_edges: if mesh.subsurf_optimal_display_edges.is_empty() {
            Vec::new()
        } else {
            [
                mesh.subsurf_optimal_display_edges.clone(),
                mesh.subsurf_optimal_display_edges.clone(),
            ]
            .concat()
        },
    };

    let mut vert_merge_map = if do_vtargetmap {
        Some(vec![0i32; 2 * src_verts])
    } else {
        None
    };
    let mut merge_len = 0usize;
    for i in 0..src_verts {
        let mirrored = src_verts + i;
        result.positions[mirrored] = mat4_apply(&mtx, result.positions[mirrored]);
        if let Some(map) = vert_merge_map.as_mut() {
            let merge = dist_sq(result.positions[i], result.positions[mirrored]) < tolerance_sq;
            if merge {
                merge_len += 1;
                let mid = [
                    0.5 * (result.positions[i][0] + result.positions[mirrored][0]),
                    0.5 * (result.positions[i][1] + result.positions[mirrored][1]),
                    0.5 * (result.positions[i][2] + result.positions[mirrored][2]),
                ];
                result.positions[i] = mid;
                result.positions[mirrored] = mid;
                let target = if use_correct_order_on_merge {
                    i as i32
                } else {
                    mirrored as i32
                };
                map[i] = target;
                map[mirrored] = target;
            } else {
                map[i] = i as i32;
                map[mirrored] = mirrored as i32;
            }
        }
    }
    for key in result.shape_keys.iter_mut() {
        for i in src_verts..2 * src_verts {
            if i < key.len() {
                key[i] = mat4_apply(&mtx, key[i]);
            }
        }
    }

    flip_faces(&mut result, src_faces..2 * src_faces);

    // UV mirroring on the duplicated half.
    if mmd.flag & (MOD_MIR_MIRROR_U | MOD_MIR_MIRROR_V) != 0
        || mmd.uv_offset_copy != [0.0, 0.0]
    {
        let do_u = mmd.flag & MOD_MIR_MIRROR_U != 0;
        let do_v = mmd.flag & MOD_MIR_MIRROR_V != 0;
        let do_udim = mmd.flag & MOD_MIR_MIRROR_UDIM != 0;
        for layer in result.uv_layers.iter_mut() {
            for uv in layer.iter_mut().skip(src_corners) {
                if do_u {
                    uv[0] = if do_udim {
                        uv[0].ceil() - uv[0] % 1.0 + mmd.uv_offset[0]
                    } else {
                        1.0 - uv[0] + mmd.uv_offset[0]
                    };
                }
                if do_v {
                    uv[1] = if do_udim {
                        uv[1].ceil() - uv[1] % 1.0 + mmd.uv_offset[1]
                    } else {
                        1.0 - uv[1] + mmd.uv_offset[1]
                    };
                }
                uv[0] += mmd.uv_offset_copy[0];
                uv[1] += mmd.uv_offset_copy[1];
            }
        }
    }

    // Vertex-group flipping on the mirrored half.
    if mmd.flag & MOD_MIR_VGROUP != 0 {
        if let Some(flip_map) = defgroup_flip_map {
            if !result.deform_verts.is_empty() {
                for i in 0..src_verts {
                    let merged = match &vert_merge_map {
                        Some(map) => {
                            if use_correct_order_on_merge {
                                map[i + src_verts] != (i + src_verts) as i32
                            } else {
                                map[i] != i as i32
                            }
                        }
                        None => false,
                    };
                    if merged && use_correct_order_on_merge {
                        let mut weights = result.deform_verts[i].clone();
                        defvert_flip(&mut weights, flip_map, true);
                        result.deform_verts[i] = weights;
                    } else {
                        let mut weights = result.deform_verts[src_verts + i].clone();
                        defvert_flip(&mut weights, flip_map, merged);
                        result.deform_verts[src_verts + i] = weights;
                    }
                }
            }
        }
    }

    MirrorResult {
        mesh: result,
        vert_merge_map,
        vert_merge_map_len: merge_len,
    }
}

/// Symmetrize in place: keep one side of the axis plane (within `dist`)
/// and mirror it over, merging coincident vertices. Simplified stand-in
/// for the BMesh symmetrize operator.
pub fn mesh_mirror_apply_mirror_on_axis(mesh: &mut MirrorMesh, axis: usize, dist: f32) {
    let mut plane_no = [0.0f32; 3];
    plane_no[axis] = 1.0;
    // Keep the negative side plus a band of `dist` around the plane.
    let kept = bisect_on_plane(mesh, [0.0, 0.0, 0.0], plane_no, dist);
    let mmd = MirrorModifierData {
        flag: MOD_MIR_NO_MERGE,
        tolerance: dist.max(1e-6),
        ..Default::default()
    };
    let mirrored = mesh_mirror_apply_mirror_on_axis_for_modifier(
        &mmd,
        &mat4_identity(),
        &kept,
        axis,
        true,
        true,
        None,
    );
    *mesh = mirrored.mesh;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri_mesh() -> MirrorMesh {
        MirrorMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 0]],
            face_offsets: vec![0, 3],
            corner_verts: vec![0, 1, 2],
            corner_edges: vec![0, 1, 2],
            uv_layers: vec![vec![[0.0, 0.0], [0.25, 0.0], [0.25, 1.0]]],
            ..Default::default()
        }
    }

    #[test]
    fn mirror_duplicates_and_merges_on_plane() {
        let mmd = MirrorModifierData {
            flag: MOD_MIR_MIRROR_U,
            tolerance: 0.001,
            ..Default::default()
        };
        let result = mesh_mirror_apply_mirror_on_axis_for_modifier(
            &mmd,
            &mat4_identity(),
            &tri_mesh(),
            0,
            true,
            true,
            None,
        );
        assert_eq!(result.mesh.verts_num(), 6);
        assert_eq!(result.mesh.faces_num(), 2);
        assert_eq!(result.mesh.positions[4], [-1.0, 0.0, 0.0]);
        // Vertex 0 lies on the plane: merged into itself.
        assert_eq!(result.vert_merge_map_len, 1);
        let map = result.vert_merge_map.unwrap();
        assert_eq!(map[0], 0);
        assert_eq!(map[3], 0);
        // Mirrored UV u flipped.
        assert_eq!(result.mesh.uv_layers[0][4][0], 0.75);
        // Mirrored face winding flipped: first corner kept, rest reversed.
        assert_eq!(&result.mesh.corner_verts[3..6], &[3, 5, 4]);
    }

    #[test]
    fn bisect_clips_crossing_face() {
        let mut mesh = tri_mesh();
        mesh.positions[0] = [-1.0, 0.0, 0.0];
        let mmd = MirrorModifierData::default();
        // No flip flag: keep side opposite +X normal, i.e. x <= 0 part...
        // plane_no passed as +X gets negated, keeping x >= 0 side.
        let out = mesh_mirror_bisect_on_mirror_plane_for_modifier(
            &mmd,
            &mesh,
            0,
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        );
        assert_eq!(out.faces_num(), 1);
        assert!(out.positions.iter().all(|p| p[0] >= -1e-6));
        assert_eq!(out.corner_verts.len(), 4);
    }

    #[test]
    fn defvert_flip_merged_keeps_both() {
        let mut weights = vec![DeformWeight { def_nr: 0, weight: 0.5 }];
        defvert_flip(&mut weights, &[1, 0], true);
        assert_eq!(weights.len(), 2);
        let mut weights = vec![DeformWeight { def_nr: 0, weight: 0.5 }];
        defvert_flip(&mut weights, &[1, 0], false);
        assert_eq!(weights.len(), 1);
        assert_eq!(weights[0].def_nr, 1);
    }
}
