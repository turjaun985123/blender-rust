//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/GridDensityProvider.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/GridDensityProvider.h";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

pub type Proscenium=[f64;4];
#[derive(Clone,Copy,Debug,Default)]
pub struct GridDensity{pub cells_x:u32,pub cells_y:u32,pub cell_size:f32,pub cell_origin:[f32;2]}
impl GridDensity{
 pub fn cell_size(&self)->f32{self.cell_size}pub fn cells_x(&self)->u32{self.cells_x}pub fn cells_y(&self)->u32{self.cells_y}
 pub fn cell_origin(&self,index:usize)->f32{self.cell_origin[index.min(1)]}}
pub fn expand_proscenium(p:&mut Proscenium,poly:&[Vec3]){
 for v in poly{p[0]=p[0].min(v[0]);p[1]=p[1].max(v[0]);p[2]=p[2].min(v[1]);p[3]=p[3].max(v[1]);}}
/// Optimal proscenium: bounding box over every occluder polygon vertex.
pub fn calculate_optimal_proscenium(polygons:&[Vec<Vec3>])->Proscenium{
 let mut p=[0.0,0.0,0.0,0.0];let mut first=true;
 for poly in polygons{for v in poly{
  if first{p=[v[0],v[0],v[1],v[1]];first=false;}
  else{expand_proscenium(&mut p,&[*v]);}}}
 p
}

/// Quick proscenium: transform the 8 bbox corners, take XY bounds.
pub fn calculate_quick_proscenium<F:Fn(Vec3)->Vec3>(transform:F,min:Vec3,max:Vec3)->Proscenium{
 let mut p=[f64::INFINITY,f64::NEG_INFINITY,f64::INFINITY,f64::NEG_INFINITY];
 for x in[min[0],max[0]]{for y in[min[1],max[1]]{for z in[min[2],max[2]]{
  let q=transform([x,y,z]);p[0]=p[0].min(q[0]);p[1]=p[1].max(q[0]);p[2]=p[2].min(q[1]);p[3]=p[3].max(q[1]);}}}
 p
}
pub trait GridDensityProviderFactory{
 fn new_provider(&self,proscenium:&Proscenium)->GridDensity;
 fn new_provider_bbox<F:Fn(Vec3)->Vec3>(&self,min:Vec3,max:Vec3,transform:F)->GridDensity{
  self.new_provider(&calculate_quick_proscenium(transform,min,max))}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn proscenia(){assert_eq!(calculate_optimal_proscenium(&[vec![[0.0,0.0,0.0],[2.0,3.0,0.0]]]),[0.0,2.0,0.0,3.0]);
  assert_eq!(calculate_quick_proscenium(|v|v,[0.0;3],[1.0,2.0,3.0]),[0.0,1.0,0.0,2.0]);}}
