//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_geom_world.bsl.hh";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "vertex: fullscreen triangle for world shading, placeholder interpolants (resource id zero, normal one), view-space position passed through, reverse-Z transform";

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

#[derive(Clone,Copy,Debug)]
pub struct Mat4{pub cols:[Vec4;4]}
impl Mat4{
 pub fn identity()->Self{Self{cols:[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
  [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]}}
 pub fn transform_point(&self,p:Vec3)->Vec3{
  [self.cols[0][0]*p[0]+self.cols[1][0]*p[1]+self.cols[2][0]*p[2]+self.cols[3][0],
   self.cols[0][1]*p[0]+self.cols[1][1]*p[1]+self.cols[2][1]*p[2]+self.cols[3][1],
   self.cols[0][2]*p[0]+self.cols[1][2]*p[1]+self.cols[2][2]*p[2]+self.cols[3][2]]}
 pub fn transform_dir(&self,d:Vec3)->Vec3{
  norm3([self.cols[0][0]*d[0]+self.cols[1][0]*d[1]+self.cols[2][0]*d[2],
   self.cols[0][1]*d[0]+self.cols[1][1]*d[1]+self.cols[2][1]*d[2],
   self.cols[0][2]*d[0]+self.cols[1][2]*d[1]+self.cols[2][2]*d[2]])}
 pub fn project(&self,p:Vec3)->Vec4{
  let mut o=[0.0;4];
  for r in 0..4{o[r]=self.cols[0][r]*p[0]+self.cols[1][r]*p[1]
   +self.cols[2][r]*p[2]+self.cols[3][r];}
  o}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct VertOutCommon{pub point:Vec3,pub normal:Vec3,pub resource_id_raw:u32}
pub fn reverse_z_transform(mut clip:Vec4)->Vec4{
 // Reverse-Z: depth flipped so near maps to 1, far to 0.
 clip[2]=clip[3]-clip[2];clip}

/// Fullscreen triangle vertex from id: (-1,-1), (3,-1), (-1,3) in NDC.
pub fn fullscreen_triangle(vert_id:i32)->Vec4{
 let v=vert_id.rem_euclid(3);
 [((v&1)<<2) as f32-1.0,((v&2)<<1) as f32-1.0,1.0,1.0]}
pub fn geom_world(vert_id:i32,ndc_to_view:&dyn Fn(Vec3)->Vec3)
 ->(Vec4,VertOutCommon){
 let position=fullscreen_triangle(vert_id);
 let interp=VertOutCommon{
  point:ndc_to_view([position[0],position[1],position[2]]),
  normal:[1.0,1.0,1.0],resource_id_raw:0};
 (reverse_z_transform(position),interp)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn triangle_covers_screen(){
  let pts:Vec<Vec4>=(0..3).map(fullscreen_triangle).collect();
  assert_eq!(pts[0],[-1.0,-1.0,1.0,1.0]);
  assert_eq!(pts[1],[3.0,-1.0,1.0,1.0]);
  assert_eq!(pts[2],[-1.0,3.0,1.0,1.0]);}
 #[test] fn placeholders(){let (_,interp)=geom_world(0,&|p|p);
  assert_eq!(interp.resource_id_raw,0);assert_eq!(interp.normal,[1.0;3]);}}
