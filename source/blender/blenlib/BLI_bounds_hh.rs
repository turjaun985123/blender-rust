// Rust port of upstream Blender file `source/blender/blenlib/BLI_bounds.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// Axis-aligned bounds over scalars and fixed-size vectors. Omissions:
// parallel reduction, IndexMask/VArray overloads (slice/iterator forms
// provided), profiling scopes. Note upstream `is_empty` uses <=, so a
// zero-size bound counts as empty and `intersect` rejects touching boxes.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bounds.hh";
pub const ORIGINAL_LINES: u32 = 616;
pub const STATUS: &str = "written-partial";

use std::ops::{Add, Div, Mul, Sub};

/// Element type supporting component-wise min/max and arithmetic.
pub trait BoundValue: Copy + PartialOrd {
    fn add(self, other: Self) -> Self;
    fn sub(self, other: Self) -> Self;
    fn comp_min(self, other: Self) -> Self;
    fn comp_max(self, other: Self) -> Self;
    fn midpoint(self, other: Self) -> Self;
    fn abs(self) -> Self;
    fn scale(self, factor: f64) -> Self;
    fn any_less(self, other: Self) -> bool;
    fn any_greater(self, other: Self) -> bool;
    fn any_less_or_equal(self, other: Self) -> bool;
}
macro_rules! scalar_bound {
    ($($t:ty),*) => {$(
        impl BoundValue for $t {
            fn add(self, o: Self) -> Self { self + o }
            fn sub(self, o: Self) -> Self { self - o }
            fn comp_min(self, o: Self) -> Self { if self < o { self } else { o } }
            fn comp_max(self, o: Self) -> Self { if self > o { self } else { o } }
            fn midpoint(self, o: Self) -> Self { (self + o) / 2.0 }
            fn abs(self) -> Self { <$t>::abs(self) }
            fn scale(self, f: f64) -> Self { self * f as $t }
            fn any_less(self, o: Self) -> bool { self < o }
            fn any_greater(self, o: Self) -> bool { self > o }
            fn any_less_or_equal(self, o: Self) -> bool { self <= o }
        }
    )*};
}
scalar_bound!(f32, f64);
impl BoundValue for i32 {
    fn add(self, o: Self) -> Self { self + o }
    fn sub(self, o: Self) -> Self { self - o }
    fn comp_min(self, o: Self) -> Self { self.min(o) }
    fn comp_max(self, o: Self) -> Self { self.max(o) }
    fn midpoint(self, o: Self) -> Self { (self + o) / 2 }
    fn abs(self) -> Self { i32::abs(self) }
    fn scale(self, f: f64) -> Self { (self as f64 * f) as i32 }
    fn any_less(self, o: Self) -> bool { self < o }
    fn any_greater(self, o: Self) -> bool { self > o }
    fn any_less_or_equal(self, o: Self) -> bool { self <= o }
}
macro_rules! vec_bound {
    ($n:expr) => {
        impl<T: BoundValue> BoundValue for [T; $n] {
            fn add(self, o: Self) -> Self {
                std::array::from_fn(|i| self[i].add(o[i]))
            }
            fn sub(self, o: Self) -> Self {
                std::array::from_fn(|i| self[i].sub(o[i]))
            }
            fn comp_min(self, o: Self) -> Self {
                std::array::from_fn(|i| self[i].comp_min(o[i]))
            }
            fn comp_max(self, o: Self) -> Self {
                std::array::from_fn(|i| self[i].comp_max(o[i]))
            }
            fn midpoint(self, o: Self) -> Self {
                std::array::from_fn(|i| self[i].midpoint(o[i]))
            }
            fn abs(self) -> Self { std::array::from_fn(|i| self[i].abs()) }
            fn scale(self, f: f64) -> Self { std::array::from_fn(|i| self[i].scale(f)) }
            fn any_less(self, o: Self) -> bool {
                (0..$n).any(|i| self[i].any_less(o[i]))
            }
            fn any_greater(self, o: Self) -> bool {
                (0..$n).any(|i| self[i].any_greater(o[i]))
            }
            fn any_less_or_equal(self, o: Self) -> bool {
                (0..$n).any(|i| self[i].any_less_or_equal(o[i]))
            }
        }
    };
}
vec_bound!(2);
vec_bound!(3);
vec_bound!(4);
// No `impl Add/Sub for [T; N]` (orphan rule); use BoundValue::add/sub.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds<T> {
    pub min: T,
    pub max: T,
}
impl<T: BoundValue> Bounds<T> {
    pub fn new(min: T, max: T) -> Self { Self { min, max } }
    pub fn from_point(p: T) -> Self { Self { min: p, max: p } }
    pub fn is_empty(&self) -> bool { self.max.any_less_or_equal(self.min) }
    pub fn center(&self) -> T { self.min.midpoint(self.max) }
    pub fn size(&self) -> T { self.max.sub(self.min).abs() }
    pub fn translate(&mut self, offset: T) {
        self.min = self.min.add(offset);
        self.max = self.max.add(offset);
    }
    pub fn scale_from_center(&mut self, scale: f64) {
        let center = self.center();
        let half = self.size().scale(0.5 * scale);
        self.min = center.sub(half);
        self.max = center.add(half);
    }
    pub fn resize(&mut self, new_size: T) {
        self.min = self.center().sub(new_size.scale(0.5));
        self.max = self.min.add(new_size);
    }
    pub fn recenter(&mut self, new_center: T) {
        let offset = new_center.sub(self.center());
        self.translate(offset);
    }
    pub fn pad(&mut self, padding: T) {
        self.min = self.min.sub(padding);
        self.max = self.max.add(padding);
    }
    pub fn contains(&self, point: T) -> bool {
        !point.any_less(self.min) && !point.any_greater(self.max)
    }
    pub fn intersects(&self, other: &Bounds<T>) -> bool {
        intersect(self, other).is_some()
    }
}

