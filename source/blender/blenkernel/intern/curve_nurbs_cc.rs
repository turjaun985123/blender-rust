//! NURBS curve evaluation: knot generation for every knots mode,
//! basis-function cache (de Boor) and rational/non-rational
//! attribute interpolation.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_nurbs.cc";
pub const ORIGINAL_LINES: u32 = 383;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnotsMode { Normal, Endpoint, Bezier, EndpointBezier, Custom }

impl KnotsMode {
    fn is_bezier(self) -> bool {
        matches!(self, KnotsMode::Bezier | KnotsMode::EndpointBezier)
    }
    fn is_endpoint(self) -> bool {
        matches!(self, KnotsMode::Endpoint | KnotsMode::EndpointBezier)
    }
}

pub fn knots_num(points_num: usize, order: i32, cyclic: bool) -> usize {
    points_num + order.max(0) as usize + if cyclic { (order - 1).max(0) as usize } else { 0 }
}
pub fn control_points_num(points_num: usize, order: i32, cyclic: bool) -> usize {
    points_num + if cyclic { (order - 1).max(0) as usize } else { 0 }
}

pub fn check_valid_eval_params(points_num: usize, order: i32, cyclic: bool,
    mode: KnotsMode, resolution: i32) -> bool {
    if (points_num as i32) < order || order < 2 || resolution < 1 {
        return false;
    }
    if mode.is_bezier() {
        if mode == KnotsMode::Bezier && points_num as i32 <= order {
            return false;
        }
        return !cyclic || points_num % (order as usize - 1) == 0;
    }
    true
}

fn calc_nonzero_knot_spans(points_num: usize, mode: KnotsMode,
    order: i32, cyclic: bool) -> usize {
    let repeat_inner = if mode.is_bezier() { order - 1 } else { 1 };
    let before = order + i32::from(mode.is_bezier() && !mode.is_endpoint() && order > 2);
    let after = order - 1
        + if cyclic && mode == KnotsMode::Endpoint { order - 2 } else { 0 };
    let geometry = knots_num(points_num, order, cyclic) as i32 - before - after;
    ((geometry + repeat_inner - 1) / repeat_inner).max(0) as usize
}

fn is_breakpoint(knots: &[f32], span: usize) -> bool {
    knots.get(span + 1).zip(knots.get(span)).is_some_and(|(b, a)| b - a > 0.0)
}

fn count_nonzero_knot_spans(points_num: usize, order: i32, cyclic: bool,
    knots: &[f32]) -> usize {
    let degree = (order - 1).max(0) as usize;
    let wrapped = control_points_num(points_num, order, cyclic);
    (degree..wrapped).filter(|&span| is_breakpoint(knots, span)).count()
}

pub fn calculate_evaluated_num(points_num: usize, order: i32, cyclic: bool,
    resolution: i32, mode: KnotsMode, knots: &[f32]) -> usize {
    if !check_valid_eval_params(points_num, order, cyclic, mode, resolution) {
        return points_num;
    }
    let spans = if mode == KnotsMode::Custom && !knots.is_empty() {
        count_nonzero_knot_spans(points_num, order, cyclic, knots)
    } else {
        calc_nonzero_knot_spans(points_num, mode, order, cyclic)
    };
    resolution as usize * spans + usize::from(!cyclic)
}

fn copy_custom_knots(order: i32, cyclic: bool, custom: &[f32], knots: &mut [f32]) {
    let n = custom.len().min(knots.len());
    knots[..n].copy_from_slice(&custom[..n]);
    if cyclic && order >= 2 {
        let tail_len = (order - 1) as usize;
        if knots.len() >= tail_len && !custom.is_empty() {
            let shift = custom[custom.len() - 1] - knots[(order - 1) as usize];
            let tail_start = knots.len() - tail_len;
            for i in 0..tail_len {
                knots[tail_start + i] = knots[order as usize + i] + shift;
            }
        }
    }
}

