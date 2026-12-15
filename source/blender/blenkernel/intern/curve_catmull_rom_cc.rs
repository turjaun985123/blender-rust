// Catmull-Rom curve evaluation: basis weights, segment evaluation
// and attribute interpolation, cyclic and non-cyclic, including the
// one- and two-point special cases.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_catmull_rom.cc";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];

pub fn segments_num(points_num: usize, cyclic: bool) -> usize {
    // Upstream BKE_curves.hh: (cyclic && points_num > 1) ? points_num
    // : points_num - 1. A single cyclic point has zero segments, so
    // calculate_evaluated_num yields max(0, 1) = 1 evaluated point.
    if cyclic && points_num > 1 { points_num } else { points_num.saturating_sub(1) }
}

pub fn calculate_evaluated_num(points_num: usize, cyclic: bool, resolution: i32) -> usize {
    let per_segment = resolution.max(1) as usize;
    let eval = per_segment * segments_num(points_num, cyclic);
    if cyclic { eval.max(1) } else { eval + 1 }
}

/// Basis weights (not yet scaled by 1/2) for the four control points
/// around a segment at `parameter`.
pub fn calculate_basis(parameter: f32) -> [f32; 4] {
    let t = parameter;
    let s = 1.0 - parameter;
    [
        -t * s * s,
        2.0 + t * t * (3.0 * t - 5.0),
        2.0 + s * s * (3.0 * s - 5.0),
        -s * t * t,
    ]
}

fn interpolate4<T: Copy>(a: T, b: T, c: T, d: T, t: f32,
    blend: &impl Fn(&[(T, f32)]) -> T) -> T {
    let w = calculate_basis(t);
    blend(&[(a, w[0] * 0.5), (b, w[1] * 0.5), (c, w[2] * 0.5), (d, w[3] * 0.5)])
}

fn evaluate_segment<T: Copy>(a: T, b: T, c: T, d: T, dst: &mut [T],
    blend: &impl Fn(&[(T, f32)]) -> T) {
    if dst.is_empty() { return; }
    let step = 1.0 / dst.len() as f32;
    dst[0] = b;
    for i in 1..dst.len() {
        dst[i] = interpolate4(a, b, c, d, i as f32 * step, blend);
    }
}

fn interpolate_generic<T: Copy>(src: &[T], cyclic: bool,
    ranges: &dyn Fn(usize) -> (usize, usize), total: usize,
    blend: impl Fn(&[(T, f32)]) -> T) -> Vec<T> {
    if src.is_empty() || total == 0 { return Vec::new(); }
    let mut dst = vec![src[0]; total];
    if src.len() == 1 {
        dst[0] = src[0];
        return dst;
    }
    let n = src.len();
    if n == 2 {
        let (s, e) = ranges(0);
        evaluate_segment(src[0], src[0], src[1], src[1], &mut dst[s..e], &blend);
        if cyclic {
            let (s, e) = ranges(1);
            evaluate_segment(src[1], src[1], src[0], src[0], &mut dst[s..e], &blend);
        } else if let Some(last) = dst.last_mut() {
            *last = src[1];
        }
        return dst;
    }
    // First, second-to-last and last segments wrap or clamp.
    let seg = |dst: &mut Vec<T>, index: usize, a: T, b: T, c: T, d: T| {
        let (s, e) = ranges(index);
        if s < e { evaluate_segment(a, b, c, d, &mut dst[s..e], &blend); }
    };
    if cyclic {
        seg(&mut dst, 0, src[n - 1], src[0], src[1], src[2]);
        seg(&mut dst, n - 2, src[n - 3], src[n - 2], src[n - 1], src[0]);
        seg(&mut dst, n - 1, src[n - 2], src[n - 1], src[0], src[1]);
    } else {
        seg(&mut dst, 0, src[0], src[0], src[1], src[2]);
        seg(&mut dst, n - 2, src[n - 3], src[n - 2], src[n - 1], src[n - 1]);
        if let Some(last) = dst.last_mut() { *last = src[n - 1]; }
    }
    for i in 1..n.saturating_sub(2) {
        seg(&mut dst, i, src[i - 1], src[i], src[i + 1], src[i + 2]);
    }
    dst
}

pub fn interpolate_to_evaluated_f32(src: &[f32], cyclic: bool, resolution: i32) -> Vec<f32> {
    let per = resolution.max(1) as usize;
    let total = calculate_evaluated_num(src.len(), cyclic, resolution);
    interpolate_generic(src, cyclic, &|i| (i * per, (i + 1) * per), total,
        |terms| terms.iter().map(|(v, w)| v * w).sum())
}

pub fn interpolate_to_evaluated_vec3(src: &[Vec3], cyclic: bool, resolution: i32) -> Vec<Vec3> {
    let per = resolution.max(1) as usize;
    let total = calculate_evaluated_num(src.len(), cyclic, resolution);
    interpolate_generic(src, cyclic, &|i| (i * per, (i + 1) * per), total, |terms| {
        let mut out = [0.0; 3];
        for (v, w) in terms {
            for axis in 0..3 { out[axis] += v[axis] * w; }
        }
        out
    })
}

/// Variant driven by per-segment evaluated offsets (size points+1).
pub fn interpolate_to_evaluated_offsets_f32(src: &[f32], cyclic: bool,
    offsets: &[usize]) -> Vec<f32> {
    let total = offsets.last().copied().unwrap_or(0);
    interpolate_generic(src, cyclic, &|i| (offsets[i], offsets[i + 1]), total,
        |terms| terms.iter().map(|(v, w)| v * w).sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evaluated_counts() {
        assert_eq!(calculate_evaluated_num(4, false, 3), 10);
        assert_eq!(calculate_evaluated_num(4, true, 3), 12);
        assert_eq!(calculate_evaluated_num(1, true, 3), 1);
        assert_eq!(calculate_evaluated_num(1, false, 3), 1);
        assert_eq!(calculate_evaluated_num(2, false, 0), 2);
    }
    #[test]
    fn basis_endpoints() {
        assert_eq!(calculate_basis(0.0), [0.0, 2.0, 0.0, 0.0]);
        assert_eq!(calculate_basis(1.0), [0.0, 0.0, 2.0, 0.0]);
        let sum: f32 = calculate_basis(0.37).iter().sum();
        assert!((sum - 2.0).abs() < 1e-6);
    }
    #[test]
    fn interpolation_passes_through_points() {
        let src = [0.0f32, 1.0, 3.0, 6.0];
        let out = interpolate_to_evaluated_f32(&src, false, 2);
        assert_eq!(out.len(), 7);
        assert_eq!([out[0], out[2], out[4], out[6]], src);
        let cyclic = interpolate_to_evaluated_f32(&src, true, 2);
        assert_eq!(cyclic.len(), 8);
        assert_eq!([cyclic[0], cyclic[2], cyclic[4], cyclic[6]], src);
        assert_eq!(interpolate_to_evaluated_f32(&[5.0], true, 4), vec![5.0]);
        let two = interpolate_to_evaluated_vec3(
            &[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]], false, 2);
        assert_eq!(two.len(), 3);
        assert_eq!(two[2], [2.0, 0.0, 0.0]);
    }
}
