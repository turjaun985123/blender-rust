//! user_clear misuse example (what not to do).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.ID.user_clear.1.py";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written-partial: bpy ID.user_clear and data removal (documented hazard as data; not executed)";
pub const OBJECT_NAME:&str="Cube";
pub const WARNING:&str="advanced use only; misuse can crash Blender";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Step{ pub action:&'static str, pub effect:&'static str }
pub const STEPS:[Step;2]=[
    Step{action:"obj.user_clear()",effect:"removal no longer raises"},
    Step{action:"data.objects.remove(obj)",effect:"no exception, crash on redraw"}];
pub fn removal_blocked(users:u32,user_cleared:bool)->bool{ users>0 && !user_cleared }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn hazard_model(){ assert!(removal_blocked(1,false));
        assert!(!removal_blocked(1,true)); assert_eq!(STEPS.len(),2); } }
