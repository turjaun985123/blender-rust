//! Freestyle scene graph: OrientedLineRep implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/OrientedLineRep.cpp";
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinesStyle { #[default] Lines, LineStrip, LineLoop }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineRep { pub vertices: Vec<Vec3r>, pub colors: Vec<[f32;4]>, pub style: LinesStyle, pub width: f32, pub bbox: BBox, pub id: u64, pub name: String }
impl LineRep {
    pub fn new()->Self{Self::default()}
    pub fn from_pair(v1:Vec3r,v2:Vec3r)->Self{let mut s=Self{vertices:vec![v1,v2],..Default::default()};s.compute_bbox();s}
    pub fn from_vertices(vertices:Vec<Vec3r>)->Self{let mut s=Self{vertices,..Default::default()};s.compute_bbox();s}
    pub fn style(&self)->LinesStyle{self.style} pub fn set_style(&mut self,s:LinesStyle){self.style=s;}
    pub fn width(&self)->f32{self.width} pub fn set_width(&mut self,w:f32){self.width=w;}
    pub fn compute_bbox(&mut self){self.bbox=bbox_of(&self.vertices);}
    pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("LineRep");}
    pub fn segments(&self)->Vec<(Vec3r,Vec3r)>{ match self.style{
        LinesStyle::Lines=>self.vertices.chunks_exact(2).map(|c|(c[0],c[1])).collect(),
        LinesStyle::LineStrip=>self.vertices.windows(2).map(|c|(c[0],c[1])).collect(),
        LinesStyle::LineLoop=>{let mut s:Vec<_>=self.vertices.windows(2).map(|c|(c[0],c[1])).collect(); if self.vertices.len()>2{s.push((*self.vertices.last().unwrap(),self.vertices[0]));} s}
    }}
    pub fn length(&self)->f64{self.segments().iter().map(|(a,b)|((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()).sum()}
}

#[derive(Clone, Debug, Default, PartialEq)] pub struct OrientedLineRep{pub base:LineRep}
impl OrientedLineRep{pub fn new()->Self{Self::default()} pub fn from_pair(v1:Vec3r,v2:Vec3r)->Self{Self{base:LineRep::from_pair(v1,v2)}}
 pub fn from_vertices(vertices:Vec<Vec3r>)->Self{Self{base:LineRep::from_vertices(vertices)}}
 pub fn direction(&self)->Option<Vec3r>{let v=&self.base.vertices; if v.len()<2{None}else{let d=[v[v.len()-1][0]-v[0][0],v[v.len()-1][1]-v[0][1],v[v.len()-1][2]-v[0][2]];let l=(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt(); if l==0.0{None}else{Some([d[0]/l,d[1]/l,d[2]/l])}}}}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("OrientedLineRep");}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let o=OrientedLineRep::new(); let mut v=RecordingVisitor::default(); o.accept(&mut v); assert_eq!(v.visited,vec!["OrientedLineRep"]); }
}
