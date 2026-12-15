//! Model base: point/plane/line/cube model kinds for non-point tracks.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/model.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/model.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModelType{Point=0,Plane=1,Line=2,Cube=3}
#[derive(Clone,Debug,PartialEq)] pub struct Model{pub model_type:ModelType,pub id:i32,
 pub origin:[f64;3],pub basis:[[f64;3];3]}
impl Model{
 pub fn point(id:i32,origin:[f64;3])->Self{Self{model_type:ModelType::Point,id,origin,
  basis:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}}
 pub fn plane(id:i32,origin:[f64;3],u:[f64;3],v:[f64;3])->Self{
  let n=cross(u,v);Self{model_type:ModelType::Plane,id,origin,basis:[u,v,normalize(n)]}}
 pub fn local_to_world(&self,p:[f64;3])->[f64;3]{let mut o=self.origin;
  for i in 0..3{for j in 0..3{o[j]+=p[i]*self.basis[i][j];}}o}
 pub fn dimension(&self)->usize{match self.model_type{ModelType::Point=>0,
  ModelType::Line=>1,ModelType::Plane=>2,ModelType::Cube=>3}}
}
pub fn cross(a:[f64;3],b:[f64;3])->[f64;3]{
 [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn normalize(a:[f64;3])->[f64;3]{let n=(a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt();
 if n==0.0{a}else{[a[0]/n,a[1]/n,a[2]/n]}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn plane_normal(){let m=Model::plane(1,[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]);
  assert_eq!(m.basis[2],[0.0,0.0,1.0]);assert_eq!(m.dimension(),2);
  assert_eq!(m.local_to_world([2.0,3.0,0.0]),[2.0,3.0,0.0]);}}
