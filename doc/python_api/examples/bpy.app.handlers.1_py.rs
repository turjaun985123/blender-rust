//! Persistent load handler surviving file loads.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.app.handlers.1.py";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written-partial: bpy persistent decorator and handlers.load_post (handler logic over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Handler{ pub name:&'static str,
    pub list:&'static str, pub persistent:bool }
pub const LOAD_HANDLER:Handler=Handler{name:"load_handler",list:"load_post",persistent:true};
pub fn load_handler(filepath:&str)->String{ format!("Load Handler: {filepath}") }
pub fn survives_file_load(h:&Handler)->bool{ h.persistent }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn persistent(){ assert!(survives_file_load(&LOAD_HANDLER));
        assert_eq!(load_handler("/tmp/a.blend"),"Load Handler: /tmp/a.blend"); } }
