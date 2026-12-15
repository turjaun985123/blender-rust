//! Declarations for cube/triangle separating-axis projections: the
//! 13 projection axes, inheritable triangle projection, per-axis cube
//! projection, and the `CubeTriangleIsect` test object.
//!
//! Dual-contouring conversion (write-only batch DUA2): types and
//! constants as upstream; the shared `inherit` pointer becomes an
//! `Rc<TriangleProjection>` (children share the parent's triangle
//! projection). Table data (`vertmap`/`centmap`/`edgemap`/`facemap`,
//! declared `extern` here upstream) and all method bodies live in
//! `Projections_cpp.rs`. `MEM_CXX_CLASS_ALLOC_FUNCS` is omitted; the
//! pre-MSVC2015 `isnan`/`LONG` shims have no Rust counterpart.

use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/Projections.h";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written-partial: method bodies and extern tables in Projections_cpp; inherit pointer as Rc; MEM alloc funcs and Win32 shims omitted";

/// `CONTAINS_INDEX` is defined upstream.
pub const CONTAINS_INDEX: bool = true;
/// Grid resolution exponent: root cell spans `1 << GRID_DIMENSION`
/// integer units per axis.
pub const GRID_DIMENSION: i32 = 20;

/// Number of separating axes: 0-2 cube face normals, 3 triangle
/// normal, 4-12 cross of each triangle edge with each cube face normal.
pub const NUM_AXES: usize = 13;

/// Inheritable portion: triangle projections shared by all descendant
/// cubes of a scan-conversion node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TriangleProjection {
    /// Per-axis `[min, max]` projection of the triangle.
    pub tri_proj: [[i64; 2]; NUM_AXES],
    /// Normalized triangle normal.
    pub norm: [f64; 3],
    /// Index of the polygon.
    pub index: i32,
}

impl Default for TriangleProjection {
    fn default() -> Self {
        Self {
            tri_proj: [[0; 2]; NUM_AXES],
            norm: [0.0; 3],
            index: 0,
        }
    }
}

/// Projection of the cube onto a single axis: origin projection, the
/// three edge-vector projections, and the min/max offsets of the cube
/// corners relative to the origin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubeProjection {
    pub origin: i64,
    pub edges: [i64; 3],
    pub min: i64,
    pub max: i64,
}

/// Cube/triangle intersection test state. Constructors and methods
/// (`getBoxMask`, `shift`, `isIntersecting`, `isIntersectingPrimary`,
/// `getIntersectionPrimary`) are implemented in `Projections_cpp.rs`
/// over a self-contained copy of these types.
#[derive(Clone, Debug)]
pub struct CubeTriangleIsect {
    /// Shared inheritable triangle projection.
    pub inherit: Rc<TriangleProjection>,
    /// Per-axis cube projections.
    pub cube_proj: [CubeProjection; NUM_AXES],
}

impl Default for CubeTriangleIsect {
    fn default() -> Self {
        Self {
            inherit: Rc::new(TriangleProjection::default()),
            cube_proj: [CubeProjection::default(); NUM_AXES],
        }
    }
}

impl CubeTriangleIsect {
    /// Child state sharing the parent's triangle projection, with cube
    /// projections halved (the upstream parent constructor; origins
    /// are then adjusted with `shift` in the cpp file).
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_child_halving() {
        assert!(CONTAINS_INDEX);
        assert_eq!(GRID_DIMENSION, 20);
        assert_eq!(NUM_AXES, 13);
        let mut parent = CubeTriangleIsect::default();
        parent.cube_proj[0] = CubeProjection {
            origin: 10,
            edges: [8, -8, 0],
            min: -8,
            max: 8,
        };
        let child = CubeTriangleIsect::from_parent(&parent);
        assert_eq!(child.cube_proj[0].origin, 10);
        assert_eq!(child.cube_proj[0].edges, [4, -4, 0]);
        assert_eq!((child.cube_proj[0].min, child.cube_proj[0].max), (-4, 4));
        assert!(Rc::ptr_eq(&child.inherit, &parent.inherit));
    }
}
