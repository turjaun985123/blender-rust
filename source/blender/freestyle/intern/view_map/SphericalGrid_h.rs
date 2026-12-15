//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/SphericalGrid.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/SphericalGrid.h";
pub const ORIGINAL_LINES: u32 = 415;
pub const STATUS: &str = "written-partial: OccluderSource/ViewMap pointers become polygon indices; debug tracing omitted";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

pub const EPSILON:f64=1.0e-06;
#[derive(Clone,Debug,Default)]
pub struct Polygon{pub vertices:Vec<Vec3>,pub normal:Vec3,pub shape:Option<usize>}
impl Polygon{pub fn bbox(&self)->(Vec3,Vec3){let mut lo=[f64::INFINITY;3];let mut hi=[f64::NEG_INFINITY;3];
 for v in &self.vertices{for i in 0..3{lo[i]=lo[i].min(v[i]);hi[i]=hi[i].max(v[i]);}}(lo,hi)}}
#[derive(Clone,Debug)]
pub struct OccluderData{pub poly:Polygon,pub camera_space:Polygon,pub shallowest:f64,pub deepest:f64}
impl OccluderData{
 pub fn new(poly:Polygon,camera_space:Polygon)->Self{
  let depths:Vec<f64>=camera_space.vertices.iter().map(|v|norm3(*v)).collect();
  let shallowest=depths.iter().cloned().fold(f64::INFINITY,f64::min);
  let deepest=depths.iter().cloned().fold(f64::NEG_INFINITY,f64::max);
  Self{poly,camera_space,shallowest,deepest}}
 pub fn compare_by_shallowest(a:&Self,b:&Self)->std::cmp::Ordering{
  a.shallowest.partial_cmp(&b.shallowest).unwrap_or(std::cmp::Ordering::Equal)}}
#[derive(Clone,Debug,Default)]
pub struct Cell{pub boundary:[f64;4],pub occluders:Vec<usize>}
impl Cell{
 pub fn set_dimensions(&mut self,x:f64,y:f64,size_x:f64,size_y:f64){
  self.boundary=[x-EPSILON,x+size_x+EPSILON,y-EPSILON,y+size_y+EPSILON];}
 pub fn contains(&self,p:Vec2)->bool{p[0]>=self.boundary[0]&&p[0]<=self.boundary[1]&&p[1]>=self.boundary[2]&&p[1]<=self.boundary[3]}
 pub fn check_and_insert(&mut self,poly:&Polygon,occluder:usize)->bool{
  let(lo,hi)=poly.bbox();
  if hi[0]<self.boundary[0]||lo[0]>self.boundary[1]||hi[1]<self.boundary[2]||lo[1]>self.boundary[3]{return false;}
  if !self.occluders.contains(&occluder){self.occluders.push(occluder);}true}
 pub fn index_polygons(&mut self,data:&[OccluderData]){
  self.occluders.sort_by(|a,b|OccluderData::compare_by_shallowest(&data[*a],&data[*b]));}}
/// Spherical projection transform (see cpp): sign from z.
pub fn spherical_projection(m:Vec3)->Vec3{
 let sign=if m[2].is_sign_negative(){-1.0}else{1.0};
 [(sign*m[0]).atan2(m[2].abs()),(sign*m[1]).atan2(m[2].abs()),norm3(m)]}
#[derive(Clone,Copy,Debug,Default)]pub struct Transform{pub orthographic:bool}
impl Transform{pub fn apply(&self,p:Vec3)->Vec3{if self.orthographic{p}else{spherical_projection(p)}}}
#[derive(Clone,Debug)]
pub struct SphericalGrid{pub cells:Vec<Cell>,pub occluders:Vec<OccluderData>,
 pub cells_x:u32,pub cells_y:u32,pub cell_size:f32,pub cell_origin:[f32;2],
 pub viewpoint:Vec3,pub enable_qi:bool,pub orthographic:bool}
impl SphericalGrid{
 pub fn cell_coordinates(&self,point:Vec3)->(u32,u32){
  let x=((point[0]-self.cell_origin[0]as f64).max(0.0)/self.cell_size as f64).floor()as u32;
  let y=((point[1]-self.cell_origin[1]as f64).max(0.0)/self.cell_size as f64).floor()as u32;
  (x.min(self.cells_x.saturating_sub(1)),y.min(self.cells_y.saturating_sub(1)))}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn projection(){let p=spherical_projection([0.0,0.0,2.0]);assert_eq!(p,[0.0,0.0,2.0]);
  let mut c=Cell::default();c.set_dimensions(0.0,0.0,1.0,1.0);assert!(c.contains([0.5,0.5]));}}
