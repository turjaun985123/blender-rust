//! Visibility (hide/show) operator API declarations.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_hide.hh";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum PbvhKind{Mesh,Grids,BMesh}
/// Operator registrations declared here; definitions in paint_hide_cc.rs.
pub const OPERATORS:&[&str]=&[
 "PAINT_OT_hide_show_masked","PAINT_OT_hide_show_all","PAINT_OT_hide_show",
 "PAINT_OT_hide_show_lasso_gesture","PAINT_OT_hide_show_line_gesture",
 "PAINT_OT_hide_show_polyline_gesture","PAINT_OT_visibility_invert",
 "PAINT_OT_visibility_filter"];
/// Public functions: sync_all_from_faces, mesh_show_all, grids_show_all,
/// tag_update_visibility (implemented in paint_hide_cc.rs).
pub fn is_gesture_operator(idname:&str)->bool{
 matches!(idname,"PAINT_OT_hide_show"|"PAINT_OT_hide_show_lasso_gesture"
  |"PAINT_OT_hide_show_line_gesture"|"PAINT_OT_hide_show_polyline_gesture")}
#[cfg(test)]mod tests{use super::*;
 #[test]fn ops(){assert_eq!(OPERATORS.len(),8);
  assert!(is_gesture_operator("PAINT_OT_hide_show_lasso_gesture"));
  assert!(!is_gesture_operator("PAINT_OT_visibility_filter"));}}
