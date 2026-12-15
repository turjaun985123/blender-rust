//! Rust equivalent of upstream Blender file `source/blender/io/alembic/tests/abc_matrix_test.cc`.
//! Test cases preserved; axis-conversion helpers included as a
//! stand-in copy. Tests written, not run.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/tests/abc_matrix_test.cc";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str = "written";

pub type Mat3 = [[f32; 3]; 3]; // [col][row]
pub type Mat4 = [[f32; 4]; 4];
pub const ABC_ZUP_FROM_YUP: i32 = 1;
pub const ABC_YUP_FROM_ZUP: i32 = 2;

pub fn unit_m3() -> Mat3 {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}
fn rot_x(angle: f32) -> Mat3 {
    let (s, c) = angle.sin_cos();
    let mut m = unit_m3();
    m[1][1] = c; m[1][2] = s; m[2][1] = -s; m[2][2] = c;
    m
}
fn rot_y(angle: f32) -> Mat3 {
    let (s, c) = angle.sin_cos();
    let mut m = unit_m3();
    m[0][0] = c; m[0][2] = -s; m[2][0] = s; m[2][2] = c;
    m
}
fn rot_z(angle: f32) -> Mat3 {
    let (s, c) = angle.sin_cos();
    let mut m = unit_m3();
    m[0][0] = c; m[0][1] = s; m[1][0] = -s; m[1][1] = c;
    m
}
/// Per-axis rotation matrices with euler angles swapped between
/// Y-up and Z-up conventions. X is unchanged; Y/Z swap with a sign.
pub fn create_swapped_rotation_matrix(euler: [f32; 3], mode: i32) -> (Mat3, Mat3, Mat3) {
    match mode {
        ABC_YUP_FROM_ZUP => (rot_x(euler[0]), rot_y(euler[2]), rot_z(-euler[1])),
        _ => (rot_x(euler[0]), rot_y(-euler[2]), rot_z(euler[1])),
    }
}
/// Convert a 4x4 between Z-up and Y-up (similarity transform by the
/// axis permutation). In-place safe by construction.
pub fn copy_m44_axis_swap(src: &Mat4, mode: i32) -> Mat4 {
    // Coordinate map S as rows: dst_coord = S * src_coord.
    let s: [[f32; 3]; 3] = if mode == ABC_YUP_FROM_ZUP {
        // (x, y, z) -> (x, z, -y)
        [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]]
    } else {
        // (x, y, z) -> (x, -z, y)
        [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]]
    };
    // A[row][col] view of the column-major input.
    let a = |row: usize, col: usize| src[col][row];
    let mut out = [[0.0f32; 4]; 4];
    for row in 0..3 {
        for col in 0..3 {
            let mut sum = 0.0;
            for i in 0..3 {
                for j in 0..3 {
                    sum += s[row][i] * a(i, j) * s[col][j]; // S A S^T
                }
            }
            out[col][row] = sum;
        }
    }
    for row in 0..3 {
        out[3][row] = s[row][0] * src[3][0] + s[row][1] * src[3][1] + s[row][2] * src[3][2];
    }
    out[3][3] = src[3][3];
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const SQRT1_2: f32 = std::f32::consts::FRAC_1_SQRT_2;
    fn assert_m3_near(actual: &Mat3, expected: &Mat3) {
        for col in 0..3 {
            for row in 0..3 {
                assert!((actual[col][row] - expected[col][row]).abs() < 1e-5,
                    "[{col}][{row}] {} vs {}", actual[col][row], expected[col][row]);
            }
        }
    }
    fn assert_m4_near(actual: &Mat4, expected: &Mat4) {
        for col in 0..4 {
            for row in 0..4 {
                assert!((actual[col][row] - expected[col][row]).abs() < 1e-5,
                    "[{col}][{row}] {} vs {}", actual[col][row], expected[col][row]);
            }
        }
    }

    #[test]
    fn create_rotation_matrix_y_yfrom_z() {
        let euler = [0.0, std::f32::consts::FRAC_PI_4, 0.0];
        let mut expected_z = unit_m3();
        expected_z[0][0] = SQRT1_2;
        expected_z[0][1] = -SQRT1_2;
        expected_z[1][0] = SQRT1_2;
        expected_z[1][1] = SQRT1_2;
        let (rx, ry, rz) = create_swapped_rotation_matrix(euler, ABC_YUP_FROM_ZUP);
        assert_m3_near(&rx, &unit_m3());
        assert_m3_near(&ry, &unit_m3());
        assert_m3_near(&rz, &expected_z);
    }
    #[test]
    fn create_rotation_matrix_z_yfrom_z() {
        let euler = [0.0, 0.0, std::f32::consts::FRAC_PI_4];
        let mut expected_y = unit_m3();
        expected_y[0][0] = SQRT1_2;
        expected_y[0][2] = -SQRT1_2;
        expected_y[2][0] = SQRT1_2;
        expected_y[2][2] = SQRT1_2;
        let (rx, ry, rz) = create_swapped_rotation_matrix(euler, ABC_YUP_FROM_ZUP);
        assert_m3_near(&rx, &unit_m3());
        assert_m3_near(&ry, &expected_y);
        assert_m3_near(&rz, &unit_m3());
    }
    #[test]
    fn create_rotation_matrix_xyz_yfrom_z() {
        // Degrees: X=10, Y=20, Z=30.
        let euler = [0.17453292012214, 0.34906581044197, 0.52359879016876];
        let mut rot_x_p10 = unit_m3();
        rot_x_p10[1][1] = 0.9848077297210693;
        rot_x_p10[1][2] = 0.1736481785774231;
        rot_x_p10[2][1] = -0.1736481785774231;
        rot_x_p10[2][2] = 0.9848077297210693;
        let mut rot_y_p30 = unit_m3();
        rot_y_p30[0][0] = 0.8660253882408142;
        rot_y_p30[0][2] = -0.5;
        rot_y_p30[2][0] = 0.5;
        rot_y_p30[2][2] = 0.8660253882408142;
        let mut rot_z_m20 = unit_m3();
        rot_z_m20[0][0] = 0.9396926164627075;
        rot_z_m20[0][1] = -0.3420201241970062;
        rot_z_m20[1][0] = 0.3420201241970062;
        rot_z_m20[1][1] = 0.9396926164627075;
        let (rx, ry, rz) = create_swapped_rotation_matrix(euler, ABC_YUP_FROM_ZUP);
        assert_m3_near(&rx, &rot_x_p10);
        assert_m3_near(&ry, &rot_y_p30);
        assert_m3_near(&rz, &rot_z_m20);
    }
    #[test]
    fn create_rotation_matrix_xyz_zfrom_y() {
        let euler = [0.1745329201221466, 0.3490658104419708, 0.5235987901687622];
        let mut rot_x_p10 = unit_m3();
        rot_x_p10[1][1] = 0.9848077297210693;
        rot_x_p10[1][2] = 0.1736481785774231;
        rot_x_p10[2][1] = -0.1736481785774231;
        rot_x_p10[2][2] = 0.9848077297210693;
        let mut rot_y_m30 = unit_m3();
        rot_y_m30[0][0] = 0.8660253882408142;
        rot_y_m30[0][2] = 0.5;
        rot_y_m30[2][0] = -0.5;
        rot_y_m30[2][2] = 0.8660253882408142;
        let mut rot_z_p20 = unit_m3();
        rot_z_p20[0][0] = 0.9396926164627075;
        rot_z_p20[0][1] = 0.3420201241970062;
        rot_z_p20[1][0] = -0.3420201241970062;
        rot_z_p20[1][1] = 0.9396926164627075;
        let (rx, ry, rz) = create_swapped_rotation_matrix(euler, ABC_ZUP_FROM_YUP);
        assert_m3_near(&rx, &rot_x_p10);
        assert_m3_near(&ry, &rot_y_m30);
        assert_m3_near(&rz, &rot_z_p20);
    }
    #[test]
    fn copy_m44_axis_swap_yfrom_z() {
        // Rotation (X=10, Y=20, Z=30 XYZ), translation (1, 2, 3).
        let input: Mat4 = [
            [0.81379765272, 0.4698463380336, -0.342020124197, 0.0],
            [-0.44096961617, 0.8825641274452, 0.163175910711, 0.0],
            [0.37852230668, 0.0180283170193, 0.925416588783, 0.0],
            [1.0, 2.0, 3.0, 1.0],
        ];
        let result = copy_m44_axis_swap(&input, ABC_YUP_FROM_ZUP);
        for (actual, expected) in result[3].iter().zip([1.0, 3.0, -2.0, 1.0]) {
            assert!((actual - expected).abs() < 1e-5);
        }
        // Rotation (X=10, Y=30, Z=-20 XZY), translation (1, 3, -2).
        let expected: Mat4 = [
            [0.813797652721, -0.342020124197, -0.469846338033, 0.0],
            [0.378522306680, 0.925416588783, -0.018028317019, 0.0],
            [0.440969616174, -0.163175910711, 0.882564127445, 0.0],
            [1.0, 3.0, -2.0, 1.0],
        ];
        assert_m4_near(&result, &expected);
    }
    #[test]
    fn copy_m44_axis_swap_with_scale_yfrom_z() {
        let input: Mat4 = [
            [3.25519061088, 1.8793853521347, -1.368080496788, 0.0],
            [-2.20484805107, 4.4128208160400, 0.815879583358, 0.0],
            [2.27113389968, 0.1081698983907, 5.552499771118, 0.0],
            [1.0, 2.0, 3.0, 1.0],
        ];
        let result = copy_m44_axis_swap(&input, ABC_YUP_FROM_ZUP);
        let expected: Mat4 = [
            [3.255190610885, -1.368080496788, -1.879385352134, 0.0],
            [2.271133899688, 5.552499771118, -0.108169898390, 0.0],
            [2.204848051071, -0.815879583358, 4.412820816040, 0.0],
            [1.0, 3.0, -2.0, 1.0],
        ];
        assert_m4_near(&result, &expected);
    }
    #[test]
    fn copy_m44_axis_swap_zfrom_y() {
        let input: Mat4 = [
            [0.813797652721, -0.342020124197, -0.469846338033, 0.0],
            [0.378522306680, 0.925416588783, -0.018028317019, 0.0],
            [0.440969616174, -0.163175910711, 0.882564127445, 0.0],
            [1.0, 3.0, -2.0, 1.0],
        ];
        let result = copy_m44_axis_swap(&input, ABC_ZUP_FROM_YUP);
        let expected: Mat4 = [
            [0.813797652721, 0.469846338033, -0.342020124197, 0.0],
            [-0.44096961617, 0.882564127445, 0.163175910711, 0.0],
            [0.378522306680, 0.018028317019, 0.925416588783, 0.0],
            [1.0, 2.0, 3.0, 1.0],
        ];
        assert_m4_near(&result, &expected);
    }
    #[test]
    fn copy_m44_axis_swap_with_scale_zfrom_y() {
        let input: Mat4 = [
            [3.2551906108, -1.36808049678, -1.879385352134, 0.0],
            [2.2711338996, 5.55249977111, -0.108169898390, 0.0],
            [2.2048480510, -0.81587958335, 4.412820816040, 0.0],
            [1.0, 3.0, -2.0, 1.0],
        ];
        let result = copy_m44_axis_swap(&input, ABC_ZUP_FROM_YUP);
        let expected: Mat4 = [
            [3.25519061088, 1.879385352134, -1.36808049678, 0.0],
            [-2.2048480510, 4.412820816040, 0.81587958335, 0.0],
            [2.27113389968, 0.108169898390, 5.55249977111, 0.0],
            [1.0, 2.0, 3.0, 1.0],
        ];
        assert_m4_near(&result, &expected);
    }
    #[test]
    fn copy_m44_axis_swap_with_scale_gimbal_zfrom_y() {
        // Rotation (-90, -0, -0) degrees, translation (-0, -0.1, -0), Y-up.
        let input: Mat4 = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, -1.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, -0.1, 0.0, 1.0],
        ];
        let result = copy_m44_axis_swap(&input, ABC_ZUP_FROM_YUP);
        // X-axis rotation unchanged; translation changes.
        let expected: Mat4 = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, -1.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, -0.1, 1.0],
        ];
        assert_m4_near(&result, &expected);
    }
}
