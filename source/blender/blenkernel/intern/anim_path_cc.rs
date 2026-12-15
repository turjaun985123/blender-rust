//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/anim_path.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Curve-follow paths: accumulated segment lengths over the first bevel list,
//! binary search by arc length, and `where_on_path` interpolation of
//! position/tilt, direction, quaternion, radius and weight with the same
//! key-curve weight selection (linear for poly/bezier/NURBS splines,
//! cardinal at a duplicated end point, B-spline otherwise; direction always
//! B-spline tangent weights, negated for `vec_to_quat` compatibility).
//! Omissions: the `Object`/`Curve`/`CurveCache` DNA plumbing is a local
//! [`CurvePath`] value; the weight polynomials come from `BKE_key`
//! (`key_curve_*_weights`) and are reproduced here.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/anim_path.cc";
pub const ORIGINAL_LINES: u32 = 399;
pub const STATUS: &str = "written-partial";

/// `BevPoint` (fields this file reads).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BevPoint {
    pub vec: [f32; 3],
    pub tilt: f32,
    pub radius: f32,
    pub weight: f32,
    /// Quaternion, w-first as in DNA.
    pub quat: [f32; 4],
}

impl Default for BevPoint {
    fn default() -> Self {
        Self { vec: [0.0; 3], tilt: 0.0, radius: 0.0, weight: 0.0, quat: [1.0, 0.0, 0.0, 0.0] }
    }
}

/// Spline type of the first NURB (`CU_*`); decides position weights.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplineType {
    Poly,
    Bezier,
    Nurbs,
    /// Anything else (e.g. B-spline curve): cardinal/B-spline weights.
    Other,
}

/// The first bevel list plus its accumulated-length array
/// (`CurveCache::anim_path_accum_length`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvePath {
    pub points: Vec<BevPoint>,
    /// `BevList::poly >= 0` upstream.
    pub cyclic: bool,
    pub spline_type: SplineType,
    pub accum_length: Option<Vec<f32>>,
}

impl Default for SplineType {
    fn default() -> Self {
        SplineType::Other
    }
}

fn len_v3v3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// `get_bevlist_seg_array_size`.
pub fn seg_array_size(point_count: usize, cyclic: bool) -> usize {
    if cyclic {
        point_count
    } else {
        point_count.saturating_sub(1)
    }
}

impl CurvePath {
    /// `BKE_anim_path_get_array_size`.
    pub fn array_size(&self) -> usize {
        debug_assert!(self.points.len() > 1);
        seg_array_size(self.points.len(), self.cyclic)
    }

    /// `BKE_anim_path_get_length`: total arc length, if calculated.
    pub fn length(&self) -> Option<f32> {
        let accum = self.accum_length.as_ref()?;
        accum.get(self.array_size() - 1).copied()
    }

    /// `BKE_anim_path_calc_data`: (re)build the accumulated lengths.
    /// Empty/single-point lists leave no array, as upstream.
    pub fn calc_data(&mut self) {
        self.accum_length = None;
        let nr = self.points.len();
        if nr == 0 {
            return;
        }
        let seg_size = seg_array_size(nr, self.cyclic);
        if seg_size == 0 {
            // Single non-cyclic point: upstream allocates a zero-length array
            // and writes nothing; represent that as an empty array.
            self.accum_length = Some(Vec::new());
            return;
        }
        let mut len_data = vec![0.0f32; seg_size];
        let mut prev_len = 0.0f32;
        for i in 0..nr.saturating_sub(1) {
            prev_len += len_v3v3(self.points[i].vec, self.points[i + 1].vec);
            len_data[i] = prev_len;
        }
        if self.cyclic {
            len_data[seg_size - 1] =
                prev_len + len_v3v3(self.points[0].vec, self.points[nr - 1].vec);
        }
        self.accum_length = Some(len_data);
    }
}

