//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_curves_utils.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Curve utilities: segment/point references with cyclic ordering,
/// selection conversion between point and curve domains, per-type
/// iteration helpers and custom-knot gathering.
/// Omission: the templated attribute-span machinery; selections and
/// values are plain slices.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_curves_utils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 645;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vlen(a: Vec3) -> f32 { (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l == 0.0 { a } else { vscale(a, 1.0/l) } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum HandleType { Free = 0, Auto = 1, Vector = 2, Align = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum KnotsMode { Normal = 0, Endpoint = 1, Bezier = 2, EndpointBezier = 3, Custom = 4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum NormalMode { ZUp = 0, Minimum = 1, Free = 2 }

/// Reference to a segment: control point `index` and its successor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurveSegment { pub index: i32, pub next_index: i32 }
/// Reference to a point inside a segment, parameter in [0, 1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvePoint {
    pub segment: CurveSegment,
    pub parameter: f32,
}
impl CurvePoint {
    pub fn new(index: i32, next_index: i32, parameter: f32) -> Self {
        Self { segment: CurveSegment { index, next_index }, parameter }
    }
    pub fn is_controlpoint(&self) -> bool {
        self.parameter == 0.0 || self.parameter == 1.0
    }
    /// Ordering key: loop segment (next wraps to start) sorts first.
    fn order_key(&self) -> (i32, f32) {
        if self.segment.next_index < self.segment.index {
            (i32::MIN, self.parameter)
        } else { (self.segment.index, self.parameter) }
    }
}
impl PartialOrd for CurvePoint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.order_key().0.cmp(&other.order_key().0)
            .then(self.order_key().1.total_cmp(&other.order_key().1)).into()
    }
}

/// Cyclic index range over an array of `size`: iterates
/// `[start, size)` then `[0, end)`, possibly wrapping repeatedly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexRangeCyclic {
    pub start: i64,
    pub size: i64,
    pub count: i64,
}
impl IndexRangeCyclic {
    pub fn new(start: i64, size: i64, count: i64) -> Self {
        Self { start, size, count }
    }
    pub fn iter(&self) -> impl Iterator<Item = i64> + '_ {
        let (start, size) = (self.start, self.size.max(1));
        (0..self.count).map(move |i| (start + i).rem_euclid(size))
    }
    pub fn len(&self) -> i64 { self.count }
    pub fn is_empty(&self) -> bool { self.count == 0 }
}

