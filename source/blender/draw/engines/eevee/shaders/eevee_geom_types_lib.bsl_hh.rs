//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_geom_types_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "shared geometry point records: mesh vertex, pointcloud point, curves point, world point, volume point with grid coordinates";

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

pub const DRW_GRID_PER_VOLUME_MAX:usize=8;
#[derive(Clone,Copy,Debug)]
pub struct MeshVertex{pub local_pos:Vec3,
 /// World-to-object rotation (rows) for tangent transformation.
 pub world_to_object:[Vec3;3],
 /// Default object coordinates derived from local position.
 pub orco_default:Vec3}
impl MeshVertex{
 pub fn new(local_pos:Vec3)->Self{Self{local_pos,
  world_to_object:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],
  orco_default:local_pos}}
 pub fn tangent_to_object(&self,tangent:Vec3)->Vec3{
  [dot3(self.world_to_object[0],tangent),dot3(self.world_to_object[1],tangent),
   dot3(self.world_to_object[2],tangent)]}
}
#[derive(Clone,Copy,Debug)]
pub struct PointCloudPoint{pub local_pos:Vec3,pub point_id:i32,pub orco_default:Vec3}
impl PointCloudPoint{
 pub fn new(local_pos:Vec3,point_id:i32)->Self{
  Self{local_pos,point_id,orco_default:local_pos}}}
#[derive(Clone,Copy,Debug)]
pub struct CurvesPoint{pub curve_id:i32,pub point_id:i32,pub curve_segment:i32,
 /// One bit per attribute, up to 16.
 pub is_point_attribute:u32,pub orco_default:Vec3}
impl CurvesPoint{
 pub fn attribute_is_point(&self,index:u32)->bool{
  index<16&&(self.is_point_attribute>>index)&1!=0}}
#[derive(Clone,Copy,Debug,Default)]
pub struct WorldPoint{pub local_pos:Vec3}
#[derive(Clone,Copy,Debug)]
pub struct VolumePoint{pub local_pos:Vec3,pub orco_default:Vec3,
 pub grid_co:[Vec3;DRW_GRID_PER_VOLUME_MAX]}
impl VolumePoint{
 pub fn new(local_pos:Vec3)->Self{Self{local_pos,orco_default:local_pos,
  grid_co:[[0.0;3];DRW_GRID_PER_VOLUME_MAX]}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn orco_defaults(){assert_eq!(MeshVertex::new([1.0,2.0,3.0]).orco_default,
  [1.0,2.0,3.0]);}
 #[test] fn attribute_bits(){let p=CurvesPoint{curve_id:0,point_id:0,curve_segment:0,
   is_point_attribute:0b101,orco_default:[0.0;3]};
  assert!(p.attribute_is_point(0));assert!(!p.attribute_is_point(1));
  assert!(!p.attribute_is_point(20));}}
