//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/OccluderSource.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/OccluderSource.cpp";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written-partial: transform functor applied at construction by caller; debug print omitted";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Debug,Default)]
pub struct Polygon{pub vertices:Vec<Vec3>,pub normal:Vec3,pub face:Option<usize>}
impl Polygon{pub fn bbox(&self)->(Vec3,Vec3){let mut lo=[f64::INFINITY;3];let mut hi=[f64::NEG_INFINITY;3];
 for v in &self.vertices{for i in 0..3{lo[i]=lo[i].min(v[i]);hi[i]=hi[i].max(v[i]);}}(lo,hi)}}
#[derive(Clone,Debug)]
pub struct OccluderSource{pub shapes:Vec<Vec<Polygon>>,pub camera_shapes:Vec<Vec<Polygon>>,
 pub shape:usize,pub face:usize,pub valid:bool,pub cached:Polygon}
impl OccluderSource{
 pub fn new(shapes:Vec<Vec<Polygon>>)->Self{let camera=shapes.clone();
  let mut s=Self{shapes,camera_shapes:camera,shape:0,face:0,valid:false,cached:Polygon::default()};s.begin();s}
 fn build_cached(&mut self){self.cached=self.shapes[self.shape][self.face].clone();}
 pub fn begin(&mut self){self.shape=0;self.face=0;self.valid=false;
  while self.shape<self.shapes.len()&&self.shapes[self.shape].is_empty(){self.shape+=1;}
  if self.shape<self.shapes.len(){self.build_cached();self.valid=true;}}
 pub fn next(&mut self)->bool{
  if !self.valid{return false;}
  self.face+=1;
  while self.shape<self.shapes.len()&&self.face>=self.shapes[self.shape].len(){
   self.shape+=1;self.face=0;
   if self.shape>=self.shapes.len(){self.valid=false;return false;}}
  self.build_cached();true}
 pub fn is_valid(&self)->bool{self.valid}
 pub fn get_wface(&self)->Option<usize>{if self.valid{self.cached.face}else{None}}
 pub fn camera_space_polygon(&self)->Option<Polygon>{
  if self.valid{Some(self.camera_shapes[self.shape][self.face].clone())}else{None}}
 pub fn grid_space_polygon(&self)->&Polygon{&self.cached}
 pub fn occluder_proscenium(&mut self)->[f64;4]{
  self.begin();let mut p=[0.0;4];
  if self.valid{let v=self.cached.vertices[0];p=[v[0],v[0],v[1],v[1]];}
  while self.is_valid(){
   for v in &self.cached.vertices.clone(){p[0]=p[0].min(v[0]);p[1]=p[1].max(v[0]);p[2]=p[2].min(v[1]);p[3]=p[3].max(v[1]);}
   self.next();}
  p}
 pub fn average_occluder_area(&mut self)->f64{
  let mut area=0.0;let mut n=0u32;self.begin();
  while self.is_valid(){let(lo,hi)=self.cached.bbox();area+=(hi[0]-lo[0])*(hi[1]-lo[1]);n+=1;self.next();}
  if n==0{0.0}else{area/n as f64}}
}
#[cfg(test)]mod tests{use super::*;
 fn poly(x:f64)->Polygon{Polygon{vertices:vec![[x,0.0,0.0],[x+2.0,1.0,0.0]],normal:[0.0,0.0,1.0],face:None}}
 #[test]fn iterates_shapes(){let mut s=OccluderSource::new(vec![vec![],vec![poly(0.0),poly(5.0)]]);
  assert!(s.is_valid());assert!(s.next());assert!(!s.next());
  assert_eq!(s.average_occluder_area(),2.0);assert_eq!(s.occluder_proscenium(),[0.0,7.0,0.0,1.0]);}}
