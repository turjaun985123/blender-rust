//! Rust port of `source/blender/freestyle/intern/stroke/StrokeShader.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/StrokeShader.cpp";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";
#[derive(Clone,Debug,Default)] pub struct StrokeVertexData{pub color:[f32;3],pub alpha:f32,pub thickness:[f32;2],pub u:f32}
pub trait StrokeShader{fn shade(&mut self,vertices:&mut [StrokeVertexData])->Result<(),String>;}
pub struct ClosureShader<F:FnMut(&mut [StrokeVertexData])->Result<(),String>>(pub F);
impl<F:FnMut(&mut [StrokeVertexData])->Result<(),String>> StrokeShader for ClosureShader<F>{fn shade(&mut self,v:&mut [StrokeVertexData])->Result<(),String>{(self.0)(v)}}
pub struct ConstantColorShader(pub [f32;3]); impl StrokeShader for ConstantColorShader{fn shade(&mut self,v:&mut [StrokeVertexData])->Result<(),String>{for x in v{x.color=self.0;}Ok(())}}
#[cfg(test)] mod tests{use super::*;#[test] fn s(){let mut v=vec![StrokeVertexData::default()];ConstantColorShader([1.0,0.0,0.0]).shade(&mut v).unwrap();assert_eq!(v[0].color[0],1.0);}}
