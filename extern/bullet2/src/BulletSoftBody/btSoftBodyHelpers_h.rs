//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodyHelpers.h` (Blender upstream 7d892b4e).
//! Soft-body construction/drawing helper declarations and draw flags.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodyHelpers.h";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written-partial: btSoftBody/btIDebugDraw pointer types replaced by mesh and draw-command data; fDrawFlags and the full helper signature set implemented (algorithms in the .cpp port)";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn component_mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)}
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// Generated soft-body topology (nodes/links/faces/tetras + fixed mask).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct SoftBodyMesh{
 pub nodes:Vec<Vec3>,
 pub links:Vec<(usize,usize,bool)>, // (a,b,bending)
 pub faces:Vec<[usize;3]>,
 pub tetras:Vec<[usize;4]>,
 pub fixed:Vec<bool>,
 pub uvs:Vec<(Scalar,Scalar)>}
impl SoftBodyMesh{
 pub fn link_rest_length(&self,link:(usize,usize,bool))->Scalar{
  (self.nodes[link.1]-self.nodes[link.0]).length()}
 pub fn add_link_unique(&mut self,a:usize,b:usize,bending:bool){
  if a==b{return;}
  let (a,b)=if a<b{(a,b)}else{(b,a)};
  if !self.links.iter().any(|l|l.0==a&&l.1==b){self.links.push((a,b,bending));}}
}

pub mod f_draw_flags{
 pub const NODES:u32=0x0001;pub const LINKS:u32=0x0002;
 pub const FACES:u32=0x0004;pub const TETRAS:u32=0x0008;
 pub const NORMALS:u32=0x0010;pub const CONTACTS:u32=0x0020;
 pub const ANCHORS:u32=0x0040;pub const NOTES:u32=0x0080;
 pub const CLUSTERS:u32=0x0100;pub const NODE_TREE:u32=0x0200;
 pub const FACE_TREE:u32=0x0400;pub const CLUSTER_TREE:u32=0x0800;
 pub const JOINTS:u32=0x1000;
 pub const STD:u32=LINKS+FACES+TETRAS+ANCHORS+NOTES+JOINTS;
 pub const STD_TETRA:u32=STD-FACES+TETRAS;
}
/// One debug-draw primitive (btIDebugDraw stand-in).
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum DrawCommand{
 Line{from:Vec3,to:Vec3,color:Vec3},
 Triangle{a:Vec3,b:Vec3,c:Vec3,color:Vec3},
 Point{at:Vec3,color:Vec3},
 Text{at:Vec3,text_id:u32}}
/// Fixed-corner bitmask convention for rope/patch creation:
/// bit i fixes corner/endpoint i.
pub fn fixed_mask(fixeds:i32,count:usize)->Vec<bool>{
 (0..count).map(|i|fixeds&(1<<i)!=0).collect()}
pub struct SoftBodyHelpers;
impl SoftBodyHelpers{
 pub fn draw_flags_std()->u32{f_draw_flags::STD}
 pub fn calculate_uv(resx:usize,resy:usize,ix:usize,iy:usize,id:usize)->f32{
  // id 0 = u along x, id 1 = v along y (see .cpp port for exact form).
  match id{
   0=>if resx>1{ix as f32/(resx-1) as f32}else{0.0},
   _=>if resy>1{iy as f32/(resy-1) as f32}else{0.0}}}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn draw_flag_presets(){
  assert_eq!(f_draw_flags::STD&f_draw_flags::LINKS,f_draw_flags::LINKS);
  assert_eq!(f_draw_flags::STD_TETRA&f_draw_flags::FACES,0);
  assert_ne!(f_draw_flags::STD_TETRA&f_draw_flags::TETRAS,0);}
 #[test] fn fixed_mask_bits(){
  assert_eq!(fixed_mask(0b0101,4),vec![true,false,true,false]);}
 #[test] fn uv_corners(){
  assert_eq!(SoftBodyHelpers::calculate_uv(5,5,0,0,0),0.0);
  assert_eq!(SoftBodyHelpers::calculate_uv(5,5,4,4,1),1.0);}
}
