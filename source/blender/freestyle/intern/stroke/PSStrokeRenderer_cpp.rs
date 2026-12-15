//! Rust port of `source/blender/freestyle/intern/stroke/PSStrokeRenderer.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/PSStrokeRenderer.cpp";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written-partial: PostScript file output returned as String instead of FILE*";
#[derive(Clone,Debug)] pub struct PsStrokeRenderer{pub output:String,pub line_width:f32}
impl Default for PsStrokeRenderer{fn default()->Self{Self{output:String::new(),line_width:1.0}}}
impl PsStrokeRenderer{pub fn render_stroke(&mut self,pts:&[[f64;2]]){self.output.push_str(&format!("{} setlinewidth\nnewpath\n",self.line_width));for (i,p) in pts.iter().enumerate(){self.output.push_str(&format!("{} {} {}\n",p[0],p[1],if i==0{"moveto"}else{"lineto"}));}self.output.push_str("stroke\n");}}
#[cfg(test)] mod tests{use super::*;#[test] fn ps(){let mut r=PsStrokeRenderer::default();r.render_stroke(&[[0.0,0.0],[1.0,1.0]]);assert!(r.output.contains("moveto"));}}

impl PsStrokeRenderer{pub fn header(&self)->String{"%!PS-Adobe-3.0\n".into()}pub fn footer(&self)->&str{"showpage\n"}pub fn document(&self)->String{format!("{}{}{}",self.header(),self.output,self.footer())}}
