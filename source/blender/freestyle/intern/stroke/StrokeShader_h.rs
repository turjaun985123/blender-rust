//! Rust port of `source/blender/freestyle/intern/stroke/StrokeShader.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/StrokeShader.h";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written-partial: Python shader callback as closure/Err";
#[derive(Clone,Debug,Default)] pub struct StrokeVertexData{pub color:[f32;3],pub alpha:f32,pub thickness:[f32;2],pub u:f32}
pub trait StrokeShader{fn shade(&mut self,vertices:&mut [StrokeVertexData])->Result<(),String>;}
pub struct ClosureShader<F:FnMut(&mut [StrokeVertexData])->Result<(),String>>(pub F);
impl<F:FnMut(&mut [StrokeVertexData])->Result<(),String>> StrokeShader for ClosureShader<F>{fn shade(&mut self,v:&mut [StrokeVertexData])->Result<(),String>{(self.0)(v)}}
pub struct ConstantColorShader(pub [f32;3]); impl StrokeShader for ConstantColorShader{fn shade(&mut self,v:&mut [StrokeVertexData])->Result<(),String>{for x in v{x.color=self.0;}Ok(())}}
