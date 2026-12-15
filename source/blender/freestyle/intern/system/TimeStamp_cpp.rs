//! Rust port of `source/blender/freestyle/intern/system/TimeStamp.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/TimeStamp.cpp";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";
use std::sync::atomic::{AtomicU32,Ordering};
static INSTANCE:AtomicU32=AtomicU32::new(1);
#[derive(Clone,Copy,Debug)] pub struct TimeStamp{value:u32}
impl Default for TimeStamp{fn default()->Self{Self{value:1}}}
impl TimeStamp{pub fn instance_value()->u32{INSTANCE.load(Ordering::Relaxed)}
 pub fn increment_instance(){INSTANCE.fetch_add(1,Ordering::Relaxed);}
 pub fn reset_instance(){INSTANCE.store(1,Ordering::Relaxed);}
 pub fn get(&self)->u32{self.value} pub fn increment(&mut self){self.value+=1;} pub fn reset(&mut self){self.value=1;}}
#[cfg(test)] mod tests{use super::*;#[test] fn ts(){let mut t=TimeStamp::default();t.increment();assert_eq!(t.get(),2);t.reset();assert_eq!(t.get(),1);}}
