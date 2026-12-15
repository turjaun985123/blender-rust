//! Run a function every 2 seconds.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.app.timers.2.py";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written-partial: bpy.app.timers.register (repeat-interval logic over stand-ins)";
pub fn every_2_seconds()->(&'static str,f64){ ("Hello World",2.0) }
pub fn run_ticks(n:usize)->Vec<f64>{ (0..n).map(|_|every_2_seconds().1).collect() }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn repeats(){ assert_eq!(run_ticks(3),vec![2.0,2.0,2.0]); } }
