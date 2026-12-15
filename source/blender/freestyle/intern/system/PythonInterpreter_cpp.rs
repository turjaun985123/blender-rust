//! Rust port of `source/blender/freestyle/intern/system/PythonInterpreter.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/PythonInterpreter.cpp";
pub const ORIGINAL_LINES: u32 = 10;
pub const STATUS: &str = "written-partial: Python execution via closure/Err";
#[derive(Default,Debug)] pub struct PythonInterpreter{pub initialized:bool,pub last_script:String}
impl PythonInterpreter{pub fn new()->Self{Self{initialized:true,last_script:String::new()}}
 pub fn interpret<F:FnMut(&str)->Result<(),String>>(&mut self,script:&str,mut f:F)->Result<(),String>{self.last_script=script.into();f(script)}
 pub fn interpret_unsupported(&mut self,_:&str)->Result<(),String>{Err("Python interpreter not embedded in Rust port".into())}
 pub fn reset(&mut self){self.last_script.clear();}}
