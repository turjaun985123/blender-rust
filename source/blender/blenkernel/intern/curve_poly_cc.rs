// Poly curve tangents and normals: bisect tangents robust to
// duplicate points and sharp turns, Z-up normals and minimum-twist
// normals with cyclic correction.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_poly.cc";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];

fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1],
     a[2] * b[0] - a[0] * b[2],
     a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let len = length(a);
    if len == 0.0 { [0.0; 3] } else { scale(a, 1.0 / len) }
}
fn is_zero(a: Vec3) -> bool { a == [0.0; 3] }

fn delta_dir(pos: Vec3, next: Vec3) -> Option<Vec3> {
    let delta = sub(next, pos);
    let norm = length(delta);
    if norm < 1.0e-9 { None } else { Some(scale(delta, 1.0 / norm)) }
}

/// Tangent at `pos` bisecting the previous direction (`other_dir`,
/// updated to the next segment direction) and the next segment.
/// `is_equal` tracks whether the previous segment was degenerate.
fn direction_bisect(pos: Vec3, next: Vec3, other_dir: &mut Vec3,
    is_equal: &mut bool) -> Vec3 {
    let prev_equal = *is_equal;
    let next_delta = sub(next, pos);
    let next_norm = length(next_delta);
    *is_equal = next_norm < 1.0e-9;
    if *is_equal {
        return *other_dir;
    }
    let prev_dir = *other_dir;
    *other_dir = scale(next_delta, 1.0 / next_norm);
    if prev_equal {
        return *other_dir;
    }
    let tangent = add(prev_dir, *other_dir);
    let norm = length(tangent);
    if norm < 0.662_761_9 {
        // Sharp turn: the sum suffers cancellation, use cross products.
        if norm < 2.0e-7 {
            return *other_dir;
        }
        let binormal = cross(*other_dir, prev_dir);
        let normal = sub(*other_dir, prev_dir);
        return normalize(cross(binormal, normal));
    }
    scale(tangent, 1.0 / norm)
}

pub fn calculate_tangents(positions: &[Vec3], cyclic: bool) -> Vec<Vec3> {
    let n = positions.len();
    let mut tangents = vec![[0.0; 3]; n];
    if n == 0 { return tangents; }
    if n == 1 {
        tangents[0] = [0.0, 0.0, 1.0];
        return tangents;
    }
    let mut first_valid: Option<usize> = None;
    for i in 0..n - 1 {
        if let Some(dir) = delta_dir(positions[i], positions[i + 1]) {
            tangents[i] = dir;
            first_valid = Some(i);
            break;
        }
    }
    let Some(first_valid) = first_valid else {
        return vec![[0.0, 0.0, 1.0]; n];
    };
    let first_tangent = tangents[first_valid];
    for slot in tangents.iter_mut().take(first_valid) {
        *slot = first_tangent;
    }
    let mut prev_delta = tangents[first_valid];
    let mut prev_equal = false;
    for i in first_valid + 1..n - 1 {
        tangents[i] = direction_bisect(positions[i], positions[i + 1],
            &mut prev_delta, &mut prev_equal);
    }
    if cyclic {
        tangents[n - 1] = direction_bisect(positions[n - 1], positions[0],
            &mut prev_delta, &mut prev_equal);
        tangents[0] = direction_bisect(positions[0], positions[1],
            &mut prev_delta, &mut prev_equal);
    } else if let Some(dir) = delta_dir(positions[n - 2], positions[n - 1]) {
        tangents[n - 1] = dir;
    } else {
        tangents[n - 1] = prev_delta;
    }
    tangents
}

pub fn calculate_normals_z_up(tangents: &[Vec3]) -> Vec<Vec3> {
    tangents.iter().map(|t| {
        if t[0].abs() + t[1].abs() < 1.0e-4 {
            [1.0, 0.0, 0.0]
        } else {
            normalize([t[1], -t[0], 0.0])
        }
    }).collect()
}

