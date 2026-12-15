//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodySolverVertexBuffer.h` (Blender upstream 7d892b4e).
//! Vertex buffer descriptors for solver output (CPU buffer variant).
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodySolverVertexBuffer.h";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial: raw float* base pointer replaced by an owned Vec<f32> buffer with the same offset/stride addressing; descriptor, CPU descriptor and vertex/normal read-write implemented";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BufferTypes{CpuBuffer,Dx11Buffer,OpenClBuffer}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct VertexBufferDescriptor{
 pub has_vertex_positions:bool,pub has_normals:bool,
 pub vertex_offset:usize,pub vertex_stride:usize,
 pub normal_offset:usize,pub normal_stride:usize}
impl VertexBufferDescriptor{
 pub fn new()->Self{Self::default()}
 pub fn has_vertex_positions(&self)->bool{self.has_vertex_positions}
 pub fn has_normals(&self)->bool{self.has_normals}
 pub fn vertex_offset(&self)->usize{self.vertex_offset}
 pub fn vertex_stride(&self)->usize{self.vertex_stride}
 pub fn normal_offset(&self)->usize{self.normal_offset}
 pub fn normal_stride(&self)->usize{self.normal_stride}
}
/// btCPUVertexBufferDescriptor over an owned float buffer.
#[derive(Clone,Debug,PartialEq)]
pub struct CpuVertexBufferDescriptor{
 pub descriptor:VertexBufferDescriptor,
 pub base:Vec<f32>}
impl CpuVertexBufferDescriptor{
 pub fn new(base:Vec<f32>,vertex_offset:usize,vertex_stride:usize)->Self{
  Self{descriptor:VertexBufferDescriptor{has_vertex_positions:true,
   has_normals:false,vertex_offset,vertex_stride,
   normal_offset:0,normal_stride:0},base}}
 pub fn with_normals(base:Vec<f32>,vertex_offset:usize,vertex_stride:usize,
   normal_offset:usize,normal_stride:usize)->Self{
  Self{descriptor:VertexBufferDescriptor{has_vertex_positions:true,
   has_normals:true,vertex_offset,vertex_stride,
   normal_offset,normal_stride},base}}
 pub fn buffer_type(&self)->BufferTypes{BufferTypes::CpuBuffer}
 pub fn base_pointer(&self)->&[f32]{&self.base}
 fn read3(&self,offset:usize,stride:usize,index:usize)->Option<Vec3>{
  let base=offset+index*stride;
  if base+2>=self.base.len(){return None;}
  Some(Vec3::new(self.base[base] as f64,self.base[base+1] as f64,
   self.base[base+2] as f64))}
 fn write3(&mut self,offset:usize,stride:usize,index:usize,v:Vec3)->bool{
  let base=offset+index*stride;
  if base+2>=self.base.len(){return false;}
  self.base[base]=v.x as f32;self.base[base+1]=v.y as f32;
  self.base[base+2]=v.z as f32;true}
 pub fn vertex(&self,index:usize)->Option<Vec3>{
  if !self.descriptor.has_vertex_positions{return None;}
  self.read3(self.descriptor.vertex_offset,
   self.descriptor.vertex_stride,index)}
 pub fn set_vertex(&mut self,index:usize,v:Vec3)->bool{
  let (o,s)=(self.descriptor.vertex_offset,self.descriptor.vertex_stride);
  self.write3(o,s,index,v)}
 pub fn normal(&self,index:usize)->Option<Vec3>{
  if !self.descriptor.has_normals{return None;}
  self.read3(self.descriptor.normal_offset,
   self.descriptor.normal_stride,index)}
 pub fn set_normal(&mut self,index:usize,v:Vec3)->bool{
  let (o,s)=(self.descriptor.normal_offset,self.descriptor.normal_stride);
  self.write3(o,s,index,v)}
 /// Vertex count implied by buffer length and stride.
 pub fn vertex_count(&self)->usize{
  let d=&self.descriptor;
  if d.vertex_stride==0||self.base.len()<=d.vertex_offset{return 0;}
  (self.base.len()-d.vertex_offset)/d.vertex_stride}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn interleaved_position_normal(){
  // stride 6: xyz nxnynz per vertex.
  let mut buf=CpuVertexBufferDescriptor::with_normals(
   vec![0.0;12],0,6,3,6);
  assert_eq!(buf.buffer_type(),BufferTypes::CpuBuffer);
  assert!(buf.descriptor.has_normals());
  assert!(buf.set_vertex(1,Vec3::new(1.0,2.0,3.0)));
  assert!(buf.set_normal(1,Vec3::new(0.0,1.0,0.0)));
  assert_eq!(buf.vertex(1),Some(Vec3::new(1.0,2.0,3.0)));
  assert_eq!(buf.normal(1),Some(Vec3::new(0.0,1.0,0.0)));
  assert_eq!(buf.vertex_count(),2);
  assert!(!buf.set_vertex(5,Vec3::ZERO));
  assert_eq!(buf.vertex(5),None);}
 #[test] fn positions_only(){
  let buf=CpuVertexBufferDescriptor::new(vec![1.0,2.0,3.0,4.0,5.0,6.0],0,3);
  assert!(!buf.descriptor.has_normals());
  assert_eq!(buf.normal(0),None);
  assert_eq!(buf.vertex(1),Some(Vec3::new(4.0,5.0,6.0)));}
}
