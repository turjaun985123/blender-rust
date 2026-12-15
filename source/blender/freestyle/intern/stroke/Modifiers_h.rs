//! Rust port of `source/blender/freestyle/intern/stroke/Modifiers.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/Modifiers.h";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";
pub trait EdgeModifier<E>{fn apply(&mut self,edge:&mut E);}
pub struct NoopModifier; impl<E> EdgeModifier<E> for NoopModifier{fn apply(&mut self,_:&mut E){}}
pub trait HasTimestamp{fn set_timestamp(&mut self,t:u32);}
#[derive(Clone,Copy,Debug)] pub struct TimestampModifier{pub timestamp:u32}
impl<E:HasTimestamp> EdgeModifier<E> for TimestampModifier{fn apply(&mut self,e:&mut E){e.set_timestamp(self.timestamp);}}
#[cfg(test)] mod tests{use super::*;struct E(u32);impl HasTimestamp for E{fn set_timestamp(&mut self,t:u32){self.0=t;}}#[test] fn ts(){let mut e=E(0);TimestampModifier{timestamp:7}.apply(&mut e);assert_eq!(e.0,7);}}
