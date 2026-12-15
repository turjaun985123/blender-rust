//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_vertex_buffer.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_vertex_buffer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 315;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: staging/direct upload paths recorded; texel buffer view format from vertex format stand-in";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Usage{Static,Dynamic,Stream}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum Op{Allocate{size:usize},DirectUpload{size:usize},
  StagingUpload{size:usize},CopySub{dst:usize,src:usize,size:usize},
  Readback{size:usize},CreateBufferView{format:u32}}
#[derive(Clone,Copy,Debug)] pub struct CopyRange{pub src_offset:usize,pub dst_offset:usize,
  pub vertex_len:usize}
#[derive(Clone,Debug)] pub struct VertexBuffer{pub name:String,pub vertex_len:usize,
  pub stride:usize,pub format:u32,pub usage:Usage,pub handle:u64,pub buffer_view:u64,
  pub host_data:Vec<u8>,pub device_data:Vec<u8>,pub dirty:bool,pub host_visible:bool,
  pub ops:Vec<Op>}
impl VertexBuffer{
  pub fn new(vertex_len:usize,stride:usize,format:u32,usage:Usage,name:&str)->Self{
    let size=vertex_len*stride;
    Self{name:name.into(),vertex_len,stride,format,usage,handle:0,buffer_view:0,
      host_data:vec![0;size],device_data:vec![0;size],dirty:true,
      host_visible:matches!(usage,Usage::Stream),ops:vec![]}}
  pub fn size(&self)->usize{self.vertex_len*self.stride}
  pub fn allocate(&mut self,next_handle:u64){if self.handle==0{self.handle=next_handle;
    self.ops.push(Op::Allocate{size:self.size()});}}
  pub fn to_vk_format(&self)->u32{self.format}
  pub fn update_sub(&mut self,start:usize,data:&[u8])->bool{
    if start+data.len()>self.size(){return false;}
    self.host_data[start..start+data.len()].copy_from_slice(data);
    self.dirty=true;true}
  pub fn upload_data_direct(&mut self)->bool{
    self.device_data.copy_from_slice(&self.host_data);
    self.ops.push(Op::DirectUpload{size:self.size()});self.dirty=false;true}
  pub fn upload_data_via_staging(&mut self)->bool{
    self.device_data.copy_from_slice(&self.host_data);
    self.ops.push(Op::StagingUpload{size:self.size()});self.dirty=false;true}
  pub fn upload_data(&mut self)->bool{
    if self.host_visible{self.upload_data_direct()}
    else{self.upload_data_via_staging()}}
  pub fn ensure_updated(&mut self){if self.dirty{self.upload_data();}}
  pub fn copy_sub(&mut self,src:&VertexBuffer,ranges:&[CopyRange]){
    for r in ranges{let size=r.vertex_len*self.stride;
      let n=size.min(src.device_data.len().saturating_sub(r.src_offset))
        .min(self.device_data.len().saturating_sub(r.dst_offset));
      let chunk=src.device_data[r.src_offset..r.src_offset+n].to_vec();
      self.device_data[r.dst_offset..r.dst_offset+n].copy_from_slice(&chunk);
      self.ops.push(Op::CopySub{dst:r.dst_offset,src:r.src_offset,size:n});}}
  pub fn read(&mut self,out:&mut [u8])->bool{let n=out.len().min(self.size());
    out[..n].copy_from_slice(&self.device_data[..n]);
    self.ops.push(Op::Readback{size:n});true}
  pub fn ensure_buffer_view(&mut self,next_handle:u64){
    if self.buffer_view==0{self.buffer_view=next_handle;
      self.ops.push(Op::CreateBufferView{format:self.format});}}
  pub fn bind_as_ssbo(&mut self,_binding:u32){self.ensure_updated();}
  pub fn bind_as_texture(&mut self,_binding:u32,next_view:u64){
    self.ensure_updated();self.ensure_buffer_view(next_view);}
  pub fn destroy(&mut self,discard:&mut Vec<u64>){
    if self.buffer_view!=0{discard.push(self.buffer_view);self.buffer_view=0;}
    if self.handle!=0{discard.push(self.handle);self.handle=0;}} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn upload_paths(){let mut s=VertexBuffer::new(2,4,44,Usage::Stream,"s");
  s.allocate(1);s.update_sub(0,&[1,2,3,4]);s.ensure_updated();
  assert!(s.ops.contains(&Op::DirectUpload{size:8}));
  let mut d=VertexBuffer::new(2,4,44,Usage::Static,"d");d.allocate(2);
  d.copy_sub(&s,&[CopyRange{src_offset:0,dst_offset:4,vertex_len:1}]);
  assert_eq!(&d.device_data[4..8],&[1,2,3,4]);
  d.bind_as_texture(0,9);assert_eq!(d.buffer_view,9);}
}
