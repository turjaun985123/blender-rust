//! Coordinate helpers shared by subdivision code: ptex/grid/quad-corner
//! UV conversions, crease/sharpness conversion, bilinear quad weights.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_inline.hh";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 {
    pub x: f32,
    pub y: f32,
}
impl Float2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
impl Float4 {
    pub fn sum(self) -> f32 {
        self.x + self.y + self.z + self.w
    }
    pub fn as_array(self) -> [f32; 4] {
        [self.x, self.y, self.z, self.w]
    }
}

/// Ptex UVs run opposite to multires grid UVs on both axes (and swap).
pub fn ptex_face_uv_to_grid_uv(ptex_u: f32, ptex_v: f32) -> (f32, f32) {
    (1.0 - ptex_v, 1.0 - ptex_u)
}
pub fn ptex_face_uv_to_grid_uv2(ptex_uv: Float2) -> Float2 {
    Float2::new(1.0 - ptex_uv.y, 1.0 - ptex_uv.x)
}
/// Inverse of the above; the transform is its own inverse.
pub fn grid_uv_to_ptex_face_uv(grid_u: f32, grid_v: f32) -> (f32, f32) {
    (1.0 - grid_v, 1.0 - grid_u)
}

/// Grid points along one side at `level` (level 1 = one quad = 2).
pub fn grid_size_from_level(level: i32) -> i32 {
    debug_assert!(level >= 1);
    (1 << (level - 1)) + 1
}

/// Which quad quadrant `(u, v)` lies in, plus UV remapped into that
/// corner's unit square rotated so the corner is at the origin.
pub fn rotate_quad_to_corner(quad_u: f32, quad_v: f32) -> (i32, f32, f32) {
    if quad_u <= 0.5 && quad_v <= 0.5 {
        (0, 2.0 * quad_u, 2.0 * quad_v)
    } else if quad_u > 0.5 && quad_v <= 0.5 {
        (1, 2.0 * quad_v, 2.0 * (1.0 - quad_u))
    } else if quad_u > 0.5 && quad_v > 0.5 {
        (2, 2.0 * (1.0 - quad_u), 2.0 * (1.0 - quad_v))
    } else {
        debug_assert!(quad_u <= 0.5 && quad_v >= 0.5);
        (3, 2.0 * (1.0 - quad_v), 2.0 * quad_u)
    }
}

pub fn rotate_quad_to_corner_at(corner: i32, quad: Float2) -> Float2 {
    match corner {
        0 => Float2::new(2.0 * quad.x, 2.0 * quad.y),
        1 => Float2::new(2.0 * quad.y, 2.0 * (1.0 - quad.x)),
        2 => Float2::new(2.0 * (1.0 - quad.x), 2.0 * (1.0 - quad.y)),
        _ => {
            debug_assert_eq!(corner, 3);
            Float2::new(2.0 * (1.0 - quad.y), 2.0 * quad.x)
        }
    }
}

/// Map a corner-grid UV back into whole-quad UV space.
pub fn rotate_grid_to_quad(corner: i32, grid_u: f32, grid_v: f32) -> (f32, f32) {
    match corner {
        0 => (0.5 - grid_v * 0.5, 0.5 - grid_u * 0.5),
        1 => (0.5 + grid_u * 0.5, 0.5 - grid_v * 0.5),
        2 => (0.5 + grid_v * 0.5, 0.5 + grid_u * 0.5),
        _ => {
            debug_assert_eq!(corner, 3);
            (0.5 - grid_u * 0.5, 0.5 + grid_v * 0.5)
        }
    }
}

/// Crease [0,1] maps quadratically to OpenSubdiv sharpness (1 -> 10).
pub fn crease_to_sharpness(crease: f32) -> f32 {
    crease * crease * 10.0
}
pub fn sharpness_to_crease(sharpness: f32) -> f32 {
    (sharpness * 0.1).sqrt()
}

/// Bilinear corner weights at (u,v), ordered (0,0),(1,0),(1,1),(0,1).
pub fn quad_weights_from_uv(u: f32, v: f32) -> Float4 {
    Float4 {
        x: (1.0 - u) * (1.0 - v),
        y: u * (1.0 - v),
        z: u * v,
        w: (1.0 - u) * v,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trips() {
        let (gu, gv) = ptex_face_uv_to_grid_uv(0.25, 0.75);
        assert_eq!(grid_uv_to_ptex_face_uv(gu, gv), (0.25, 0.75));
        assert_eq!(grid_size_from_level(1), 2);
        assert_eq!(grid_size_from_level(5), 17);
        for c in [0.0f32, 0.5, 1.0] {
            assert!((sharpness_to_crease(crease_to_sharpness(c)) - c).abs() < 1e-6);
        }
    }
    #[test]
    fn corners_and_weights() {
        assert_eq!(rotate_quad_to_corner(0.25, 0.25), (0, 0.5, 0.5));
        assert_eq!(rotate_quad_to_corner(0.75, 0.25).0, 1);
        assert_eq!(rotate_quad_to_corner(0.75, 0.75).0, 2);
        assert_eq!(rotate_quad_to_corner(0.25, 0.75).0, 3);
        assert!((quad_weights_from_uv(0.3, 0.7).sum() - 1.0).abs() < 1e-6);
        assert_eq!(quad_weights_from_uv(1.0, 1.0).z, 1.0);
    }
}
