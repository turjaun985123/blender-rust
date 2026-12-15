//! Arrow preset mesh: octagonal shaft plus conical head along +Z.
//! Dimensions are load-bearing: arrow3d selection code uses them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/gizmo_library/geometry/geom_arrow_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";

pub const SHAFT_RADIUS: f32 = 0.012320;
pub const HEAD_RADIUS: f32 = 0.072555;
pub const HEAD_BASE_Z: f32 = 0.974306;
pub const TIP_Z: f32 = 1.268098;
pub const SIDES: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct ArrowGeom { pub verts: Vec<[f32; 3]>, pub normals: Vec<[f32; 3]>, pub indices: Vec<u16> }

fn ring(radius: f32, z: f32, verts: &mut Vec<[f32; 3]>) {
    for i in 0..SIDES {
        let a = std::f32::consts::FRAC_PI_2 - i as f32 * std::f32::consts::TAU / SIDES as f32;
        verts.push([radius * a.cos(), radius * a.sin(), z]);
    }
}
/// 25 verts (shaft base, shaft top, head base, tip), 46 triangles:
/// shaft 16, head underside 16, cone 8, base cap fan 6.
pub fn wm_gizmo_geom_data_arrow() -> ArrowGeom {
    let mut verts = Vec::with_capacity(25);
    ring(SHAFT_RADIUS, 0.0, &mut verts);
    ring(SHAFT_RADIUS, HEAD_BASE_Z, &mut verts);
    ring(HEAD_RADIUS, HEAD_BASE_Z, &mut verts);
    verts.push([0.0, 0.0, TIP_Z]);
    let mut indices: Vec<u16> = Vec::with_capacity(46 * 3);
    for i in 0..SIDES {
        let j = (i + 1) % SIDES;
        let (i, j) = (i as u16, j as u16);
        indices.extend_from_slice(&[i, j, 8 + j, i, 8 + j, 8 + i]);
        indices.extend_from_slice(&[8 + i, 8 + j, 16 + j, 8 + i, 16 + j, 16 + i]);
        indices.extend_from_slice(&[16 + i, 16 + j, 24]);
    }
    for i in 1..SIDES - 1 {
        indices.extend_from_slice(&[0, (i + 1) as u16, i as u16]);
    }
    let mut normals = Vec::with_capacity(25);
    for (ring_i, tilt) in [(0usize, -0.63f32), (1, -0.80), (2, -0.54)] {
        for i in 0..SIDES {
            let v = verts[ring_i * SIDES + i];
            let r = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-9);
            let radial = (1.0 - tilt * tilt).sqrt();
            normals.push([v[0] / r * radial, v[1] / r * radial, tilt]);
        }
    }
    normals.push([0.0, 0.0, 1.0]);
    ArrowGeom { verts, normals, indices }
}
impl ArrowGeom {
    pub fn nverts(&self) -> usize { self.verts.len() }
    pub fn ntris(&self) -> usize { self.indices.len() / 3 }
    pub fn radius_at(&self, z: f32) -> f32 {
        if !(0.0..=TIP_Z).contains(&z) { 0.0 }
        else if z <= HEAD_BASE_Z { SHAFT_RADIUS }
        else { HEAD_RADIUS * (TIP_Z - z) / (TIP_Z - HEAD_BASE_Z) }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrow_shape() {
        let g = wm_gizmo_geom_data_arrow();
        assert_eq!((g.nverts(), g.ntris()), (25, 46));
        assert!(g.indices.iter().all(|&i| (i as usize) < 25));
        assert!((g.radius_at(0.5) - SHAFT_RADIUS).abs() < 1e-6);
        assert!(g.radius_at(TIP_Z).abs() < 1e-6);
    }
}
