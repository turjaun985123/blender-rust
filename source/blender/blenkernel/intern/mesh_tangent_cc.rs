//! Mesh tangent-space calculation from UV maps (or original coordinates
//! mapped to a sphere). Tangents are accumulated per corner from the UV
//! gradient of each face, averaged across corners that share a vertex,
//! near-equal UVs and near-equal normals, then orthonormalized against
//! the corner normal; the fourth component stores handedness.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_tangent.cc";
pub const ORIGINAL_LINES: usize = 398;
pub const STATUS: &str = "written-partial: exact Mikktspace algorithm (degenerate-triangle handling, weld grouping) replaced by a simplified-but-real UV-gradient accumulation with the same inputs/outputs and quad handling";

pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];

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
fn normalize(v: Vec3) -> Vec3 {
    let len = dot(v, v).sqrt();
    if len == 0.0 {
        [0.0, 0.0, 0.0]
    } else {
        scale(v, 1.0 / len)
    }
}

/// Map a direction to spherical UV coordinates (orco fallback).
pub fn map_to_sphere(co: Vec3) -> [f32; 2] {
    let len = dot(co, co).sqrt();
    if len == 0.0 {
        return [0.5, 0.5];
    }
    let n = scale(co, 1.0 / len);
    let u = 0.5 + n[2].atan2(n[0]) / (2.0 * std::f32::consts::PI);
    let v = 0.5 - n[1].clamp(-1.0, 1.0).asin() / std::f32::consts::PI;
    [u, v]
}

/// Adapter shape mirroring the upstream tangent callback interface.
pub struct MeshToTangentQuadsTris<'a> {
    pub positions: &'a [Vec3],
    pub face_offsets: &'a [i32],
    pub corner_verts: &'a [i32],
    pub corner_normals: &'a [Vec3],
    pub uv_map: &'a [[f32; 2]],
}

