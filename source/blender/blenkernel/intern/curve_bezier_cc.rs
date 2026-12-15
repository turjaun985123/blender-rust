//! Bezier curve evaluation and handle calculation: evaluated
//! offsets, de Casteljau insertion, auto/aligned/vector handles,
//! forward-difference segment evaluation and attribute interpolation.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_bezier.cc";
pub const ORIGINAL_LINES: u32 = 452;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];
pub type Vec2 = [f32; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Auto, Vector, Align }

fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn length(a: Vec3) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn distance(a: Vec3, b: Vec3) -> f32 { length(sub(a, b)) }
fn normalize(a: Vec3) -> Vec3 {
    let len = length(a);
    if len == 0.0 { [0.0; 3] } else { scale(a, 1.0 / len) }
}
fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b, a), t)) }

pub fn segment_is_vector_types(right: HandleType, left_next: HandleType) -> bool {
    right == HandleType::Vector && left_next == HandleType::Vector
}
pub fn segment_is_vector(left: &[HandleType], right: &[HandleType], segment: usize) -> bool {
    segment_is_vector_types(right[segment], left[segment + 1])
}
pub fn last_cyclic_segment_is_vector(left: &[HandleType], right: &[HandleType]) -> bool {
    match (left.first(), right.last()) {
        (Some(&l), Some(&r)) => segment_is_vector_types(r, l),
        _ => false,
    }
}

