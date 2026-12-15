//! Rust port of `source/blender/freestyle/intern/system/RenderMonitor.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/RenderMonitor.h";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";
#[derive(Clone,Debug,Default)] pub struct RenderMonitor{pub progress:f64,pub cancelled:bool,pub message:String}
impl RenderMonitor{pub fn set_progress(&mut self,p:f64){self.progress=p.clamp(0.0,1.0);}
 pub fn cancel(&mut self){self.cancelled=true;} pub fn is_cancelled(&self)->bool{self.cancelled}
 pub fn reset(&mut self){*self=Self::default();}}
#[cfg(test)] mod tests{use super::*;#[test] fn rm(){let mut m=RenderMonitor::default();m.set_progress(2.0);assert_eq!(m.progress,1.0);}}