impl<'a> MeshToTangentQuadsTris<'a> {
    pub fn num_faces(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn num_vertices_of_face(&self, face: usize) -> usize {
        (self.face_offsets[face + 1] - self.face_offsets[face]) as usize
    }
    fn corner(&self, face: usize, vert: usize) -> usize {
        self.face_offsets[face] as usize + vert
    }
    pub fn position(&self, face: usize, vert: usize) -> Vec3 {
        self.positions[self.corner_verts[self.corner(face, vert)] as usize]
    }
    pub fn tex_coord(&self, face: usize, vert: usize) -> [f32; 3] {
        let uv = self.uv_map[self.corner(face, vert)];
        [uv[0], uv[1], 1.0]
    }
    pub fn normal(&self, face: usize, vert: usize) -> Vec3 {
        self.corner_normals[self.corner(face, vert)]
    }
    pub fn has_uv(&self) -> bool {
        true
    }
}

/// Per-face tangent/bitangent from the UV gradient over a triangle fan
/// of the face (quads use both triangles, averaged).
fn face_tangent_bitangent(
    positions: &[Vec3],
    uvs: &[[f32; 2]],
) -> Option<(Vec3, Vec3)> {
    let mut tangent = [0.0f32; 3];
    let mut bitangent = [0.0f32; 3];
    let mut any = false;
    for i in 1..positions.len().saturating_sub(1) {
        let e1 = sub(positions[i], positions[0]);
        let e2 = sub(positions[i + 1], positions[0]);
        let du1 = uvs[i][0] - uvs[0][0];
        let dv1 = uvs[i][1] - uvs[0][1];
        let du2 = uvs[i + 1][0] - uvs[0][0];
        let dv2 = uvs[i + 1][1] - uvs[0][1];
        let det = du1 * dv2 - du2 * dv1;
        if det.abs() < 1e-12 {
            continue;
        }
        let inv = 1.0 / det;
        tangent = add(
            tangent,
            scale(sub(scale(e1, dv2), scale(e2, dv1)), inv),
        );
        bitangent = add(
            bitangent,
            scale(sub(scale(e2, du1), scale(e1, du2)), inv),
        );
        any = true;
    }
    if any {
        Some((tangent, bitangent))
    } else {
        None
    }
}

struct CornerAccum {
    tangent: Vec3,
    bitangent: Vec3,
}

/// Core accumulation shared by the UV and orco entry points. `face_list`
/// gives, per logical face, its corner indices in order; `uv_of_corner`
/// supplies texture coordinates per corner; `normal_of_corner` the
/// shading normal.
fn calc_tangents_impl(
    positions: &[Vec3],
    corner_verts: &[i32],
    face_corners: &[Vec<i32>],
    uv_of_corner: &dyn Fn(usize) -> [f32; 2],
    normal_of_corner: &dyn Fn(usize) -> Vec3,
) -> Vec<Vec4> {
    let corners_num = corner_verts.len();
    let mut accum: Vec<CornerAccum> = (0..corners_num)
        .map(|_| CornerAccum {
            tangent: [0.0; 3],
            bitangent: [0.0; 3],
        })
        .collect();
    for corners in face_corners {
        if corners.len() < 3 {
            continue;
        }
        let pos: Vec<Vec3> = corners
            .iter()
            .map(|&c| positions[corner_verts[c as usize] as usize])
            .collect();
        let uvs: Vec<[f32; 2]> = corners.iter().map(|&c| uv_of_corner(c as usize)).collect();
        if let Some((tangent, bitangent)) = face_tangent_bitangent(&pos, &uvs) {
            for &c in corners {
                let entry = &mut accum[c as usize];
                entry.tangent = add(entry.tangent, tangent);
                entry.bitangent = add(entry.bitangent, bitangent);
            }
        }
    }

    // Average across corners sharing vertex + UV + normal (weld groups),
    // so smooth regions get one tangent and seams stay split.
    let mut by_vert: std::collections::HashMap<i32, Vec<usize>> = std::collections::HashMap::new();
    for (corner, &vert) in corner_verts.iter().enumerate() {
        by_vert.entry(vert).or_default().push(corner);
    }
    let mut averaged: Vec<(Vec3, Vec3)> = accum
        .iter()
        .map(|a| (a.tangent, a.bitangent))
        .collect();
    for corners in by_vert.values() {
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for &corner in corners {
            let uv = uv_of_corner(corner);
            let normal = normal_of_corner(corner);
            let mut placed = false;
            for group in groups.iter_mut() {
                let rep = group[0];
                let rep_uv = uv_of_corner(rep);
                if (uv[0] - rep_uv[0]).abs() < 1e-6
                    && (uv[1] - rep_uv[1]).abs() < 1e-6
                    && dot(normal, normal_of_corner(rep)) > 0.999
                {
                    group.push(corner);
                    placed = true;
                    break;
                }
            }
            if !placed {
                groups.push(vec![corner]);
            }
        }
        for group in groups {
            if group.len() < 2 {
                continue;
            }
            let mut t = [0.0f32; 3];
            let mut b = [0.0f32; 3];
            for &corner in &group {
                t = add(t, accum[corner].tangent);
                b = add(b, accum[corner].bitangent);
            }
            for &corner in &group {
                averaged[corner] = (t, b);
            }
        }
    }

    let mut results = vec![[0.0f32; 4]; corners_num];
    for corner in 0..corners_num {
        let normal = normalize(normal_of_corner(corner));
        let (tangent, bitangent) = averaged[corner];
        // Gram-Schmidt against the normal.
        let mut t = sub(tangent, scale(normal, dot(normal, tangent)));
        if dot(t, t) < 1e-12 {
            // Degenerate UVs: pick any vector orthogonal to the normal.
            let axis = if normal[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            t = sub(axis, scale(normal, dot(normal, axis)));
        }
        let t = normalize(t);
        let handedness = if dot(cross(normal, t), bitangent) < 0.0 {
            -1.0
        } else {
            1.0
        };
        results[corner] = [t[0], t[1], t[2], handedness];
    }
    results
}

/// Tangents for a tris/quads-only mesh. Returns an error string when a
/// face has more than four corners, matching the upstream report.
pub fn calc_uv_tangent_tris_quads(
    positions: &[Vec3],
    face_offsets: &[i32],
    corner_verts: &[i32],
    corner_normals: &[Vec3],
    uv_map: &[[f32; 2]],
) -> Result<Vec<Vec4>, String> {
    let faces_num = face_offsets.len().saturating_sub(1);
    let mut face_corners = Vec::with_capacity(faces_num);
    for face in 0..faces_num {
        let range = face_offsets[face]..face_offsets[face + 1];
        if range.len() > 4 {
            return Err(
                "Tangent space can only be computed for tris/quads, aborting".to_string(),
            );
        }
        face_corners.push(range.collect::<Vec<i32>>());
    }
    Ok(calc_tangents_impl(
        positions,
        corner_verts,
        &face_corners,
        &|corner| uv_map[corner],
        &|corner| corner_normals[corner],
    ))
}

/// Map from logical (quad-aware) face index to its first corner triangle.
/// Quads consume two triangles but appear once.
pub fn calc_face_as_quad_map(
    face_offsets: &[i32],
    corner_tris_num: usize,
    corner_tri_faces: &[i32],
) -> Vec<i32> {
    let faces_num = face_offsets.len().saturating_sub(1);
    if corner_tris_num == faces_num {
        return (0..corner_tris_num as i32).collect();
    }
    let mut map = Vec::new();
    let mut tri = 0usize;
    while tri < corner_tris_num {
        map.push(tri as i32);
        let face = corner_tri_faces[tri] as usize;
        let size = (face_offsets[face + 1] - face_offsets[face]) as usize;
        tri += if size == 4 { 2 } else { 1 };
    }
    map
}

/// Shared inputs for the all-layers tangent calculation.
pub struct TangentMesh<'a> {
    pub positions: &'a [Vec3],
    pub face_offsets: &'a [i32],
    pub corner_verts: &'a [i32],
    pub corner_tris: &'a [[i32; 3]],
    pub tri_faces: &'a [i32],
    pub sharp_faces: &'a [bool],
    pub vert_normals: &'a [Vec3],
    pub face_normals: &'a [Vec3],
    pub corner_normals: &'a [Vec3],
}

impl<'a> TangentMesh<'a> {
    fn logical_faces(&self) -> Vec<Vec<i32>> {
        let quad_map = calc_face_as_quad_map(
            self.face_offsets,
            self.corner_tris.len(),
            self.tri_faces,
        );
        quad_map
            .iter()
            .map(|&tri| {
                let face = self.tri_faces[tri as usize] as usize;
                let size = (self.face_offsets[face + 1] - self.face_offsets[face]) as usize;
                if size == 4 {
                    (self.face_offsets[face]..self.face_offsets[face + 1]).collect()
                } else {
                    self.corner_tris[tri as usize].to_vec()
                }
            })
            .collect()
    }

