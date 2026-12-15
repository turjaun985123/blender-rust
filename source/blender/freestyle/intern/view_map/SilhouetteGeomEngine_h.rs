//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/SilhouetteGeomEngine.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/SilhouetteGeomEngine.h";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written-partial: global singleton statics become an explicit engine value";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Debug)]
pub struct SilhouetteGeomEngine{
 pub viewpoint:Vec3,pub translation:[f64;3],
 pub model_view:[[f64;4];4],pub projection:[[f64;4];4],pub transform:[[f64;4];4],
 pub viewport:[i32;4],pub focal:f64,pub znear:f64,pub zfar:f64,
 pub gl_projection:[[f64;4];4],pub gl_model_view:[[f64;4];4],pub orthographic:bool}
impl Default for SilhouetteGeomEngine{fn default()->Self{let i=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
 Self{viewpoint:[0.0;3],translation:[0.0;3],model_view:i,projection:i,transform:i,viewport:[0;4],
 focal:0.0,znear:0.0,zfar:100.0,gl_projection:i,gl_model_view:i,orthographic:false}}}
impl SilhouetteGeomEngine{
 pub fn set_viewpoint(&mut self,v:Vec3){self.viewpoint=v;}
 pub fn set_frustum(&mut self,near:f64,far:f64){self.znear=near;self.zfar=far;}
 pub fn retrieve_viewport(&self)->[i32;4]{self.viewport}
 pub fn is_orthographic(&self)->bool{self.orthographic}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults(){let e=SilhouetteGeomEngine::default();assert_eq!(e.zfar,100.0);assert_eq!(e.focal,0.0);}}
