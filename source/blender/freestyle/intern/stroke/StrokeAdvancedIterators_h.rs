//! Rust port of `source/blender/freestyle/intern/stroke/StrokeAdvancedIterators.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/StrokeAdvancedIterators.h";
pub const ORIGINAL_LINES: u32 = 164;
pub const STATUS: &str = "written-partial: sampling iterator materialises sampled vertices";
#[derive(Clone,Debug)] pub struct VertexIterator<T:Clone>{items:Vec<T>,index:usize,step:f32}
impl<T:Clone> VertexIterator<T>{pub fn new(items:Vec<T>,step:f32)->Self{Self{items,index:0,step}}
 pub fn is_begin(&self)->bool{self.index==0} pub fn is_end(&self)->bool{self.index>=self.items.len()}
 pub fn increment(&mut self){self.index+=1;} pub fn decrement(&mut self){self.index=self.index.saturating_sub(1);}
 pub fn get(&self)->Option<&T>{self.items.get(self.index)} pub fn step(&self)->f32{self.step}}
impl<T:Clone> Iterator for VertexIterator<T>{type Item=T;fn next(&mut self)->Option<T>{let r=self.items.get(self.index).cloned();if r.is_some(){self.index+=1;}r}}
impl<T:Clone> DoubleEndedIterator for VertexIterator<T>{fn next_back(&mut self)->Option<T>{if self.index<self.items.len(){self.items.pop()}else{None}}}
pub type StrokeVertexIterator<T>=VertexIterator<T>;#[cfg(test)] mod tests{use super::*;#[test] fn it(){assert_eq!(VertexIterator::new(vec![1,2],0.0).count(),2);}}
