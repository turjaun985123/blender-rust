//! Rust equivalent of `source/blender/editors/space_info/info_draw.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_info/info_draw.cc";

pub const ORIGINAL_LINES: u32 = 227;

pub const STATUS: &str = "written-partial: font/GPU text drawing omitted; report line layout, picking and height logic modelled";

pub const RPT_DEBUG: i32 = 1<<0;
pub const RPT_INFO: i32 = 1<<1;
pub const RPT_OPERATOR: i32 = 1<<2;

pub const RPT_PROPERTY: i32 = 1<<3;
pub const RPT_WARNING: i32 = 1<<4;
pub const RPT_ERROR: i32 = 1<<5;

pub const RPT_ERROR_INVALID_INPUT: i32 = 1<<6;
pub const RPT_ERROR_INVALID_CONTEXT: i32 = 1<<7;
pub const RPT_ERROR_OUT_OF_MEMORY: i32 = 1<<8;

pub const RPT_ERROR_ALL: i32 = RPT_ERROR|RPT_ERROR_INVALID_INPUT|RPT_ERROR_INVALID_CONTEXT|RPT_ERROR_OUT_OF_MEMORY;

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
pub kind: i32, pub message: String, pub selected: bool, pub operator_idname: Option<String>
}

impl Report {
pub fn new(kind:i32,message:&str)->Self{
Self{
kind,message:message.to_string(),selected:false,operator_idname:None
}

}

}

pub fn report_mask(rpt_mask: i8) -> i32 {
if rpt_mask==0 {
RPT_INFO|RPT_OPERATOR|RPT_PROPERTY|RPT_WARNING|RPT_ERROR_ALL
}
else {
i32::from(rpt_mask)
}

}

pub fn visible_reports<'a>(reports:&'a [Report],mask:i32)->Vec<&'a Report>{
reports.iter().filter(|r| r.kind & mask != 0).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineStyle {
pub fg: [u8;
4], pub bg: [u8;
4], pub icon: i32
}

pub fn report_line_data(kind: i32) -> LineStyle {

    if kind & RPT_ERROR_ALL != 0 {
LineStyle{
fg:[255,120,120,255],bg:[80,20,20,255],icon:3
}

}

    else if kind & RPT_WARNING != 0 {
LineStyle{
fg:[255,210,120,255],bg:[70,55,15,255],icon:2
}

}

    else if kind & RPT_OPERATOR != 0 {
LineStyle{
fg:[170,220,255,255],bg:[20,35,55,255],icon:1
}

}

    else {
LineStyle{
fg:[220,220,220,255],bg:[35,35,35,255],icon:0
}

}

}

pub fn wrapped_line_count(message:&str,columns:usize)->usize{
if columns==0 {
1
}
else {
message.chars().count().div_ceil(columns).max(1)
}

}

pub fn info_textview_height(reports:&[Report],mask:i32,line_height:i32,columns:usize)->i32{

    visible_reports(reports,mask).iter().map(|r| wrapped_line_count(&r.message,columns) as i32*line_height).sum()

}

pub fn info_text_pick(reports:&[Report],mask:i32,mouse_y:i32,region_height:i32,line_height:i32,columns:usize)->Option<usize>{

    if line_height<=0 {
return None;

}

    let mut y=region_height;

    for (i,r) in reports.iter().enumerate() {
if r.kind & mask==0 {
continue;

}
let h=wrapped_line_count(&r.message,columns) as i32*line_height;
y-=h;
if mouse_y>=y && mouse_y<y+h {
return Some(i);

}

}

    None

}

pub fn draw_rect(region_w:i32,region_h:i32,scrollbar_w:i32)->(i32,i32,i32,i32){
(4,4,(region_w-scrollbar_w-4).max(4),region_h-4)
}

#[cfg(test)] mod tests{
use super::*;
#[test]fn pick_and_height(){
let r=vec![Report::new(RPT_INFO,"hello"),Report::new(RPT_ERROR,"bad")];
assert_eq!(info_textview_height(&r,report_mask(0),10,80),20);
assert_eq!(info_text_pick(&r,report_mask(0),95,100,10,80),Some(0));
assert_eq!(report_line_data(RPT_ERROR).icon,3);

}

}
