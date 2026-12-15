//! Maximize 3D view in every window via temp_override.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.ops.3.py";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written-partial: bpy window/area context override and screen operator (search logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Area{ pub area_type:String }
#[derive(Clone,Debug,PartialEq)] pub struct Window{ pub areas:Vec<Area> }
pub fn first_view3d(window:&Window)->Option<usize>{
    window.areas.iter().position(|a|a.area_type=="VIEW_3D") }
pub fn maximize_calls(windows:&[Window])->Vec<(usize,usize,&'static str)>{
    windows.iter().enumerate().filter_map(|(wi,w)|
        first_view3d(w).map(|ai|(wi,ai,"screen.screen_full_area"))).collect() }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn one_per_window(){ let ws=vec![
        Window{areas:vec![Area{area_type:"VIEW_3D".into()},Area{area_type:"VIEW_3D".into()}]},
        Window{areas:vec![Area{area_type:"IMAGE_EDITOR".into()}]}];
        assert_eq!(maximize_calls(&ws).len(),1); } }
