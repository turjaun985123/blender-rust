//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Interface0D.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Interface0D.h";
pub const ORIGINAL_LINES: u32 = 322;
pub const STATUS: &str = "written-partial: Python type names via exact_type_name; pointer casts become kind tags/indices";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum VertexKind{SVertex,ViewVertex,NonTVertex,TVertex,Point}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]pub struct Id{pub first:i64,pub second:i64}
#[derive(Clone,Debug)]
pub struct Interface0D{pub kind:VertexKind,pub point3d:Vec3,pub point2d:Vec3,pub id:Id,pub nature:u32,pub fedge:Option<usize>}
impl Interface0D{
 pub fn new(kind:VertexKind,point3d:Vec3,point2d:Vec3,id:Id)->Self{Self{kind,point3d,point2d,id,nature:0,fedge:None}}
 pub fn exact_type_name(&self)->&'static str{match self.kind{VertexKind::SVertex=>"SVertex",VertexKind::ViewVertex=>"ViewVertex",VertexKind::NonTVertex=>"NonTVertex",VertexKind::TVertex=>"TVertex",VertexKind::Point=>"Interface0D"}}
 pub fn x(&self)->f64{self.point3d[0]}pub fn y(&self)->f64{self.point3d[1]}pub fn z(&self)->f64{self.point3d[2]}
 pub fn projected_x(&self)->f64{self.point2d[0]}pub fn projected_y(&self)->f64{self.point2d[1]}pub fn projected_z(&self)->f64{self.point2d[2]}
 pub fn point2d_xy(&self)->Vec2{[self.point2d[0],self.point2d[1]]}
 pub fn get_fedge(&self,_other:&Interface0D)->Option<usize>{self.fedge}
 pub fn cast_to_svertex(&self)->Option<&Self>{(self.kind==VertexKind::SVertex).then_some(self)}
 pub fn cast_to_view_vertex(&self)->Option<&Self>{(self.kind==VertexKind::ViewVertex).then_some(self)}
 pub fn cast_to_non_t_vertex(&self)->Option<&Self>{(self.kind==VertexKind::NonTVertex).then_some(self)}
 pub fn cast_to_t_vertex(&self)->Option<&Self>{(self.kind==VertexKind::TVertex).then_some(self)}}
/// Bidirectional iterator over a vertex slice; index==len is end,
/// a separate begin flag distinguishes before-first state via t/u params.
#[derive(Clone,Debug)]
pub struct Interface0DIterator{pub vertices:Vec<Interface0D>,pub index:Option<usize>,pub t_value:f32,pub u_value:f32}
impl Interface0DIterator{
 pub fn new(vertices:Vec<Interface0D>)->Self{let index=if vertices.is_empty(){None}else{Some(0)};Self{vertices,index,t_value:0.0,u_value:0.0}}
 pub fn end(vertices:Vec<Interface0D>)->Self{Self{vertices,index:None,t_value:1.0,u_value:1.0}}
 pub fn is_begin(&self)->bool{self.index==Some(0)}
 pub fn is_end(&self)->bool{self.index.is_none()}
 pub fn at_last(&self)->bool{match self.index{Some(i)=>i+1>=self.vertices.len(),None=>true}}
 pub fn current(&self)->Option<&Interface0D>{self.index.and_then(|i|self.vertices.get(i))}
 pub fn increment(&mut self)->i32{match self.index{Some(i)if i+1<self.vertices.len()=>{self.index=Some(i+1);0}Some(_)=>{self.index=None;0}None=>-1}}
 pub fn decrement(&mut self)->i32{match self.index{Some(0)=>-1,Some(i)=>{self.index=Some(i-1);0}
  None if !self.vertices.is_empty()=>{self.index=Some(self.vertices.len()-1);0}None=>-1}}
 pub fn t(&self)->f32{self.t_value}pub fn u(&self)->f32{self.u_value}}
impl PartialEq for Interface0DIterator{fn eq(&self,o:&Self)->bool{self.index==o.index&&self.vertices.len()==o.vertices.len()}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn iterates_both_ways(){let v=Interface0D::new(VertexKind::SVertex,[1.0,2.0,3.0],[4.0,5.0,6.0],Id::default());
  let mut it=Interface0DIterator::new(vec![v.clone(),v]);assert!(it.is_begin());assert_eq!(it.increment(),0);
  assert!(it.at_last());assert_eq!(it.increment(),0);assert!(it.is_end());assert_eq!(it.decrement(),0);assert!(it.at_last());}}
