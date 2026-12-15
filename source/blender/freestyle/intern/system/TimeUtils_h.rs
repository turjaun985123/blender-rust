//! Rust port of `source/blender/freestyle/intern/system/TimeUtils.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/TimeUtils.h";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";
use std::time::Instant;
#[derive(Debug)] pub struct Chronometer{start:Option<Instant>,elapsed:f64}
impl Default for Chronometer{fn default()->Self{Self{start:None,elapsed:0.0}}}
impl Chronometer{pub fn start(&mut self){self.start=Some(Instant::now());}
 pub fn stop(&mut self)->f64{if let Some(s)=self.start.take(){self.elapsed+=s.elapsed().as_secs_f64();}self.elapsed}
 pub fn elapsed(&self)->f64{self.elapsed+self.start.map(|s|s.elapsed().as_secs_f64()).unwrap_or(0.0)}
 pub fn reset(&mut self){self.start=None;self.elapsed=0.0;}}
#[cfg(test)] mod tests{use super::*;#[test] fn chrono(){let mut c=Chronometer::default();c.start();assert!(c.stop()>=0.0);}}
