//! `KernelBase` constructors (MantaFlow `kernel.cpp`, generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/kernel.cpp";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";
pub type IndexInt = i64;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
/// What the constructors read from GridBase / Grid4dBase.
#[derive(Clone, Copy, Debug)]
pub struct GridShape {
    pub size: Vec3i, pub size_t: i32, pub is_3d: bool,
    pub stride: (IndexInt, IndexInt, IndexInt, IndexInt), // x, y, z, t
}
impl GridShape {
    pub fn new(size: Vec3i) -> Self {
        Self { size, size_t: 1, is_3d: size.z > 1,
               stride: (1, size.x as IndexInt,
                        size.x as IndexInt * size.y as IndexInt, 0) }
    }
    pub fn new_4d(size: Vec3i, size_t: i32) -> Self {
        let mut s = Self::new(size);
        s.size_t = size_t;
        s.stride.3 = s.stride.2 * size.z as IndexInt;
        s
    }
}
/// Upstream `KernelBase` (declared in kernel.h).
#[derive(Clone, Copy, Debug, Default)]
pub struct KernelBase {
    pub max_x: i32, pub max_y: i32, pub max_z: i32, pub min_z: i32,
    pub max_t: i32, pub min_t: i32,
    pub stride_x: IndexInt, pub stride_y: IndexInt, pub stride_z: IndexInt,
    pub dim_t: IndexInt, pub size: IndexInt,
}
impl KernelBase {
    /// From a 3D/2D grid: z range collapses to one layer in 2D, t is inert.
    pub fn from_grid(base: &GridShape, bnd: i32) -> Self {
        Self {
            max_x: base.size.x - bnd, max_y: base.size.y - bnd,
            max_z: if base.is_3d { base.size.z - bnd } else { 1 },
            min_z: if base.is_3d { bnd } else { 0 },
            max_t: 1, min_t: 0,
            stride_x: base.stride.0, stride_y: base.stride.1, stride_z: base.stride.2,
            dim_t: 0,
            size: base.size.x as IndexInt * base.size.y as IndexInt
                * base.size.z as IndexInt,
        }
    }
    /// Index-mode kernel over `num` items; spatial fields zero.
    /// (Upstream leaves `minT` uninitialised here; zeroed in this port.)
    pub fn from_count(num: IndexInt) -> Self { Self { size: num, ..Self::default() } }
    /// From a 4D grid: boundary applies on every axis including t.
    pub fn from_grid_4d(base: &GridShape, bnd: i32) -> Self {
        Self {
            max_x: base.size.x - bnd, max_y: base.size.y - bnd,
            max_z: base.size.z - bnd, min_z: bnd,
            max_t: base.size_t - bnd, min_t: bnd,
            stride_x: base.stride.0, stride_y: base.stride.1, stride_z: base.stride.2,
            dim_t: base.stride.3,
            size: base.size.x as IndexInt * base.size.y as IndexInt
                * base.size.z as IndexInt * base.size_t as IndexInt,
        }
    }
    pub fn index(&self, i: i32, j: i32, k: i32) -> IndexInt {
        i as IndexInt * self.stride_x + j as IndexInt * self.stride_y
            + k as IndexInt * self.stride_z
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn constructors() {
        let g = GridShape::new(Vec3i { x: 4, y: 3, z: 1 });
        let k = KernelBase::from_grid(&g, 1);
        assert_eq!((k.max_x, k.max_y, k.max_z, k.min_z), (3, 2, 1, 0));
        assert_eq!(k.size, 12);
        let g3 = GridShape::new(Vec3i { x: 4, y: 3, z: 5 });
        let k3 = KernelBase::from_grid(&g3, 1);
        assert_eq!((k3.max_z, k3.min_z, k3.stride_z), (4, 1, 12));
        assert_eq!(KernelBase::from_count(7).size, 7);
        let g4 = GridShape::new_4d(Vec3i { x: 2, y: 2, z: 2 }, 3);
        let k4 = KernelBase::from_grid_4d(&g4, 1);
        assert_eq!((k4.max_t, k4.min_t, k4.size), (2, 1, 24));
    } }
