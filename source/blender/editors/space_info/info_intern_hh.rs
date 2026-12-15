//! Rust equivalent of `source/blender/editors/space_info/info_intern.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_info/info_intern.hh";

pub const ORIGINAL_LINES: u32 = 54;

pub const STATUS: &str = "written";

pub const OPERATOR_DECLARATIONS: &[&str] = &["FILE_OT_autopack_toggle","FILE_OT_pack_all","FILE_OT_unpack_all","FILE_OT_unpack_item","FILE_OT_pack_libraries","FILE_OT_unpack_libraries","FILE_OT_make_paths_relative","FILE_OT_make_paths_absolute","FILE_OT_report_missing_files","FILE_OT_find_missing_files","INFO_OT_reports_display_update","INFO_OT_select_pick","INFO_OT_select_all","INFO_OT_select_box","INFO_OT_report_replay","INFO_OT_report_delete","INFO_OT_report_copy"];

pub const DRAW_DECLARATIONS: &[&str] = &["info_text_pick","info_textview_height","info_textview_main","info_report_mask"];

pub fn declares(name:&str)->bool{
OPERATOR_DECLARATIONS.contains(&name)||DRAW_DECLARATIONS.contains(&name)
}

#[cfg(test)] mod tests{
use super::*;
#[test]fn decls(){
assert_eq!(OPERATOR_DECLARATIONS.len(),17);
assert!(declares("info_report_mask"));

}

}
