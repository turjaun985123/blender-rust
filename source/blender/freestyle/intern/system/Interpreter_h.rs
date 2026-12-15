//! Rust port of `source/blender/freestyle/intern/system/Interpreter.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/Interpreter.h";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: script execution via closure/Err";
pub trait Interpreter{fn interpret(&mut self,script:&str)->Result<(),String>;fn reset(&mut self){}}
pub struct ClosureInterpreter<F:FnMut(&str)->Result<(),String>>(pub F);
impl<F:FnMut(&str)->Result<(),String>> Interpreter for ClosureInterpreter<F>{fn interpret(&mut self,s:&str)->Result<(),String>{(self.0)(s)}}
