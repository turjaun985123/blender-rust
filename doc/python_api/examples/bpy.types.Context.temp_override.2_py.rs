//! Set context after reloading file, add sphere, edit mode.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Context.temp_override.2.py";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written-partial: bpy ops.wm.open_mainfile/temp_override/mesh and mode operators (sequence over stand-ins)";
pub fn steps(filepath:&str)->Vec<String>{ vec![
    format!("ops.wm.open_mainfile(filepath={filepath:?})"),
    "window = window_manager.windows[0]".into(),
    "temp_override(window=window)".into(),
    "ops.mesh.primitive_uv_sphere_add()".into(),
    "ops.object.mode_set(mode=EDIT)".into()] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn sequence(){ assert_eq!(steps("/tmp/a.blend").len(),5); } }
