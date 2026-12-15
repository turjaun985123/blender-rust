//! Rust port of `source/blender/freestyle/intern/stroke/StyleModule.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/StyleModule.h";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str = "written-partial: Python execution via closure/Err";
#[derive(Clone,Debug,Default)] pub struct StyleModule{pub name:String,pub path:String,pub visible:bool,pub shaders:Vec<usize>}
impl StyleModule{pub fn new(name:&str,path:&str)->Self{Self{name:name.into(),path:path.into(),visible:true,shaders:vec![]}}
 pub fn execute<F:FnMut(&Self)->Result<(),String>>(&self,mut f:F)->Result<(),String>{if self.visible{f(self)}else{Ok(())}}}
#[cfg(test)] mod tests{use super::*;#[test] fn sm(){assert!(StyleModule::new("a","a.py").execute(|_|Ok(())).is_ok());}}
