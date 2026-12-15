//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh_tessellate.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Polygon tessellation: triangles pass through, quads split on the
//! 0-2 diagonal (flipped out of a degenerate state when needed), n-gons
//! are projected along the dominant normal axis and ear-clipped.
//! Omissions: multithreading above `BM_FACE_TESSELLATE_THREADED_LIMIT`
//! faces (results are identical, only slower); the exact
//! `BLI_polyfill_beautify` diagonal-flip metric (beauty mode here picks
//! the quad diagonal with the better worst-triangle quality and
//! ear-clips n-gons without beautify passes); MemArena scratch (Vec).
//! Note: upstream `BM_mesh_calc_tessellation_with_partial` passes a null
//! params pointer that the `_ex` function dereferences; here it uses
//! default params (`face_normals = false`), the evident intent.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_tessellate.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 568;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Above this many faces upstream switches to threaded tessellation.
pub const BM_FACE_TESSELLATE_THREADED_LIMIT: usize = 1024;

pub type Vec3 = [f32; 3];
/// Loop triangle: indices into the mesh loop array (face-major order).
pub type BmLoopTri = [usize; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmeshCalcTessellationParams {
    pub face_normals: bool,
}

/// Self-contained mesh view: vertex coordinates, faces as vertex loops,
/// and per-face normals (read for projection, written when requested).
#[derive(Clone, Debug, Default)]
pub struct BmTessMesh {
    pub vert_co: Vec<Vec3>,
    pub faces: Vec<Vec<usize>>,
    pub face_no: Vec<Vec3>,
}

impl BmTessMesh {
    /// First loop index of each face (loops are face-major).
    fn first_loop(&self, face: usize) -> usize {
        self.faces[..face].iter().map(|f| f.len()).sum()
    }
    pub fn looptri_count(&self) -> usize {
        self.faces.iter().map(|f| f.len().saturating_sub(2)).sum()
    }
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize(v: Vec3) -> Vec3 {
    let len = dot(v, v).sqrt();
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0; 3]
    }
}

