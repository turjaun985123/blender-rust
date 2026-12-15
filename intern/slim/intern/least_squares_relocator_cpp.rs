//! Least-squares relocation of a freshly initialized UV map onto the
//! pinned vertices: translation for one pin, rotation+scale for two
//! pins, and a Procrustes fit (rotation/reflection handling plus
//! uniform scale) for three or more. Eigen's `JacobiSVD` and
//! column-pivoting QR are replaced by closed-form 2×2 SVD and the
//! 1-column least-squares solution, which compute the same quantities.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/least_squares_relocator.cpp";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written";

type Mat2 = [[f64; 2]; 2]; // row-major

/// Stand-in for `slim::SLIMData` (fields used here).
#[derive(Clone, Debug, Default)]
pub struct SlimData {
    pub valid: bool,
    pub v_o: Vec<[f64; 2]>,
    pub f: Vec<[usize; 3]>,
    pub b: Vec<usize>,
    pub bc: Vec<[f64; 2]>,
    pub reflection_mode: i32,
    pub skip_initialization: bool,
}

fn mat_vec(m: &Mat2, p: [f64; 2]) -> [f64; 2] {
    [m[0][0] * p[0] + m[0][1] * p[1], m[1][0] * p[0] + m[1][1] * p[1]]
}
fn mat_mul(a: &Mat2, b: &Mat2) -> Mat2 {
    let mut out = [[0.0; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j];
        }
    }
    out
}
fn transpose(m: &Mat2) -> Mat2 {
    [[m[0][0], m[1][0]], [m[0][1], m[1][1]]]
}
fn det(m: &Mat2) -> f64 {
    m[0][0] * m[1][1] - m[0][1] * m[1][0]
}

/// Closed-form SVD `s = u · diag(sigma) · vᵀ` of a 2×2 matrix via the
/// eigendecomposition of `sᵀs`; singular values descending.
fn svd2(s: &Mat2) -> (Mat2, [f64; 2], Mat2) {
    // a = sᵀs, symmetric positive semi-definite.
    let a = [
        [s[0][0] * s[0][0] + s[1][0] * s[1][0], s[0][0] * s[0][1] + s[1][0] * s[1][1]],
        [s[0][0] * s[0][1] + s[1][0] * s[1][1], s[0][1] * s[0][1] + s[1][1] * s[1][1]],
    ];
    let mean = (a[0][0] + a[1][1]) / 2.0;
    let radius = (((a[0][0] - a[1][1]) / 2.0).powi(2) + a[0][1].powi(2)).sqrt();
    let (lam1, lam2) = ((mean + radius).max(0.0), (mean - radius).max(0.0));
    // Eigenvector for lam1; pick the better-conditioned of the two
    // textbook forms, falling back to an axis when a is diagonal.
    let cand1 = [lam1 - a[1][1], a[0][1]];
    let cand2 = [a[0][1], lam1 - a[0][0]];
    let norm = |p: [f64; 2]| (p[0] * p[0] + p[1] * p[1]).sqrt();
    let mut v1 = if norm(cand1) >= norm(cand2) { cand1 } else { cand2 };
    if norm(v1) == 0.0 {
        v1 = if a[0][0] >= a[1][1] { [1.0, 0.0] } else { [0.0, 1.0] };
    }
    let n = norm(v1);
    v1 = [v1[0] / n, v1[1] / n];
    let v2 = [-v1[1], v1[0]]; // perpendicular eigenvector for lam2
    let v: Mat2 = [[v1[0], v2[0]], [v1[1], v2[1]]]; // columns are v1, v2
    let sigma = [lam1.sqrt(), lam2.sqrt()];
    // u_i = s·v_i / sigma_i; for a zero singular value take the
    // perpendicular of the other column (or identity if s is zero).
    let eps = 1e-14;
    let col = |m: &Mat2, j: usize| [m[0][j], m[1][j]];
    let u1 = if sigma[0] > eps {
        let p = mat_vec(s, v1);
        [p[0] / sigma[0], p[1] / sigma[0]]
    } else {
        [1.0, 0.0]
    };
    let u2 = if sigma[1] > eps {
        let p = mat_vec(s, v2);
        [p[0] / sigma[1], p[1] / sigma[1]]
    } else {
        [-u1[1], u1[0]]
    };
    let _ = col;
    let u: Mat2 = [[u1[0], u2[0]], [u1[1], u2[1]]];
    (u, sigma, v)
}

fn apply_transformation(slim_data: &mut SlimData, transformation_matrix: &Mat2) {
    debug_assert!(slim_data.valid);
    for p in slim_data.v_o.iter_mut() {
        *p = mat_vec(transformation_matrix, *p);
    }
}