/// Offsets of evaluated points per control point (`size + 1` entries).
/// Vector segments contribute a single point.
pub fn calculate_evaluated_offsets(left: &[HandleType], right: &[HandleType],
    cyclic: bool, resolution: i32) -> Vec<usize> {
    let size = left.len();
    let mut offsets = vec![0usize; size + 1];
    if size == 0 { return offsets; }
    if size == 1 {
        offsets[1] = 1;
        return offsets;
    }
    let per_segment = resolution.max(1) as usize;
    let mut offset = 0usize;
    for i in 0..size - 1 {
        offsets[i] = offset;
        offset += if segment_is_vector(left, right, i) { 1 } else { per_segment };
    }
    offsets[size - 1] = offset;
    offset += if cyclic {
        if last_cyclic_segment_is_vector(left, right) { 1 } else { per_segment }
    } else { 1 };
    offsets[size] = offset;
    offsets
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Insertion {
    pub handle_prev: Vec3,
    pub left_handle: Vec3,
    pub position: Vec3,
    pub right_handle: Vec3,
    pub handle_next: Vec3,
}

/// De Casteljau subdivision at `parameter`.
pub fn insert(point_prev: Vec3, handle_prev: Vec3, handle_next: Vec3,
    point_next: Vec3, parameter: f32) -> Insertion {
    let center = mix(handle_prev, handle_next, parameter);
    let new_handle_prev = mix(point_prev, handle_prev, parameter);
    let new_handle_next = mix(handle_next, point_next, parameter);
    let left_handle = mix(new_handle_prev, center, parameter);
    let right_handle = mix(center, new_handle_next, parameter);
    Insertion {
        handle_prev: new_handle_prev,
        left_handle,
        position: mix(left_handle, right_handle, parameter),
        right_handle,
        handle_next: new_handle_next,
    }
}

fn calculate_aligned_handle(position: Vec3, other: Vec3, aligned: Vec3) -> Vec3 {
    let len = distance(aligned, position);
    let dir = normalize(sub(other, position));
    if dir == [0.0; 3] { aligned } else { sub(position, scale(dir, len)) }
}

fn calculate_align_both(position: Vec3, left: Vec3, right: Vec3) -> (Vec3, Vec3) {
    let left_dir = sub(left, position);
    let right_dir = sub(right, position);
    let (left_len, right_len) = (length(left_dir), length(right_dir));
    if left_len == 0.0 && right_len == 0.0 { return (left, right); }
    if left_len == 0.0 { return (sub(position, right_dir), right); }
    if right_len == 0.0 { return (left, sub(position, left_dir)); }
    let align_dir = add(normalize(left_dir), normalize(right_dir));
    let align_len = length(align_dir);
    if align_len <= 0.0001 * (left_len + right_len) {
        return (left, right); // already aligned
    }
    let align_dir = scale(align_dir, 1.0 / align_len);
    let project = |dir: Vec3| {
        let d = dir[0] * align_dir[0] + dir[1] * align_dir[1] + dir[2] * align_dir[2];
        sub(dir, scale(align_dir, d))
    };
    (
        add(position, scale(normalize(project(left_dir)), left_len)),
        add(position, scale(normalize(project(right_dir)), right_len)),
    )
}

pub fn vector_handle(position: Vec3, neighbor: Vec3) -> Vec3 {
    add(position, scale(sub(neighbor, position), 1.0 / 3.0))
}

fn calculate_point_handles(type_left: HandleType, type_right: HandleType,
    position: Vec3, prev: Vec3, next: Vec3, left: &mut Vec3, right: &mut Vec3) {
    if type_left == HandleType::Auto || type_right == HandleType::Auto {
        let prev_diff = sub(position, prev);
        let next_diff = sub(next, position);
        let mut prev_len = length(prev_diff);
        let mut next_len = length(next_diff);
        if prev_len == 0.0 { prev_len = 1.0; }
        if next_len == 0.0 { next_len = 1.0; }
        let dir = add(scale(next_diff, 1.0 / next_len), scale(prev_diff, 1.0 / prev_len));
        // Factor approximating a circular arc, kept for compatibility.
        let len = length(dir) * 2.5614;
        if len != 0.0 {
            if type_left == HandleType::Auto {
                let clamped = prev_len.min(next_len * 5.0);
                *left = add(position, scale(dir, -(clamped / len)));
            }
            if type_right == HandleType::Auto {
                let clamped = next_len.min(prev_len * 5.0);
                *right = add(position, scale(dir, clamped / len));
            }
        }
    }
    if type_left == HandleType::Vector { *left = vector_handle(position, prev); }
    if type_right == HandleType::Vector { *right = vector_handle(position, next); }
    if type_left == HandleType::Align && type_right != HandleType::Align {
        *left = calculate_aligned_handle(position, *right, *left);
    } else if type_left != HandleType::Align && type_right == HandleType::Align {
        *right = calculate_aligned_handle(position, *left, *right);
    }
}

pub fn set_handle_position(position: Vec3, handle_type: HandleType,
    other_type: HandleType, new_handle: Vec3,
    handle: &mut Vec3, handle_other: &mut Vec3) {
    if matches!(handle_type, HandleType::Auto | HandleType::Vector) { return; }
    *handle = new_handle;
    if other_type == HandleType::Align {
        *handle_other = calculate_aligned_handle(position, *handle, *handle_other);
    }
}

pub fn calculate_single_aligned_handles(selection: &[usize], positions: &[Vec3],
    align_with: &[Vec3], align_handles: &mut [Vec3]) {
    for &i in selection {
        align_handles[i] = calculate_aligned_handle(positions[i], align_with[i], align_handles[i]);
    }
}

pub fn calculate_aligned_handles(selection: &[usize], positions: &[Vec3],
    left_in: &[Vec3], right_in: &[Vec3],
    left_out: &mut [Vec3], right_out: &mut [Vec3]) {
    for &i in selection {
        let (l, r) = calculate_align_both(positions[i], left_in[i], right_in[i]);
        left_out[i] = l;
        right_out[i] = r;
    }
}

pub fn calculate_auto_handles(cyclic: bool, types_left: &[HandleType],
    types_right: &[HandleType], positions: &[Vec3],
    left: &mut [Vec3], right: &mut [Vec3]) {
    let n = positions.len();
    if n <= 1 { return; }
    for i in 0..n {
        let prev = if i > 0 {
            positions[i - 1]
        } else if cyclic {
            positions[n - 1]
        } else {
            sub(scale(positions[0], 2.0), positions[1])
        };
        let next = if i + 1 < n {
            positions[i + 1]
        } else if cyclic {
            positions[0]
        } else {
            sub(scale(positions[n - 1], 2.0), positions[n - 2])
        };
        let (mut l, mut r) = (left[i], right[i]);
        calculate_point_handles(types_left[i], types_right[i], positions[i], prev, next,
            &mut l, &mut r);
        left[i] = l;
        right[i] = r;
    }
}

/// Forward-difference evaluation of one cubic segment into `result`
/// (the endpoint is the next segment's first point).
pub fn evaluate_segment(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, result: &mut [Vec3]) {
    if result.is_empty() { return; }
    let inv = 1.0 / result.len() as f32;
    let rt1 = scale(sub(p1, p0), 3.0 * inv);
    let rt2 = scale(add(sub(p0, scale(p1, 2.0)), p2), 3.0 * inv * inv);
    let rt3 = scale(add(sub(p3, p0), scale(sub(p1, p2), 3.0)), inv * inv * inv);
    let (mut q0, mut q1) = (p0, add(add(rt1, rt2), rt3));
    let (mut q2, q3) = (add(scale(rt2, 2.0), scale(rt3, 6.0)), scale(rt3, 6.0));
    for slot in result.iter_mut() {
        *slot = q0;
        q0 = add(q0, q1);
        q1 = add(q1, q2);
        q2 = add(q2, q3);
    }
}

pub fn evaluate_segment_2d(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, result: &mut [Vec2]) {
    let mut tmp = vec![[0.0; 3]; result.len()];
    evaluate_segment([p0[0], p0[1], 0.0], [p1[0], p1[1], 0.0],
        [p2[0], p2[1], 0.0], [p3[0], p3[1], 0.0], &mut tmp);
    for (dst, src) in result.iter_mut().zip(tmp) { *dst = [src[0], src[1]]; }
}

pub fn calculate_evaluated_positions(positions: &[Vec3], left: &[Vec3],
    right: &[Vec3], offsets: &[usize]) -> Vec<Vec3> {
    let total = offsets.last().copied().unwrap_or(0);
    let mut out = vec![[0.0; 3]; total];
    if positions.is_empty() || total == 0 { return out; }
    if total == 1 {
        out[0] = positions[0];
        return out;
    }
    let n = positions.len();
    for i in 0..n {
        let (start, end) = (offsets[i], offsets[i + 1]);
        if start >= end { continue; }
        if end - start == 1 {
            out[start] = positions[i];
        } else {
            let next = (i + 1) % n;
            evaluate_segment(positions[i], right[i], left[next], positions[next],
                &mut out[start..end]);
        }
    }
    out
}

fn linear_interpolation<T: Copy>(a: T, b: T, dst: &mut [T],
    mix_fn: impl Fn(T, T, f32) -> T) {
    if dst.is_empty() { return; }
    dst[0] = a;
    let step = 1.0 / dst.len() as f32;
    for i in 1..dst.len() {
        dst[i] = mix_fn(a, b, i as f32 * step);
    }
}

/// Linearly interpolate a per-point attribute to evaluated points.
/// The final segment wraps to the first point (its range has size 1
/// for non-cyclic curves, holding the last point).
pub fn interpolate_to_evaluated_f32(src: &[f32], offsets: &[usize]) -> Vec<f32> {
    interpolate_generic(src, offsets, |a, b, t| a + (b - a) * t)
}
pub fn interpolate_to_evaluated_vec3(src: &[Vec3], offsets: &[usize]) -> Vec<Vec3> {
    interpolate_generic(src, offsets, mix)
}

fn interpolate_generic<T: Copy>(src: &[T], offsets: &[usize],
    mix_fn: impl Fn(T, T, f32) -> T) -> Vec<T> {
    let total = offsets.last().copied().unwrap_or(0);
    if src.is_empty() || total == 0 { return Vec::new(); }
    let mut out = vec![src[0]; total];
    if src.len() == 1 { return out; }
    for i in 0..src.len() {
        let (start, end) = (offsets[i], offsets[i + 1]);
        if start < end {
            linear_interpolation(src[i], src[(i + 1) % src.len()],
                &mut out[start..end], &mix_fn);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offsets_vector_segments() {
        let left = [HandleType::Auto, HandleType::Vector, HandleType::Auto];
        let right = [HandleType::Vector, HandleType::Auto, HandleType::Auto];
        // Segment 0 is vector (1 point), segment 1 has resolution points.
        assert_eq!(calculate_evaluated_offsets(&left, &right, false, 4),
            vec![0, 1, 5, 6]);
        assert_eq!(calculate_evaluated_offsets(&left[..1], &right[..1], true, 4),
            vec![0, 1]);
    }
    #[test]
    fn insertion_on_line() {
        let ins = insert([0.0, 0.0, 0.0], [1.0, 0.0, 0.0],
            [2.0, 0.0, 0.0], [3.0, 0.0, 0.0], 0.5);
        assert_eq!(ins.position, [1.5, 0.0, 0.0]);
        assert_eq!(ins.handle_prev, [0.5, 0.0, 0.0]);
        assert_eq!(ins.handle_next, [2.5, 0.0, 0.0]);
    }
    #[test]
    fn auto_and_vector_handles() {
        let positions = [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]];
        let types = [HandleType::Auto; 3];
        let (mut l, mut r) = (vec![[0.0; 3]; 3], vec![[0.0; 3]; 3]);
        calculate_auto_handles(false, &types, &types, &positions, &mut l, &mut r);
        // Middle auto handles are horizontal, opposite each other.
        assert!((l[1][1] - 1.0).abs() < 1e-6 && (r[1][1] - 1.0).abs() < 1e-6);
        assert!(l[1][0] < 1.0 && r[1][0] > 1.0);
        let vtypes = [HandleType::Vector; 3];
        calculate_auto_handles(false, &vtypes, &vtypes, &positions, &mut l, &mut r);
        assert!((r[0][0] - 1.0 / 3.0).abs() < 1e-6);
    }
    #[test]
    fn evaluated_positions_endpoints() {
        let positions = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
        let left = [[-1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        let right = [[1.0, 0.0, 0.0], [4.0, 0.0, 0.0]];
        let offsets = vec![0, 4, 5];
        let out = calculate_evaluated_positions(&positions, &left, &right, &offsets);
        assert_eq!(out.len(), 5);
        assert_eq!(out[0], positions[0]);
        assert!((out[2][0] - 1.5).abs() < 1e-5);
        assert_eq!(out[4], positions[1]);
        let attr = interpolate_to_evaluated_f32(&[0.0, 8.0], &offsets);
        assert_eq!(attr, vec![0.0, 2.0, 4.0, 6.0, 8.0]);
    }
}
