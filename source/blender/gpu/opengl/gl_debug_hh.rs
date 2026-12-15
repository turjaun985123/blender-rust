// Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_debug.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_debug.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)]
pub enum Action{RaiseGlError(String),CheckGlError(String),CheckGlResources(String),InitGlCallbacks,ObjectLabel{object_type:u32,object:u32,name:String}}
#[derive(Clone,Debug,Default)]
pub struct GlDebug{pub actions:Vec<Action>,pub callbacks_initialized:bool}
impl GlDebug{
    pub fn new()->Self{Self::default()}
    pub fn raise_gl_error(&mut self,info:&str){self.actions.push(Action::RaiseGlError(info.into()));}
    pub fn check_gl_error(&mut self,info:&str){self.actions.push(Action::CheckGlError(info.into()));}
    pub fn check_gl_resources(&mut self,info:&str){self.actions.push(Action::CheckGlResources(info.into()));}
    /// Needs to be called once per context; repeat calls are ignored.
    pub fn init_gl_callbacks(&mut self){if !self.callbacks_initialized{self.callbacks_initialized=true;self.actions.push(Action::InitGlCallbacks);}}
    pub fn object_label(&mut self,object_type:u32,object:u32,name:&str){self.actions.push(Action::ObjectLabel{object_type,object,name:name.into()});}
}
/// GL_CHECK_RESOURCES(info) macro equivalent.
pub fn gl_check_resources(debug:&mut GlDebug,info:&str){debug.check_gl_resources(info);}
#[cfg(test)]mod tests{use super::*;#[test]fn callbacks_once(){let mut d=GlDebug::new();d.init_gl_callbacks();d.init_gl_callbacks();assert_eq!(d.actions.len(),1);gl_check_resources(&mut d,"Compute");assert_eq!(d.actions.len(),2);}}
