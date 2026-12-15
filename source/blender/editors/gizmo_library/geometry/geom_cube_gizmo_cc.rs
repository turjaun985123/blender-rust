//! Unit-cube preset mesh for gizmos (8 corners, 12 triangles).
pub const ORIGINAL_PATH: &str = "source/blender/editors/gizmo_library/geometry/geom_cube_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub struct CubeGeom { pub verts: Vec<[f32; 3]>, pub normals: Vec<[f32; 3]>, pub indices: Vec<u16> }

/// Corners at (+-1,+-1,+-1); normals along the corner diagonal
/// (the original shades the cube smooth, not per-face).
pub fn wm_gizmo_geom_data_cube() -> CubeGeom {
    let mut verts = Vec::with_capacity(8);
    let mut normals = Vec::with_capacity(8);
    let inv = 1.0f32 / 3.0f32.sqrt();
    for (x, y, z) in [
        (1.0, 1.0, -1.0), (1.0, -1.0, -1.0), (-1.0, -1.0, -1.0), (-1.0, 1.0, -1.0),
        (1.0, 1.0, 1.0), (1.0, -1.0, 1.0), (-1.0, -1.0, 1.0), (-1.0, 1.0, 1.0),
    ] {
        verts.push([x, y, z]);
        normals.push([x * inv, y * inv, z * inv]);
    }
    let indices = vec![
        1, 2, 3, 0, 1, 3, 7, 6, 5, 4, 7, 5, 4, 5, 1, 0, 4, 1,
        5, 6, 2, 1, 5, 2, 2, 6, 7, 3, 2, 7, 0, 3, 7, 4, 0, 7,
    ];
    CubeGeom { verts, normals, indices }
}
impl CubeGeom {
    pub fn nverts(&self) -> usize { self.verts.len() }
    pub fn ntris(&self) -> usize { self.indices.len() / 3 }
    pub fn face_normal(&self, tri: usize) -> [f32; 3] {
        let t = &self.indices[tri * 3..tri * 3 + 3];
        let (a, b, c) = (self.verts[t[0] as usize], self.verts[t[1] as usize], self.verts[t[2] as usize]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9);
        [n[0] / len, n[1] / len, n[2] / len]
    }
    pub fn signed_volume(&self) -> f32 {
        let mut vol = 0.0;
        for t in self.indices.chunks_exact(3) {
            let (a, b, c) = (self.verts[t[0] as usize], self.verts[t[1] as usize], self.verts[t[2] as usize]);
            vol += a[0] * (b[1] * c[2] - b[2] * c[1])
                 - a[1] * (b[0] * c[2] - b[2] * c[0])
                 + a[2] * (b[0] * c[1] - b[1] * c[0]);
        }
        vol / 6.0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cube_shape() {
        let g = wm_gizmo_geom_data_cube();
        assert_eq!((g.nverts(), g.ntris()), (8, 12));
        assert!((g.signed_volume().abs() - 8.0).abs() < 1e-4);
        for t in 0..12 {
            assert_eq!(g.face_normal(t).iter().filter(|v| v.abs() > 0.99).count(), 1);
        }
    }
}
