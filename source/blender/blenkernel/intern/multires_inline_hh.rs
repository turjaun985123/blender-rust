//! Tangent-frame construction for multires grid corners.
//!
//! A displacement grid sits on one corner of a base face. Depending on which
//! corner, the grid's local axes point along (or against) the surface
//! derivatives `dP/du` and `dP/dv`; this builds the orthonormal frame that
//! maps tangent-space displacement back to object space.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_inline.hh";
pub const ORIGINAL_LINES: usize = 49;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];

/// Column frame: `axes[0]` is X, `axes[1]` is Y, `axes[2]` is Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TangentMatrix {
    pub axes: [Vec3; 3],
}

fn neg(v: Vec3) -> Vec3 {
    [-v[0], -v[1], -v[2]]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: Vec3) -> Vec3 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        [0.0; 3]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// Build the tangent frame for base-face `corner` (0..=3). The corner picks
/// which derivative (and sign) feeds X and Y; Z is the normalized cross
/// product. `None` for an out-of-range corner instead of an assert.
pub fn construct_tangent_matrix(dp_du: Vec3, dp_dv: Vec3, corner: i32) -> Option<TangentMatrix> {
    let (x, y) = match corner {
        0 => (neg(dp_dv), neg(dp_du)),
        1 => (dp_du, neg(dp_dv)),
        2 => (dp_dv, dp_du),
        3 => (neg(dp_du), dp_dv),
        _ => return None,
    };
    Some(TangentMatrix {
        axes: [normalize(x), normalize(y), normalize(cross(dp_du, dp_dv))],
    })
}

impl TangentMatrix {
    pub fn transform_direction(&self, d: Vec3) -> Vec3 {
        let mut out = [0.0f32; 3];
        for axis in 0..3 {
            for c in 0..3 {
                out[c] += self.axes[axis][c] * d[axis];
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corner_frames() {
        let m = construct_tangent_matrix([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1).unwrap();
        assert_eq!(m.axes, [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(m.transform_direction([2.0, 3.0, 4.0]), [2.0, -3.0, 4.0]);
        let du = [2.0, 0.0, 0.0];
        let dv = [0.0, 2.0, 0.0];
        assert_eq!(construct_tangent_matrix(du, dv, 0).unwrap().axes[0], [0.0, -1.0, 0.0]);
        assert_eq!(construct_tangent_matrix(du, dv, 2).unwrap().axes[1], [1.0, 0.0, 0.0]);
        assert_eq!(construct_tangent_matrix(du, dv, 3).unwrap().axes[0], [-1.0, 0.0, 0.0]);
        assert!(construct_tangent_matrix(du, dv, 4).is_none());
    }
}
