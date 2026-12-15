//! Rust port of `source/blender/freestyle/intern/stroke/Module.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/Module.h";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial: Python style-module execution via closure/Err";
#[derive(Clone,Debug,Default)] pub struct Module{pub name:String,pub path:String,pub visible:bool}
impl Module{pub fn new(name:&str,path:&str)->Self{Self{name:name.into(),path:path.into(),visible:true}}
 pub fn execute<F:FnMut(&Self)->Result<(),String>>(&self,mut f:F)->Result<(),String>{f(self)}}
pub trait StyleModuleTrait{fn name(&self)->&str;fn execute(&mut self)->Result<(),String>;}
#[cfg(test)] mod tests{use super::*;#[test] fn m(){assert!(Module::new("a","a.py").execute(|_|Ok(())).is_ok());}}
