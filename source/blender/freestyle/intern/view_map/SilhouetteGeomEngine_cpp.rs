//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/SilhouetteGeomEngine.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/SilhouetteGeomEngine.cpp";
pub const ORIGINAL_LINES: u32 = 297;
pub const STATUS: &str = "written-partial: matrix convention is row-major stand-in; bisection ImageToWorldParameter ported";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

pub type Mat4=[[f64;4];4];
pub const EPS:f64=1.0e-6;
pub fn mat_mul(a:&Mat4,b:&Mat4)->Mat4{let mut r=[[0.0;4];4];
 for i in 0..4{for j in 0..4{for k in 0..4{r[i][j]+=a[i][k]*b[k][j];}}}r}
pub fn apply(m:&Mat4,p:Vec3)->[f64;4]{let v=[p[0],p[1],p[2],1.0];let mut r=[0.0;4];
 for i in 0..4{for k in 0..4{r[i]+=m[i][k]*v[k];}}r}
#[derive(Clone,Debug)]
pub struct GeomEngine{pub viewpoint:Vec3,pub model_view:Mat4,pub projection:Mat4,pub transform:Mat4,
 pub viewport:[i32;4],pub focal:f64,pub znear:f64,pub zfar:f64,pub orthographic:bool}
impl Default for GeomEngine{fn default()->Self{let i=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
 Self{viewpoint:[0.0;3],model_view:i,projection:i,transform:i,viewport:[0,0,1,1],focal:0.0,znear:0.0,zfar:100.0,orthographic:false}}}
impl GeomEngine{
 pub fn set_transform(&mut self,mv:Mat4,proj:Mat4,viewport:[i32;4],focal:f64){
  self.model_view=mv;self.projection=proj;self.viewport=viewport;self.focal=focal;
  self.orthographic=proj[3][3]!=0.0;self.transform=mat_mul(&proj,&mv);}
 pub fn set_frustum(&mut self,n:f64,f:f64){self.znear=n;self.zfar=f;}
 pub fn world_to_image(&self,m:Vec3)->Vec3{
  let c=apply(&self.transform,m);
  let w=if c[3]==0.0{1.0}else{c[3]};
  [(c[0]/w+1.0)/2.0*self.viewport[2]as f64+self.viewport[0]as f64,
   (c[1]/w+1.0)/2.0*self.viewport[3]as f64+self.viewport[1]as f64,c[2]/w]}
 pub fn camera_to_image(&self,m:Vec3)->Vec3{
  // Camera-space point: projection only.
  let saved=self.transform;let mut e=self.clone();e.transform=self.projection;
  let r=e.world_to_image(m);let _=saved;r}
 pub fn project_silhouette(&self,points3d:&[Vec3])->Vec<Vec3>{points3d.iter().map(|p|self.world_to_image(*p)).collect()}
 /// Invert projection along segment A-B for image parameter t by bisection
 /// on the dominant image axis (upstream threshold 1e-6).
 pub fn image_to_world_parameter(&self,a:Vec3,b:Vec3,t:f64)->f64{
  let ai=self.world_to_image(a);let bi=self.world_to_image(b);
  let target=[ai[0]+t*(bi[0]-ai[0]),ai[1]+t*(bi[1]-ai[1])];
  let axis=if (bi[0]-ai[0]).abs()>=(bi[1]-ai[1]).abs(){0}else{1};
  if (bi[axis]-ai[axis]).abs()<EPS{return t;}
  let(mut lo,mut hi)=(0.0f64,1.0f64);
  for _ in 0..60{
   let mid=(lo+hi)/2.0;
   let p=add3(a,scale3(sub3(b,a),mid));let ip=self.world_to_image(p);
   let d=((ip[0]-target[0]).powi(2)+(ip[1]-target[1]).powi(2)).sqrt();
   if d<EPS{return mid;}
   if (ip[axis]-target[axis])*(bi[axis]-ai[axis])<0.0{lo=mid;}else{hi=mid;}}
  (lo+hi)/2.0}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn identity_projection(){let mut e=GeomEngine::default();e.viewport=[0,0,2,2];
  assert_eq!(e.world_to_image([0.0,0.0,0.0]),[1.0,1.0,0.0]);
  assert!((e.image_to_world_parameter([-1.0,0.0,0.0],[1.0,0.0,0.0],0.25)-0.25).abs()<1e-6);}}