pub fn merge<T: BoundValue>(a: &Bounds<T>, b: &Bounds<T>) -> Bounds<T> {
    Bounds::new(a.min.comp_min(b.min), a.max.comp_max(b.max))
}
pub fn merge_opt<T: BoundValue>(a: Option<Bounds<T>>, b: Option<Bounds<T>>)
    -> Option<Bounds<T>> {
    match (a, b) {
        (Some(a), Some(b)) => Some(merge(&a, &b)),
        (a, None) => a,
        (None, b) => b,
    }
}
pub fn min_max_point<T: BoundValue>(a: Option<Bounds<T>>, b: T) -> Option<Bounds<T>> {
    Some(match a {
        Some(a) => merge(&a, &Bounds::from_point(b)),
        None => Bounds::from_point(b),
    })
}

/// 4-lane min/max (upstream detail::min_max_lanes; breaks dependency chains).
fn min_max_lanes<T: BoundValue>(values: &[T]) -> Bounds<T> {
    let mut lo = [values[0]; 4];
    let mut hi = [values[0]; 4];
    let full = values.len() & !3;
    for chunk in values[..full].chunks_exact(4) {
        for lane in 0..4 {
            lo[lane] = lo[lane].comp_min(chunk[lane]);
            hi[lane] = hi[lane].comp_max(chunk[lane]);
        }
    }
    let mut result = Bounds::new(lo[0], hi[0]);
    for lane in 1..4 {
        result.min = result.min.comp_min(lo[lane]);
        result.max = result.max.comp_max(hi[lane]);
    }
    for &v in &values[full..] {
        result.min = result.min.comp_min(v);
        result.max = result.max.comp_max(v);
    }
    result
}

pub fn min_max<T: BoundValue>(values: &[T]) -> Option<Bounds<T>> {
    if values.is_empty() { None } else { Some(min_max_lanes(values)) }
}
/// Masked form: indices select values (upstream IndexMask overload).
pub fn min_max_masked<T: BoundValue>(indices: &[usize], values: &[T]) -> Option<Bounds<T>> {
    let mut result: Option<Bounds<T>> = None;
    for &i in indices {
        result = min_max_point(result, values[i]);
    }
    result
}
pub fn min_max_with_radii<T: BoundValue>(values: &[T], radii: &[T]) -> Option<Bounds<T>> {
    assert_eq!(values.len(), radii.len());
    if values.is_empty() { return None; }
    let mut result = Bounds::new(values[0].sub(radii[0]), values[0].add(radii[0]));
    for i in 1..values.len() {
        result.min = result.min.comp_min(values[i].sub(radii[i]));
        result.max = result.max.comp_max(values[i].add(radii[i]));
    }
    Some(result)
}
/// Virtual-array form: any iterator of values.
pub fn min_max_iter<T: BoundValue>(values: impl Iterator<Item = T>) -> Option<Bounds<T>> {
    values.fold(None, min_max_point)
}
pub fn max_value<T: BoundValue>(values: &[T]) -> Option<T> {
    values.iter().copied().reduce(|a, b| a.comp_max(b))
}

pub fn intersect<T: BoundValue>(a: &Bounds<T>, b: &Bounds<T>) -> Option<Bounds<T>> {
    let result = Bounds::new(a.min.comp_max(b.min), a.max.comp_min(b.max));
    if result.is_empty() { None } else { Some(result) }
}
pub fn intersect_opt<T: BoundValue>(a: Option<Bounds<T>>, b: Option<Bounds<T>>)
    -> Option<Bounds<T>> {
    intersect(&a?, &b?)
}