fn apply_translation(slim_data: &mut SlimData, translation_vector: [f64; 2]) {
    debug_assert!(slim_data.valid);
    for p in slim_data.v_o.iter_mut() {
        p[0] += translation_vector[0];
        p[1] += translation_vector[1];
    }
}

fn retrieve_positions_of_pinned_vertices_in_initialization(
    all_uv_positions: &[[f64; 2]],
    indices_of_pinned_vertices: &[usize],
) -> Vec<[f64; 2]> {
    indices_of_pinned_vertices.iter().map(|&i| all_uv_positions[i]).collect()
}

/// Swaps face winding (columns 0 and 2) so a reflected map becomes
/// consistently oriented again.
fn flip_input_geometry(slim_data: &mut SlimData) {
    debug_assert!(slim_data.valid);
    for face in slim_data.f.iter_mut() {
        face.swap(0, 2);
    }
}

fn compute_centroid(point_cloud: &[[f64; 2]]) -> [f64; 2] {
    let mut centroid = [0.0, 0.0];
    for p in point_cloud {
        centroid[0] += p[0];
        centroid[1] += p[1];
    }
    let n = point_cloud.len() as f64;
    [centroid[0] / n, centroid[1] / n]
}

/// Uniform scale `a` minimizing `|a·initialized − pins|` over the
/// stacked coordinates (upstream solves the 2n×1 system by QR; the
/// closed form is `(x·p)/(x·x)`), made non-negative.
fn compute_least_squares_scaling(
    centered_pins: &[[f64; 2]],
    centered_initialized_pins: &[[f64; 2]],
) -> Mat2 {
    let mut dot = 0.0;
    let mut norm_sq = 0.0;
    for (pin, init) in centered_pins.iter().zip(centered_initialized_pins) {
        for d in 0..2 {
            dot += init[d] * pin[d];
            norm_sq += init[d] * init[d];
        }
    }
    let t = (dot / norm_sq).abs();
    [[t, 0.0], [0.0, t]]
}

/// Procrustes rotation (and reflection handling) plus uniform scale
/// for ≥3 pins; returns (translation, transformation).
fn compute_least_squares_rotation_scale_only(
    slim_data: &mut SlimData,
    is_flip_allowed: bool,
) -> ([f64; 2], Mat2) {
    debug_assert!(slim_data.valid);
    let initialized_pins =
        retrieve_positions_of_pinned_vertices_in_initialization(&slim_data.v_o, &slim_data.b);
    let centroid_of_initialized = compute_centroid(&initialized_pins);
    let centroid_of_pins = compute_centroid(&slim_data.bc);
    let centered_initialized: Vec<[f64; 2]> = initialized_pins
        .iter()
        .map(|p| [p[0] - centroid_of_initialized[0], p[1] - centroid_of_initialized[1]])
        .collect();
    let centered_pins: Vec<[f64; 2]> = slim_data
        .bc
        .iter()
        .map(|p| [p[0] - centroid_of_pins[0], p[1] - centroid_of_pins[1]])
        .collect();

    // s = centered_initializedᵀ · centered_pins
    let mut s: Mat2 = [[0.0; 2]; 2];
    for (init, pin) in centered_initialized.iter().zip(&centered_pins) {
        for i in 0..2 {
            for j in 0..2 {
                s[i][j] += init[i] * pin[j];
            }
        }
    }
    let (u, _sigma, v) = svd2(&s);
    let vu_t = mat_mul(&v, &transpose(&u));
    let mut singular_values: Mat2 = [[1.0, 0.0], [0.0, 1.0]];
    if det(&vu_t) < 0.0 {
        if !is_flip_allowed {
            // Suppress the reflection by signing the smaller axis.
            singular_values[1][1] = det(&vu_t);
        } else {
            flip_input_geometry(slim_data);
        }
    }
    let scaling = compute_least_squares_scaling(&centered_pins, &centered_initialized);
    let transformation = mat_mul(
        &mat_mul(&mat_mul(&scaling, &v), &singular_values),
        &transpose(&u),
    );
    let rotated_centroid = mat_vec(&transformation, centroid_of_initialized);
    let translation = [
        centroid_of_pins[0] - rotated_centroid[0],
        centroid_of_pins[1] - rotated_centroid[1],
    ];
    (translation, transformation)
}

