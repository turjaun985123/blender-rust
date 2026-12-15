//! Cycles node tree visible only with Cycles engine.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.NodeTree.0.py";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: bpy NodeTree registration (poll logic over stand-ins)";
pub const BL_LABEL:&str="Cycles Node Tree"; pub const BL_ICON:&str="NONE";
pub fn poll(render_engine:&str)->bool{ render_engine=="CYCLES" }
pub fn registration()->Vec<&'static str>{ vec!["register_class(CyclesNodeTree)"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn poll_engine(){ assert!(poll("CYCLES")); assert!(!poll("BLENDER_EEVEE")); } }