pub fn corners_3d<T: BoundValue>(b: &Bounds<[T; 3]>) -> [[T; 3]; 8] {
    let (lo, hi) = (b.min, b.max);
    [
        [lo[0], lo[1], lo[2]], [lo[0], lo[1], hi[2]],
        [lo[0], hi[1], hi[2]], [lo[0], hi[1], lo[2]],
        [hi[0], lo[1], lo[2]], [hi[0], lo[1], hi[2]],
        [hi[0], hi[1], hi[2]], [hi[0], hi[1], lo[2]],
    ]
}
pub fn corners_2d<T: BoundValue>(b: &Bounds<[T; 2]>) -> [[T; 2]; 4] {
    [b.min, [b.max[0], b.min[1]], b.max, [b.min[0], b.max[1]]]
}

/// Transform bounds by mapping corners (grows the box; compose transforms
/// first instead of chaining, per upstream note). Matrix is row-major
/// affine: point' = m * point + translation, for 2D and 3D.
pub fn transform_bounds_3d(b: &Bounds<[f32; 3]>, m: &[[f32; 3]; 3], t: [f32; 3])
    -> Bounds<[f32; 3]> {
    let pts: Vec<[f32; 3]> = corners_3d(b).iter().map(|p| {
        std::array::from_fn(|r| m[r][0] * p[0] + m[r][1] * p[1] + m[r][2] * p[2] + t[r])
    }).collect();
    min_max(&pts).unwrap()
}
pub fn transform_bounds_2d(b: &Bounds<[f32; 2]>, m: &[[f32; 2]; 2], t: [f32; 2])
    -> Bounds<[f32; 2]> {
    let pts: Vec<[f32; 2]> = corners_2d(b).iter().map(|p| {
        std::array::from_fn(|r| m[r][0] * p[0] + m[r][1] * p[1] + t[r])
    }).collect();
    min_max(&pts).unwrap()
}

/// Liang-Barsky segment/bounds test with rational enter/exit parameters
/// (avoids division), as upstream detail::segment_enter_exit_bounds.
pub fn segment_intersects_bounds<const N: usize>(
    bounds: &Bounds<[f32; N]>, start: [f32; N], end: [f32; N]) -> bool {
    if bounds.contains(start) || bounds.contains(end) { return true; }
    let (mut p_enter, mut q_enter) = (0.0f32, 1.0f32);
    let (mut p_exit, mut q_exit) = (1.0f32, 1.0f32);
    for i in 0..N {
        let di = end[i] - start[i];
        if di == 0.0 {
            if start[i] < bounds.min[i] || start[i] > bounds.max[i] { return false; }
            continue;
        }
        let (p_low, p_high) = if di > 0.0 {
            (bounds.min[i] - start[i], bounds.max[i] - start[i])
        } else {
            (-(bounds.max[i] - start[i]), -(bounds.min[i] - start[i]))
        };
        let di_abs = di.abs();
        if p_low * q_enter > p_enter * di_abs { p_enter = p_low; q_enter = di_abs; }
        if p_high * q_exit < p_exit * di_abs { p_exit = p_high; q_exit = di_abs; }
        if p_enter * q_exit > p_exit * q_enter { return false; }
    }
    p_exit >= 0.0 && p_enter <= q_enter
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merge_intersect_minmax() {
        let a = Bounds::new([0.0f32, 0.0], [2.0, 2.0]);
        let b = Bounds::new([1.0f32, -1.0], [3.0, 1.0]);
        assert_eq!(merge(&a, &b), Bounds::new([0.0, -1.0], [3.0, 2.0]));
        assert_eq!(intersect(&a, &b), Some(Bounds::new([1.0, 0.0], [2.0, 1.0])));
        assert!(a.contains([2.0, 2.0]));
        assert_eq!(min_max(&[[1.0f32, 5.0], [-2.0, 3.0], [4.0, 0.0]]),
                   Some(Bounds::new([-2.0, 0.0], [4.0, 5.0])));
        assert_eq!(min_max::<f32>(&[]), None);
        assert_eq!(corners_2d(&a), [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]]);
        assert!(segment_intersects_bounds(&a, [-1.0, 1.0], [3.0, 1.0]));
        assert!(!segment_intersects_bounds(&a, [-1.0, 3.0], [3.0, 3.0]));
        let mut c = a;
        c.pad([1.0, 1.0]);
        assert_eq!(c, Bounds::new([-1.0, -1.0], [3.0, 3.0]));
    }
}
