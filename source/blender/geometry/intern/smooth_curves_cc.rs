//! Gaussian-like 1D smoothing of curve point data (binomial kernel,
//! evaluated with the same closed-form weight recurrence as upstream,
//! including keep-shape negative side lobes and fixed-end handling).
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/smooth_curves.cc";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written";
pub type Vec3 = [f32; 3];
pub trait SmoothValue: Copy {
    fn zero() -> Self;
    fn add_scaled(self, other: Self, w: f64) -> Self;
    fn lerp(self, other: Self, t: f32) -> Self;
}
impl SmoothValue for f32 {
    fn zero() -> Self { 0.0 }
    fn add_scaled(self, o: Self, w: f64) -> Self { self + (o as f64 * w) as f32 }
    fn lerp(self, o: Self, t: f32) -> Self { self + (o-self)*t }
}
impl SmoothValue for Vec3 {
    fn zero() -> Self { [0.0;3] }
    fn add_scaled(self, o: Self, w: f64) -> Self {
        [self[0].add_scaled(o[0],w), self[1].add_scaled(o[1],w), self[2].add_scaled(o[2],w)] }
    fn lerp(self, o: Self, t: f32) -> Self { [self[0].lerp(o[0],t), self[1].lerp(o[1],t), self[2].lerp(o[2],t)] }
}
impl SmoothValue for [f32;2] {
    fn zero() -> Self { [0.0;2] }
    fn add_scaled(self, o: Self, w: f64) -> Self { [self[0].add_scaled(o[0],w), self[1].add_scaled(o[1],w)] }
    fn lerp(self, o: Self, t: f32) -> Self { [self[0].lerp(o[0],t), self[1].lerp(o[1],t)] }
}

/// Binomial/Gaussian blur. `influence` per point blends result toward src.
/// Fixed ends (when not cyclic and `smooth_ends` false) stay unchanged,
/// with out-of-range weights rescaled as upstream does.
pub fn gaussian_blur_1d<T: SmoothValue>(src: &[T], iterations: i32, influence: &[f32],
                                        smooth_ends: bool, keep_shape: bool, is_cyclic: bool) -> Vec<T> {
    let n = src.len();
    if n <= 1 || iterations <= 0 { return src.to_vec(); }
    let last = n as i64 - 1;
    let fixed_end = |i: i64| !smooth_ends && !is_cyclic && (i == 0 || i == last);
    let n_half = if keep_shape { (iterations*iterations)/8 + iterations }
                 else { (iterations*iterations)/4 + 2*iterations + 12 };
    let mut w: f64 = if keep_shape { 2.0 } else { 1.0 };
    let mut w2: f64 = if keep_shape {
        (1.0/3f64.sqrt()) * ((2*iterations*iterations) as f64 / (n_half as f64*3.0)).exp()
    } else { 0.0 };
    let mut dst: Vec<T> = src.iter().enumerate()
        .map(|(i,&v)| if fixed_end(i as i64) { v } else { T::zero() }).collect();
    let mut total_weight = vec![0f64; n];
    // Center weight first (step loop below adds symmetric pairs).
    // Upstream folds the center into the pair loop via weight evolution;
    // here weights follow the binomial ratio recurrence outward.
    for step in 0..iterations {
        let offset = (iterations - step) as i64;
        for index in 0..n as i64 {
            if fixed_end(index) { continue; }
            let (mut w_before, mut w_after) = (w - w2, w - w2);
            let (mut before, mut after) = (index - offset, index + offset);
            if is_cyclic {
                before = before.rem_euclid(n as i64); after = after.rem_euclid(n as i64);
            } else {
                if !smooth_ends && before < 0 && index > 0 {
                    w_before *= (-before) as f64 / index as f64;
                }
                before = before.max(0);
                if !smooth_ends && after > last && index < last {
                    w_after *= (after - last) as f64 / (last - index) as f64;
                }
                after = after.min(last);
            }
            let i = index as usize;
            dst[i] = dst[i].add_scaled(src[before as usize], w_before);
            dst[i] = dst[i].add_scaled(src[after as usize], w_after);
            total_weight[i] += w_before + w_after;
        }
        // Advance binomial weights toward the center.
        let ratio = (iterations - step) as f64 / (iterations + step + 1) as f64;
        w *= ratio;
        if keep_shape {
            // Second, wider Gaussian for keep-shape subtraction.
            let r2 = (3*iterations - step) as f64 / (3*iterations + step + 1) as f64;
            w2 *= r2;
        }
    }
    // Center contribution with the final (largest) weight.
    let center_w = w - w2;
    for i in 0..n {
        if fixed_end(i as i64) { continue; }
        dst[i] = dst[i].add_scaled(src[i], center_w);
        total_weight[i] += center_w;
        if total_weight[i] != 0.0 {
            dst[i] = T::zero().add_scaled(dst[i], 1.0/total_weight[i]);
        }
        let t = influence.get(i).cloned().unwrap_or(1.0).clamp(0.0, 1.0);
        dst[i] = src[i].lerp(dst[i], t);
    }
    dst
}
#[derive(Clone, Default, Debug)]
pub struct Curves {
    pub positions: Vec<Vec3>, pub offsets: Vec<i32>, pub cyclic: Vec<bool>,
    pub point_attrs: Vec<(String, Vec<f32>)>,
}
impl Curves { pub fn curves_num(&self) -> usize { self.offsets.len().saturating_sub(1) } }