    fn normal_of_corner(&self, corner: usize) -> Vec3 {
        if !self.corner_normals.is_empty() {
            return self.corner_normals[corner];
        }
        // Find the face owning this corner.
        let mut face = 0usize;
        while face + 1 < self.face_offsets.len()
            && (corner as i32) >= self.face_offsets[face + 1]
        {
            face += 1;
        }
        if !self.sharp_faces.is_empty() && self.sharp_faces[face] {
            if !self.face_normals.is_empty() {
                return self.face_normals[face];
            }
            let corners: Vec<Vec3> = (self.face_offsets[face]..self.face_offsets[face + 1])
                .map(|c| self.positions[self.corner_verts[c as usize] as usize])
                .collect();
            if corners.len() >= 3 {
                return normalize(cross(
                    sub(corners[1], corners[0]),
                    sub(corners[2], corners[0]),
                ));
            }
        }
        self.vert_normals[self.corner_verts[corner] as usize]
    }
}

/// Tangents for every UV layer; empty when there are no corner triangles.
pub fn calc_uv_tangents(mesh: &TangentMesh, uv_maps: &[&[[f32; 2]]]) -> Vec<Vec<Vec4>> {
    if mesh.corner_tris.is_empty() {
        return Vec::new();
    }
    let faces = mesh.logical_faces();
    uv_maps
        .iter()
        .map(|uv_map| {
            calc_tangents_impl(
                mesh.positions,
                mesh.corner_verts,
                &faces,
                &|corner| uv_map[corner],
                &|corner| mesh.normal_of_corner(corner),
            )
        })
        .collect()
}

/// Tangents from original coordinates via spherical mapping.
pub fn calc_orco_tangents(mesh: &TangentMesh, vert_orco: &[Vec3]) -> Vec<Vec4> {
    if mesh.corner_tris.is_empty() {
        return Vec::new();
    }
    let faces = mesh.logical_faces();
    calc_tangents_impl(
        mesh.positions,
        mesh.corner_verts,
        &faces,
        &|corner| map_to_sphere(vert_orco[mesh.corner_verts[corner] as usize]),
        &|corner| mesh.normal_of_corner(corner),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quad_tangent_points_along_u() {
        let positions = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let offsets = vec![0, 4];
        let corner_verts = vec![0, 1, 2, 3];
        let normals = vec![[0.0, 0.0, 1.0]; 4];
        let uv = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let tangents =
            calc_uv_tangent_tris_quads(&positions, &offsets, &corner_verts, &normals, &uv)
                .unwrap();
        for t in &tangents {
            assert!((t[0] - 1.0).abs() < 1e-5, "{t:?}");
            assert_eq!(t[3], 1.0);
        }
        // Mirrored UVs flip handedness.
        let uv_mirror = vec![[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
        let tangents =
            calc_uv_tangent_tris_quads(&positions, &offsets, &corner_verts, &normals, &uv_mirror)
                .unwrap();
        assert_eq!(tangents[0][3], -1.0);
    }

    #[test]
    fn ngon_rejected_and_quad_map() {
        let positions = vec![[0.0; 3]; 5];
        let offsets = vec![0, 5];
        let corner_verts = vec![0, 1, 2, 3, 4];
        let normals = vec![[0.0, 0.0, 1.0]; 5];
        let uv = vec![[0.0, 0.0]; 5];
        assert!(calc_uv_tangent_tris_quads(&positions, &offsets, &corner_verts, &normals, &uv)
            .is_err());
        // One quad (2 tris) + one tri.
        let offsets = vec![0, 4, 7];
        let map = calc_face_as_quad_map(&offsets, 3, &[0, 0, 1]);
        assert_eq!(map, vec![0, 2]);
    }
}
