//! Freestyle scene graph: Node header.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/Node.h";
pub const ORIGINAL_LINES: u32 = 96;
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

#[derive(Clone, Debug, Default, PartialEq)] pub struct Node{pub name:String,bbox:BBox}
impl Node{pub fn new()->Self{Self::default()} pub fn bbox(&self)->BBox{self.bbox} pub fn set_bbox(&mut self,b:BBox){self.bbox=b;}
 pub fn add_bbox(&mut self,b:&BBox){self.bbox.add_box(b);} pub fn update_bbox(&mut self)->BBox{self.bbox}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("Node");}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut n=Node::new(); n.add_bbox(&BBox::new([0.0;3],[1.0;3])); n.add_bbox(&BBox::new([-2.0;3],[0.5;3])); assert_eq!(n.update_bbox().min,[-2.0;3]); }
}
