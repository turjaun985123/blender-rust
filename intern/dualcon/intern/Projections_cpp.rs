//! Cube/triangle separating-axis projections for scan conversion:
//! the corner/center/edge/face maps, axis construction, and
//! `CubeTriangleIsect` (construction, child shrinking, box mask,
//! shifting, intersection and primary-edge intersection tests).
//!
//! Dual-contouring conversion (write-only batch DUA2): integer (`i64`)
//! projection arithmetic exactly as upstream — axes 0-2 cube face
//! normals, 3 triangle normal, 4-12 triangle-edge x face-normal
//! crosses; octant numbering `x` = bit 2, `y` = bit 1, `z` = bit 0.
//! Tables are extracted fully as data. The shared `inherit` pointer
//! is an `Rc`. Types are self-contained copies of `Projections_h.rs`.

use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/Projections.cpp";
pub const ORIGINAL_LINES: u32 = 346;
pub const STATUS: &str = "written";

/// Number of separating axes (see module docs).
pub const NUM_AXES: usize = 13;

/// Corner offsets of the unit cube, octant order (x = bit 2).
pub const VERTMAP: [[i32; 3]; 8] = [
    [0, 0, 0],
    [0, 0, 1],
    [0, 1, 0],
    [0, 1, 1],
    [1, 0, 0],
    [1, 0, 1],
    [1, 1, 0],
    [1, 1, 1],
];

/// `centmap[i][j][k]` = corner pair bracketing child cell `(i,j,k)`
/// relative position (0 = low half, 1 = center, 2 = high half) per axis.
pub const CENTMAP: [[[[i32; 2]; 3]; 3]; 3] = [
    [
        [[0, 0], [0, 1], [1, 1]],
        [[0, 2], [0, 3], [1, 3]],
        [[2, 2], [2, 3], [3, 3]],
    ],
    [
        [[0, 4], [0, 5], [1, 5]],
        [[0, 6], [0, 7], [1, 7]],
        [[2, 6], [2, 7], [3, 7]],
    ],
    [
        [[4, 4], [4, 5], [5, 5]],
        [[4, 6], [4, 7], [5, 7]],
        [[6, 6], [6, 7], [7, 7]],
    ],
];

/// The 12 cube edges as corner pairs: 4 along x, 4 along y, 4 along z.
pub const EDGEMAP: [[i32; 2]; 12] = [
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],
    [0, 2],
    [1, 3],
    [4, 6],
    [5, 7],
    [0, 1],
    [2, 3],
    [4, 5],
    [6, 7],
];

/// The 6 cube faces as corner quadruples (x-, x+, y-, y+, z-, z+).
pub const FACEMAP: [[i32; 4]; 6] = [
    [0, 1, 2, 3],
    [4, 5, 6, 7],
    [0, 1, 4, 5],
    [2, 3, 6, 7],
    [0, 2, 4, 6],
    [1, 3, 5, 7],
];

fn cross_product_i64(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn cross_product_f64(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot_product(a: [i64; 3], b: [i64; 3]) -> i64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize(a: &mut [f64; 3]) {
    let mag = a[0] * a[0] + a[1] * a[1] + a[2] * a[2];
    if mag > 0.0 {
        let mag = mag.sqrt();
        a[0] /= mag;
        a[1] /= mag;
        a[2] /= mag;
    }
}

/// Create the 13 projection axes for a triangle (see module docs).
fn create_projection_axes(tri: &[[i64; 3]; 3]) -> [[i64; 3]; NUM_AXES] {
    let mut axes = [[0i64; 3]; NUM_AXES];
    axes[0] = [1, 0, 0];
    axes[1] = [0, 1, 0];
    axes[2] = [0, 0, 1];

    let mut tri_edges = [[0i64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            tri_edges[i][j] = tri[(i + 1) % 3][j] - tri[i][j];
        }
    }

    axes[3] = cross_product_i64(tri_edges[0], tri_edges[1]);

    let mut ct = 4;
    for i in 0..3 {
        for j in 0..3 {
            axes[ct] = cross_product_i64(axes[j], tri_edges[i]);
            ct += 1;
        }
    }
    axes
}

/// Inheritable triangle projection (stand-in copy of the header type).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TriangleProjection {
    pub tri_proj: [[i64; 2]; NUM_AXES],
    pub norm: [f64; 3],
    pub index: i32,
}

/// Per-axis cube projection (stand-in copy of the header type).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubeProjection {
    pub origin: i64,
    pub edges: [i64; 3],
    pub min: i64,
    pub max: i64,
}

