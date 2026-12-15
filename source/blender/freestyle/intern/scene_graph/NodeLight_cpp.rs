//! Freestyle scene graph: NodeLight implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/NodeLight.cpp";
pub const ORIGINAL_LINES: u32 = 65;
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

use std::sync::atomic::{AtomicI32,Ordering};
static NUMBER_OF_LIGHTS: AtomicI32 = AtomicI32::new(0);
pub const MAX_LIGHT_NUMBER: i32 = 7;
#[derive(Clone, Debug, PartialEq)] pub struct NodeLight{pub ambient:[f32;4],pub diffuse:[f32;4],pub specular:[f32;4],pub position:[f32;4],pub on:bool,number:i32,pub bbox:BBox}
fn next_number()->i32{let n=NUMBER_OF_LIGHTS.load(Ordering::SeqCst); if n>7 {7} else {NUMBER_OF_LIGHTS.store(n+1,Ordering::SeqCst); n}}
impl Default for NodeLight{fn default()->Self{Self{ambient:[0.0,0.0,0.0,1.0],diffuse:[1.0;4],specular:[1.0;4],position:[0.0,0.0,1.0,0.0],on:true,number:next_number(),bbox:BBox::default()}}}
impl NodeLight{pub fn new()->Self{Self::default()} pub fn from_brother(o:&Self)->Self{Self{number:next_number(),..o.clone()}}
 pub fn ambient(&self)->[f32;4]{self.ambient} pub fn diffuse(&self)->[f32;4]{self.diffuse} pub fn specular(&self)->[f32;4]{self.specular} pub fn position(&self)->[f32;4]{self.position}
 pub fn is_on(&self)->bool{self.on} pub fn number(&self)->i32{self.number}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("NodeLight");}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let l=NodeLight::new(); assert_eq!(l.ambient(),[0.0,0.0,0.0,1.0]); assert_eq!(l.diffuse(),[1.0;4]); let mut v=RecordingVisitor::default(); l.accept(&mut v); assert_eq!(v.visited,vec!["NodeLight"]); }
}
