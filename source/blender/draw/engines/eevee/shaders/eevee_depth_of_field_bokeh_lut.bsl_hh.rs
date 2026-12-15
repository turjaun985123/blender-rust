//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_depth_of_field_bokeh_lut.bsl.hh";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "compute LUT generation: per texel compute gather UV remapped through polygonal/anamorphic bokeh shape, scatter radius and slight-focus distance; three output images";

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

pub const BINDINGS:&[Binding]=&[
 binding(0,"uniform","dof_buf","DepthOfFieldData"),
 binding(0,"image_write","out_gather_lut_img","SFLOAT_16_16"),
 binding(1,"image_write","out_scatter_lut_img","SFLOAT_16"),
 binding(2,"image_write","out_resolve_lut_img","SFLOAT_16")];
#[derive(Clone,Copy,Debug)]
pub struct BokehParams{pub blades:f32,pub rotation:f32,pub anisotropic_scale_inv:Vec2,
 pub lut_size:i32,pub max_slight_focus_radius:f32}
impl Default for BokehParams{fn default()->Self{Self{blades:0.0,rotation:0.0,
 anisotropic_scale_inv:[1.0,1.0],lut_size:64,max_slight_focus_radius:8.0}}}
/// Radius multiplier of a regular polygon (blades sides) at angle theta,
/// relative to the circumscribed circle.
pub fn circle_to_polygon_radius(blades:f32,theta:f32)->f32{
 if blades<3.0{return 1.0;}
 let sector=std::f32::consts::TAU/blades;
 let a=(theta.rem_euclid(sector))-sector*0.5;
 (sector*0.5).cos()/a.cos().max(1e-6)}
pub fn circle_to_polygon_angle(blades:f32,theta:f32)->f32{
 if blades<3.0{return theta;}
 let sector=std::f32::consts::TAU/blades;
 let k=(theta/sector).floor();
 k*sector+(theta-k*sector)}
#[derive(Clone,Copy,Debug)]
pub struct LutTexel{pub gather_uv:Vec2,pub scatter_radius:f32,pub slight_focus_distance:f32}
pub fn comp_main(params:&BokehParams,global_id:UVec3)->LutTexel{
 let size=params.lut_size.max(1) as f32;
 let mut uv=[(global_id[0] as f32+0.5)/size*2.0-1.0,(global_id[1] as f32+0.5)/size*2.0-1.0];
 let mut slight=[global_id[0] as f32-params.max_slight_focus_radius,
                 global_id[1] as f32-params.max_slight_focus_radius];
 let mut radius=(uv[0]*uv[0]+uv[1]*uv[1]).sqrt();
 if params.blades>0.0{
  let theta=uv[1].atan2(uv[0])+std::f32::consts::TAU;
  radius/=circle_to_polygon_radius(params.blades,theta-params.rotation);
  let theta_new=circle_to_polygon_angle(params.blades,theta)-params.rotation;
  let r_new=circle_to_polygon_radius(params.blades,theta_new+params.rotation);
  uv=[r_new*(-theta_new.cos()),r_new*theta_new.sin()];
  slight=[slight[0]*params.anisotropic_scale_inv[0],slight[1]*params.anisotropic_scale_inv[1]];
  let t=(slight[1]+1e-8).atan2(-slight[0]+1e-8)+std::f32::consts::TAU;
  let d=circle_to_polygon_radius(params.blades,t+params.rotation);
  slight=[slight[0]/d,slight[1]/d];
 }else{
  let l=radius.max(1e-8);uv=[uv[0]/l,uv[1]/l];
 }
 LutTexel{gather_uv:uv,scatter_radius:radius,
  slight_focus_distance:(slight[0]*slight[0]+slight[1]*slight[1]).sqrt()}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn circle_radius_one(){assert!((circle_to_polygon_radius(0.0,1.0)-1.0).abs()<1e-6);}
 #[test] fn polygon_radius_bounded(){for i in 0..32{
  let r=circle_to_polygon_radius(6.0,i as f32*0.2);assert!(r>=0.8&&r<=1.01);}}
 #[test] fn center_texel(){let p=BokehParams::default();
  let t=comp_main(&p,[32,32,0]);assert!(t.scatter_radius<0.1);}}
