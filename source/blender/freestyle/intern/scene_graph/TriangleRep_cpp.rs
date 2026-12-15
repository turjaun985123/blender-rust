//! Freestyle scene graph: TriangleRep implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/TriangleRep.cpp";
pub const ORIGINAL_LINES: u32 = 54;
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub enum TriangleStyle{#[default]Fill,Lines}
#[derive(Clone, Debug, PartialEq)] pub struct TriangleRep{pub style:TriangleStyle,pub vertices:[Vec3r;3],pub colors:[[f32;4];3],pub bbox:BBox,pub id:u64}
impl Default for TriangleRep{fn default()->Self{Self{style:TriangleStyle::Fill,vertices:[[0.0;3];3],colors:[[0.0;4];3],bbox:BBox::default(),id:0}}}
impl TriangleRep{pub fn new(v0:Vec3r,v1:Vec3r,v2:Vec3r)->Self{let mut s=Self{vertices:[v0,v1,v2],..Default::default()};s.compute_bbox();s}
 pub fn style(&self)->TriangleStyle{self.style} pub fn set_style(&mut self,s:TriangleStyle){self.style=s;}
 pub fn set_vertex(&mut self,i:usize,v:Vec3r){self.vertices[i]=v;} pub fn vertex(&self,i:usize)->Vec3r{self.vertices[i]}
 pub fn set_color(&mut self,i:usize,c:[f32;4]){self.colors[i]=c;} pub fn color(&self,i:usize)->[f32;4]{self.colors[i]}
 pub fn compute_bbox(&mut self){self.bbox=bbox_of(&self.vertices);}
 pub fn area(&self)->f64{let a=self.vertices[0];let b=self.vertices[1];let c=self.vertices[2];let u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];let v=[c[0]-a[0],c[1]-a[1],c[2]-a[2]];let cr=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];0.5*(cr[0]*cr[0]+cr[1]*cr[1]+cr[2]*cr[2]).sqrt()}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("TriangleRep");}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut t=TriangleRep::new([-1.0,2.0,0.0],[3.0,-4.0,5.0],[0.0;3]); t.compute_bbox(); assert_eq!(t.bbox.min,[-1.0,-4.0,0.0]); assert_eq!(t.bbox.max,[3.0,2.0,5.0]); }
}
