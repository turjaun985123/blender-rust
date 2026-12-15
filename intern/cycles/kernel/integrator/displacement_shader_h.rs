//! Displacement shader evaluation dispatch (OSL vs SVM).
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/displacement_shader.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/displacement_shader.h";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";
pub type V2=[f32;2]; pub type V3=[f32;3]; pub type V4=[f32;4];
pub fn v3_add(a:V3,b:V3)->V3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:V3,b:V3)->V3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:V3,s:f32)->V3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:V3,b:V3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:V3,b:V3)->V3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:V3)->f32{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:V3)->V3{let l=v3_len(a);if l>0.0{v3_scale(a,1.0/l)}else{[0.0;3]}}
pub fn v3_lerp(a:V3,b:V3,t:f32)->V3{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t]}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{if x<lo{lo}else if x>hi{hi}else{x}}
pub fn average3(a:V3)->f32{(a[0]+a[1]+a[2])/3.0}

pub const KERNEL_FEATURE_OSL_SHADING:u64=1<<26;
pub const MASK_DISPLACEMENT:u64=(1<<5)|(1<<3)|(1<<4)|(1<<10);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DisplacementBackend{Osl,Svm,None}
pub fn backend(kernel_features:u64,has_osl:bool,has_svm:bool)->DisplacementBackend{
  if has_osl&&kernel_features&KERNEL_FEATURE_OSL_SHADING!=0{DisplacementBackend::Osl}
  else if has_svm{DisplacementBackend::Svm}else{DisplacementBackend::None}}
#[derive(Clone,Copy,Debug,Default)]
pub struct DisplacementState{pub p:V3,pub lcg_state:u32,pub num_closure:i32,pub num_closure_left:i32}
/// Reset closure state, then let the chosen backend move P.
pub fn displacement_shader_eval(state:&mut DisplacementState,kernel_features:u64,
                                has_osl:bool,has_svm:bool,displace:impl Fn(&mut V3))->DisplacementBackend{
  state.lcg_state=0;state.num_closure=0;state.num_closure_left=0;
  let b=backend(kernel_features,has_osl,has_svm);
  if b!=DisplacementBackend::None{displace(&mut state.p);}
  b}
#[cfg(test)]mod tests{use super::*;
#[test]fn disp(){let mut s=DisplacementState{p:[0.0;3],lcg_state:9,num_closure:3,num_closure_left:2};
let b=displacement_shader_eval(&mut s,KERNEL_FEATURE_OSL_SHADING,true,true,|p|p[2]+=1.0);
assert_eq!(b,DisplacementBackend::Osl);assert_eq!(s.p[2],1.0);assert_eq!(s.num_closure,0);
assert_eq!(backend(0,true,true),DisplacementBackend::Svm);
assert_eq!(backend(0,false,false),DisplacementBackend::None);}}
