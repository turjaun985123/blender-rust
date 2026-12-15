//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/CulledOccluderSource.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/CulledOccluderSource.h";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: WingedEdge/ViewMap ownership replaced by index-based edge chains";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

/// [xmin,xmax,ymin,ymax] in projected/grid space.
pub type Proscenium=[f64;4];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CulledFEdge{pub a:Vec2,pub b:Vec2,pub center3d:Vec3,pub in_image:bool,pub view_edge:usize}
impl CulledFEdge{pub fn center2d(&self)->Vec2{[(self.a[0]+self.b[0])/2.0,(self.a[1]+self.b[1])/2.0]}}
pub fn inside_proscenium(p:&Proscenium,pt:Vec2)->bool{pt[0]>=p[0]&&pt[0]<=p[1]&&pt[1]>=p[2]&&pt[1]<=p[3]}
pub fn crosses_proscenium(p:&Proscenium,e:&CulledFEdge)->bool{
 // Segment/AABB via slab clipping (Liang-Barsky).
 let d=[e.b[0]-e.a[0],e.b[1]-e.a[1]];let mut t0=0.0f64;let mut t1=1.0f64;
 for (origin,dir,lo,hi) in [(e.a[0],d[0],p[0],p[1]),(e.a[1],d[1],p[2],p[3])]{
  if dir.abs()<1e-12{if origin<lo||origin>hi{return false;}}
  else{let mut ta=(lo-origin)/dir;let mut tb=(hi-origin)/dir;if ta>tb{std::mem::swap(&mut ta,&mut tb);}t0=t0.max(ta);t1=t1.min(tb);if t0>t1{return false;}}}
 true}
pub fn expand_proscenium(p:&mut Proscenium,pt:Vec2){p[0]=p[0].min(pt[0]);p[1]=p[1].max(pt[0]);p[2]=p[2].min(pt[1]);p[3]=p[3].max(pt[1]);}
#[derive(Clone,Debug)]
pub struct CulledOccluderSource{
 pub occluder_proscenium:Proscenium,pub grid_space_occluder_proscenium:Proscenium,
 pub grid_space_initialized:bool,pub extensive_fedge_search:bool,
 pub chains:Vec<Vec<CulledFEdge>>,pub current:Option<(usize,usize)>,pub valid:bool}
impl CulledOccluderSource{
 pub fn new(chains:Vec<Vec<CulledFEdge>>,extensive:bool)->Self{Self{occluder_proscenium:[0.0;4],grid_space_occluder_proscenium:[0.0;4],grid_space_initialized:false,extensive_fedge_search:extensive,chains,current:None,valid:false}}
 pub fn current_edge(&self)->Option<&CulledFEdge>{self.current.and_then(|(c,i)|self.chains.get(c).and_then(|ch|ch.get(i)))}
 pub fn expand_grid_space_occluder_proscenium(&mut self,e:&CulledFEdge){
  if !self.grid_space_initialized{self.grid_space_occluder_proscenium=[e.a[0],e.a[0],e.a[1],e.a[1]];self.grid_space_initialized=true;}
  expand_proscenium(&mut self.grid_space_occluder_proscenium,e.a);
  expand_proscenium(&mut self.grid_space_occluder_proscenium,e.b);}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn crossing(){let p=[0.0,1.0,0.0,1.0];let e=CulledFEdge{a:[-1.0,0.5],b:[2.0,0.5],center3d:[0.0;3],in_image:false,view_edge:0};assert!(crosses_proscenium(&p,&e));assert!(inside_proscenium(&p,[0.5,0.5]));}}
