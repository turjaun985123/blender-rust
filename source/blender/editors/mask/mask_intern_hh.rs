//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_intern.hh";
pub const ORIGINAL_LINES: u32 = 151;
pub const STATUS: &str = "written";

/// Internal declarations grouped by defining file, as in the header.
pub const DECLARATIONS:&[(&str,&str)]=&[
 ("MASK_OT_add_vertex","mask_add.cc"),("MASK_OT_add_feather_vertex","mask_add.cc"),
 ("MASK_OT_primitive_circle_add","mask_add.cc"),
 ("MASK_OT_primitive_square_add","mask_add.cc"),
 ("ED_mask_new","mask_ops.cc"),("ED_mask_layer_ensure","mask_ops.cc"),
 ("MASK_OT_new","mask_ops.cc"),("MASK_OT_layer_new","mask_ops.cc"),
 ("MASK_OT_layer_remove","mask_ops.cc"),("MASK_OT_cyclic_toggle","mask_ops.cc"),
 ("MASK_OT_slide_point","mask_ops.cc"),
 ("MASK_OT_slide_spline_curvature","mask_ops.cc"),("MASK_OT_delete","mask_ops.cc"),
 ("MASK_OT_hide_view_clear","mask_ops.cc"),("MASK_OT_hide_view_set","mask_ops.cc"),
 ("MASK_OT_feather_weight_clear","mask_ops.cc"),
 ("MASK_OT_switch_direction","mask_ops.cc"),
 ("MASK_OT_normals_make_consistent","mask_ops.cc"),
 ("MASK_OT_handle_type_set","mask_ops.cc"),("MASK_OT_layer_move","mask_ops.cc"),
 ("MASK_OT_move_to_layer","mask_ops.cc"),("MASK_OT_duplicate","mask_ops.cc"),
 ("MASK_OT_copy_splines","mask_ops.cc"),("MASK_OT_paste_splines","mask_ops.cc"),
 ("MASK_OT_parent_set","mask_relationships.cc"),
 ("MASK_OT_parent_clear","mask_relationships.cc"),
 ("MASK_OT_select","mask_select.cc"),("MASK_OT_select_all","mask_select.cc"),
 ("MASK_OT_select_box","mask_select.cc"),("MASK_OT_select_lasso","mask_select.cc"),
 ("MASK_OT_select_circle","mask_select.cc"),
 ("MASK_OT_select_linked_pick","mask_select.cc"),
 ("MASK_OT_select_linked","mask_select.cc"),("MASK_OT_select_more","mask_select.cc"),
 ("MASK_OT_select_less","mask_select.cc"),
 ("ED_mask_spline_select_check","mask_select.cc"),
 ("ED_mask_layer_select_check","mask_select.cc"),
 ("ED_mask_select_check","mask_select.cc"),
 ("ED_mask_spline_select_set","mask_select.cc"),
 ("ED_mask_layer_select_set","mask_select.cc"),
 ("ED_mask_select_toggle_all","mask_select.cc"),
 ("ED_mask_select_flush_all","mask_select.cc"),
 ("ED_mask_view_lock_state_store","mask_edit.cc"),
 ("ED_mask_view_lock_state_restore_no_jump","mask_edit.cc"),
 ("ED_mask_find_nearest_diff_point","mask_query.cc"),
 ("ED_mask_feather_find_nearest","mask_query.cc"),
 ("ED_mask_point_find_nearest","mask_query.cc"),
 ("MASK_OT_shape_key_insert","mask_shapekey.cc"),
 ("MASK_OT_shape_key_clear","mask_shapekey.cc"),
 ("MASK_OT_shape_key_feather_reset","mask_shapekey.cc"),
 ("MASK_OT_shape_key_rekey","mask_shapekey.cc"),
];
pub fn declarations_from(file:&str)->Vec<&'static str>{
 DECLARATIONS.iter().filter(|(_,f)|*f==file).map(|(o,_)|*o).collect()}
pub fn defining_file(name:&str)->Option<&'static str>{
 DECLARATIONS.iter().find(|(o,_)|*o==name).map(|(_,f)|*f)}
/// Forward-declared types in the header.
pub const FORWARD_TYPES:&[&str]=&["Mask","MaskLayer","MaskSpline","MaskSplinePoint",
 "MaskSplinePointUW","bContext","wmOperatorType","MaskViewLockState"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn decls(){assert_eq!(defining_file("MASK_OT_delete"),Some("mask_ops.cc"));
  assert_eq!(declarations_from("mask_add.cc").len(),4);}}
