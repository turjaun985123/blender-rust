//! Sculpt gesture (box/lasso/line) data declarations (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_gesture.hh";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial: ViewContext, Paint/Brush and PBVH node mask held as stand-in fields";
pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub type Float4x4 = [[f32; 4]; 4];
pub const IDENTITY4: Float4x4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ShapeType { #[default] Box = 0, Lasso = 1, Line = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum SelectionType { #[default] Inside = 0, Outside = 1 }
#[derive(Clone, Debug, Default)]
pub struct LassoData {
    pub projviewobjmat: Float4x4,
    /// Screen-space bounding box (xmin, ymin, xmax, ymax).
    pub boundbox: [i32; 4],
    pub width: i32,
    /// 2D bitmap testing whether a projected vertex is inside the shape.
    pub mask_px: Vec<bool>,
}
#[derive(Clone, Debug, Default)]
pub struct LineData {
    pub true_plane: Float4,
    pub plane: Float4,
    pub side_plane: [Float4; 2],
    pub true_side_plane: [Float4; 2],
    pub use_side_planes: bool,
    pub flip: bool,
}
#[derive(Clone, Debug)]
pub struct GestureData {
    pub symmetry_flags: u32,
    pub symmetry_pass: u32,
    pub shape_type: ShapeType,
    pub front_faces_only: bool,
    pub selection_type: SelectionType,
    pub gesture_points: Vec<Float2>,
    pub true_view_normal: Float3,
    pub view_normal: Float3,
    pub true_view_origin: Float3,
    pub view_origin: Float3,
    pub true_clip_planes: [Float4; 4],
    pub clip_planes: [Float4; 4],
    pub world_space_view_origin: Float3,
    pub world_space_view_normal: Float3,
    pub lasso: LassoData,
    pub line: LineData,
    pub node_mask: Vec<usize>,
}
impl Default for GestureData {
    fn default() -> Self {
        Self {
            symmetry_flags: 0, symmetry_pass: 0, shape_type: ShapeType::Box,
            front_faces_only: false, selection_type: SelectionType::Inside,
            gesture_points: Vec::new(), true_view_normal: [0.0; 3], view_normal: [0.0; 3],
            true_view_origin: [0.0; 3], view_origin: [0.0; 3],
            true_clip_planes: [[0.0; 4]; 4], clip_planes: [[0.0; 4]; 4],
            world_space_view_origin: [0.0; 3], world_space_view_normal: [0.0; 3],
            lasso: LassoData { projviewobjmat: IDENTITY4, ..Default::default() },
            line: LineData::default(), node_mask: Vec::new(),
        }
    }
}
/// Operation callbacks: begin, apply per symmetry pass, end.
pub struct Operation {
    pub begin: fn(&mut GestureData),
    pub apply_for_symmetry_pass: fn(&mut GestureData),
    pub end: fn(&mut GestureData),
}
/// Common gesture operator properties as layout/property-plan data.
pub fn operator_properties(shape_type: ShapeType) -> Vec<&'static str> {
    let mut props = vec!["use_front_faces_only", "selection_type"];
    match shape_type {
        ShapeType::Box => props.extend(["xmin", "xmax", "ymin", "ymax"]),
        ShapeType::Lasso => props.push("path"),
        ShapeType::Line => props.extend(["xstart", "ystart", "xend", "yend", "flip"]),
    }
    props
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_props() {
        assert_eq!(ShapeType::Lasso as i32, 1);
        assert!(operator_properties(ShapeType::Line).contains(&"flip"));
        assert_eq!(GestureData::default().selection_type, SelectionType::Inside);
    }
}