fn rotate_around_axis(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    // Rodrigues' formula; `axis` is assumed normalized.
    let (sin, cos) = angle.sin_cos();
    add(add(scale(v, cos), scale(cross(axis, v), sin)),
        scale(axis, dot(axis, v) * (1.0 - cos)))
}

fn angle_between(a: Vec3, b: Vec3) -> f32 {
    dot(normalize(a), normalize(b)).clamp(-1.0, 1.0).acos()
}

fn calculate_next_normal(last_normal: Vec3, last_tangent: Vec3,
    current_tangent: Vec3) -> Vec3 {
    if is_zero(last_tangent) || is_zero(current_tangent) {
        return last_normal;
    }
    let angle = angle_between(last_tangent, current_tangent);
    if angle != 0.0 {
        let axis = normalize(cross(last_tangent, current_tangent));
        if !is_zero(axis) {
            return normalize(rotate_around_axis(last_normal, axis, angle));
        }
    }
    last_normal
}

pub fn calculate_normals_minimum(tangents: &[Vec3], cyclic: bool) -> Vec<Vec3> {
    let n = tangents.len();
    let mut normals = vec![[0.0; 3]; n];
    if n == 0 { return normals; }
    let first = tangents[0];
    normals[0] = if first[0].abs() + first[1].abs() < 1.0e-4 {
        [1.0, 0.0, 0.0]
    } else {
        normalize([first[1], -first[0], 0.0])
    };
    for i in 1..n {
        normals[i] = calculate_next_normal(normals[i - 1], tangents[i - 1], tangents[i]);
    }
    if !cyclic || n == 1 { return normals; }

    // Spread the closure mismatch evenly around the loop.
    let uncorrected = calculate_next_normal(normals[n - 1], tangents[n - 1], tangents[0]);
    let axis = normalize(tangents[0]);
    let mut correction = dot(cross(normals[0], uncorrected), axis)
        .atan2(dot(normals[0], uncorrected));
    if correction > std::f32::consts::PI {
        correction -= 2.0 * std::f32::consts::PI;
    }
    let step = correction / n as f32;
    for i in 0..n {
        if is_zero(tangents[i]) { continue; }
        normals[i] = rotate_around_axis(normals[i], normalize(tangents[i]),
            step * i as f32);
    }
    normals
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn straight_line_tangents() {
        let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        assert_eq!(calculate_tangents(&pos, false), vec![[1.0, 0.0, 0.0]; 3]);
    }
    #[test]
    fn corner_and_duplicates() {
        let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]];
        let t = calculate_tangents(&pos, false);
        let diag = std::f32::consts::FRAC_1_SQRT_2;
        assert!((t[1][0] - diag).abs() < 1e-6 && (t[1][1] - diag).abs() < 1e-6);
        let dup = [[1.0, 1.0, 1.0]; 3];
        assert_eq!(calculate_tangents(&dup, false), vec![[0.0, 0.0, 1.0]; 3]);
        assert_eq!(calculate_tangents(&[[0.0; 3]], true), vec![[0.0, 0.0, 1.0]]);
    }
    #[test]
    fn normals_are_perpendicular() {
        let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 1.0], [2.0, 1.0, 1.0]];
        let tangents = calculate_tangents(&pos, false);
        for normals in [calculate_normals_z_up(&tangents),
                        calculate_normals_minimum(&tangents, false),
                        calculate_normals_minimum(&tangents, true)] {
            for (t, nrm) in tangents.iter().zip(&normals) {
                assert!(dot(*t, *nrm).abs() < 1e-5, "{t:?} {nrm:?}");
                assert!((length(*nrm) - 1.0).abs() < 1e-5);
            }
        }
        assert_eq!(calculate_normals_z_up(&[[0.0, 0.0, 1.0]]), vec![[1.0, 0.0, 0.0]]);
    }
}