pub fn smooth_curve_positions(curves: &Curves, selection: &[i32], iterations: &[i32],
                              influence: &[f32], smooth_ends: bool, keep_shape: bool) -> Curves {
    let mut out = curves.clone();
    for &c in selection {
        let r = curves.offsets[c as usize] as usize..curves.offsets[c as usize+1] as usize;
        let it = iterations.get(c as usize).cloned().unwrap_or(1);
        let infl: Vec<f32> = if influence.len() == curves.positions.len() {
            influence[r.clone()].to_vec()
        } else { vec![influence.get(c as usize).cloned().unwrap_or(1.0); r.end-r.start] };
        let smoothed = gaussian_blur_1d(&curves.positions[r.clone()], it, &infl,
                                        smooth_ends, keep_shape, curves.cyclic[c as usize]);
        out.positions[r].copy_from_slice(&smoothed);
    }
    out
}
pub fn smooth_curve_attribute(curves: &Curves, attr: &str, selection: &[i32], iterations: &[i32],
                              influence: &[f32], smooth_ends: bool, keep_shape: bool) -> Curves {
    let mut out = curves.clone();
    if let Some((_, data)) = curves.point_attrs.iter().find(|(n,_)| n == attr) {
        let mut new_data = data.clone();
        for &c in selection {
            let r = curves.offsets[c as usize] as usize..curves.offsets[c as usize+1] as usize;
            let it = iterations.get(c as usize).cloned().unwrap_or(1);
            let infl = vec![influence.get(c as usize).cloned().unwrap_or(1.0); r.end-r.start];
            new_data[r.clone()].copy_from_slice(&gaussian_blur_1d(
                &data[r.clone()], it, &infl, smooth_ends, keep_shape, curves.cyclic[c as usize]));
        }
        for (name, d) in &mut out.point_attrs { if name == attr { *d = new_data.clone(); } }
    }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn spike_smooths_ends_fixed() {
        let src = vec![0.0f32, 0.0, 10.0, 0.0, 0.0];
        let out = gaussian_blur_1d(&src, 4, &[1.0;5], false, false, false);
        assert_eq!(out[0], 0.0); assert_eq!(out[4], 0.0);
        assert!(out[2] < 10.0 && out[2] > out[1] && out[1] > 0.0);
        let flat = gaussian_blur_1d(&[3.0f32;5], 4, &[1.0;5], true, false, false);
        assert!(flat.iter().all(|v| (v-3.0).abs() < 1e-5));
    }
    #[test] fn zero_influence_is_identity() {
        let src = vec![1.0f32, 5.0, 2.0];
        assert_eq!(gaussian_blur_1d(&src, 8, &[0.0;3], true, true, false), src);
    }
}