pub fn calculate_knots(points_num: usize, mode: KnotsMode, order: i32,
    cyclic: bool) -> Vec<f32> {
    let total = knots_num(points_num, order, cyclic);
    let mut knots = vec![0.0f32; total];
    let repeat_inner = if mode.is_bezier() { order - 1 } else { 1 };
    let head = if mode.is_endpoint() {
        order - i32::from(cyclic)
    } else if mode.is_bezier() {
        2.min(repeat_inner)
    } else { 1 };
    let tail = if cyclic {
        2 * order - 1
    } else if mode.is_endpoint() { order } else { 0 };
    let offset = usize::from(mode.is_endpoint() && cyclic);
    let mut current = 0.0f32;
    if offset == 1 {
        knots[0] = current;
        current += 1.0;
    }
    let mut r = head;
    let body_end = total.saturating_sub(offset + tail.max(0) as usize) + offset;
    for slot in knots.iter_mut().take(body_end).skip(offset) {
        *slot = current;
        r -= 1;
        if r == 0 {
            current += 1.0;
            r = repeat_inner;
        }
    }
    let tail = tail.max(0) as usize;
    if tail > 0 && total >= tail {
        let tail_index = total - tail;
        for i in 0..tail {
            knots[tail_index + i] = current + (knots[i] - knots[0]);
        }
    }
    knots
}

pub fn load_curve_knots(mode: KnotsMode, points_num: usize, order: i32,
    cyclic: bool, custom_knots: &[f32]) -> Vec<f32> {
    if mode == KnotsMode::Custom {
        let mut knots = vec![0.0; knots_num(points_num, order, cyclic)];
        copy_custom_knots(order, cyclic, custom_knots, &mut knots);
        knots
    } else {
        calculate_knots(points_num, mode, order, cyclic)
    }
}

pub fn calculate_multiplicity_sequence(knots: &[f32]) -> Vec<usize> {
    if knots.is_empty() { return Vec::new(); }
    let mut out = Vec::new();
    let mut m = 1usize;
    for i in 1..knots.len() {
        if knots[i - 1] == knots[i] {
            m += 1;
        } else {
            out.push(m);
            m = 1;
        }
    }
    out.push(m);
    out
}

