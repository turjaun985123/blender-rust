//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bounds_types.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bounds_types.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 82;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! `Bounds<T>`: min/max pair with the rectangle-like operations declared
//! in the header (definitions live in `BLI_bounds.hh`, not this batch).
//! Implemented for scalars and float/int vectors via [`BoundsValue`].
//!
//! Omission: exact semantics are reconstructed from the declarations and
//! their `BLI_rct*` counterparts; segment intersection uses the slab
//! method with inclusive bounds.

/// Component-wise operations bounds need.
pub trait BoundsValue: Copy {
    /// Number of components.
    const DIM: usize;
    fn component(&self, i: usize) -> f64;
    fn from_components(c: &[f64]) -> Self;
    fn add(self, other: Self) -> Self;
    fn sub(self, other: Self) -> Self;
    fn mul_components(self, other: Self) -> Self;
    fn midpoint(self, other: Self) -> Self;
}

macro_rules! scalar_value {
    ($t:ty) => {
        impl BoundsValue for $t {
            const DIM: usize = 1;
            fn component(&self, _i: usize) -> f64 {
                *self as f64
            }
            fn from_components(c: &[f64]) -> Self {
                c[0] as $t
            }
            fn add(self, other: Self) -> Self {
                self + other
            }
            fn sub(self, other: Self) -> Self {
                self - other
            }
            fn mul_components(self, other: Self) -> Self {
                self * other
            }
            fn midpoint(self, other: Self) -> Self {
                ((self as f64 + other as f64) / 2.0) as $t
            }
        }
    };
}
scalar_value!(f32);
scalar_value!(f64);
scalar_value!(i32);
scalar_value!(i64);

macro_rules! vec_value {
    ($t:ty, $n:expr) => {
        impl BoundsValue for [$t; $n] {
            const DIM: usize = $n;
            fn component(&self, i: usize) -> f64 {
                self[i] as f64
            }
            fn from_components(c: &[f64]) -> Self {
                let mut out = [0 as $t; $n];
                for i in 0..$n {
                    out[i] = c[i] as $t;
                }
                out
            }
            fn add(self, other: Self) -> Self {
                let mut out = [0 as $t; $n];
                for i in 0..$n {
                    out[i] = self[i] + other[i];
                }
                out
            }
            fn sub(self, other: Self) -> Self {
                let mut out = [0 as $t; $n];
                for i in 0..$n {
                    out[i] = self[i] - other[i];
                }
                out
            }
            fn mul_components(self, other: Self) -> Self {
                let mut out = [0 as $t; $n];
                for i in 0..$n {
                    out[i] = self[i] * other[i];
                }
                out
            }
            fn midpoint(self, other: Self) -> Self {
                let mut out = [0 as $t; $n];
                for i in 0..$n {
                    out[i] = ((self[i] as f64 + other[i] as f64) / 2.0) as $t;
                }
                out
            }
        }
    };
}
vec_value!(f32, 2);
vec_value!(f32, 3);
vec_value!(f32, 4);
vec_value!(i32, 2);
vec_value!(i32, 3);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Bounds<T> {
    pub min: T,
    pub max: T,
}