/// Cube/triangle intersection test state.
#[derive(Clone, Debug)]
pub struct CubeTriangleIsect {
    pub inherit: Rc<TriangleProjection>,
    pub cube_proj: [CubeProjection; NUM_AXES],
}

impl CubeTriangleIsect {
    /// Construction from an axis-aligned cube (`cube[0]`/`cube[1]` =
    /// min/max corners) and a triangle, in integer grid coordinates.
    /// `error` is unused upstream.
    pub fn new(cube: [[i64; 3]; 2], tri: [[i64; 3]; 3], _error: i64, triind: i32) -> Self {
        let axes = create_projection_axes(&tri);

        // Normalized face normal.
        let dedge1 = [
            (tri[1][0] - tri[0][0]) as f64,
            (tri[1][1] - tri[0][1]) as f64,
            (tri[1][2] - tri[0][2]) as f64,
        ];
        let dedge2 = [
            (tri[2][0] - tri[1][0]) as f64,
            (tri[2][1] - tri[1][1]) as f64,
            (tri[2][2] - tri[1][2]) as f64,
        ];
        let mut norm = cross_product_f64(dedge1, dedge2);
        normalize(&mut norm);

        let mut cubeedge = [[0i64; 3]; 3];
        for i in 0..3 {
            cubeedge[i][i] = cube[1][i] - cube[0][i];
        }

        // Project the cube onto each axis.
        let mut cube_proj = [CubeProjection::default(); NUM_AXES];
        for axis in 0..NUM_AXES {
            let proj = &mut cube_proj[axis];
            proj.origin = dot_product(axes[axis], cube[0]);
            for i in 0..3 {
                proj.edges[i] = dot_product(axes[axis], cubeedge[i]);
            }
            let (mut min, mut max) = (0i64, 0i64);
            for v in VERTMAP.iter().skip(1) {
                let p = v[0] as i64 * proj.edges[0]
                    + v[1] as i64 * proj.edges[1]
                    + v[2] as i64 * proj.edges[2];
                max = max.max(p);
                min = min.min(p);
            }
            proj.min = min;
            proj.max = max;
        }

        // Project the triangle onto each axis.
        let mut tri_proj = [[0i64; 2]; NUM_AXES];
        for axis in 0..NUM_AXES {
            let vts = [
                dot_product(axes[axis], tri[0]),
                dot_product(axes[axis], tri[1]),
                dot_product(axes[axis], tri[2]),
            ];
            tri_proj[axis] = [
                vts[0].min(vts[1]).min(vts[2]),
                vts[0].max(vts[1]).max(vts[2]),
            ];
        }

        Self {
            inherit: Rc::new(TriangleProjection {
                tri_proj,
                norm,
                index: triind,
            }),
            cube_proj,
        }
    }

    /// Child construction from a parent: shares the triangle
    /// projection, cube projections halved (origin kept; caller then
    /// [`shift`](Self::shift)s to the child's octant).
    pub fn from_parent(parent: &CubeTriangleIsect) -> Self {
        let mut cube_proj = [CubeProjection::default(); NUM_AXES];
        for (dst, src) in cube_proj.iter_mut().zip(parent.cube_proj.iter()) {
            dst.origin = src.origin;
            for j in 0..3 {
                dst.edges[j] = src.edges[j] >> 1;
            }
            dst.min = src.min >> 1;
            dst.max = src.max >> 1;
        }
        Self {
            inherit: Rc::clone(&parent.inherit),
            cube_proj,
        }
    }

