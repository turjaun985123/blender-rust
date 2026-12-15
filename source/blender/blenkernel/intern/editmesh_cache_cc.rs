//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/editmesh_cache.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! `MeshWrapperCacheData`: lazily derived face/vert normals, face
//! centers and bounds for an edit-mesh wrapper, computed from an
//! optional overridden vertex-position array (`vert_positions`).
//! BMesh is a local value type (verts + face corner vert indices);
//! element-index bookkeeping upstream is plain indexing here.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/editmesh_cache.cc";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";

pub type Float3 = [f32; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds {
    pub min: Float3,
    pub max: Float3,
}

/// Local BMesh stand-in: vertex coordinates plus faces as ordered
/// corner vertex indices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMesh {
    pub vert_coords: Vec<Float3>,
    pub faces: Vec<Vec<usize>>,
}

impl BMesh {
    pub fn totvert(&self) -> usize {
        self.vert_coords.len()
    }
    pub fn totface(&self) -> usize {
        self.faces.len()
    }
}

/// Cached derived data. Empty vectors mean "not computed yet", exactly
/// like upstream; `bounds` is only copied when it was already cached.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshWrapperCacheData {
    pub vert_positions: Vec<Float3>,
    pub vert_normals: Vec<Float3>,
    pub face_normals: Vec<Float3>,
    pub face_centers: Vec<Float3>,
    pub bounds: Option<Bounds>,
}

impl MeshWrapperCacheData {
    /// Copy constructor: arrays are duplicated; bounds only when the
    /// source had them cached (upstream `bounds_mutex.is_cached()`).
    pub fn copy_from(other: &MeshWrapperCacheData) -> Self {
        Self {
            vert_positions: other.vert_positions.clone(),
            vert_normals: other.vert_normals.clone(),
            face_normals: other.face_normals.clone(),
            face_centers: other.face_centers.clone(),
            bounds: other.bounds,
        }
    }
}

fn add(a: Float3, b: Float3) -> Float3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn cross(a: Float3, b: Float3) -> Float3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: Float3) -> Float3 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 0.0, 0.0]
    }
}

/// Newell normal of a polygon given its corner positions
/// (`BM_face_calc_normal_vcos`).
fn face_normal_vcos(face: &[usize], positions: &[Float3]) -> Float3 {
    let mut normal = [0.0f32; 3];
    for i in 0..face.len() {
        let cur = positions[face[i]];
        let next = positions[face[(i + 1) % face.len()]];
        normal = add(normal, cross(cur, next));
    }
    normalize(normal)
}

/// Face normals, computed only when overridden positions exist and
/// the cache is empty; otherwise returns whatever is cached
/// (possibly empty).
pub fn bke_editmesh_cache_ensure_face_normals<'a>(
    bm: &BMesh,
    emd: &'a mut MeshWrapperCacheData,
) -> &'a [Float3] {
    if emd.vert_positions.is_empty() || !emd.face_normals.is_empty() {
        return &emd.face_normals;
    }
    emd.face_normals = bm
        .faces
        .iter()
        .map(|face| face_normal_vcos(face, &emd.vert_positions))
        .collect();
    &emd.face_normals
}

/// Vertex normals from face normals (`BM_verts_calc_normal_vcos`:
/// unweighted accumulation of incident face normals, normalized).
/// Same early-out conditions as face normals.
pub fn bke_editmesh_cache_ensure_vert_normals<'a>(
    bm: &BMesh,
    emd: &'a mut MeshWrapperCacheData,
) -> &'a [Float3] {
    if emd.vert_positions.is_empty() || !emd.vert_normals.is_empty() {
        return &emd.vert_normals;
    }
    let face_normals: Vec<Float3> =
        bke_editmesh_cache_ensure_face_normals(bm, emd).to_vec();
    let mut vert_normals = vec![[0.0f32; 3]; bm.totvert()];
    for (face, normal) in bm.faces.iter().zip(face_normals.iter()) {
        for &vert in face {
            if vert < vert_normals.len() {
                vert_normals[vert] = add(vert_normals[vert], *normal);
            }
        }
    }
    for normal in &mut vert_normals {
        *normal = normalize(*normal);
    }
    emd.vert_normals = vert_normals;
    &emd.vert_normals
}