impl<T: BoundsValue> Bounds<T> {
    pub fn from_value(value: T) -> Self {
        Self { min: value, max: value }
    }
    pub fn new(min: T, max: T) -> Self {
        Self { min, max }
    }
    /// Zero or negative size in any component.
    pub fn is_empty(&self) -> bool {
        (0..T::DIM).any(|i| self.max.component(i) - self.min.component(i) <= 0.0)
    }
    pub fn center(&self) -> T {
        self.min.midpoint(self.max)
    }
    pub fn size(&self) -> T {
        self.max.sub(self.min)
    }
    pub fn translate(&mut self, offset: T) {
        self.min = self.min.add(offset);
        self.max = self.max.add(offset);
    }
    /// Scale size from the center, per component.
    pub fn scale_from_center(&mut self, scale: T) {
        let center = self.center();
        let half = self.size().mul_components(scale);
        let half = T::from_components(
            &(0..T::DIM).map(|i| half.component(i) / 2.0).collect::<Vec<_>>(),
        );
        self.min = center.sub(half);
        self.max = center.add(half);
    }
    pub fn resize(&mut self, new_size: T) {
        let center = self.center();
        let half = T::from_components(
            &(0..T::DIM).map(|i| new_size.component(i) / 2.0).collect::<Vec<_>>(),
        );
        self.min = center.sub(half);
        self.max = center.add(half);
    }
    pub fn recenter(&mut self, new_center: T) {
        let offset = new_center.sub(self.center());
        self.translate(offset);
    }
    /// Add padding on all sides (same type as the bounds value).
    pub fn pad(&mut self, padding: T) {
        self.min = self.min.sub(padding);
        self.max = self.max.add(padding);
    }
    pub fn contains(&self, point: T) -> bool {
        (0..T::DIM).all(|i| {
            point.component(i) >= self.min.component(i)
                && point.component(i) < self.max.component(i)
        })
    }
    pub fn intersects(&self, other: &Bounds<T>) -> bool {
        (0..T::DIM).all(|i| {
            self.min.component(i) < other.max.component(i)
                && other.min.component(i) < self.max.component(i)
        })
    }
    /// Slab-method segment intersection (inclusive).
    pub fn intersects_segment(&self, start: T, end: T) -> bool {
        let (mut t_min, mut t_max) = (0.0f64, 1.0f64);
        for i in 0..T::DIM {
            let (s, e) = (start.component(i), end.component(i));
            let d = e - s;
            let (lo, hi) = (self.min.component(i), self.max.component(i));
            if d == 0.0 {
                if s < lo || s > hi {
                    return false;
                }
            } else {
                let mut t1 = (lo - s) / d;
                let mut t2 = (hi - s) / d;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                t_min = t_min.max(t1);
                t_max = t_max.min(t2);
                if t_min > t_max {
                    return false;
                }
            }
        }
        true
    }
    /// Grow to include a point.
    pub fn union_point(&mut self, point: T) {
        let min: Vec<f64> = (0..T::DIM)
            .map(|i| self.min.component(i).min(point.component(i)))
            .collect();
        let max: Vec<f64> = (0..T::DIM)
            .map(|i| self.max.component(i).max(point.component(i)))
            .collect();
        self.min = T::from_components(&min);
        self.max = T::from_components(&max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn float3_bounds() {
        let mut b = Bounds::new([0.0f32, 0.0, 0.0], [2.0, 4.0, 6.0]);
        assert!(!b.is_empty());
        assert_eq!(b.center(), [1.0, 2.0, 3.0]);
        assert_eq!(b.size(), [2.0, 4.0, 6.0]);
        assert!(b.contains([1.0, 1.0, 1.0]));
        assert!(!b.contains([2.0, 1.0, 1.0])); // max exclusive
        b.translate([1.0, 0.0, 0.0]);
        assert_eq!(b.min, [1.0, 0.0, 0.0]);
        b.recenter([0.0, 0.0, 0.0]);
        assert_eq!(b.center(), [0.0, 0.0, 0.0]);
        b.pad([0.5, 0.5, 0.5]);
        assert_eq!(b.size(), [3.0, 5.0, 7.0]);
        assert!(b.intersects_segment([-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]));
        assert!(!b.intersects_segment([-10.0, 10.0, 0.0], [10.0, 10.0, 0.0]));
    }
    #[test]
    fn scalar_bounds() {
        let b = Bounds::new(2.0f32, 5.0);
        assert_eq!(b.center(), 3.5);
        assert!(b.intersects(&Bounds::new(4.0, 9.0)));
        assert!(!b.intersects(&Bounds::new(5.0, 9.0)));
    }
}
