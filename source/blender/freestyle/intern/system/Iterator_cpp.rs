//! Rust port of `source/blender/freestyle/intern/system/Iterator.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/Iterator.cpp";
pub const ORIGINAL_LINES: u32 = 9;
pub const STATUS: &str = "written";
#[derive(Clone,Debug)] pub struct FreestyleIterator<T:Clone>{items:Vec<T>,index:usize}
impl<T:Clone> FreestyleIterator<T>{pub fn new(items:Vec<T>)->Self{Self{items,index:0}}pub fn is_end(&self)->bool{self.index>=self.items.len()}pub fn increment(&mut self){self.index+=1;}pub fn get(&self)->Option<&T>{self.items.get(self.index)}}
impl<T:Clone> Iterator for FreestyleIterator<T>{type Item=T;fn next(&mut self)->Option<T>{let r=self.items.get(self.index).cloned();if r.is_some(){self.index+=1;}r}}
