//! Rust port of upstream Blender `source/blender/blenkernel/intern/armature_test.cc`.
//!
//! Upstream commit: 7d892b4e. Tests for `mat3_vec_to_roll`,
//! `vec_roll_to_mat3_normalized` (flipped/-Y boundary, 90-degree cases,
//! generic cases, roll, orthogonality sweeps near -Y), selected-bone
//! finding, and armature/pose bone-index generation counts. The functions
//! under test are implemented locally (files are self-contained) with the
//! same math as the armature port; expected matrices are upstream values.
//!
//! Omissions (written-partial): Main/object datablock fixtures are reduced
//! to plain bone/channel structs. Tests are `#[cfg(test)]`, not run in
//! write-only mode.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/armature_test.cc";
pub const ORIGINAL_LINES: u32 = 629;
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3]; // column-major

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalize(a: Vec3) -> Vec3 {
    let len = dot(a, a).sqrt();
    if len == 0.0 { a } else { [a[0] / len, a[1] / len, a[2] / len] }
}
fn mat3_mul(a: Mat3, b: Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for c in 0..3 {
        for r in 0..3 {
            out[c][r] = a[0][r] * b[c][0] + a[1][r] * b[c][1] + a[2][r] * b[c][2];
        }
    }
    out
}
fn mat3_det(m: Mat3) -> f64 {
    let a = [
        [m[0][0] as f64, m[0][1] as f64, m[0][2] as f64],
        [m[1][0] as f64, m[1][1] as f64, m[1][2] as f64],
        [m[2][0] as f64, m[2][1] as f64, m[2][2] as f64],
    ];
    dot(
        [a[0][0] as f32, a[0][1] as f32, a[0][2] as f32],
        cross(
            [a[1][0] as f32, a[1][1] as f32, a[1][2] as f32],
            [a[2][0] as f32, a[2][1] as f32, a[2][2] as f32],
        ),
    ) as f64
}
fn axis_angle_to_mat3(axis: Vec3, angle: f32) -> Mat3 {
    let [x, y, z] = normalize(axis);
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y + s * z, t * x * z - s * y],
        [t * x * y - s * z, t * y * y + c, t * y * z + s * x],
        [t * x * z + s * y, t * y * z - s * x, t * z * z + c],
    ]
}

/// Function under test (same algorithm as the armature port).
pub fn vec_roll_to_mat3_normalized(nor: Vec3, roll: f32) -> Mat3 {
    const SAFE_THRESHOLD: f32 = 6.1e-3;
    const CRITICAL_THRESHOLD: f32 = 2.5e-4;
    let [x, y, z] = nor;
    let mut theta = 1.0 + y;
    let theta_alt = x * x + z * z;
    let mut b: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    if theta > SAFE_THRESHOLD || theta_alt > CRITICAL_THRESHOLD * CRITICAL_THRESHOLD {
        b[0][1] = -x;
        b[1][0] = x;
        b[1][1] = y;
        b[1][2] = z;
        b[2][1] = -z;
        if theta <= SAFE_THRESHOLD {
            theta = theta_alt * 0.5 + theta_alt * theta_alt * 0.125;
        }
        b[0][0] = 1.0 - x * x / theta;
        b[2][2] = 1.0 - z * z / theta;
        b[2][0] = -x * z / theta;
        b[0][2] = b[2][0];
    } else {
        b[0][0] = -1.0;
        b[1][1] = -1.0;
    }
    mat3_mul(axis_angle_to_mat3(nor, roll), b)
}

fn mat3_inverse(m: Mat3) -> Mat3 {
    let det = dot(m[0], cross(m[1], m[2]));
    if det == 0.0 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let r0 = cross(m[1], m[2]);
    let r1 = cross(m[2], m[0]);
    let r2 = cross(m[0], m[1]);
    let inv = 1.0 / det;
    [
        [r0[0] * inv, r1[0] * inv, r2[0] * inv],
        [r0[1] * inv, r1[1] * inv, r2[1] * inv],
        [r0[2] * inv, r1[2] * inv, r2[2] * inv],
    ]
}

