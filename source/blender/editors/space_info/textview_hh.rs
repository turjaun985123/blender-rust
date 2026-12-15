//! Rust equivalent of `source/blender/editors/space_info/textview.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_info/textview.hh";

pub const ORIGINAL_LINES: u32 = 92;

pub const STATUS: &str = "written";

pub const TVC_TAB_COLUMNS: i32 = 4;

pub const TVC_LINE_FG: u32 = 1<<0;
pub const TVC_LINE_BG: u32 = 1<<1;
pub const TVC_LINE_ICON: u32 = 1<<2;

pub const TVC_LINE_ICON_FG: u32 = 1<<3;
pub const TVC_LINE_ICON_BG: u32 = 1<<4;

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct RctI{
pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32
}

impl RctI{
pub fn width(&self)->i32{
self.xmax-self.xmin
}
pub fn height(&self)->i32{
self.ymax-self.ymin
}

}

#[derive(Clone,Debug,PartialEq)] pub struct TextViewContext{
pub line_height:i32,pub sel_start:i32,pub sel_end:i32,pub row_vpadding:i32,pub draw_rect:RctI,pub draw_rect_outer:RctI,pub scroll_ymin:i32,pub scroll_ymax:i32,pub iter_index:i32,pub iter_char_begin:i32,pub iter_char_end:i32,pub iter_tmp:i32
}

impl Default for TextViewContext{
fn default()->Self{
Self{
line_height:0,sel_start:-1,sel_end:-1,row_vpadding:0,draw_rect:RctI::default(),draw_rect_outer:RctI::default(),scroll_ymin:0,scroll_ymax:0,iter_index:0,iter_char_begin:0,iter_char_end:0,iter_tmp:0
}

}

}

pub trait TextViewSource{
fn begin(&mut self)->i32;
fn end(&mut self);
fn step(&mut self)->bool;
fn line_get(&self)->(&str,usize);
fn line_data(&self)->u32;

}

#[cfg(test)] mod tests{
use super::*;
#[test]fn flags(){
assert_eq!(TVC_TAB_COLUMNS,4);
assert_eq!(TVC_LINE_ICON_BG,16);
assert_eq!(RctI{
xmin:0,xmax:10,ymin:0,ymax:5
}
.width(),10);

}

}
