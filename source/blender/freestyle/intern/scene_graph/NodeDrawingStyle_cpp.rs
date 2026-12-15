//! Freestyle scene graph: NodeDrawingStyle implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/NodeDrawingStyle.cpp";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";


pub type Vec3r = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBox { pub min: Vec3r, pub max: Vec3r }
impl Default for BBox { fn default() -> Self { Self { min: [f64::INFINITY;3], max: [f64::NEG_INFINITY;3] } } }
impl BBox {
    pub fn new(min: Vec3r, max: Vec3r) -> Self { Self { min, max } }
    pub fn is_empty(&self) -> bool { (0..3).any(|i| self.min[i] > self.max[i]) }
    pub fn add_point(&mut self, p: Vec3r) { for i in 0..3 { self.min[i]=self.min[i].min(p[i]); self.max[i]=self.max[i].max(p[i]); } }
    pub fn add_box(&mut self, o: &BBox) { if !o.is_empty() { self.add_point(o.min); self.add_point(o.max); } }
    pub fn center(&self) -> Vec3r { std::array::from_fn(|i| (self.min[i]+self.max[i])*0.5) }
    pub fn size(&self) -> Vec3r { std::array::from_fn(|i| (self.max[i]-self.min[i]).max(0.0)) }
}
pub fn bbox_of(points: &[Vec3r]) -> BBox { let mut b=BBox::default(); for p in points { b.add_point(*p); } b }

pub trait SceneVisitor { fn visit(&mut self, kind: &str) { let _ = kind; } }
#[derive(Default)] pub struct RecordingVisitor { pub visited: Vec<String> }
impl SceneVisitor for RecordingVisitor { fn visit(&mut self, kind: &str) { self.visited.push(kind.to_string()); } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub enum Style{#[default]Filled,Lines,Points,Invisible}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct DrawingStyle{pub style:Style,pub line_width:f32,pub point_size:f32,pub lighting_enabled:bool}
impl Default for DrawingStyle{fn default()->Self{Self{style:Style::Filled,line_width:2.0,point_size:2.0,lighting_enabled:true}}}
#[derive(Clone, Debug, Default, PartialEq)] pub struct NodeDrawingStyle{pub drawing_style:DrawingStyle,pub bbox:BBox}
impl NodeDrawingStyle{ pub fn new()->Self{Self::default()} pub fn set_style(&mut self,s:Style){self.drawing_style.style=s;} pub fn style(&self)->Style{self.drawing_style.style}
 pub fn set_line_width(&mut self,w:f32){self.drawing_style.line_width=w;} pub fn line_width(&self)->f32{self.drawing_style.line_width}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("NodeDrawingStyle");} }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let n=NodeDrawingStyle::new(); let mut v=RecordingVisitor::default(); n.accept(&mut v); assert_eq!(v.visited,vec!["NodeDrawingStyle"]); }
}
