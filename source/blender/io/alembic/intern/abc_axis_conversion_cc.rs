//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_axis_conversion.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_axis_conversion.cc";
pub const ORIGINAL_LINES: u32 = 158;
pub const STATUS: &str = "written";

pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const MAT3_IDENTITY: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub const MAT4_IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AbcAxisSwapMode {
    ZupFromYup = 1,
    YupFromZup = 2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AbcMatrixMode {
    World = 1,
    Local = 2,
}
pub fn copy_zup_from_yup(yup: [f32; 3]) -> [f32; 3] { [yup[0], -yup[2], yup[1]] }
pub fn copy_yup_from_zup(zup: [f32; 3]) -> [f32; 3] { [zup[0], zup[2], -zup[1]] }
/// Build X/Y/Z rotation matrices from euler angles with Y/Z swapped
/// according to `mode`. Matrices are column-major.
pub fn create_swapped_rotation_matrix(euler: [f32; 3], mode: AbcAxisSwapMode) -> (Mat3, Mat3, Mat3) {
    let rx = euler[0];
    let (ry, rz) = match mode {
        AbcAxisSwapMode::ZupFromYup => (-euler[2], euler[1]),
        AbcAxisSwapMode::YupFromZup => (euler[2], -euler[1]),
    };
    let mut rot_x = MAT3_IDENTITY;
    rot_x[1][1] = rx.cos();
    rot_x[2][1] = -rx.sin();
    rot_x[1][2] = rx.sin();
    rot_x[2][2] = rx.cos();
    let mut rot_y = MAT3_IDENTITY;
    rot_y[2][2] = ry.cos();
    rot_y[0][2] = -ry.sin();
    rot_y[2][0] = ry.sin();
    rot_y[0][0] = ry.cos();
    let mut rot_z = MAT3_IDENTITY;
    rot_z[0][0] = rz.cos();
    rot_z[1][0] = -rz.sin();
    rot_z[0][1] = rz.sin();
    rot_z[1][1] = rz.cos();
    (rot_x, rot_y, rot_z)
}
pub fn mul_m3(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0f32; 3]; 3];
    for col in 0..3 { for row in 0..3 { out[col][row] = (0..3).map(|k| a[k][row] * b[col][k]).sum(); } }
    out
}
pub fn mul_m4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 { for row in 0..4 { out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum(); } }
    out
}
/// Decompose into translation, rotation (column-normalized) and scale.
/// Assumes no shear and no homogeneous scaling, as upstream.
pub fn mat4_to_loc_rot_size(mat: &Mat4) -> ([f32; 3], Mat3, [f32; 3]) {
    let translation = [mat[3][0], mat[3][1], mat[3][2]];
    let mut rotation = MAT3_IDENTITY;
    let mut scale = [0.0f32; 3];
    for col in 0..3 {
        let len = (mat[col][0].powi(2) + mat[col][1].powi(2) + mat[col][2].powi(2)).sqrt();
        scale[col] = len;
        if len > 0.0 {
            for row in 0..3 {
                rotation[col][row] = mat[col][row] / len;
            }
        }
    }
    (translation, rotation, scale)
}
/// Euler angles in XZY order from a rotation matrix.
pub fn mat3_to_euler_xzy(rot: &Mat3) -> [f32; 3] {
    // Column-major access: rot[col][row].
    let z = (-rot[1][0]).atan2(rot[0][0]);
    let x = (-rot[2][1]).atan2(rot[2][2]);
    let y = rot[2][0].asin().clamp(-1.0, 1.0);
    [x, y, z]
}
/// Axis-swap a full transform matrix. Scale axes swap without negation.
pub fn copy_m44_axis_swap(src: &Mat4, mode: AbcAxisSwapMode) -> Mat4 {
    let (translation, rotation, scale) = mat4_to_loc_rot_size(src);
    let euler = mat3_to_euler_xzy(&rotation);
    let (rot_x, rot_y, rot_z) = create_swapped_rotation_matrix(euler, mode);
    let mut dst_rot = MAT3_IDENTITY;
    dst_rot = mul_m3(&dst_rot, &rot_z);
    dst_rot = mul_m3(&dst_rot, &rot_y);
    dst_rot = mul_m3(&dst_rot, &rot_x);
    let mut dst = MAT4_IDENTITY;
    for col in 0..3 {
        for row in 0..3 {
            dst[col][row] = dst_rot[col][row];
        }
    }
    let swapped_translation = match mode {
        AbcAxisSwapMode::ZupFromYup => copy_zup_from_yup(translation),
        AbcAxisSwapMode::YupFromZup => copy_yup_from_zup(translation),
    };
    dst[3][0] = swapped_translation[0];
    dst[3][1] = swapped_translation[1];
    dst[3][2] = swapped_translation[2];
    let dst_scale = [scale[0], scale[2], scale[1]];
    let mut scale_mat = MAT4_IDENTITY;
    scale_mat[0][0] = dst_scale[0];
    scale_mat[1][1] = dst_scale[1];
    scale_mat[2][2] = dst_scale[2];
    mul_m4(&dst, &scale_mat)
}
#[derive(Clone, Copy, Debug)]
pub struct ObjectTransform {
    pub matrix_world: Mat4,
    pub parent_matrix_world_inv: Option<Mat4>,
    pub proxy_matrix_world: Option<Mat4>,
}
/// Y-up transform matrix for an object, world or parent-relative.
pub fn create_transform_matrix(obj: &ObjectTransform, mode: AbcMatrixMode) -> Mat4 {
    let mut zup = match (mode, &obj.parent_matrix_world_inv) {
        (AbcMatrixMode::Local, Some(parent_inv)) => mul_m4(parent_inv, &obj.matrix_world),
        _ => obj.matrix_world,
    };
    if let Some(proxy) = &obj.proxy_matrix_world {
        zup = mul_m4(proxy, &zup);
    }
    copy_m44_axis_swap(&zup, AbcAxisSwapMode::YupFromZup)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_swap_is_identity() {
        let out = copy_m44_axis_swap(&MAT4_IDENTITY, AbcAxisSwapMode::YupFromZup);
        for col in 0..4 {
            for row in 0..4 {
                assert!((out[col][row] - MAT4_IDENTITY[col][row]).abs() < 1e-6);
            }
        }
    }
    #[test]
    fn translation_swap() {
        let mut mat = MAT4_IDENTITY;
        mat[3] = [1.0, 2.0, 3.0, 1.0];
        let yup = copy_m44_axis_swap(&mat, AbcAxisSwapMode::YupFromZup);
        assert_eq!([yup[3][0], yup[3][1], yup[3][2]], [1.0, 3.0, -2.0]);
        let back = copy_m44_axis_swap(&yup, AbcAxisSwapMode::ZupFromYup);
        assert!((back[3][1] - 2.0).abs() < 1e-6);
        assert!((back[3][2] - 3.0).abs() < 1e-6);
    }
    #[test]
    fn swapped_euler_signs() {
        let (rx, ry, rz) = create_swapped_rotation_matrix([0.0, 0.3, 0.5], AbcAxisSwapMode::ZupFromYup);
        assert_eq!(rx, MAT3_IDENTITY);
        // ry = -0.5, rz = 0.3.
        assert!((ry[0][0] - (-0.5f32).cos()).abs() < 1e-6);
        assert!((rz[0][0] - 0.3f32.cos()).abs() < 1e-6);
    }
}
