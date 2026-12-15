//! Run a function 10 times every 0.1 seconds.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.app.timers.3.py";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: bpy.app.timers.register (counter logic over stand-ins)";
#[derive(Clone,Debug,Default,PartialEq)] pub struct Counter{ pub value:u32 }
impl Counter{ pub fn run_10_times(&mut self)->Option<f64>{
    self.value+=1; if self.value==10{None}else{Some(0.1)} } }
pub fn run_all()->Vec<u32>{ let mut c=Counter::default(); let mut seen=Vec::new();
    loop{ let next=c.run_10_times(); seen.push(c.value); if next.is_none(){break;} } seen }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn ten_times(){ assert_eq!(run_all(),(1..=10).collect::<Vec<_>>()); } }