/// Rotation+scale aligning the two initialized pins with the two pin
/// positions. Upstream TODO kept: the sine sign is always positive,
/// so this sometimes rotates in the wrong direction.
fn compute_transformation_matrix_2_pins(slim_data: &SlimData) -> Mat2 {
    debug_assert!(slim_data.valid);
    let mut pinned_diff = [
        slim_data.bc[0][0] - slim_data.bc[1][0],
        slim_data.bc[0][1] - slim_data.bc[1][1],
    ];
    let mut initialized_diff = [
        slim_data.v_o[slim_data.b[0]][0] - slim_data.v_o[slim_data.b[1]][0],
        slim_data.v_o[slim_data.b[0]][1] - slim_data.v_o[slim_data.b[1]][1],
    ];
    let norm = |p: [f64; 2]| (p[0] * p[0] + p[1] * p[1]).sqrt();
    let (pinned_norm, initialized_norm) = (norm(pinned_diff), norm(initialized_diff));
    let scale = pinned_norm / initialized_norm;
    for d in 0..2 {
        pinned_diff[d] /= pinned_norm;
        initialized_diff[d] /= initialized_norm;
    }
    let cos_angle = pinned_diff[0] * initialized_diff[0] + pinned_diff[1] * initialized_diff[1];
    let sin_angle = (1.0 - cos_angle * cos_angle).max(0.0).sqrt();
    [
        [scale * cos_angle, -scale * sin_angle],
        [scale * sin_angle, scale * cos_angle],
    ]
}

fn compute_translation_1_pin(slim_data: &SlimData) -> [f64; 2] {
    debug_assert!(slim_data.valid);
    [
        slim_data.bc[0][0] - slim_data.v_o[slim_data.b[0]][0],
        slim_data.bc[0][1] - slim_data.v_o[slim_data.b[0]][1],
    ]
}

fn transform_initialized_map(slim_data: &mut SlimData) {
    debug_assert!(slim_data.valid);
    match slim_data.b.len() {
        0 => {}
        1 => {
            let translation = compute_translation_1_pin(slim_data);
            apply_translation(slim_data, translation);
        }
        2 => {
            let transformation = compute_transformation_matrix_2_pins(slim_data);
            apply_transformation(slim_data, &transformation);
            let translation = compute_translation_1_pin(slim_data);
            apply_translation(slim_data, translation);
        }
        _ => {
            let flip_allowed = slim_data.reflection_mode == 0;
            let (translation, transformation) =
                compute_least_squares_rotation_scale_only(slim_data, flip_allowed);
            apply_transformation(slim_data, &transformation);
            apply_translation(slim_data, translation);
        }
    }
}

fn is_translation_needed(slim_data: &SlimData) -> bool {
    debug_assert!(slim_data.valid);
    !slim_data.b.is_empty() && !slim_data.skip_initialization
}

/// Entry point: relocate the initialized map onto the pins when it
/// was just initialized and pins exist.
pub fn transform_initialization_if_necessary(slim_data: &mut SlimData) {
    debug_assert!(slim_data.valid);
    if is_translation_needed(slim_data) {
        transform_initialized_map(slim_data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> SlimData {
        SlimData { valid: true, ..Default::default() }
    }
    #[test]
    fn svd_reconstructs() {
        let s = [[2.0, 1.0], [-1.0, 3.0]];
        let (u, sigma, v) = svd2(&s);
        let recon = mat_mul(&mat_mul(&u, &[[sigma[0], 0.0], [0.0, sigma[1]]]), &transpose(&v));
        for i in 0..2 {
            for j in 0..2 {
                assert!((recon[i][j] - s[i][j]).abs() < 1e-12);
            }
        }
        assert!(sigma[0] >= sigma[1]);
    }
    #[test]
    fn one_pin_translates() {
        let mut d = base();
        d.v_o = vec![[0.0, 0.0], [1.0, 0.0]];
        d.b = vec![1];
        d.bc = vec![[3.0, 4.0]];
        transform_initialization_if_necessary(&mut d);
        assert_eq!(d.v_o, vec![[2.0, 4.0], [3.0, 4.0]]);
    }
    #[test]
    fn skipped_initialization_is_noop() {
        let mut d = base();
        d.v_o = vec![[0.0, 0.0]];
        d.b = vec![0];
        d.bc = vec![[9.0, 9.0]];
        d.skip_initialization = true;
        transform_initialization_if_necessary(&mut d);
        assert_eq!(d.v_o, vec![[0.0, 0.0]]);
    }
    #[test]
    fn three_pins_recover_scale_and_translation() {
        // Pins are the initialized points scaled by 2 and shifted.
        let mut d = base();
        d.v_o = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.25, 0.25]];
        d.f = vec![[0, 1, 2]];
        d.b = vec![0, 1, 2];
        d.bc = vec![[5.0, 7.0], [7.0, 7.0], [5.0, 9.0]];
        d.reflection_mode = 1; // no flip needed anyway
        transform_initialization_if_necessary(&mut d);
        for (got, want) in d.v_o.iter().zip([[5.0, 7.0], [7.0, 7.0], [5.0, 9.0], [5.5, 7.5]]) {
            assert!((got[0] - want[0]).abs() < 1e-9 && (got[1] - want[1]).abs() < 1e-9);
        }
        assert_eq!(d.f, vec![[0, 1, 2]]);
    }
}
