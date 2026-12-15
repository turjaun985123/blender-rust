//! BBox.h: axis-aligned bounding box over fixed-dimension points.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/BBox.h";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written";
pub const MEM_TAG: &str = "Freestyle:BBox";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBox<const N: usize> { min: [f64; N], max: [f64; N], empty: bool }
impl<const N: usize> Default for BBox<N> { fn default() -> Self { Self::new() } }
impl<const N: usize> BBox<N> {
    pub fn new() -> Self { Self { min: [0.0; N], max: [0.0; N], empty: true } }
    pub fn from_min_max(min: [f64; N], max: [f64; N]) -> Self { Self { min, max, empty: false } }
    pub fn dim() -> usize { N }
    pub fn clear(&mut self) { self.empty = true; }
    pub fn empty(&self) -> bool { self.empty }
    pub fn get_min(&self) -> [f64; N] { self.min }
    pub fn get_max(&self) -> [f64; N] { self.max }
    pub fn extend_to_contain(&mut self, p: [f64; N]) {
        if self.empty { self.min = p; self.max = p; self.empty = false; return; }
        for i in 0..N { if p[i] < self.min[i] { self.min[i] = p[i]; }
            else if p[i] > self.max[i] { self.max[i] = p[i]; } }
        self.empty = false; }
    /// `operator+=`; upstream asserts the other box is non-empty.
    pub fn union_assign(&mut self, b: &BBox<N>) {
        assert!(!b.empty());
        if self.empty { *self = *b; return; }
        for i in 0..N { if b.min[i] < self.min[i] { self.min[i] = b.min[i]; }
            if b.max[i] > self.max[i] { self.max[i] = b.max[i]; } } }
    pub fn inside(&self, p: [f64; N]) -> bool {
        if self.empty { return false; }
        (0..N).all(|i| self.min[i] <= p[i] && p[i] <= self.max[i]) }
    pub fn center(&self) -> [f64; N] { let mut c = [0.0; N];
        for i in 0..N { c[i] = (self.min[i] + self.max[i]) / 2.0; } c }
    pub fn size(&self) -> [f64; N] { let mut s = [0.0; N];
        if !self.empty { for i in 0..N { s[i] = self.max[i] - self.min[i]; } } s }
}
/// Free `operator+` (component-wise min/max of both boxes).
pub fn bbox_union<const N: usize>(a: &BBox<N>, b: &BBox<N>) -> BBox<N> {
    let (mut lo, mut hi) = ([0.0; N], [0.0; N]);
    for i in 0..N { lo[i] = a.min[i].min(b.min[i]); hi[i] = a.max[i].max(b.max[i]); }
    BBox::from_min_max(lo, hi) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut b = BBox::<3>::new(); assert!(b.empty()); assert!(!b.inside([0.0; 3]));
        b.extend_to_contain([1.0, 2.0, 3.0]); b.extend_to_contain([-1.0, 5.0, 0.0]);
        assert_eq!(b.get_min(), [-1.0, 2.0, 0.0]); assert_eq!(b.get_max(), [1.0, 5.0, 3.0]);
        assert!(b.inside([0.0, 3.0, 1.0])); assert!(!b.inside([2.0, 3.0, 1.0]));
        let c = bbox_union(&b, &BBox::from_min_max([0.0; 3], [10.0; 3]));
        assert_eq!(c.get_max(), [10.0; 3]); assert_eq!(c.center(), [4.5, 6.0, 5.0]);
        b.clear(); assert!(b.empty()); } }
