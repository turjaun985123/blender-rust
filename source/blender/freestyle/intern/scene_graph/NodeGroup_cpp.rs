//! Freestyle scene graph: NodeGroup implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/NodeGroup.cpp";
pub const ORIGINAL_LINES: u32 = 111;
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

#[derive(Clone, Debug, Default, PartialEq)] pub struct Node{pub name:String,pub bbox:BBox}
impl Node{pub fn new(name:&str,bbox:BBox)->Self{Self{name:name.to_string(),bbox}} pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("Node");}}
#[derive(Clone, Debug, Default, PartialEq)] pub struct NodeGroup{pub children:Vec<Node>,pub bbox:BBox}
impl NodeGroup{
 pub fn new()->Self{Self::default()}
 pub fn add_child(&mut self,child:Node){self.children.push(child); self.update_bbox();}
 pub fn number_of_children(&self)->usize{self.children.len()}
 pub fn destroy(&mut self)->i32{let n=self.children.len() as i32; self.children.clear(); self.bbox=BBox::default(); n}
 pub fn detach_children(&mut self)->Vec<Node>{let c=std::mem::take(&mut self.children); self.bbox=BBox::default(); c}
 pub fn detach_child(&mut self,index:usize)->Option<Node>{if index<self.children.len(){let c=self.children.remove(index); self.update_bbox(); Some(c)}else{None}}
 pub fn retrieve_children(&self)->Vec<Node>{self.children.clone()}
 pub fn update_bbox(&mut self)->BBox{let mut b=BBox::default(); for c in &self.children{b.add_box(&c.bbox);} self.bbox=b; b}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("NodeGroupBefore"); for c in &self.children{c.accept(v);} v.visit("NodeGroupAfter");}
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut g=NodeGroup::new(); g.add_child(Node::new("a",BBox::new([0.0;3],[2.0;3]))); g.add_child(Node::new("b",BBox::new([-1.0;3],[1.0;3]))); assert_eq!(g.update_bbox().min,[-1.0;3]); assert!(g.detach_child(0).is_some()); assert_eq!(g.destroy(),1); }
}