/// Newell normal of a face (upstream `BM_face_calc_normal`).
pub fn face_calc_normal(co: &[Vec3], face: &[usize]) -> Vec3 {
    let mut n = [0.0f32; 3];
    for i in 0..face.len() {
        let a = co[face[i]];
        let b = co[face[(i + 1) % face.len()]];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize(n)
}

fn normal_tri(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    normalize(cross(sub(b, a), sub(c, a)))
}

/// Whether quad `0 1 2 3` should flip away from the 0-2 diagonal:
/// one of the two triangles is degenerate or faces opposite the other
/// (upstream `is_quad_flip_v3_first_third_fast`, approximated by signed
/// areas against the quad normal).
fn quad_flip_first_third(co: [Vec3; 4]) -> bool {
    let n = normalize(cross(sub(co[2], co[0]), sub(co[3], co[1])));
    let a = dot(cross(sub(co[1], co[0]), sub(co[2], co[0])), n);
    let b = dot(cross(sub(co[2], co[0]), sub(co[3], co[0])), n);
    a <= 0.0 || b <= 0.0
}

/// Project points to 2D dropping the dominant normal axis, keeping
/// winding consistent with the normal sign (upstream axis matrix).
fn project(co: &[Vec3], face: &[usize], no: Vec3) -> Vec<[f32; 2]> {
    let axis = (0..3).max_by(|&i, &j| no[i].abs().total_cmp(&no[j].abs())).unwrap_or(2);
    let (u, v) = match axis {
        0 => (1, 2),
        1 => (2, 0),
        _ => (0, 1),
    };
    let flip = no[axis] < 0.0;
    face.iter()
        .map(|&vi| {
            let p = co[vi];
            if flip {
                [p[v], p[u]]
            } else {
                [p[u], p[v]]
            }
        })
        .collect()
}

fn tri_area2(p: [f32; 2], q: [f32; 2], r: [f32; 2]) -> f32 {
    (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
}

fn point_in_tri(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    let d1 = tri_area2(a, b, p);
    let d2 = tri_area2(b, c, p);
    let d3 = tri_area2(c, a, p);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Ear-clip a simple polygon (either winding). Returns index triples
/// into the polygon; falls back to a fan if no ear is found (degenerate
/// input), so the triangle count is always `len - 2`.
pub fn polyfill_calc(proj: &[[f32; 2]]) -> Vec<[usize; 3]> {
    let n = proj.len();
    if n < 3 {
        return Vec::new();
    }
    let signed: f32 = (0..n).map(|i| tri_area2([0.0; 2], proj[i], proj[(i + 1) % n])).sum();
    let ccw = signed >= 0.0;
    let mut idx: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = 0usize;
    while idx.len() > 3 {
        guard += 1;
        if guard > n * n + 16 {
            break;
        }
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let area = tri_area2(proj[ia], proj[ib], proj[ic]);
            if (ccw && area <= 0.0) || (!ccw && area >= 0.0) {
                continue; // reflex or degenerate corner
            }
            let contains = idx.iter().any(|&j| {
                j != ia && j != ib && j != ic && point_in_tri(proj[j], proj[ia], proj[ib], proj[ic])
            });
            if contains {
                continue;
            }
            tris.push([ia, ib, ic]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0], idx[1], idx[2]]);
    } else {
        // Degenerate polygon: fan from vertex 0 to keep the count.
        tris.clear();
        for i in 1..n - 1 {
            tris.push([0, i, i + 1]);
        }
    }
    tris
}

/// Tessellate one face into `out` (loop indices). Returns triangles
/// written. When `face_normal` is set, the face normal is recomputed
/// into `no` first/alongside, as upstream.
fn tessellate_face(
    bm: &BmTessMesh,
    face_index: usize,
    out: &mut [BmLoopTri],
    no: &mut Vec3,
    face_normal: bool,
    beauty: bool,
) -> usize {
    let face = &bm.faces[face_index];
    let base = bm.first_loop(face_index);
    let co = |i: usize| bm.vert_co[face[i]];
    match face.len() {
        0..=2 => 0,
        3 => {
            out[0] = [base, base + 1, base + 2];
            if face_normal {
                *no = normal_tri(co(0), co(1), co(2));
            }
            1
        }
        4 => {
            if face_normal {
                *no = face_calc_normal(&bm.vert_co, face);
            }
            let split_13 = if beauty {
                // Better worst-triangle quality wins (beautify approx).
                let quality = |a: usize, b: usize, c: usize| {
                    let area = dot(cross(sub(co(b), co(a)), sub(co(c), co(a))), *no).abs();
                    let e = [dot(sub(co(b), co(a)), sub(co(b), co(a))),
                             dot(sub(co(c), co(b)), sub(co(c), co(b))),
                             dot(sub(co(a), co(c)), sub(co(a), co(c)))];
                    area / e[0].max(e[1]).max(e[2]).max(f32::EPSILON)
                };
                quality(0, 1, 2).min(quality(0, 2, 3)) >= quality(0, 1, 3).min(quality(1, 2, 3))
            } else {
                !quad_flip_first_third([co(0), co(1), co(2), co(3)])
            };
            if split_13 {
                out[0] = [base, base + 1, base + 2];
                out[1] = [base, base + 2, base + 3];
            } else {
                out[0] = [base, base + 1, base + 3];
                out[1] = [base + 1, base + 2, base + 3];
            }
            2
        }
        _ => {
            if face_normal {
                *no = face_calc_normal(&bm.vert_co, face);
            }
            let proj = project(&bm.vert_co, face, *no);
            let tris = polyfill_calc(&proj);
            for (i, t) in tris.iter().enumerate() {
                out[i] = [base + t[0], base + t[1], base + t[2]];
            }
            tris.len()
        }
    }
}

/// Full tessellation. `looptris` must hold `bm.looptri_count()` entries.
pub fn bm_mesh_calc_tessellation_ex(
    bm: &mut BmTessMesh,
    looptris: &mut [BmLoopTri],
    params: BmeshCalcTessellationParams,
) {
    if bm.face_no.len() < bm.faces.len() {
        bm.face_no.resize(bm.faces.len(), [0.0; 3]);
    }
    // Snapshot geometry so normals can be written while reading faces.
    let snapshot = BmTessMesh {
        vert_co: bm.vert_co.clone(),
        faces: bm.faces.clone(),
        face_no: bm.face_no.clone(),
    };
    let mut offset = 0usize;
    for fi in 0..snapshot.faces.len() {
        let mut no = snapshot.face_no[fi];
        let written = tessellate_face(
            &snapshot,
            fi,
            &mut looptris[offset..],
            &mut no,
            params.face_normals,
            false,
        );
        if params.face_normals {
            bm.face_no[fi] = no;
        }
        offset += written;
    }
    debug_assert!(offset <= looptris.len());
}

pub fn bm_mesh_calc_tessellation(bm: &mut BmTessMesh, looptris: &mut [BmLoopTri]) {
    bm_mesh_calc_tessellation_ex(bm, looptris, BmeshCalcTessellationParams::default());
}

/// Beauty tessellation: avoids degenerate triangles (see header note).
pub fn bm_mesh_calc_tessellation_beauty(bm: &mut BmTessMesh, looptris: &mut [BmLoopTri]) {
    if bm.face_no.len() < bm.faces.len() {
        bm.face_no.resize(bm.faces.len(), [0.0; 3]);
    }
    let snapshot = BmTessMesh {
        vert_co: bm.vert_co.clone(),
        faces: bm.faces.clone(),
        face_no: bm.face_no.clone(),
    };
    let mut offset = 0usize;
    for fi in 0..snapshot.faces.len() {
        let mut no = snapshot.face_no[fi];
        offset += tessellate_face(&snapshot, fi, &mut looptris[offset..], &mut no, false, true);
    }
    debug_assert!(offset <= looptris.len());
}

/// Partial tessellation: only `faces` are rewritten, at their looptri
/// offsets (`first_loop - 2 * face_index`).
pub fn bm_mesh_calc_tessellation_with_partial_ex(
    bm: &mut BmTessMesh,
    looptris: &mut [BmLoopTri],
    faces: &[usize],
    params: BmeshCalcTessellationParams,
) {
    if faces.is_empty() {
        return; // avoid index work when there is nothing to do
    }
    if bm.face_no.len() < bm.faces.len() {
        bm.face_no.resize(bm.faces.len(), [0.0; 3]);
    }
    let snapshot = BmTessMesh {
        vert_co: bm.vert_co.clone(),
        faces: bm.faces.clone(),
        face_no: bm.face_no.clone(),
    };
    for &fi in faces {
        let offset = snapshot.first_loop(fi) - 2 * fi;
        let mut no = snapshot.face_no[fi];
        tessellate_face(&snapshot, fi, &mut looptris[offset..], &mut no, params.face_normals, false);
        if params.face_normals {
            bm.face_no[fi] = no;
        }
    }
}

pub fn bm_mesh_calc_tessellation_with_partial(
    bm: &mut BmTessMesh,
    looptris: &mut [BmLoopTri],
    faces: &[usize],
) {
    bm_mesh_calc_tessellation_with_partial_ex(
        bm,
        looptris,
        faces,
        BmeshCalcTessellationParams::default(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> BmTessMesh {
        BmTessMesh {
            vert_co: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2, 3]],
            face_no: vec![[0.0, 0.0, 1.0]],
        }
    }

    #[test]
    fn quad_and_normal() {
        let mut bm = quad_mesh();
        let mut tris = vec![[0; 3]; bm.looptri_count()];
        bm_mesh_calc_tessellation_ex(
            &mut bm,
            &mut tris,
            BmeshCalcTessellationParams { face_normals: true },
        );
        assert_eq!(tris, vec![[0, 1, 2], [0, 2, 3]]);
        assert_eq!(bm.face_no[0], [0.0, 0.0, 1.0]);
    }

    #[test]
    fn ngon_earclip_and_partial() {
        // Concave pentagon (arrowhead), one quad after it.
        let mut bm = BmTessMesh {
            vert_co: vec![
                [0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0],
                [1.0, 1.0, 0.0], [0.0, 2.0, 0.0],
                [3.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 1.0, 0.0], [3.0, 1.0, 0.0],
            ],
            faces: vec![vec![0, 1, 2, 3, 4], vec![5, 6, 7, 8]],
            face_no: vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
        };
        let mut tris = vec![[usize::MAX; 3]; bm.looptri_count()];
        assert_eq!(tris.len(), 5);
        bm_mesh_calc_tessellation_with_partial(&mut bm, &mut tris, &[1]);
        assert_eq!(tris[3], [5, 6, 7]);
        assert_eq!(tris[4], [5, 7, 8]);
        assert_eq!(tris[0], [usize::MAX; 3], "untouched face left alone");
        bm_mesh_calc_tessellation(&mut bm, &mut tris);
        for t in &tris[..3] {
            assert!(t.iter().all(|&l| l < 5));
        }
        let mut beauty = vec![[0; 3]; 5];
        bm_mesh_calc_tessellation_beauty(&mut bm, &mut beauty);
        assert_eq!(beauty[3], [5, 6, 7]);
    }
}
