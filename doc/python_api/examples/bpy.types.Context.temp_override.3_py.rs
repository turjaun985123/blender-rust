//! Add cube in the other window.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Context.temp_override.3.py";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written-partial: bpy window iteration/temp_override/cube operator (selection logic over stand-ins)";
pub fn other_window(windows:&[&str],active:&str)->Option<String>{
    windows.iter().find(|w|**w!=active).map(|w|w.to_string()) }
pub fn add_cube_steps(windows:&[&str],active:&str)->Vec<String>{
    match other_window(windows,active){
        Some(win)=>vec![format!("temp_override(window={win})"),
            "ops.mesh.primitive_cube_add()".into()],
        None=>vec!["temp_override(window=None)".into(),
            "ops.mesh.primitive_cube_add()".into()] } }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn picks_other(){ assert_eq!(other_window(&["a","b"],"a").unwrap(),"b");
        assert_eq!(other_window(&["a"],"a"),None); } }
