// EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
// GPU execution, texture objects and pipeline creation live outside this
// file; the types below describe bindings/state and reproduce the math
// over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_filter.bsl.hh";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "filter weight helpers: gaussian factor/weight, planar distance weight, normal angle weight";

pub type Vec2=[f32;2]; pub type Vec3=[f32;3]; pub type Vec4=[f32;4];
pub type IVec2=[i32;2]; pub type UVec2=[u32;2]; pub type UVec3=[u32;3];
pub fn saturate(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix3(a:Vec3,b:Vec3,t:f32)->Vec3{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)]}
pub fn dot3(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn len3(a:Vec3)->f32{dot3(a,a).sqrt()}
pub fn norm3(a:Vec3)->Vec3{let l=len3(a);if l>1e-8{scale3(a,1.0/l)}else{[0.0,0.0,1.0]}}
pub fn clamp3(a:Vec3,lo:f32,hi:f32)->Vec3{[a[0].clamp(lo,hi),a[1].clamp(lo,hi),a[2].clamp(lo,hi)]}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Binding{pub slot:u32,pub kind:&'static str,pub name:&'static str,pub format:&'static str}
pub const fn binding(slot:u32,kind:&'static str,name:&'static str,format:&'static str)->Binding{Binding{slot,kind,name,format}}

pub const LOG_2_INV:f32=1.442695041;
/// Factor for gaussian_weight: at `linear_distance` the bell has covered
/// the fraction implied by `standard_deviation` (1 = 68%, 2 = 95%).
pub fn gaussian_factor(linear_distance:f32,standard_deviation:f32)->f32{
 LOG_2_INV*standard_deviation/(linear_distance*linear_distance).max(1e-12)}
/// Gaussian weight via exp2 (factor already accounts for the base change).
pub fn gaussian_weight(factor:f32,square_distance:f32)->f32{
 (-factor*square_distance).exp2()}
/// Weight by distance of P from the plane through plane_p with normal n.
pub fn planar_weight(plane_n:Vec3,plane_p:Vec3,p:Vec3,scale:f32)->f32{
 let d=dot3(plane_n,p)-dot3(plane_n,plane_p);
 gaussian_weight(scale,d*d)}
/// Weight by normal agreement: saturate(dot^8), normals pre-normalised.
pub fn angle_weight(center_n:Vec3,sample_n:Vec3)->f32{
 saturate(dot3(center_n,sample_n).powi(8))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn gaussian_at_center(){assert_eq!(gaussian_weight(2.0,0.0),1.0);}
 #[test] fn gaussian_falls(){assert!(gaussian_weight(1.0,4.0)<gaussian_weight(1.0,1.0));}
 #[test] fn planar_on_plane(){assert_eq!(planar_weight([0.0,0.0,1.0],[0.0;3],[5.0,5.0,0.0],1.0),1.0);}
 // Upstream: saturate(pow8f(dot(center_N, sample_N))) -- the even 8th
 // power makes opposite normals (dot = -1) weigh 1, not 0; only
 // perpendicular normals (dot = 0) weigh 0.
 #[test] fn angle_opposite(){assert_eq!(angle_weight([0.0,0.0,1.0],[0.0,0.0,-1.0]),1.0);
  assert_eq!(angle_weight([0.0,0.0,1.0],[0.0,1.0,0.0]),0.0);
  assert_eq!(angle_weight([0.0,0.0,1.0],[0.0,0.0,1.0]),1.0);}}
