//! Dial preset mesh: hexagonal-profile torus (ring) in the XY plane.
//! Original table: 192 verts / 384 tris = 32 segments x 6 profile pts.
pub const ORIGINAL_PATH: &str = "source/blender/editors/gizmo_library/geometry/geom_dial_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 283;
pub const STATUS: &str = "written";

pub const SEGMENTS: usize = 32;
pub const CENTER_RADIUS: f32 = 1.0;
pub const PROFILE: [(f32, f32); 6] = [
    (0.034, 0.0), (0.017, 0.029445), (-0.017, 0.029445),
    (-0.034, 0.0), (-0.017, -0.029445), (0.017, -0.029445),
];
#[derive(Clone, Debug, PartialEq)]
pub struct DialGeom { pub verts: Vec<[f32; 3]>, pub normals: Vec<[f32; 3]>, pub indices: Vec<u16> }

pub fn wm_gizmo_geom_data_dial() -> DialGeom {
    let mut verts = Vec::with_capacity(SEGMENTS * 6);
    let mut normals = Vec::with_capacity(SEGMENTS * 6);
    for s in 0..SEGMENTS {
        let a = s as f32 * std::f32::consts::TAU / SEGMENTS as f32;
        let (sin, cos) = a.sin_cos();
        for &(dr, z) in &PROFILE {
            let r = CENTER_RADIUS + dr;
            verts.push([r * cos, r * sin, z]);
            let tube_r = (dr * dr + z * z).sqrt().max(1e-9);
            normals.push([dr / tube_r * cos, dr / tube_r * sin, z / tube_r]);
        }
    }
    let mut indices = Vec::with_capacity(SEGMENTS * 36);
    for s in 0..SEGMENTS {
        let next = (s + 1) % SEGMENTS;
        for p in 0..6 {
            let q = (p + 1) % 6;
            let (a, b, c, d) = ((s * 6 + p) as u16, (next * 6 + p) as u16,
                                (next * 6 + q) as u16, (s * 6 + q) as u16);
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    DialGeom { verts, normals, indices }
}
impl DialGeom {
    pub fn nverts(&self) -> usize { self.verts.len() }
    pub fn ntris(&self) -> usize { self.indices.len() / 3 }
    pub fn distance_to_ring(&self, p: [f32; 3]) -> f32 {
        let radial = (p[0] * p[0] + p[1] * p[1]).sqrt();
        ((radial - CENTER_RADIUS).powi(2) + p[2] * p[2]).sqrt()
    }
    pub fn max_radius(&self) -> f32 {
        self.verts.iter().map(|v| (v[0] * v[0] + v[1] * v[1]).sqrt()).fold(0.0, f32::max)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dial_shape() {
        let g = wm_gizmo_geom_data_dial();
        assert_eq!((g.nverts(), g.ntris()), (192, 384));
        assert!((g.max_radius() - 1.034).abs() < 1e-5);
        assert!(g.distance_to_ring([1.0, 0.0, 0.0]) < 1e-6);
    }
}
