//! Rust port of `source/blender/freestyle/intern/stroke/StrokeLayer.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/StrokeLayer.cpp";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";
#[derive(Clone,Debug,Default)] pub struct StrokeLayer{pub strokes:Vec<usize>,pub visible:bool,pub name:String}
impl StrokeLayer{pub fn new(name:&str)->Self{Self{strokes:vec![],visible:true,name:name.into()}}
 pub fn add_stroke(&mut self,id:usize){self.strokes.push(id);}
 pub fn remove_all(&mut self){self.strokes.clear();}
 pub fn len(&self)->usize{self.strokes.len()} pub fn is_empty(&self)->bool{self.strokes.is_empty()}
 pub fn render<R:FnMut(usize)>(&self,mut r:R){if self.visible{for s in &self.strokes{r(*s);}}}}
#[cfg(test)] mod tests{use super::*;#[test] fn l(){let mut l=StrokeLayer::new("a");l.add_stroke(1);assert_eq!(l.len(),1);}}
