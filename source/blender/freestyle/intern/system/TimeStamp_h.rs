//! Rust port of `source/blender/freestyle/intern/system/TimeStamp.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/TimeStamp.h";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written";
use std::sync::atomic::{AtomicU32,Ordering};
static INSTANCE:AtomicU32=AtomicU32::new(1);
#[derive(Clone,Copy,Debug)] pub struct TimeStamp{value:u32}
impl Default for TimeStamp{fn default()->Self{Self{value:1}}}
impl TimeStamp{pub fn instance_value()->u32{INSTANCE.load(Ordering::Relaxed)}
 pub fn increment_instance(){INSTANCE.fetch_add(1,Ordering::Relaxed);}
 pub fn reset_instance(){INSTANCE.store(1,Ordering::Relaxed);}
 pub fn get(&self)->u32{self.value} pub fn increment(&mut self){self.value+=1;} pub fn reset(&mut self){self.value=1;}}