/// Indices of the four control points for segment `idx`
/// (`get_curve_points_from_idx`), with end duplication / cyclic wrap.
fn curve_point_indices(idx: usize, nr: usize, cyclic: bool) -> [usize; 4] {
    debug_assert!(nr > 1);
    debug_assert!(idx < nr - 1 || (cyclic && idx < nr));
    if idx == 0 {
        let p0 = if cyclic { nr - 1 } else { 0 };
        let p3 = if nr > 2 { 2 } else { 1 };
        return [p0, 0, 1, p3];
    }
    if idx == nr - 2 {
        let p3 = if cyclic { 0 } else { idx + 1 };
        return [idx - 1, idx, idx + 1, p3];
    }
    if idx == nr - 1 {
        // Last segment of a cyclic curve, wrapping to the start.
        return [idx - 1, idx, 0, 1];
    }
    [idx - 1, idx, idx + 1, idx + 2]
}

/// `binary_search_anim_path`: find the segment containing `goal_len` and the
/// fraction through it. Ported with its original search shape, including
/// the single-segment special case.
pub fn binary_search_anim_path(accum_len: &[f32], goal_len: f32) -> Option<(usize, f32)> {
    let seg_size = accum_len.len();
    if seg_size == 0 {
        return None;
    }
    if seg_size == 1 {
        return Some((0, goal_len / accum_len[0]));
    }
    let mut cur_base = 0usize;
    let mut cur_step = seg_size - 1;
    loop {
        let cur_idx = cur_base + cur_step / 2;
        if cur_idx + 1 >= seg_size {
            return None;
        }
        let left_len = accum_len[cur_idx];
        let right_len = accum_len[cur_idx + 1];
        if left_len <= goal_len && right_len > goal_len {
            return Some((cur_idx + 1, (goal_len - left_len) / (right_len - left_len)));
        }
        if cur_idx == 0 {
            return Some((0, goal_len / accum_len[0]));
        }
        if cur_step == 0 {
            return None;
        }
        if left_len < goal_len {
            cur_base = cur_idx + 1;
            cur_step -= 1;
        }
        cur_step /= 2;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyInterpolation {
    Linear,
    Cardinal,
    BSpline,
}

/// `key_curve_position_weights` from `BKE_key`.
fn position_weights(t: f32, kind: KeyInterpolation) -> [f32; 4] {
    match kind {
        KeyInterpolation::Linear => [0.0, 1.0 - t, t, 0.0],
        KeyInterpolation::Cardinal => {
            let t2 = t * t;
            let t3 = t2 * t;
            [
                -0.5 * t3 + t2 - 0.5 * t,
                1.5 * t3 - 2.5 * t2 + 1.0,
                -1.5 * t3 + 2.0 * t2 + 0.5 * t,
                0.5 * t3 - 0.5 * t2,
            ]
        }
        KeyInterpolation::BSpline => {
            let t2 = t * t;
            let t3 = t2 * t;
            let inv = 1.0 - t;
            [
                inv * inv * inv / 6.0,
                (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0,
                (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0,
                t3 / 6.0,
            ]
        }
    }
}

/// `key_curve_tangent_weights` (derivative of the position weights).
fn tangent_weights(t: f32, kind: KeyInterpolation) -> [f32; 4] {
    match kind {
        KeyInterpolation::Linear => [0.0, -1.0, 1.0, 0.0],
        KeyInterpolation::Cardinal => {
            let t2 = t * t;
            [
                -1.5 * t2 + 2.0 * t - 0.5,
                4.5 * t2 - 5.0 * t,
                -4.5 * t2 + 4.0 * t + 0.5,
                1.5 * t2 - t,
            ]
        }
        KeyInterpolation::BSpline => {
            let t2 = t * t;
            let inv = 1.0 - t;
            [
                -inv * inv / 2.0,
                (3.0 * t2 - 4.0 * t) / 2.0,
                (-9.0 * t2 + 6.0 * t + 3.0) / 6.0,
                t2 / 2.0,
            ]
        }
    }
}

fn quat_normalize(q: [f32; 4]) -> [f32; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
}

/// `interp_qt_qtqt`: spherical interpolation between w-first quaternions.
fn quat_interp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let a = quat_normalize(a);
    let mut b = quat_normalize(b);
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        dot = -dot;
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    if dot > 0.9995 {
        return quat_normalize([
            a[0] + t * (b[0] - a[0]),
            a[1] + t * (b[1] - a[1]),
            a[2] + t * (b[2] - a[2]),
            a[3] + t * (b[3] - a[3]),
        ]);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    [
        wa * a[0] + wb * b[0],
        wa * a[1] + wb * b[1],
        wa * a[2] + wb * b[2],
        wa * a[3] + wb * b[3],
    ]
}

/// Everything `BKE_where_on_path` can output; `None` fields correspond to
/// null output pointers upstream. Request only what is needed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathSample {
    /// Position xyz + tilt in w.
    pub vec: Option<[f32; 4]>,
    pub dir: Option<[f32; 3]>,
    pub quat: Option<[f32; 4]>,
    pub radius: Option<f32>,
    pub weight: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PathQuery {
    pub vec: bool,
    pub dir: bool,
    pub quat: bool,
    pub radius: bool,
    pub weight: bool,
}

impl PathQuery {
    pub fn all() -> Self {
        Self { vec: true, dir: true, quat: true, radius: true, weight: true }
    }
}

/// `BKE_where_on_path`. `ctime` is normalized path time; cyclic paths wrap
/// it into `[0, 1]`, others clamp at the ends via the start/end branch.
/// Returns `None` for the upstream `false` cases: no accumulated lengths,
/// or fewer than two bevel points.
pub fn where_on_path(path: &CurvePath, mut ctime: f32, query: PathQuery) -> Option<PathSample> {
    let accum = path.accum_length.as_ref()?;
    let nr = path.points.len();
    if nr < 2 {
        return None;
    }
    if path.cyclic && !(0.0..=1.0).contains(&ctime) {
        ctime -= ctime.floor();
    }
    let seg_size = seg_array_size(nr, path.cyclic);
    if accum.len() < seg_size || seg_size == 0 {
        return None;
    }
    let goal_len = ctime * accum[seg_size - 1];

    let (idx, frac) = if ctime <= 0.0 || ctime >= 1.0 {
        let clamp_time = ctime.clamp(0.0, 1.0);
        let idx = (clamp_time * (seg_size - 1) as f32) as usize;
        let frac = if idx == 0 {
            goal_len / accum[0]
        } else {
            (goal_len - accum[idx - 1]) / (accum[idx] - accum[idx - 1])
        };
        (idx, frac)
    } else {
        binary_search_anim_path(&accum[..seg_size], goal_len)?
    };

    let indices = curve_point_indices(idx, nr, path.cyclic);
    let p: [&BevPoint; 4] = [
        &path.points[indices[0]],
        &path.points[indices[1]],
        &path.points[indices[2]],
        &path.points[indices[3]],
    ];

    let mut sample = PathSample::default();

    if query.dir {
        let w = tangent_weights(frac, KeyInterpolation::BSpline);
        let mut dir = [0.0f32; 3];
        for axis in 0..3 {
            dir[axis] = w[0] * p[0].vec[axis]
                + w[1] * p[1].vec[axis]
                + w[2] * p[2].vec[axis]
                + w[3] * p[3].vec[axis];
            dir[axis] = -dir[axis];
        }
        sample.dir = Some(dir);
    }

    let kind = match path.spline_type {
        SplineType::Poly | SplineType::Bezier | SplineType::Nurbs => KeyInterpolation::Linear,
        SplineType::Other if indices[2] == indices[3] => KeyInterpolation::Cardinal,
        SplineType::Other => KeyInterpolation::BSpline,
    };
    let mut w = position_weights(frac, kind);

    if query.vec {
        let mut vec = [0.0f32; 4];
        for axis in 0..3 {
            vec[axis] = w[0] * p[0].vec[axis]
                + w[1] * p[1].vec[axis]
                + w[2] * p[2].vec[axis]
                + w[3] * p[3].vec[axis];
        }
        sample.vec = Some(vec);
    }

    // Weights are clamped before interpolating anything but position.
    for weight in &mut w {
        *weight = weight.clamp(0.0, 1.0);
    }

    if let Some(vec) = &mut sample.vec {
        vec[3] = w[0] * p[0].tilt + w[1] * p[1].tilt + w[2] * p[2].tilt + w[3] * p[3].tilt;
    }

    if query.quat {
        let totfac = w[0] + w[3];
        let q1 = if totfac > f32::EPSILON {
            quat_interp(p[0].quat, p[3].quat, w[3] / totfac)
        } else {
            p[1].quat
        };
        let totfac = w[1] + w[2];
        let q2 = if totfac > f32::EPSILON {
            quat_interp(p[1].quat, p[2].quat, w[2] / totfac)
        } else {
            p[3].quat
        };
        let totfac = w[0] + w[1] + w[2] + w[3];
        sample.quat = Some(if totfac > f32::EPSILON {
            quat_interp(q1, q2, (w[1] + w[2]) / totfac)
        } else {
            q2
        });
    }

    if query.radius {
        sample.radius =
            Some(w[0] * p[0].radius + w[1] * p[1].radius + w[2] * p[2].radius + w[3] * p[3].radius);
    }
    if query.weight {
        sample.weight =
            Some(w[0] * p[0].weight + w[1] * p[1].weight + w[2] * p[2].weight + w[3] * p[3].weight);
    }

    Some(sample)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight_path(cyclic: bool) -> CurvePath {
        let mut path = CurvePath {
            points: (0..5)
                .map(|i| BevPoint {
                    vec: [i as f32, 0.0, 0.0],
                    radius: 1.0 + i as f32,
                    weight: 1.0,
                    ..Default::default()
                })
                .collect(),
            cyclic,
            spline_type: SplineType::Poly,
            accum_length: None,
        };
        path.calc_data();
        path
    }

    #[test]
    fn lengths_and_binary_search() {
        let path = straight_path(false);
        assert_eq!(path.array_size(), 4);
        assert_eq!(path.length(), Some(4.0));
        assert_eq!(binary_search_anim_path(&[1.0, 2.0, 3.0, 4.0], 0.5), Some((0, 0.5)));
        assert_eq!(binary_search_anim_path(&[1.0, 2.0, 3.0, 4.0], 2.5), Some((2, 0.5)));
        assert_eq!(binary_search_anim_path(&[2.0], 1.0), Some((0, 0.5)));

        let cyclic = straight_path(true);
        assert_eq!(cyclic.array_size(), 5);
        // Closing segment goes from x=4 back to x=0.
        assert_eq!(cyclic.length(), Some(8.0));
    }

    #[test]
    fn sample_midpoint_and_ends() {
        let path = straight_path(false);
        let mid = where_on_path(&path, 0.5, PathQuery::all()).expect("sample");
        assert_eq!(mid.vec.map(|v| v[0]), Some(2.0));
        assert_eq!(mid.radius, Some(3.0));
        let start = where_on_path(&path, 0.0, PathQuery::all()).expect("start");
        assert_eq!(start.vec.map(|v| v[0]), Some(0.0));
        let end = where_on_path(&path, 1.0, PathQuery::all()).expect("end");
        assert_eq!(end.vec.map(|v| v[0]), Some(4.0));
        // Direction points along -x after the upstream negation.
        assert!(mid.dir.expect("dir")[0] < 0.0);
    }

    #[test]
    fn degenerate_paths_fail() {
        let mut path = CurvePath::default();
        path.calc_data();
        assert!(where_on_path(&path, 0.5, PathQuery::all()).is_none());
        path.points.push(BevPoint::default());
        path.calc_data();
        assert!(where_on_path(&path, 0.5, PathQuery::all()).is_none());
    }
}