/// De Boor basis weights for one parameter in a knot span; returns
/// (weights of length order, first control point index).
pub fn calculate_basis_for_point(knots: &[f32], degree: usize,
    parameter: f32, span_index: usize) -> (Vec<f32>, usize) {
    let order = degree + 1;
    let mut weights = vec![0.0f32; order];
    weights[0] = 1.0;
    let mut left = vec![0.0f32; order];
    let mut right = vec![0.0f32; order];
    for j in 1..=degree {
        left[j] = parameter - knots[span_index + 1 - j];
        right[j] = knots[span_index + j] - parameter;
        let mut saved = 0.0f32;
        for r in 0..j {
            let temp = weights[r] / (right[r + 1] + left[j - r]);
            weights[r] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        weights[j] = saved;
    }
    (weights, span_index - degree)
}

#[derive(Clone, Debug, Default)]
pub struct BasisCache {
    pub weights: Vec<f32>,
    pub start_indices: Vec<usize>,
    pub invalid: bool,
}

pub fn calculate_basis_cache(points_num: usize, evaluated_num: usize,
    order: i32, resolution: i32, cyclic: bool, mode: KnotsMode,
    knots: &[f32]) -> BasisCache {
    let order_usize = order.max(0) as usize;
    let mut cache = BasisCache {
        weights: vec![0.0; evaluated_num * order_usize],
        start_indices: vec![0; evaluated_num],
        invalid: false,
    };
    if evaluated_num == 0 || points_num == 0 {
        return cache;
    }
    if !check_valid_eval_params(points_num, order, cyclic, mode, resolution) {
        cache.invalid = true;
        return cache;
    }
    let degree = (order - 1) as usize;
    let wrapped = control_points_num(points_num, order, cyclic);
    let span_offsets: Vec<usize> = (degree..wrapped)
        .filter(|&span| is_breakpoint(knots, span))
        .collect();
    let resolution = resolution.max(1) as usize;
    for (index, &span) in span_offsets.iter().enumerate() {
        let delta = knots[span + 1] - knots[span];
        let step = delta / resolution as f32;
        for s in 0..resolution {
            let eval = index * resolution + s;
            if eval >= evaluated_num { break; }
            let parameter = knots[span] + s as f32 * step;
            let (weights, start) =
                calculate_basis_for_point(knots, degree, parameter, span);
            cache.weights[eval * order_usize..(eval + 1) * order_usize]
                .copy_from_slice(&weights);
            cache.start_indices[eval] = start;
        }
    }
    if !cyclic {
        if let Some(&last_span) = span_offsets.last() {
            let eval = evaluated_num - 1;
            let (weights, start) = calculate_basis_for_point(
                knots, degree, knots[wrapped], last_span);
            cache.weights[eval * order_usize..(eval + 1) * order_usize]
                .copy_from_slice(&weights);
            cache.start_indices[eval] = start;
        }
    }
    cache
}

fn interpolate_generic<T: Copy>(cache: &BasisCache, order: usize,
    control_weights: Option<&[f32]>, src: &[T],
    blend: impl Fn(&[(T, f32)]) -> T) -> Vec<T> {
    if src.is_empty() { return Vec::new(); }
    if cache.invalid {
        return src.to_vec();
    }
    (0..cache.start_indices.len()).map(|i| {
        let terms: Vec<(T, f32)> = (0..order).map(|j| {
            let point = (cache.start_indices[i] + j) % src.len();
            let mut weight = cache.weights[i * order + j];
            if let Some(cw) = control_weights {
                weight *= cw[point];
            }
            (src[point], weight)
        }).collect();
        blend(&terms)
    }).collect()
}

pub fn interpolate_to_evaluated_f32(cache: &BasisCache, order: i32,
    control_weights: Option<&[f32]>, src: &[f32]) -> Vec<f32> {
    interpolate_generic(cache, order.max(0) as usize, control_weights, src, |terms| {
        let total: f32 = terms.iter().map(|(_, w)| w).sum();
        if total == 0.0 { 0.0 } else {
            terms.iter().map(|(v, w)| v * w).sum::<f32>() / total
        }
    })
}

pub fn interpolate_to_evaluated_vec3(cache: &BasisCache, order: i32,
    control_weights: Option<&[f32]>, src: &[Vec3]) -> Vec<Vec3> {
    interpolate_generic(cache, order.max(0) as usize, control_weights, src, |terms| {
        let total: f32 = terms.iter().map(|(_, w)| w).sum();
        let mut out = [0.0; 3];
        if total != 0.0 {
            for (v, w) in terms {
                for axis in 0..3 { out[axis] += v[axis] * w / total; }
            }
        }
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validity_and_counts() {
        assert!(check_valid_eval_params(4, 4, false, KnotsMode::Endpoint, 4));
        assert!(!check_valid_eval_params(3, 4, false, KnotsMode::Endpoint, 4));
        assert!(!check_valid_eval_params(4, 1, false, KnotsMode::Normal, 4));
        assert!(!check_valid_eval_params(4, 4, false, KnotsMode::Bezier, 4));
        assert_eq!(knots_num(4, 4, false), 8);
        assert_eq!(knots_num(4, 4, true), 11);
        assert_eq!(control_points_num(4, 4, true), 7);
    }
    #[test]
    fn endpoint_knots_and_evaluation() {
        let knots = calculate_knots(4, KnotsMode::Endpoint, 4, false);
        assert_eq!(knots, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
        let evaluated = calculate_evaluated_num(4, 4, false, 4, KnotsMode::Endpoint, &knots);
        assert_eq!(evaluated, 5);
        let cache = calculate_basis_cache(4, evaluated, 4, 4, false,
            KnotsMode::Endpoint, &knots);
        let src = [[0.0, 0.0, 0.0], [1.0, 2.0, 0.0], [2.0, 2.0, 0.0], [3.0, 0.0, 0.0]];
        let out = interpolate_to_evaluated_vec3(&cache, 4, None, &src);
        assert_eq!(out[0], src[0]);
        assert_eq!(out[4], src[3]);
        assert!((out[2][0] - 1.5).abs() < 1e-6);
        // Rational weights pull the midpoint toward the heavy point.
        let weighted = interpolate_to_evaluated_vec3(&cache, 4,
            Some(&[1.0, 10.0, 1.0, 1.0]), &src);
        assert!(weighted[2][0] < out[2][0]);
    }
    #[test]
    fn multiplicity_and_custom() {
        assert_eq!(calculate_multiplicity_sequence(&[0.0, 0.0, 1.0, 2.0, 2.0, 2.0]),
            vec![2, 1, 3]);
        let knots = load_curve_knots(KnotsMode::Custom, 3, 3, false,
            &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
        assert_eq!(knots, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
    }
}
