//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_axis_conversion.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_axis_conversion.h";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

/// Convert a Y-up vector to Z-up (Alembic to Blender), alias-safe.
pub fn copy_zup_from_yup(yup: [f32; 3]) -> [f32; 3] {
    [yup[0], -yup[2], yup[1]]
}
pub fn copy_zup_from_yup_i16(yup: [i16; 3]) -> [i16; 3] {
    [yup[0], -yup[2], yup[1]]
}
/// Convert a Z-up vector to Y-up (Blender to Alembic), alias-safe.
pub fn copy_yup_from_zup(zup: [f32; 3]) -> [f32; 3] {
    [zup[0], zup[2], -zup[1]]
}
pub fn copy_yup_from_zup_i16(zup: [i16; 3]) -> [i16; 3] {
    [zup[0], zup[2], -zup[1]]
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AbcAxisSwapMode {
    ZupFromYup = 1,
    YupFromZup = 2,
}
pub const ABC_ZUP_FROM_YUP: i32 = 1;
pub const ABC_YUP_FROM_ZUP: i32 = 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AbcMatrixMode {
    World = 1,
    Local = 2,
}
pub const ABC_MATRIX_WORLD: i32 = 1;
pub const ABC_MATRIX_LOCAL: i32 = 2;
/// Stand-in object transform source.
#[derive(Clone, Copy, Debug)]
pub struct ObjectTransform {
    pub matrix_world: [[f32; 4]; 4],
    pub matrix_local: [[f32; 4]; 4],
}
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn axis_round_trip() {
        let v = [1.0, 2.0, 3.0];
        assert_eq!(copy_zup_from_yup(v), [1.0, -3.0, 2.0]);
        assert_eq!(copy_yup_from_zup(copy_zup_from_yup(v)), v);
        assert_eq!(copy_zup_from_yup_i16([1, 2, 3]), [1, -3, 2]);
        assert_eq!(copy_yup_from_zup_i16([1, 2, 3]), [1, 3, -2]);
    }
    #[test]
    fn enum_values() {
        assert_eq!(AbcAxisSwapMode::ZupFromYup as i32, ABC_ZUP_FROM_YUP);
        assert_eq!(AbcMatrixMode::Local as i32, ABC_MATRIX_LOCAL);
    }
}
