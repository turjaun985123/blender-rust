//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_geom_pointcloud.bsl.hh";
pub const ORIGINAL_LINES: u32 = 126;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "vertex: fetch pointcloud point, transform to world, camera-facing disc shape point with radius, common + pointcloud interpolants, reverse-Z clip position";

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

#[derive(Clone,Copy,Debug,Default)]
pub struct VertOutPointcloud{pub point_id:i32,pub uv:Vec2,pub radius:f32}
#[derive(Clone,Copy,Debug)]
pub struct CloudPoint{pub position:Vec3,pub radius:f32,pub point_id:i32}
/// Camera-facing disc: build an orthonormal basis around the view
/// direction and offset the corner by the point radius.
pub fn shape_point(point:&CloudPoint,view_dir:Vec3,corner:Vec2)->Vec3{
 let up=if view_dir[1].abs()>0.99{[1.0,0.0,0.0]}else{[0.0,1.0,0.0]};
 let right=norm3([up[1]*view_dir[2]-up[2]*view_dir[1],
  up[2]*view_dir[0]-up[0]*view_dir[2],up[0]*view_dir[1]-up[1]*view_dir[0]]);
 let true_up=[view_dir[1]*right[2]-view_dir[2]*right[1],
  view_dir[2]*right[0]-view_dir[0]*right[2],view_dir[0]*right[1]-view_dir[1]*right[0]];
 add3(point.position,add3(scale3(right,corner[0]*point.radius),
  scale3(true_up,corner[1]*point.radius)))}
pub fn geom_pointcloud(point:&CloudPoint,model:&Mat4,view_proj:&Mat4,
                       camera_pos:Vec3,corner:Vec2,resource_id:u32)
 ->(Vec4,VertOutCommon,VertOutPointcloud){
 let world=CloudPoint{position:model.transform_point(point.position),..*point};
 let view_dir=norm3(sub3(camera_pos,world.position));
 let shaped=shape_point(&world,view_dir,corner);
 (reverse_z_transform(view_proj.project(shaped)),
  VertOutCommon{point:shaped,normal:view_dir,resource_id_raw:resource_id},
  VertOutPointcloud{point_id:point.point_id,uv:corner,radius:point.radius})}
#[cfg(test)] mod tests{use super::*;
 #[test] fn disc_radius(){let p=CloudPoint{position:[0.0;3],radius:2.0,point_id:0};
  let a=shape_point(&p,[0.0,0.0,1.0],[1.0,0.0]);
  assert!((len3(a)-2.0).abs()<1e-6);}}
