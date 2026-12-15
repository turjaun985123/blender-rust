//! Common geometry types for dual contouring: integer/float 3D points,
//! axis-aligned bounding boxes and a vertex-owning triangle.
//!
//! Dual-contouring conversion (write-only batch DUA2): plain data
//! structs as upstream, with small constructors/accessors added.

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/GeoCommon.h";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

/// `UCHAR` / `USHORT` upstream macros.
pub type Uchar = u8;
pub type Ushort = u16;

/// `USE_MINIMIZER` is defined upstream (QEF minimizer enabled).
pub const USE_MINIMIZER: bool = true;

/// 3D point with integer coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point3i {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Point3i {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
    pub const fn to_array(self) -> [i32; 3] {
        [self.x, self.y, self.z]
    }
}

/// Integer bounding box (`begin`/`end` corners).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundingBox {
    pub begin: Point3i,
    pub end: Point3i,
}

impl BoundingBox {
    /// Per-axis extent `end - begin`.
    pub fn size(&self) -> [i32; 3] {
        [
            self.end.x - self.begin.x,
            self.end.y - self.begin.y,
            self.end.z - self.begin.z,
        ]
    }
}

/// Triangle holding its three vertex coordinates directly.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Triangle {
    pub vt: [[f32; 3]; 3],
}

impl Triangle {
    pub fn new(vt: [[f32; 3]; 3]) -> Self {
        Self { vt }
    }
    /// True if any coordinate is NaN (the input reader drops these).
    pub fn has_nan(&self) -> bool {
        self.vt.iter().flatten().any(|c| c.is_nan())
    }
}

/// 3D point with float coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point3f {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub const fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

/// Float bounding box (`begin`/`end` corners).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundingBoxf {
    pub begin: Point3f,
    pub end: Point3f,
}

impl BoundingBoxf {
    pub fn size(&self) -> [f32; 3] {
        [
            self.end.x - self.begin.x,
            self.end.y - self.begin.y,
            self.end.z - self.begin.z,
        ]
    }
    /// Largest per-axis extent (the octree root-cube size upstream).
    pub fn max_size(&self) -> f32 {
        self.size().into_iter().fold(0.0f32, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_and_triangle() {
        assert!(USE_MINIMIZER);
        let b = BoundingBox {
            begin: Point3i::new(1, 2, 3),
            end: Point3i::new(4, 6, 3),
        };
        assert_eq!(b.size(), [3, 4, 0]);
        let bf = BoundingBoxf {
            begin: Point3f::new(0.0, 0.0, 0.0),
            end: Point3f::new(2.0, 5.0, 1.0),
        };
        assert_eq!(bf.max_size(), 5.0);
        let t = Triangle::new([[0.0; 3], [1.0, 0.0, 0.0], [0.0, f32::NAN, 0.0]]);
        assert!(t.has_nan());
        assert!(!Triangle::default().has_nan());
    }
}
