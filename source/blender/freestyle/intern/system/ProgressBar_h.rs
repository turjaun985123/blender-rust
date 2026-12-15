//! Rust port of `source/blender/freestyle/intern/system/ProgressBar.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/ProgressBar.h";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written";
#[derive(Clone,Debug,Default)] pub struct ProgressBar{pub total:usize,pub done:usize,pub label:String}
impl ProgressBar{pub fn new(total:usize,label:&str)->Self{Self{total,done:0,label:label.into()}}
 pub fn increment(&mut self){self.done=(self.done+1).min(self.total);}
 pub fn set(&mut self,done:usize){self.done=done.min(self.total);}
 pub fn fraction(&self)->f64{if self.total==0{1.0}else{self.done as f64/self.total as f64}}
 pub fn render(&self,width:usize)->String{let filled=(self.fraction()*width as f64) as usize;format!("[{}{}] {:.0}%","#".repeat(filled),"-".repeat(width-filled),self.fraction()*100.0)}}
#[cfg(test)] mod tests{use super::*;#[test] fn pb(){let mut p=ProgressBar::new(4,"x");p.increment();assert_eq!(p.fraction(),0.25);}}
