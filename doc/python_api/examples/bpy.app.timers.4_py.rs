//! Timer callbacks with bound parameters (partial).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.app.timers.4.py";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written-partial: bpy.app.timers.register and functools.partial (bound-arg timers over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BoundTimer{ pub message:&'static str, pub first_interval:f64 }
pub const TIMERS:[BoundTimer;2]=[BoundTimer{message:"Hello",first_interval:2.0},
    BoundTimer{message:"World",first_interval:3.0}];
pub fn print_message(message:&str)->String{ format!("Message: {message}") }
pub fn fire_order()->Vec<String>{ let mut t=TIMERS.to_vec();
    t.sort_by(|a,b|a.first_interval.partial_cmp(&b.first_interval).unwrap());
    t.iter().map(|x|print_message(x.message)).collect() }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn order(){ assert_eq!(fire_order(),
        vec!["Message: Hello".to_string(),"Message: World".to_string()]); } }
