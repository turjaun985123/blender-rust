//! Rust equivalent of `source/blender/editors/space_nla/nla_ops.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_nla/nla_ops.cc";

pub const ORIGINAL_LINES: u32 = 199;

pub const STATUS: &str = "written";

pub const SPACE_NLA: i32 = 13;

pub const RGN_TYPE_WINDOW: i32 = 0;

pub const OPERATOR_REGISTRATION_ORDER: &[&str] = &["NLA_OT_channels_click", "NLA_OT_action_pushdown", "NLA_OT_action_unlink", "NLA_OT_tracks_add", "NLA_OT_tracks_delete", "NLA_OT_selected_objects_add", "NLA_OT_click_select", "NLA_OT_select_box", "NLA_OT_select_all", "NLA_OT_select_leftright", "NLA_OT_view_all", "NLA_OT_view_selected", "NLA_OT_view_frame", "NLA_OT_previewrange_set", "NLA_OT_tweakmode_enter", "NLA_OT_tweakmode_exit", "NLA_OT_actionclip_add", "NLA_OT_transition_add", "NLA_OT_soundclip_add", "NLA_OT_meta_add", "NLA_OT_meta_remove", "NLA_OT_duplicate", "NLA_OT_delete", "NLA_OT_split", "NLA_OT_mute_toggle", "NLA_OT_swap", "NLA_OT_move_up", "NLA_OT_move_down", "NLA_OT_action_sync_length", "NLA_OT_make_single_user", "NLA_OT_apply_scale", "NLA_OT_clear_scale", "NLA_OT_snap", "NLA_OT_fmodifier_add", "NLA_OT_fmodifier_copy", "NLA_OT_fmodifier_paste"];

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct PollContext{
pub is_nla_space:bool,pub has_main_region:bool,pub tweak_mode:bool
}

pub fn poll_tweakmode_off(c:&PollContext)->bool{
c.is_nla_space&&!c.tweak_mode
}

pub fn poll_tweakmode_off_with_main_region(c:&PollContext)->bool{
poll_tweakmode_off(c)&&c.has_main_region
}

pub fn poll_tweakmode_on(c:&PollContext)->bool{
c.is_nla_space&&c.tweak_mode
}

pub fn is_tweakmode_on(c:&PollContext)->bool{
c.tweak_mode
}

pub const KEYMAPS:&[(&str,i32,i32)]=&[("NLA Generic",SPACE_NLA,RGN_TYPE_WINDOW),("NLA Tracks",SPACE_NLA,RGN_TYPE_WINDOW),("NLA Editor",SPACE_NLA,RGN_TYPE_WINDOW)];

#[cfg(test)] mod tests{
use super::*;
#[test]fn polls(){
assert_eq!(OPERATOR_REGISTRATION_ORDER.len(),36);
let c=PollContext{
is_nla_space:true,has_main_region:true,tweak_mode:false
}
;
assert!(poll_tweakmode_off_with_main_region(&c));
assert!(!poll_tweakmode_on(&c));

}

}
