// Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_compute.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_compute.hh";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)]
pub enum Action{CheckResources(&'static str),DispatchCompute{groups:[i32;3]}}
#[derive(Clone,Debug,Default)]
pub struct GlCompute{pub actions:Vec<Action>}
impl GlCompute{
    pub fn new()->Self{Self::default()}
    pub fn dispatch(&mut self,group_x_len:i32,group_y_len:i32,group_z_len:i32){
        self.actions.push(Action::CheckResources("Compute"));
        if group_x_len==0||group_y_len==0||group_z_len==0{return;}
        self.actions.push(Action::DispatchCompute{groups:[group_x_len,group_y_len,group_z_len]});}
}
#[cfg(test)]mod tests{use super::*;#[test]fn zero_dimension_skips(){let mut c=GlCompute::new();c.dispatch(1,0,1);assert_eq!(c.actions.len(),1);c.dispatch(2,3,4);assert_eq!(c.actions.len(),3);}}
