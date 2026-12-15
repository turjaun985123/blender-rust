//! Hello World text drawn in the viewport with blf.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/blf.0.py";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: bpy/blf font loading and draw handler registration (state/draw calls over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct FontInfo{ pub font_id:i32, pub handler:Option<String> }
impl Default for FontInfo{ fn default()->Self{Self{font_id:0,handler:None}} }
pub const FONT_PATH:&str="//Zeyada.ttf";
pub fn init(font_exists:bool,loaded_id:i32)->FontInfo{
    FontInfo{font_id:if font_exists{loaded_id}else{0},
        handler:Some("SpaceView3D.draw_handler_add(draw_callback_px,(None,None),WINDOW,POST_PIXEL)".into())} }
#[derive(Clone,Debug,PartialEq)] pub enum BlfCall{ Position(i32,i32,i32,i32), Size(i32,f64), Draw(i32,String) }
pub fn draw_callback_px(info:&FontInfo)->Vec<BlfCall>{
    vec![BlfCall::Position(info.font_id,2,80,0),BlfCall::Size(info.font_id,50.0),
        BlfCall::Draw(info.font_id,"Hello World".into())] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn init_and_draw(){ assert_eq!(init(false,7).font_id,0);
        assert_eq!(init(true,7).font_id,7);
        assert_eq!(draw_callback_px(&FontInfo::default())[2],
            BlfCall::Draw(0,"Hello World".into())); } }
