//! Rust port of `source/blender/freestyle/intern/stroke/TextStrokeRenderer.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/TextStrokeRenderer.cpp";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written-partial: file output returned as String";
#[derive(Default,Debug)] pub struct TextStrokeRenderer{pub output:String}
impl TextStrokeRenderer{pub fn render_stroke(&mut self,pts:&[[f64;2]]){for p in pts{self.output.push_str(&format!("{} {}\n",p[0],p[1]));}self.output.push_str("---\n");}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut r=TextStrokeRenderer::default();r.render_stroke(&[[1.0,2.0]]);assert!(r.output.contains("1"));}}
