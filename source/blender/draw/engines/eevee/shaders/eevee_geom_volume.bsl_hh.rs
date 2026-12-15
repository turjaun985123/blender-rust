//! EEVEE shader module mirrored in Rust (own-word descriptor + CPU logic).
//! GPU execution, texture objects and pipeline creation live outside this
//! file; the types below describe bindings/state and reproduce the math
//! over plain stand-in values so behaviour can be reasoned about on CPU.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_geom_volume.bsl.hh";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";
/// Own-word summary of stage, resources and data flow (not shader source).
pub const SHADER_DESCRIPTOR: &str = "vertex: volume bounding-box vertex input, object-to-world transform, common interpolants with grid coordinates, reverse-Z clip position";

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
pub struct GeomVolumeIn{pub position:Vec3}
#[derive(Clone,Copy,Debug,Default)]
pub struct VolumeInterp{pub grid_co:Vec3,pub local_pos:Vec3}
pub fn geom_volume(vert:&GeomVolumeIn,model:&Mat4,view_proj:&Mat4,
                   grid_transform:&Mat4,resource_id:u32)
 ->(Vec4,VertOutCommon,VolumeInterp){
 let point=model.transform_point(vert.position);
 (reverse_z_transform(view_proj.project(point)),
  VertOutCommon{point,normal:[0.0,0.0,1.0],resource_id_raw:resource_id},
  VolumeInterp{grid_co:grid_transform.transform_point(vert.position),
   local_pos:vert.position})}
/// Ray/box entry-exit distances for volume marching in the fragment stage.
pub fn ray_box(origin:Vec3,dir:Vec3,box_min:Vec3,box_max:Vec3)->Option<(f32,f32)>{
 let (mut t_min,mut t_max)=(f32::MIN,f32::MAX);
 for i in 0..3{
  if dir[i].abs()<1e-8{
   if origin[i]<box_min[i]||origin[i]>box_max[i]{return None;}
  }else{
   let inv=1.0/dir[i];
   let (mut t0,mut t1)=((box_min[i]-origin[i])*inv,(box_max[i]-origin[i])*inv);
   if t0>t1{std::mem::swap(&mut t0,&mut t1);}
   t_min=t_min.max(t0);t_max=t_max.min(t1);
   if t_max<t_min{return None;}}}
 Some((t_min.max(0.0),t_max))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ray_hits_box(){let hit=ray_box([-2.0,0.5,0.5],[1.0,0.0,0.0],
   [0.0;3],[1.0;3]);assert_eq!(hit,Some((2.0,3.0)));}
 #[test] fn ray_misses(){assert_eq!(ray_box([-2.0,5.0,0.5],[1.0,0.0,0.0],
   [0.0;3],[1.0;3]),None);}}
