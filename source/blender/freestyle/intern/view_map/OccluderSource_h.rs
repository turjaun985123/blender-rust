//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/OccluderSource.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/OccluderSource.h";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: WingedEdge/WFace pointers become shape/face indices";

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
impl Polygon{
 pub fn bbox(&self)->(Vec3,Vec3){let mut lo=[f64::INFINITY;3];let mut hi=[f64::NEG_INFINITY;3];
  for v in &self.vertices{for i in 0..3{lo[i]=lo[i].min(v[i]);hi[i]=hi[i].max(v[i]);}}(lo,hi)}
 pub fn area_xy(&self)->f64{let(lo,hi)=self.bbox();(hi[0]-lo[0])*(hi[1]-lo[1])}}
#[derive(Clone,Debug)]
pub struct OccluderSource{pub shapes:Vec<Vec<Polygon>>,pub shape:usize,pub face:usize,pub valid:bool,
 pub cached:Polygon,pub transform_name:&'static str}
impl OccluderSource{
 pub fn new(shapes:Vec<Vec<Polygon>>)->Self{let mut s=Self{shapes,shape:0,face:0,valid:false,cached:Polygon::default(),transform_name:"identity"};s.begin();s}
 pub fn is_valid(&self)->bool{self.valid}
 pub fn current_face(&self)->Option<usize>{if self.valid{self.cached.face}else{None}}
 pub fn grid_space_polygon(&self)->&Polygon{&self.cached}
 pub fn begin(&mut self){self.shape=0;self.face=0;self.valid=false;self.refresh();}
 pub fn refresh(&mut self){
  while self.shape<self.shapes.len()&&self.face>=self.shapes[self.shape].len(){self.shape+=1;self.face=0;}
  if self.shape<self.shapes.len(){self.cached=self.shapes[self.shape][self.face].clone();self.valid=true;}
  else{self.valid=false;}}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn begins_valid(){let p=Polygon{vertices:vec![[0.0,0.0,0.0],[1.0,1.0,0.0]],normal:[0.0,0.0,1.0],face:Some(7)};
  let s=OccluderSource::new(vec![vec![p]]);assert!(s.is_valid());assert_eq!(s.current_face(),Some(7));}}
