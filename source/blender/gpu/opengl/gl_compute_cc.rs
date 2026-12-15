//! Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_compute.cc` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_compute.cc";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)]
pub enum Action{CheckResources(&'static str),GlDispatchCompute{groups:[i32;3]}}
/// Stateless dispatch mirroring the upstream free-standing entry point:
/// resource check first, then a zero dimension in any axis skips the
/// dispatch entirely (some drivers report an error otherwise).
pub fn dispatch(group_x_len:i32,group_y_len:i32,group_z_len:i32,actions:&mut Vec<Action>){
    actions.push(Action::CheckResources("Compute"));
    if group_x_len==0||group_y_len==0||group_z_len==0{return;}
    actions.push(Action::GlDispatchCompute{groups:[group_x_len,group_y_len,group_z_len]});
}
#[derive(Clone,Debug,Default)]
pub struct GlCompute{pub actions:Vec<Action>}
impl GlCompute{pub fn dispatch(&mut self,x:i32,y:i32,z:i32){dispatch(x,y,z,&mut self.actions);}}
#[cfg(test)]mod tests{use super::*;#[test]fn dispatch_records(){let mut a=vec![];dispatch(1,2,3,&mut a);assert_eq!(a.len(),2);dispatch(0,2,3,&mut a);assert_eq!(a.len(),3);}}
