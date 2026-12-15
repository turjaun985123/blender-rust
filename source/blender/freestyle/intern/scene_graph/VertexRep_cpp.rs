//! Freestyle scene graph: VertexRep implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/VertexRep.cpp";
pub const ORIGINAL_LINES: u32 = 20;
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

#[derive(Clone, Debug, PartialEq)] pub struct VertexRep{pub coordinates:Vec3r,pub vid:i32,pub point_size:f32,pub bbox:BBox,pub id:u64}
impl Default for VertexRep{fn default()->Self{Self{coordinates:[0.0;3],vid:0,point_size:0.0,bbox:BBox::default(),id:0}}}
impl VertexRep{pub fn new(x:f64,y:f64,z:f64,id:i32)->Self{let mut s=Self{coordinates:[x,y,z],vid:id,..Default::default()};s.compute_bbox();s}
 pub fn coordinates(&self)->Vec3r{self.coordinates} pub fn set_coordinates(&mut self,c:Vec3r){self.coordinates=c;}
 pub fn vid(&self)->i32{self.vid} pub fn set_vid(&mut self,id:i32){self.vid=id;}
 pub fn point_size(&self)->f32{self.point_size} pub fn set_point_size(&mut self,s:f32){self.point_size=s;}
 pub fn compute_bbox(&mut self){self.bbox=BBox::new(self.coordinates,self.coordinates);}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("Rep");v.visit("VertexRep");}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut v=VertexRep::new(1.0,-2.0,3.0,0); v.compute_bbox(); assert_eq!(v.bbox.min,v.bbox.max); }
}
