//! Kernel iteration helpers (MantaFlow `kernel.h`, preprocessor-generated).
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code; the C iteration macros become iterators here.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/kernel.h";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written";
pub type IndexInt = i64;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i { pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } } }
/// Shape view the macros need from a grid (upstream GridBase/Grid4dBase).
#[derive(Clone, Copy, Debug)]
pub struct GridShape { pub size: Vec3i, pub size_t: i32, pub is_3d: bool, pub is_4d: bool }
impl GridShape {
    pub fn new(size: Vec3i) -> Self { Self { size, size_t: 1, is_3d: size.z > 1, is_4d: false } }
    pub fn total(&self) -> IndexInt {
        self.size.x as IndexInt * self.size.y as IndexInt * self.size.z as IndexInt
    }
}
/// `FOR_IJK_BND`: cells at least `bnd` from every face (z collapses in 2D).
pub fn for_ijk_bnd(shape: &GridShape, bnd: i32) -> Vec<Vec3i> {
    let (kz, kmax) = if shape.is_3d { (bnd, shape.size.z - bnd) } else { (0, 1) };
    let mut out = Vec::new();
    for k in kz..kmax { for j in bnd..shape.size.y - bnd {
        for i in bnd..shape.size.x - bnd { out.push(Vec3i::new(i, j, k)); } } }
    out
}
pub fn for_ijk(shape: &GridShape) -> Vec<Vec3i> { for_ijk_bnd(shape, 0) }
/// `FOR_IJK_REVERSE`.
pub fn for_ijk_reverse(shape: &GridShape) -> Vec<Vec3i> {
    let mut out = Vec::new();
    for k in (0..shape.size.z).rev() { for j in (0..shape.size.y).rev() {
        for i in (0..shape.size.x).rev() { out.push(Vec3i::new(i, j, k)); } } }
    out
}
/// `FOR_IDX` / `FOR_PARTS`: linear index ranges.
pub fn for_idx(shape: &GridShape) -> std::ops::Range<IndexInt> { 0..shape.total() }
pub fn for_parts(count: IndexInt) -> std::ops::Range<IndexInt> { 0..count.max(0) }
/// `FOR_IJKT_BND`: (cell, t) pairs for 4D grids.
pub fn for_ijkt_bnd(shape: &GridShape, bnd: i32) -> Vec<(Vec3i, i32)> {
    let (t0, t1) = if shape.is_4d { (bnd, shape.size_t - bnd) } else { (0, 1) };
    let mut out = Vec::new();
    for t in t0..t1 { for p in for_ijk_bnd(shape, bnd) { out.push((p, t)); } }
    out
}
/// `FOR_NEIGHBORS_BND`: cells within `radius` of (i,j,k), clipped to the
/// interior shrunk by `bnd`.
pub fn for_neighbors_bnd(shape: &GridShape, i: i32, j: i32, k: i32,
                         radius: i32, bnd: i32) -> Vec<Vec3i> {
    let (z0, z1) = if shape.is_3d {
        (bnd.max(k - radius), (k + radius).min(shape.size.z - 1 - bnd))
    } else { (0, 0) };
    let mut out = Vec::new();
    for zj in z0..=z1 {
        for yj in bnd.max(j - radius)..=(j + radius).min(shape.size.y - 1 - bnd) {
            for xj in bnd.max(i - radius)..=(i + radius).min(shape.size.x - 1 - bnd) {
                out.push(Vec3i::new(xj, yj, zj));
            }
        }
    }
    out
}
pub fn for_neighbors(shape: &GridShape, i: i32, j: i32, k: i32, r: i32) -> Vec<Vec3i> {
    for_neighbors_bnd(shape, i, j, k, r, 0)
}
/// Upstream `KernelBase`: bounds/strides a generated kernel iterates over.
/// Constructors live in kernel.cpp's port; fields mirror upstream names.
#[derive(Clone, Copy, Debug, Default)]
pub struct KernelBase {
    pub max_x: i32, pub max_y: i32, pub max_z: i32, pub min_z: i32,
    pub max_t: i32, pub min_t: i32,
    pub stride_x: IndexInt, pub stride_y: IndexInt, pub stride_z: IndexInt,
    pub dim_t: IndexInt, pub size: IndexInt,
}
impl KernelBase {
    pub fn index(&self, i: i32, j: i32, k: i32) -> IndexInt {
        i as IndexInt * self.stride_x + j as IndexInt * self.stride_y
            + k as IndexInt * self.stride_z
    }
    pub fn cell_count(&self) -> IndexInt {
        self.max_x.max(0) as IndexInt * self.max_y.max(0) as IndexInt
            * (self.max_z - self.min_z).max(0) as IndexInt
    }
}
/// Reduce-mode kernels upstream provide `setup`/`join`; this is the fold.
pub fn kernel_reduce<T, F: FnMut(&mut T, IndexInt)>(mut acc: T, n: IndexInt, mut f: F) -> T {
    for idx in 0..n.max(0) { f(&mut acc, idx); }
    acc
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn iteration_shapes() {
        let s = GridShape::new(Vec3i::new(4, 3, 1));
        assert_eq!(for_ijk(&s).len(), 12);
        assert_eq!(for_ijk_bnd(&s, 1).len(), 2);
        assert_eq!(for_ijk_reverse(&s)[0], Vec3i::new(3, 2, 0));
        assert_eq!(for_idx(&s).count(), 12);
        let s3 = GridShape::new(Vec3i::new(5, 5, 5));
        assert_eq!(for_neighbors(&s3, 0, 0, 0, 1).len(), 8);
        assert_eq!(kernel_reduce(0i64, 4, |a, i| *a += i), 6);
    } }