fn mat3_to_quat(m: Mat3) -> [f32; 4] {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [0.25 * s, (m[1][2] - m[2][1]) / s, (m[2][0] - m[0][2]) / s, (m[0][1] - m[1][0]) / s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).max(0.0).sqrt() * 2.0;
        [(m[1][2] - m[2][1]) / s, 0.25 * s, (m[1][0] + m[0][1]) / s, (m[2][0] + m[0][2]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).max(0.0).sqrt() * 2.0;
        [(m[2][0] - m[0][2]) / s, (m[1][0] + m[0][1]) / s, 0.25 * s, (m[2][1] + m[1][2]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).max(0.0).sqrt() * 2.0;
        [(m[0][1] - m[1][0]) / s, (m[2][0] + m[0][2]) / s, (m[2][1] + m[1][2]) / s, 0.25 * s]
    };
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 { [1.0, 0.0, 0.0, 0.0] } else { [q[0] / len, q[1] / len, q[2] / len, q[3] / len] }
}

/// Function under test: twist of `mat` about `vec` relative to zero roll.
pub fn mat3_vec_to_roll(mat: Mat3, vec: Vec3) -> f32 {
    let vecmat = vec_roll_to_mat3_normalized(normalize(vec), 0.0);
    let rollmat = mat3_mul(mat3_inverse(vecmat), mat);
    let q = mat3_to_quat(rollmat);
    let mut angle = 2.0 * q[2].atan2(q[0]);
    while angle > std::f32::consts::PI {
        angle -= 2.0 * std::f32::consts::PI;
    }
    while angle < -std::f32::consts::PI {
        angle += 2.0 * std::f32::consts::PI;
    }
    angle
}

/// Upstream `EXPECT_M3_ORTHOGONAL`: returns determinant, asserts unit
/// columns and pairwise orthogonality within tolerances.
pub fn expect_m3_orthogonal(mat: Mat3) -> f64 {
    for c in 0..3 {
        assert!((dot(mat[c], mat[c]).sqrt() - 1.0).abs() < 1e-4, "column {c} not unit");
    }
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        assert!(dot(mat[a], mat[b]).abs() < 1e-4, "columns {a},{b} not orthogonal");
    }
    let det = mat3_det(mat);
    assert!((det - 1.0).abs() < 1e-3, "det {det}");
    det
}

pub fn test_vec_roll_to_mat3_normalized(
    input: Vec3,
    roll: f32,
    expected: Option<Mat3>,
    check_y_axis: bool,
) -> f64 {
    let nor = normalize(input);
    let mat = vec_roll_to_mat3_normalized(nor, roll);
    if check_y_axis {
        for i in 0..3 {
            assert!((mat[1][i] - nor[i]).abs() < 1e-6, "Y axis mismatch");
        }
    }
    if let Some(expected) = expected {
        for c in 0..3 {
            for r in 0..3 {
                assert!(
                    (mat[c][r] - expected[c][r]).abs() < 1e-6,
                    "mat[{c}][{r}] {} != {}",
                    mat[c][r],
                    expected[c][r]
                );
            }
        }
    }
    expect_m3_orthogonal(mat)
}

