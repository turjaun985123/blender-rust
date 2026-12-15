//! Run a function in 5 seconds.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.app.timers.1.py";
pub const ORIGINAL_LINES: u32 = 12;
pub const STATUS: &str = "written-partial: bpy.app.timers.register (timer spec over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Timer{ pub name:&'static str, pub first_interval:f64 }
pub const TIMER:Timer=Timer{name:"in_5_seconds",first_interval:5.0};
pub fn in_5_seconds()->&'static str{ "Hello World" }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn timer(){ assert_eq!(TIMER.first_interval,5.0); assert_eq!(in_5_seconds(),"Hello World"); } }
