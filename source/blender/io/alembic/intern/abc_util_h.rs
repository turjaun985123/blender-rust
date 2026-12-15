//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_util.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_util.h";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written-partial: Alembic compound property access behind AbcUtilProvider trait; constants, name/matrix helpers and boundary enums preserved";

pub const ABC_CURVE_RESOLUTION_U_PROPNAME: &str = "blender:resolution";
pub const ABC_NURBS_CYCLIC_U_PROPNAME: &str = "cyclic_u";
pub const ABC_NURBS_CYCLIC_V_PROPNAME: &str = "cyclic_v";
pub const ABC_NURBS_ENDPOINT_U_PROPNAME: &str = "endpoint_u";
pub const ABC_NURBS_ENDPOINT_V_PROPNAME: &str = "endpoint_v";
pub const ABC_ACTIVE_COLOR_ATTRIBUTE_PROPNAME: &str = "blender:active_color_attribute";
pub const ABC_DEFAULT_COLOR_ATTRIBUTE_PROPNAME: &str = "blender:default_color_attribute";
pub const PROP_NAME_ORIGINAL_COORDINATES: &str = "Pref";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AbcFaceVaryingInterpolateBoundary {
    All = 0,
    EdgeAndCorners = 1,
    None = 2,
    Boundaries = 3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AbcInterpolateBoundary {
    None = 0,
    EdgeAndCorners = 1,
    EdgeOnly = 2,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleInterpolationSettings {
    pub index: i64,
    pub ceil_index: i64,
    pub weight: f64,
}
/// External Alembic compound-property access.
pub trait AbcUtilProvider {
    fn has_property(&self, compound: &str, name: &str) -> bool;
    fn velocity_property(&self, compound: &str, selector_time: f64, name: &str) -> Option<Vec<[f32; 3]>>;
}
pub fn begins_with<T: PartialEq>(input: &[T], match_: &[T]) -> bool {
    input.len() >= match_.len() && input[..match_.len()] == *match_
}
pub fn split(s: &str, delim: char, tokens: &mut Vec<String>) {
    tokens.clear();
    tokens.extend(s.split(delim).map(|t| t.to_string()));
}
/// Widen a float matrix to double precision.
pub fn convert_matrix_datatype(mat: &[[f32; 4]; 4]) -> [[f64; 4]; 4] {
    let mut out = [[0.0f64; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = mat[col][row] as f64;
        }
    }
    out
}
/// Narrow a double matrix to float precision.
pub fn convert_matrix_datatype_f32(xform: &[[f64; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = xform[col][row] as f32;
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants_and_helpers() {
        assert_eq!(ABC_CURVE_RESOLUTION_U_PROPNAME, "blender:resolution");
        assert_eq!(PROP_NAME_ORIGINAL_COORDINATES, "Pref");
        assert_eq!(AbcFaceVaryingInterpolateBoundary::Boundaries as i32, 3);
        assert_eq!(AbcInterpolateBoundary::EdgeOnly as i32, 2);
        assert!(begins_with(b"blender:uv", b"blender:"));
        assert!(!begins_with(b"uv", b"blender:"));
        let mut tokens = Vec::new();
        split("/root/Cube", '/', &mut tokens);
        assert_eq!(tokens, vec!["".to_string(), "root".into(), "Cube".into()]);
        let mat = [[1.0f32,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[1.0,2.0,3.0,1.0]];
        assert_eq!(convert_matrix_datatype_f32(&convert_matrix_datatype(&mat)), mat);
    }
}