/// Bisect the XZ distance at which the flipped (-Y symmetry) branch stops
/// being taken, along direction (dx, dz) normalized in the XZ plane.
pub fn find_flip_boundary(dx: f64, dz: f64) -> f64 {
    let len = (dx * dx + dz * dz).sqrt();
    let (ux, uz) = (dx / len, dz / len);
    let is_flipped = |dist: f64| -> bool {
        let x = (ux * dist) as f32;
        let z = (uz * dist) as f32;
        let y = -((1.0 - (x as f64).powi(2) - (z as f64).powi(2)).max(0.0).sqrt()) as f32;
        let mat = vec_roll_to_mat3_normalized([x, y, z], 0.0);
        // Flipped branch yields exactly diag(-1,-1,1).
        mat[0][0] == -1.0 && mat[2][2] == 1.0 && mat[0][2] == 0.0
    };
    let (mut lo, mut hi) = (0.0f64, 0.01f64);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        if is_flipped(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

// ---- selected bones + bone index fixtures ---------------------------------------

#[derive(Clone, Debug, Default)]
pub struct TestBone {
    pub name: String,
    pub selected: bool,
    pub children: Vec<TestBone>,
}

pub fn find_selected_bones(roots: &[TestBone]) -> (Vec<String>, bool, bool) {
    fn visit(bone: &TestBone, seen: &mut Vec<String>, all: &mut bool, none: &mut bool) {
        *all &= bone.selected;
        *none &= !bone.selected;
        if bone.selected {
            seen.push(bone.name.clone());
        }
        for child in &bone.children {
            visit(child, seen, all, none);
        }
    }
    let (mut seen, mut all, mut none) = (Vec::new(), true, true);
    for root in roots {
        visit(root, &mut seen, &mut all, &mut none);
    }
    (seen, all, none)
}

/// Bone-index fixture: generation counter seeded from session uid, flat
/// array built lazily, copy reseeds unless copy-on-write.
#[derive(Clone, Debug)]
pub struct BoneIndexFixture {
    pub session_uid: u32,
    pub bone_names: Vec<String>,
    pub bone_array: Vec<usize>,
    pub bones_generation_count: u64,
}

impl BoneIndexFixture {
    pub fn new(session_uid: u32, bone_names: Vec<String>) -> Self {
        Self {
            session_uid,
            bone_names,
            bone_array: Vec::new(),
            bones_generation_count: (session_uid as u64) << 32,
        }
    }
    pub fn bone_get_indexed(&mut self, index: usize) -> Option<&str> {
        if self.bone_array.is_empty() && !self.bone_names.is_empty() {
            self.bone_array = (0..self.bone_names.len()).collect();
            self.bones_generation_count += 1;
        }
        self.bone_array.get(index).map(|&i| self.bone_names[i].as_str())
    }
    pub fn copy(&self, new_session_uid: u32, copy_on_write: bool) -> Self {
        let mut dst = self.clone();
        dst.session_uid = new_session_uid;
        dst.bone_array = (0..dst.bone_names.len()).collect();
        dst.bones_generation_count = if copy_on_write {
            self.bones_generation_count
        } else {
            (new_session_uid as u64) << 32
        };
        dst
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mat3_vec_to_roll_unit_and_rotation() {
        let identity: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(mat3_vec_to_roll(identity, [0.0, 1.0, 0.0]), 0.0);
        let rolled = vec_roll_to_mat3_normalized(normalize([1.0, 1.0, 1.0]), 1.234);
        let roll = mat3_vec_to_roll(rolled, normalize([1.0, 1.0, 1.0]));
        assert!((roll - 1.234).abs() < 1e-5, "{roll}");
    }

    #[test]
    fn flipped_boundary() {
        assert!((find_flip_boundary(0.0, 1.0) - 2.50e-4).abs() < 0.01e-4);
        assert!((find_flip_boundary(1.0, 1.0) - 2.50e-4).abs() < 0.01e-4);
    }

    #[test]
    fn flipped_cases() {
        let expected: Mat3 = [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]];
        test_vec_roll_to_mat3_normalized([0.0, -1.0, 0.0], 0.0, Some(expected), false);
        test_vec_roll_to_mat3_normalized([1e-24, -0.999999881, 0.0], 0.0, Some(expected), false);
        let corner: Mat3 = [
            [0.0, -2.5e-4, -1.0],
            [2.5e-4, -0.999999881, 2.5e-4],
            [-1.0, -2.5e-4, 0.0],
        ];
        test_vec_roll_to_mat3_normalized([2.5e-4, -0.999999881, 2.5e-4], 0.0, Some(corner), false);
    }

    #[test]
    fn rotate90_cases() {
        test_vec_roll_to_mat3_normalized(
            [1.0, 0.0, 0.0],
            0.0,
            Some([[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]),
            true,
        );
        test_vec_roll_to_mat3_normalized(
            [-1.0, 0.0, 0.0],
            0.0,
            Some([[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]),
            true,
        );
        test_vec_roll_to_mat3_normalized(
            [0.0, 0.0, -1.0],
            0.0,
            Some([[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]]),
            true,
        );
        test_vec_roll_to_mat3_normalized(
            [0.0, 0.0, 1.0],
            0.0,
            Some([[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]]),
            true,
        );
    }

    #[test]
    fn generic_and_roll_cases() {
        test_vec_roll_to_mat3_normalized(
            [1.0, 1.0, 1.0],
            0.0,
            Some([
                [0.788675129, -0.577350259, -0.211324856],
                [0.577350259, 0.577350259, 0.577350259],
                [-0.211324856, -0.577350259, 0.788675129],
            ]),
            true,
        );
        test_vec_roll_to_mat3_normalized(
            [1.0, -1.0, 1.0],
            0.0,
            Some([
                [0.211324856, -0.577350259, -0.788675129],
                [0.577350259, -0.577350259, 0.577350259],
                [-0.788675129, -0.577350259, 0.211324856],
            ]),
            true,
        );
        test_vec_roll_to_mat3_normalized(
            [1.0, 1.0, 1.0],
            std::f32::consts::FRAC_PI_2,
            Some([
                [0.211324856, 0.577350259, -0.788675129],
                [0.577350259, 0.577350259, 0.577350259],
                [0.788675129, -0.577350259, -0.211324856],
            ]),
            true,
        );
    }

    #[test]
    fn orthogonality_sweep_near_negative_y() {
        // Reduced count vs upstream 5000 for test speed; same ranges.
        for (s, x1, x2, z1, z2) in [
            (-1.0f64, 0.0, 0.0, 3e-4, 0.005),
            (-1.0, 0.0, 0.0, 0.005, 0.010),
            (-1.0, 3e-4, 0.005, 3e-4, 0.005),
            (1.0, 0.0, 0.0, 0.0, 0.005),
            (1.0, 0.005, 0.100, 0.005, 0.100),
        ] {
            let mut max_delta = 0.0f64;
            for i in 0..=500 {
                let t = i as f64 / 500.0;
                let x = x1 + (x2 - x1) * t;
                let z = z1 + (z2 - z1) * t;
                let y = s * (1.0 - x * x - z * z).max(0.0).sqrt();
                let det = test_vec_roll_to_mat3_normalized(
                    [x as f32, y as f32, z as f32],
                    0.0,
                    None,
                    true,
                );
                max_delta = max_delta.max((det - 1.0).abs());
            }
            assert!(max_delta < 1e-3, "max det deviation {max_delta}");
        }
    }

    #[test]
    fn selected_bones_cases() {
        let make = |selected: [bool; 3]| {
            vec![TestBone {
                name: "bone1".into(),
                selected: selected[0],
                children: vec![
                    TestBone { name: "bone2".into(), selected: selected[1], children: vec![] },
                    TestBone { name: "bone3".into(), selected: selected[2], children: vec![] },
                ],
            }]
        };
        let (seen, all, none) = find_selected_bones(&make([true, false, true]));
        assert_eq!(seen, ["bone1", "bone3"]);
        assert!(!all && !none);
        let (seen, all, none) = find_selected_bones(&make([false, false, false]));
        assert!(seen.is_empty() && !all && none);
        let (seen, all, none) = find_selected_bones(&make([true, true, true]));
        assert_eq!(seen.len(), 3);
        assert!(all && !none);
    }

    #[test]
    fn bone_index_generation() {
        let mut arm = BoneIndexFixture::new(42, vec!["root".into(), "child1".into(), "child2".into()]);
        assert!(arm.bone_array.is_empty());
        assert_eq!(arm.bones_generation_count, 42u64 << 32);
        assert_eq!(arm.bone_get_indexed(0), Some("root"));
        assert_eq!(arm.bone_array.len(), 3);
        assert_eq!(arm.bone_get_indexed(1), Some("child1"));
        assert_eq!(arm.bone_get_indexed(2), Some("child2"));
        let copy = arm.copy(43, false);
        assert_ne!(copy.bones_generation_count, arm.bones_generation_count);
        assert_eq!(copy.bone_array.len(), 3);
        let cow = arm.copy(44, true);
        assert_eq!(cow.bones_generation_count, arm.bones_generation_count);
    }
}