/// Median face centers. Uses BMesh coordinates when there is no
/// position override, the override otherwise. Unlike normals this
/// computes even without an override.
pub fn bke_editmesh_cache_ensure_face_centers<'a>(
    bm: &BMesh,
    emd: &'a mut MeshWrapperCacheData,
) -> &'a [Float3] {
    if !emd.face_centers.is_empty() {
        return &emd.face_centers;
    }
    let positions: &[Float3] = if emd.vert_positions.is_empty() {
        &bm.vert_coords
    } else {
        &emd.vert_positions
    };
    emd.face_centers = bm
        .faces
        .iter()
        .map(|face| {
            if face.is_empty() {
                return [0.0; 3];
            }
            let mut center = [0.0f32; 3];
            for &vert in face {
                center = add(center, positions[vert]);
            }
            let inv = 1.0 / face.len() as f32;
            [center[0] * inv, center[1] * inv, center[2] * inv]
        })
        .collect();
    &emd.face_centers
}

/// Bounds over overridden positions if present, else BMesh coords.
/// `None` for an empty mesh.
pub fn bke_editmesh_cache_calc_minmax(
    bm: &BMesh,
    emd: &MeshWrapperCacheData,
) -> Option<Bounds> {
    if bm.totvert() == 0 {
        return None;
    }
    let positions: &[Float3] = if emd.vert_positions.is_empty() {
        &bm.vert_coords
    } else {
        &emd.vert_positions
    };
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for pos in positions {
        for axis in 0..3 {
            min[axis] = min[axis].min(pos[axis]);
            max[axis] = max[axis].max(pos[axis]);
        }
    }
    Some(Bounds { min, max })
}
#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> BMesh {
        BMesh {
            vert_coords: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            faces: vec![vec![0, 1, 2, 3]],
        }
    }

    #[test]
    fn normals_need_override_positions() {
        let bm = quad_mesh();
        let mut emd = MeshWrapperCacheData::default();
        assert!(bke_editmesh_cache_ensure_face_normals(&bm, &mut emd).is_empty());
        assert!(bke_editmesh_cache_ensure_vert_normals(&bm, &mut emd).is_empty());
        // Centers and bounds still work from BMesh coords.
        assert_eq!(bke_editmesh_cache_ensure_face_centers(&bm, &mut emd)[0], [0.5, 0.5, 0.0]);
        let bounds = bke_editmesh_cache_calc_minmax(&bm, &emd).unwrap();
        assert_eq!(bounds.min, [0.0, 0.0, 0.0]);
        assert_eq!(bounds.max, [1.0, 1.0, 0.0]);
    }

    #[test]
    fn normals_from_override_and_caching() {
        let bm = quad_mesh();
        let mut emd = MeshWrapperCacheData {
            vert_positions: bm.vert_coords.clone(),
            ..Default::default()
        };
        assert_eq!(bke_editmesh_cache_ensure_face_normals(&bm, &mut emd)[0], [0.0, 0.0, 1.0]);
        let vert_normals = bke_editmesh_cache_ensure_vert_normals(&bm, &mut emd).to_vec();
        assert_eq!(vert_normals, vec![[0.0, 0.0, 1.0]; 4]);
        // Cached: a second call does not recompute even if positions move.
        emd.vert_positions[0][2] = 5.0;
        assert_eq!(bke_editmesh_cache_ensure_face_normals(&bm, &mut emd)[0], [0.0, 0.0, 1.0]);
    }

    #[test]
    fn empty_mesh_has_no_bounds() {
        let bm = BMesh::default();
        assert_eq!(bke_editmesh_cache_calc_minmax(&bm, &MeshWrapperCacheData::default()), None);
    }
}
