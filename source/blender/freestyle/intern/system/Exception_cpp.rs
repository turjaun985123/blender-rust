//! Rust port of `source/blender/freestyle/intern/system/Exception.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/Exception.cpp";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";
use std::sync::atomic::{AtomicI32,Ordering};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ExceptionType{NoException=0,Undefined=1}
static STATE:AtomicI32=AtomicI32::new(0);
pub struct Exception;
impl Exception{pub fn get_exception()->i32{STATE.swap(0,Ordering::Relaxed)}
 pub fn raise_exception(e:ExceptionType)->i32{STATE.store(e as i32,Ordering::Relaxed);e as i32}
 pub fn reset(){STATE.store(0,Ordering::Relaxed);}}
#[cfg(test)] mod tests{use super::*;#[test] fn e(){Exception::raise_exception(ExceptionType::Undefined);assert_eq!(Exception::get_exception(),1);assert_eq!(Exception::get_exception(),0);}}
