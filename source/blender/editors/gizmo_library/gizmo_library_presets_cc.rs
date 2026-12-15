//! Preset gizmo shapes (box/arrow/circle) drawn from any gizmo type.
//! Matrix orientation math is real; GPU draw is a recorded command.
pub const ORIGINAL_PATH: &str = "source/blender/editors/gizmo_library/gizmo_library_presets.cc";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";

pub type Mat4 = [[f32; 4]; 4];
pub const OB_POSX: usize = 0;
pub const OB_POSY: usize = 1;
pub const OB_POSZ: usize = 2;
pub const WM_GIZMO_STATE_HIGHLIGHT: u32 = 1 << 1;

pub fn mat4_identity() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
/// Rotation (as 3x3 columns) taking unit axis `src` to unit axis `dst`,
/// the single-axis case of mat3_from_axis_conversion_single.
pub fn axis_conversion(src: usize, dst: usize) -> [[f32; 3]; 3] {
    let mut m = [[0.0f32; 3]; 3];
    // Remaining axes keep cyclic order so determinant stays +1.
    let others: Vec<usize> = (0..3).filter(|&a| a != src).collect();
    let dst_others: Vec<usize> = (0..3).filter(|&a| a != dst).collect();
    m[src][dst] = 1.0;
    // Choose signs to preserve handedness: cyclic permutation is even.
    let perm = [dst, dst_others[0], dst_others[1]];
    let inversions = (0..3).map(|i| (i + 1..3).filter(|&j| perm[j] < perm[i]).count()).sum::<usize>();
    let sign = if inversions % 2 == 0 { 1.0 } else { -1.0 };
    m[others[0]][dst_others[0]] = 1.0;
    m[others[1]][dst_others[1]] = sign;
    m
}
/// single_axis_convert: dst = src_mat * transposed axis conversion.
pub fn single_axis_convert(src_axis: usize, src_mat: &Mat4, dst_axis: usize) -> Mat4 {
    if src_axis == dst_axis { return *src_mat; }
    let rot = axis_conversion(src_axis, dst_axis);
    let mut out = *src_mat;
    for col in 0..3 {
        for row in 0..3 {
            out[col][row] = (0..3).map(|k| src_mat[k][row] * rot[col][k]).sum();
        }
    }
    out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetShape { Box, Arrow, Circle }
#[derive(Clone, Debug, PartialEq)]
pub struct PresetDraw {
    pub shape: PresetShape,
    pub matrix: Mat4,
    pub select_id: i32,
    pub highlight: bool,
    pub load_select_id: bool,
}
fn draw_preset(shape: PresetShape, state: u32, mat: &Mat4, select_id: i32) -> PresetDraw {
    let is_select = select_id != -1;
    PresetDraw {
        shape, matrix: *mat, select_id,
        highlight: is_select && state & WM_GIZMO_STATE_HIGHLIGHT != 0,
        load_select_id: is_select,
    }
}
pub fn ed_gizmo_draw_preset_box(state: u32, mat: &Mat4, select_id: i32) -> PresetDraw {
    draw_preset(PresetShape::Box, state, mat, select_id)
}
pub fn ed_gizmo_draw_preset_arrow(state: u32, mat: &Mat4, axis: usize, select_id: i32) -> PresetDraw {
    draw_preset(PresetShape::Arrow, state, &single_axis_convert(OB_POSZ, mat, axis), select_id)
}
pub fn ed_gizmo_draw_preset_circle(state: u32, mat: &Mat4, axis: usize, select_id: i32) -> PresetDraw {
    draw_preset(PresetShape::Circle, state, &single_axis_convert(OB_POSZ, mat, axis), select_id)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_axis_is_identity() {
        let m = mat4_identity();
        assert_eq!(single_axis_convert(OB_POSZ, &m, OB_POSZ), m);
    }
    #[test]
    fn arrow_to_x_points_along_x() {
        let d = ed_gizmo_draw_preset_arrow(0, &mat4_identity(), OB_POSX, -1);
        // Local +Z column now lies along world X.
        assert_eq!([d.matrix[2][0], d.matrix[2][1], d.matrix[2][2]], [1.0, 0.0, 0.0]);
        assert!(!d.load_select_id);
    }
    #[test]
    fn highlight_requires_select() {
        let d = ed_gizmo_draw_preset_box(WM_GIZMO_STATE_HIGHLIGHT, &mat4_identity(), 3);
        assert!(d.highlight && d.load_select_id);
    }
}
