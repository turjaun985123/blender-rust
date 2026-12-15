//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Interface1D.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Interface1D.h";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str = "written-partial: template integrate over iterators becomes slice integration";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum IntegrationType{Mean,Min,Max,First,Last}
pub fn integrate<T:Copy+PartialOrd+std::ops::Add<Output=T>+std::ops::Div<f64,Output=T>>(
 values:&[T],kind:IntegrationType,zero:T)->T{
 if values.is_empty(){return zero;}
 match kind{IntegrationType::Mean=>{let mut s=zero;for v in values{s=s+*v;}s/(values.len()as f64)}
  IntegrationType::Min=>values.iter().cloned().fold(values[0],|a,b|if b<a{b}else{a}),
  IntegrationType::Max=>values.iter().cloned().fold(values[0],|a,b|if b>a{b}else{a}),
  IntegrationType::First=>values[0],IntegrationType::Last=>values[values.len()-1]}}
#[derive(Clone,Debug,Default)]
pub struct Interface1D{pub vertices:Vec<Vec3>,pub projected:Vec<Vec3>,pub id:(i64,i64),pub nature:u32,pub time_stamp:u32}
impl Interface1D{
 pub fn exact_type_name(&self)->&'static str{"Interface1D"}
 pub fn vertices_begin(&self)->usize{0}pub fn vertices_end(&self)->usize{self.vertices.len()}
 pub fn points_begin(&self,_t:f32)->usize{0}pub fn points_end(&self,_t:f32)->usize{self.projected.len()}
 pub fn length2d(&self)->f64{self.projected.windows(2).map(|w|dist2([w[0][0],w[0][1]],[w[1][0],w[1][1]])).sum()}
 pub fn get_id(&self)->(i64,i64){self.id}pub fn get_nature(&self)->u32{self.nature}
 pub fn get_time_stamp(&self)->u32{self.time_stamp}pub fn set_time_stamp(&mut self,t:u32){self.time_stamp=t;}}
pub const NATURE_NO_FEATURE:u32=0;
#[cfg(test)]mod tests{use super::*;
 #[test]fn length_and_integrate(){let c=Interface1D{projected:vec![[0.0,0.0,0.0],[3.0,4.0,0.0]],..Default::default()};
  assert_eq!(c.length2d(),5.0);assert_eq!(integrate(&[1.0,3.0],IntegrationType::Mean,0.0),2.0);}}