    /// Which of the 8 child octants the triangle's bounding box can
    /// reach, as a bitmask (bit `x*4 + y*2 + z`).
    pub fn get_box_mask(&self) -> u8 {
        let mut bmask = [[0u8; 2]; 3];
        let child_len = self.cube_proj[0].edges[0] >> 1;
        for i in 0..3 {
            let mid = self.cube_proj[i].origin + child_len;
            if mid >= self.inherit.tri_proj[i][0] {
                bmask[i][0] = 1;
            }
            if mid < self.inherit.tri_proj[i][1] {
                bmask[i][1] = 1;
            }
        }
        let mut boxmask = 0u8;
        let mut ct = 0;
        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    boxmask |= (bmask[0][i] & bmask[1][j] & bmask[2][k]) << ct;
                    ct += 1;
                }
            }
        }
        boxmask
    }

    /// Shift the cube origin by `off` child-cell steps per axis.
    pub fn shift(&mut self, off: [i32; 3]) {
        for proj in self.cube_proj.iter_mut() {
            proj.origin += off[0] as i64 * proj.edges[0]
                + off[1] as i64 * proj.edges[1]
                + off[2] as i64 * proj.edges[2];
        }
    }

    /// Separating-axis intersection test of triangle and cube.
    pub fn is_intersecting(&self) -> bool {
        for i in 0..NUM_AXES {
            let proj0 = self.cube_proj[i].origin + self.cube_proj[i].min;
            let proj1 = self.cube_proj[i].origin + self.cube_proj[i].max;
            if proj0 > self.inherit.tri_proj[i][1]
                || proj1 < self.inherit.tri_proj[i][0]
            {
                return false;
            }
        }
        true
    }

    /// Intersection test of the triangle with the primary edge from
    /// the cube origin along axis `edge_ind` (0, 1 or 2).
    pub fn is_intersecting_primary(&self, edge_ind: usize) -> bool {
        for i in 0..NUM_AXES {
            let proj0 = self.cube_proj[i].origin;
            let proj1 = proj0 + self.cube_proj[i].edges[edge_ind];
            let (lo, hi) = if proj0 < proj1 {
                (proj0, proj1)
            } else {
                (proj1, proj0)
            };
            if lo > self.inherit.tri_proj[i][1] || hi < self.inherit.tri_proj[i][0] {
                return false;
            }
        }
        true
    }

    /// Parameter along primary edge `edge_ind` where it crosses the
    /// triangle plane (axis 3); 0.5 when degenerate or out of range.
    /// Upstream uses the triangle projection max on axis 3 (all three
    /// vertices project equally there).
    pub fn get_intersection_primary(&self, edge_ind: usize) -> f32 {
        let i = 3;
        let proj0 = self.cube_proj[i].origin;
        let proj1 = proj0 + self.cube_proj[i].edges[edge_ind];
        let proj2 = self.inherit.tri_proj[i][1];
        let d = proj1 - proj0;
        let alpha = if d == 0 {
            0.5
        } else {
            let a = (proj2 - proj0) as f64 / d as f64;
            if !(0.0..=1.0).contains(&a) {
                0.5
            } else {
                a
            }
        };
        alpha as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_tri(z: i64) -> CubeTriangleIsect {
        // Cube [0,8]^3, triangle in plane z = const.
        CubeTriangleIsect::new(
            [[0, 0, 0], [8, 8, 8]],
            [[0, 0, z], [8, 0, z], [0, 8, z]],
            0,
            7,
        )
    }

    #[test]
    fn tables() {
        assert_eq!(VERTMAP[4], [1, 0, 0]);
        assert_eq!(CENTMAP[1][1][1], [0, 7]);
        assert_eq!(EDGEMAP[0], [0, 4]);
        assert_eq!(EDGEMAP[11], [6, 7]);
        assert_eq!(FACEMAP[5], [1, 3, 5, 7]);
        // Every edge connects corners differing in exactly one axis.
        for e in EDGEMAP {
            let (a, b) = (VERTMAP[e[0] as usize], VERTMAP[e[1] as usize]);
            let diff = (0..3).filter(|&i| a[i] != b[i]).count();
            assert_eq!(diff, 1);
        }
    }

    #[test]
    fn intersecting_and_disjoint() {
        let hit = flat_tri(4);
        assert_eq!(hit.inherit.index, 7);
        assert_eq!(hit.inherit.norm, [0.0, 0.0, 1.0]);
        assert!(hit.is_intersecting());
        assert!(!flat_tri(20).is_intersecting());
        assert!(!flat_tri(-4).is_intersecting());
    }

    #[test]
    fn box_mask_child_and_shift() {
        let hit = flat_tri(4);
        // Triangle spans full x/y, z exactly at mid: only low-z
        // children (bits 0,2,4,6).
        assert_eq!(hit.get_box_mask(), 0b0101_0101);
        let mut child = CubeTriangleIsect::from_parent(&hit);
        assert_eq!(child.cube_proj[0].edges[0], 4);
        assert!(Rc::ptr_eq(&child.inherit, &hit.inherit));
        child.shift([1, 0, 0]);
        assert_eq!(child.cube_proj[0].origin, 4);
        assert!(child.is_intersecting());
    }

    #[test]
    fn primary_edge() {
        let hit = flat_tri(4);
        // z-edge from origin crosses the triangle plane halfway.
        assert!(hit.is_intersecting_primary(2));
        assert_eq!(hit.get_intersection_primary(2), 0.5);
        // x-edge lies in z=0 plane, below the triangle.
        assert!(!hit.is_intersecting_primary(0));
        // Degenerate direction (normal perpendicular): alpha 0.5.
        assert_eq!(hit.get_intersection_primary(0), 0.5);
    }
}
