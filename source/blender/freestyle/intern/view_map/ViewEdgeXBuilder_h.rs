//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/ViewEdgeXBuilder.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewEdgeXBuilder.h";
pub const ORIGINAL_LINES: u32 = 271;
pub const STATUS: &str = "written-partial: WX/WingedEdge pointers become indices; SVertexMap keyed by quantized position";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

use std::collections::HashMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct Quantized(pub i64,pub i64,pub i64);
pub fn quantize(p:Vec3)->Quantized{
 Quantized((p[0]*1.0e6).round()as i64,(p[1]*1.0e6).round()as i64,(p[2]*1.0e6).round()as i64)}
pub fn epsilon_equals(a:Vec3,b:Vec3,eps:f64)->bool{norm3(sub3(a,b))<eps}
pub type SVertexMap=HashMap<Quantized,usize>;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct OWXFaceLayer{pub face_layer:usize,pub order:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct OWXEdge{pub edge:usize,pub order:bool}
#[derive(Clone,Debug,Default)]
pub struct ViewEdgeXBuilder{pub current_view_id:i32,pub current_f_id:i32,pub current_svertex_id:i32,
 pub svertex_map:SVertexMap,pub current_sshape:Option<usize>,pub current_vshape:Option<usize>,
 pub svertices:Vec<Vec3>}
impl ViewEdgeXBuilder{
 pub fn new()->Self{Self::default()}
 pub fn current_view_id(&self)->i32{self.current_view_id}
 pub fn current_f_id(&self)->i32{self.current_f_id}
 pub fn current_svertex_id(&self)->i32{self.current_svertex_id}
 pub fn set_current_view_id(&mut self,id:i32){self.current_view_id=id;}
 pub fn set_current_f_id(&mut self,id:i32){self.current_f_id=id;}
 pub fn set_current_svertex_id(&mut self,id:i32){self.current_svertex_id=id;}
 pub fn init(&mut self,vshape:usize){self.current_vshape=Some(vshape);self.svertex_map.clear();}
 pub fn make_svertex(&mut self,p:Vec3,shared:bool)->usize{
  if shared{if let Some(i)=self.svertex_map.get(&quantize(p)){return *i;}}
  let i=self.svertices.len();self.svertices.push(p);self.current_svertex_id+=1;
  if shared{self.svertex_map.insert(quantize(p),i);}
  i}
 pub fn make_view_vertex(&self,svertex:usize)->usize{svertex}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn shared_vertices(){let mut b=ViewEdgeXBuilder::new();
  assert_eq!(b.make_svertex([1.0,2.0,3.0],true),b.make_svertex([1.0,2.0,3.0],true));
  assert!(epsilon_equals([0.0;3],[1e-7,0.0,0.0],1e-6));}}