/// Curve-domain selection from point selection: a curve is selected
/// when any (or all) of its points are.
pub fn point_to_curve_selection(offsets: &[i32], point_selection: &[bool],
                                all_points: bool) -> Vec<bool> {
    offsets.windows(2).map(|w| {
        let range = w[0] as usize..w[1] as usize;
        if range.is_empty() { return false; }
        if all_points {
            range.clone().all(|i| point_selection.get(i).copied().unwrap_or(false))
        } else {
            range.clone().any(|i| point_selection.get(i).copied().unwrap_or(false))
        }
    }).collect()
}
pub fn curve_to_point_selection(offsets: &[i32], curve_selection: &[bool]) -> Vec<bool> {
    let total = offsets.last().copied().unwrap_or(0) as usize;
    let mut out = vec![false; total];
    for (curve, w) in offsets.windows(2).enumerate() {
        if curve_selection.get(curve).copied().unwrap_or(false) {
            for i in w[0] as usize..w[1] as usize { out[i] = true; }
        }
    }
    out
}
/// Point selection restricted to curves of one type.
pub fn curve_type_point_selection(offsets: &[i32], curve_types: &[CurveType],
                                  kind: CurveType) -> Vec<bool> {
    let curve_selection: Vec<bool> = curve_types.iter().map(|t| *t == kind).collect();
    curve_to_point_selection(offsets, &curve_selection)
}
pub fn indices_for_type(curve_types: &[CurveType], kind: CurveType) -> Vec<usize> {
    curve_types.iter().enumerate()
        .filter(|(_, t)| **t == kind).map(|(i, _)| i).collect()
}
pub fn foreach_curve_by_type(curve_types: &[CurveType], kind: CurveType,
                             mut f: impl FnMut(usize)) {
    for i in indices_for_type(curve_types, kind) { f(i); }
}
/// Selected point ranges per curve (contiguous runs), for operators
/// that process runs instead of single points.
pub fn selected_point_ranges_per_curve(offsets: &[i32], selection: &[bool])
    -> Vec<(usize, std::ops::Range<usize>)> {
    let mut out = Vec::new();
    for (curve, w) in offsets.windows(2).enumerate() {
        let mut start: Option<usize> = None;
        for i in w[0] as usize..=w[1] as usize {
            let selected = i < w[1] as usize
                && selection.get(i).copied().unwrap_or(false);
            match (start, selected) {
                (None, true) => start = Some(i),
                (Some(s), false) => { out.push((curve, s..i)); start = None; }
                _ => {}
            }
        }
    }
    out
}
/// Fill a point-domain array with a per-curve value.
pub fn fill_points<T: Copy>(offsets: &[i32], curve_values: &[T], out: &mut [T]) {
    for (curve, w) in offsets.windows(2).enumerate() {
        if let Some(value) = curve_values.get(curve) {
            for i in w[0] as usize..w[1] as usize {
                if let Some(slot) = out.get_mut(i) { *slot = *value; }
            }
        }
    }
}
/// Copy only curve-domain values between geometries with a curve map.
pub fn copy_only_curve_domain<T: Copy>(src: &[T], curve_map: &[i32], dst: &mut [T]) {
    for (dst_i, src_i) in curve_map.iter().enumerate() {
        if *src_i >= 0 {
            if let (Some(v), Some(slot)) = (src.get(*src_i as usize), dst.get_mut(dst_i)) {
                *slot = *v;
            }
        }
    }
}
/// Gather custom knots for curves whose mode is Custom; other curves
/// contribute nothing. Returns (knots, per-curve offsets).
pub fn gather_custom_knots(knots_modes: &[KnotsMode],
                           custom_knots: &[Vec<f32>]) -> (Vec<f32>, Vec<i32>) {
    let mut knots = Vec::new();
    let mut offsets = vec![0];
    for (curve, mode) in knots_modes.iter().enumerate() {
        if *mode == KnotsMode::Custom {
            if let Some(values) = custom_knots.get(curve) {
                knots.extend_from_slice(values);
            }
        }
        offsets.push(knots.len() as i32);
    }
    (knots, offsets)
}
/// Retrieve all positions through an index map (`retrieve_all_positions`).
pub fn retrieve_positions(positions: &[Vec3], indices: &[i32]) -> Vec<Vec3> {
    indices.iter()
        .filter_map(|i| positions.get(*i as usize).copied())
        .collect()
}
pub fn write_positions(positions: &mut [Vec3], indices: &[i32], values: &[Vec3]) {
    for (index, value) in indices.iter().zip(values) {
        if let Some(slot) = positions.get_mut(*index as usize) { *slot = *value; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selections() {
        let offsets = [0, 3, 5];
        let point_sel = [true, false, false, true, true];
        assert_eq!(point_to_curve_selection(&offsets, &point_sel, false), vec![true, true]);
        assert_eq!(point_to_curve_selection(&offsets, &point_sel, true), vec![false, true]);
        assert_eq!(curve_to_point_selection(&offsets, &[false, true]),
                   vec![false, false, false, true, true]);
        assert_eq!(selected_point_ranges_per_curve(&offsets, &point_sel),
                   vec![(0, 0..1), (1, 3..5)]);
        let cyclic = IndexRangeCyclic::new(2, 4, 5);
        assert_eq!(cyclic.iter().collect::<Vec<_>>(), vec![2, 3, 0, 1, 2]);
        assert!(CurvePoint::new(0, 1, 0.0).is_controlpoint());
        assert!(CurvePoint::new(3, 0, 0.5) < CurvePoint::new(0, 1, 0.0));
    }
}
