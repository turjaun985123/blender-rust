//! Rust equivalent of `source/blender/editors/space_nla/nla_intern.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_nla/nla_intern.hh";

pub const ORIGINAL_LINES: u32 = 173;

pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum LeftRightSelectMode{
Test=-1,None=0,Left=1,Right=2
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum SnapMode{
CurrentFrame=1,NearestFrame=2,NearestSecond=3,NearestMarker=4
}

pub const OPERATOR_DECLARATIONS:&[&str]=&["NLA_OT_select_all","NLA_OT_select_box","NLA_OT_select_leftright","NLA_OT_click_select","NLA_OT_tweakmode_enter","NLA_OT_tweakmode_exit","NLA_OT_previewrange_set","NLA_OT_view_all","NLA_OT_view_selected","NLA_OT_view_frame","NLA_OT_actionclip_add","NLA_OT_transition_add","NLA_OT_soundclip_add","NLA_OT_meta_add","NLA_OT_meta_remove","NLA_OT_duplicate","NLA_OT_delete","NLA_OT_split","NLA_OT_mute_toggle","NLA_OT_swap","NLA_OT_move_up","NLA_OT_move_down","NLA_OT_action_sync_length","NLA_OT_make_single_user","NLA_OT_apply_scale","NLA_OT_clear_scale","NLA_OT_snap","NLA_OT_fmodifier_add","NLA_OT_fmodifier_copy","NLA_OT_fmodifier_paste","NLA_OT_channels_click","NLA_OT_action_pushdown","NLA_OT_action_unlink","NLA_OT_tracks_add","NLA_OT_tracks_delete","NLA_OT_selected_objects_add"];

pub const FUNCTION_DECLARATIONS:&[&str]=&["nla_panel_context","nla_buttons_register","draw_nla_main_data","draw_nla_track_list","nlaedit_disable_tweakmode","nlaedit_add_tracks_existing","nlaedit_add_tracks_empty","nlaop_poll_tweakmode_off","nlaop_poll_tweakmode_off_with_main_region","nlaop_poll_tweakmode_on","nlaedit_is_tweakmode_on","nla_operatortypes","nla_keymap"];

pub fn declares(name:&str)->bool{
OPERATOR_DECLARATIONS.contains(&name)||FUNCTION_DECLARATIONS.contains(&name)
}

#[cfg(test)] mod tests{
use super::*;
#[test]fn decls(){
assert_eq!(OPERATOR_DECLARATIONS.len(),36);
assert_eq!(LeftRightSelectMode::Test as i32,-1);
assert_eq!(SnapMode::NearestMarker as i32,4);

}

}
