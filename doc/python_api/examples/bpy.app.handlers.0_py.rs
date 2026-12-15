//! Basic frame-change handler.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.app.handlers.0.py";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written-partial: bpy.app.handlers registration (handler logic over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Scene{ pub frame_current:i32 }
pub fn my_handler(scene:&Scene)->String{ format!("Frame Change {}",scene.frame_current) }
pub const HANDLER_LIST:&str="frame_change_pre";
pub fn registration()->Vec<&'static str>{ vec!["frame_change_pre.append(my_handler)"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn handler(){ assert_eq!(my_handler(&Scene{frame_current:7}),"Frame Change 7"); } }
