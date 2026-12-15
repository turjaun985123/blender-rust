//! Operator execution contexts (invoke vs exec, region variants).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.ops.2.py";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: bpy.ops execution context handling (context table and call over stand-ins)";
pub const EXECUTION_CONTEXTS:[&str;12]=["INVOKE_DEFAULT","INVOKE_REGION_WIN",
    "INVOKE_REGION_CHANNELS","INVOKE_REGION_PREVIEW","INVOKE_AREA","INVOKE_SCREEN",
    "EXEC_DEFAULT","EXEC_REGION_WIN","EXEC_REGION_CHANNELS","EXEC_REGION_PREVIEW",
    "EXEC_AREA","EXEC_SCREEN"];
pub fn calls_invoke(ctx:&str)->bool{ ctx.starts_with("INVOKE") }
pub fn is_valid(ctx:&str)->bool{ EXECUTION_CONTEXTS.contains(&ctx) }
pub const EXAMPLE_CALL:(&str,&str)=("object.collection_instance_add","INVOKE_DEFAULT");
#[cfg(test)] mod tests{ use super::*;
    #[test] fn contexts(){ assert!(is_valid(EXAMPLE_CALL.1));
        assert!(calls_invoke("INVOKE_DEFAULT")); assert!(!calls_invoke("EXEC_DEFAULT")); } }
