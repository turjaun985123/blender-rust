//! Rust equivalent of `source/blender/editors/space_info/space_info.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_info/space_info.cc";

pub const ORIGINAL_LINES: u32 = 298;

pub const STATUS: &str = "written-partial: header drawing/UI omitted; space/region/operator/keymap registration modelled";

pub const SPACE_INFO: i32 = 7;

pub const RGN_TYPE_WINDOW: i32 = 0;

pub const RGN_TYPE_HEADER: i32 = 1;

pub const ND_SPACE_INFO_REPORT: i32 = 2 << 16;

pub const ND_SPACE_INFO: i32 = 3 << 16;

pub const OPERATOR_REGISTRATION_ORDER: &[&str] = &["FILE_OT_autopack_toggle", "FILE_OT_pack_all", "FILE_OT_pack_libraries", "FILE_OT_unpack_all", "FILE_OT_unpack_item", "FILE_OT_unpack_libraries", "FILE_OT_make_paths_relative", "FILE_OT_make_paths_absolute", "FILE_OT_report_missing_files", "FILE_OT_find_missing_files", "INFO_OT_reports_display_update", "INFO_OT_select_pick", "INFO_OT_select_all", "INFO_OT_select_box", "INFO_OT_report_replay", "INFO_OT_report_delete", "INFO_OT_report_copy"];

#[derive(Clone, Debug, Default, PartialEq)] pub struct SpaceInfo {
pub spacetype:i32, pub rpt_mask:i8, pub scroll_offset:i32
}

impl SpaceInfo{
pub fn create()->(Self,Vec<RegionDef>){
(Self{
spacetype:SPACE_INFO,rpt_mask:0,scroll_offset:0
}
,default_regions())
}

pub fn duplicate(&self)->Self{
self.clone()
}

}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct RegionDef{
pub region_type:i32,pub init:&'static str,pub draw:&'static str,pub listener:&'static str
}

pub fn default_regions()->Vec<RegionDef>{
vec![RegionDef{
region_type:RGN_TYPE_HEADER,init:"info_header_region_init",draw:"info_header_region_draw",listener:"info_header_listener"
}
,RegionDef{
region_type:RGN_TYPE_WINDOW,init:"info_main_region_init",draw:"info_main_region_draw",listener:"info_main_region_listener"
}
]
}

pub const KEYMAPS:&[(&str,i32,i32)]=&[("Window",0,RGN_TYPE_WINDOW),("Info",SPACE_INFO,RGN_TYPE_WINDOW)];

pub const SPACE_TYPE_CALLBACKS:&[(&str,&str)]=&[("create","info_create"),("free","info_free"),("init","info_init"),("duplicate","info_duplicate"),("operatortypes","info_operatortypes"),("keymap","info_keymap"),("listener","info_main_region_listener"),("blend_write","info_space_blend_write")];

pub fn listener_action(data:i32)->&'static str{
match data{
ND_SPACE_INFO_REPORT=>"update_reports_and_redraw",ND_SPACE_INFO=>"tag_redraw",_=>"ignore"
}

}

pub fn textview_update_rect(height:i32,region_h:i32)->i32{
(height-region_h).max(0)
}

#[cfg(test)] mod tests{
use super::*;
#[test]fn space(){
assert_eq!(OPERATOR_REGISTRATION_ORDER.len(),17);
assert_eq!(default_regions().len(),2);
assert_eq!(listener_action(ND_SPACE_INFO),"tag_redraw");

}

}
