//! Undoable operator call via second positional argument.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.ops.4.py";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written-partial: bpy.ops undo stack handling (call spec over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct OpCall{ pub idname:&'static str,
    pub execution_context:&'static str, pub undo:bool }
pub const EXAMPLE:OpCall=OpCall{idname:"mesh.primitive_cube_add",
    execution_context:"EXEC_DEFAULT",undo:true};
pub fn pushed_to_undo(call:&OpCall,nested:bool)->bool{
    // Default false for scripts; nested calls: outer call suppresses undo.
    call.undo && !nested }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn undo_rules(){ assert!(pushed_to_undo(&EXAMPLE,false));
        assert!(!pushed_to_undo(&EXAMPLE,true)); } }
