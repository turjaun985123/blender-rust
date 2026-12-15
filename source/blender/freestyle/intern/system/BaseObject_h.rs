//! Rust port of `source/blender/freestyle/intern/system/BaseObject.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/BaseObject.h";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";
use std::sync::atomic::{AtomicU64,Ordering};
static NEXT_ID:AtomicU64=AtomicU64::new(1);
#[derive(Clone,Debug)] pub struct BaseObject{pub id:u64,pub name:String}
impl BaseObject{pub fn new(name:&str)->Self{Self{id:NEXT_ID.fetch_add(1,Ordering::Relaxed),name:name.into()}}}
impl Default for BaseObject{fn default()->Self{Self::new("")}}
