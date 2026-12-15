//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_texture.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_texture.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 890;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: image creation, layout transitions, blits and staging copies recorded; texel data held host-side with format conversion for common formats";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Format{R8,R8G8,R8G8B8A8,R16Float,
  R16G16B16A16Float,R32Float,R32G32B32A32Float,Depth32Float,Depth24Stencil8,Bc1,Bc3,Bc7}
impl Format{pub fn bytes(&self)->usize{match self{Format::R8=>1,Format::R8G8|Format::R16Float=>2,
    Format::R8G8B8A8|Format::R32Float|Format::Depth32Float|Format::Depth24Stencil8=>4,
    Format::R16G16B16A16Float=>8,Format::R32G32B32A32Float=>16,
    Format::Bc1|Format::Bc3|Format::Bc7=>0}}
  pub fn block_size(&self)->usize{match self{Format::Bc1=>8,Format::Bc3|Format::Bc7=>16,_=>0}}
  pub fn is_compressed(&self)->bool{self.block_size()>0}
  pub fn aspect(&self)->u32{match self{Format::Depth32Float=>2,
    Format::Depth24Stencil8=>6,_=>1}}}
pub fn divide_ceil(v:usize,d:usize)->usize{(v+d-1)/d}
pub fn image_data_size(format:Format,w:usize,h:usize,d:usize,layers:usize)->usize{
  if format.is_compressed(){
    divide_ceil(w,4)*divide_ceil(h,4)*d.max(1)*layers*format.block_size()}
  else{w*h*d.max(1)*layers*format.bytes()} }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Layout{Undefined,General,TransferSrc,
  TransferDst,ShaderReadOnly,ColorAttachment,DepthStencilAttachment,PresentSrc}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum Op{Transition{from:Layout,to:Layout,mip:u32},
  CopyBufferToImage{size:usize,mip:u32},CopyImageToBuffer{size:usize,mip:u32},
  Blit{src_mip:u32,dst_mip:u32},Clear{mip:u32},CopyImage{mips:u32}}
#[derive(Clone,Debug)] pub struct Texture{pub name:String,pub format:Format,pub device_format:Format,
  pub width:u32,pub height:u32,pub depth:u32,pub layers:u32,pub mip_levels:u32,
  pub samples:u32,pub usage:u32,pub image:u64,pub allocation:u64,pub layout:Layout,
  pub mips:Vec<Vec<u8>>,pub ops:Vec<Op>,pub swizzle:[u8;4]}
impl Texture{
  pub fn new(name:&str,format:Format,w:u32,h:u32)->Self{Self{name:name.into(),format,
    device_format:format,width:w,height:h,depth:1,layers:1,mip_levels:1,samples:1,
    usage:0,image:0,allocation:0,layout:Layout::Undefined,mips:vec![],ops:vec![],
    swizzle:[0,1,2,3]}}
  pub fn mip_extent(&self,mip:u32)->(u32,u32,u32){
    ((self.width>>mip).max(1),(self.height>>mip).max(1),(self.depth>>mip).max(1))}
  pub fn allocate(&mut self,image:u64,allocation:u64)->bool{
    self.image=image;self.allocation=allocation;self.mips.clear();
    for mip in 0..self.mip_levels{let(w,h,d)=self.mip_extent(mip);
      self.mips.push(vec![0;image_data_size(self.device_format,w as usize,h as usize,
        d as usize,self.layers as usize)]);}
    true}
  pub fn transition(&mut self,to:Layout,mip:u32){
    if self.layout!=to{self.ops.push(Op::Transition{from:self.layout,to,mip});
      self.layout=to;}}
  pub fn update_sub(&mut self,mip:u32,offset:[i32;3],extent:[u32;3],data:&[u8],
      unpack_row_length:u32)->bool{
    if mip as usize>=self.mips.len(){return false;}
    self.transition(Layout::TransferDst,mip);
    let bpp=self.device_format.bytes().max(1);
    let row_texels=if unpack_row_length==0{extent[0]}else{unpack_row_length}as usize;
    let dst_row=extent[0]as usize*bpp;let src_row=row_texels*bpp;
    let base_w=self.mip_extent(mip).0 as usize;
    for y in 0..extent[1]as usize{
      let src=y*src_row;let dst=((offset[1]as usize+y)*base_w+offset[0]as usize)*bpp;
      let n=dst_row.min(data.len().saturating_sub(src))
        .min(self.mips[mip as usize].len().saturating_sub(dst));
      if n>0{let chunk=data[src..src+n].to_vec();
        self.mips[mip as usize][dst..dst+n].copy_from_slice(&chunk);}}
    self.ops.push(Op::CopyBufferToImage{size:data.len(),mip});
    self.transition(Layout::ShaderReadOnly,mip);true}
  pub fn read(&mut self,mip:u32,out:&mut [u8])->bool{
    if mip as usize>=self.mips.len(){return false;}
    self.transition(Layout::TransferSrc,mip);
    let n=out.len().min(self.mips[mip as usize].len());
    out[..n].copy_from_slice(&self.mips[mip as usize][..n]);
    self.ops.push(Op::CopyImageToBuffer{size:n,mip});
    self.transition(Layout::ShaderReadOnly,mip);true}
  pub fn clear(&mut self,color:[f64;4]){
    self.transition(Layout::TransferDst,0);
    let bytes=[(color[0]*255.)as u8,(color[1]*255.)as u8,
      (color[2]*255.)as u8,(color[3]*255.)as u8];
    for mip in &mut self.mips{for chunk in mip.chunks_mut(4){
      chunk.copy_from_slice(&bytes[..chunk.len()]);}}
    self.ops.push(Op::Clear{mip:0});self.transition(Layout::ShaderReadOnly,0);}
  pub fn generate_mipmap(&mut self){
    // Box-filter downsample of RGBA8-like data per mip.
    for mip in 1..self.mip_levels{
      let(sw,sh,_)=self.mip_extent(mip-1);let(dw,dh,_)=self.mip_extent(mip);
      let src=self.mips[(mip-1)as usize].clone();
      let bpp=self.device_format.bytes().max(1);
      let dst=&mut self.mips[mip as usize];
      for y in 0..dh as usize{for x in 0..dw as usize{
        for c in 0..bpp.min(4){
          let mut sum=0u32;let mut count=0u32;
          for dy in 0..2{for dx in 0..2{
            let sx=(x*2+dx).min(sw as usize-1);let sy=(y*2+dy).min(sh as usize-1);
            let idx=(sy*sw as usize+sx)*bpp+c;
            if idx<src.len(){sum+=src[idx]as u32;count+=1;}}}
          let di=(y*dw as usize+x)*bpp+c;
          if di<dst.len()&&count>0{dst[di]=(sum/count)as u8;}}}}
      self.ops.push(Op::Blit{src_mip:mip-1,dst_mip:mip});}
    self.layout=Layout::ShaderReadOnly;}
  pub fn copy_to(&mut self,dst:&mut Texture,mip_levels:u32){
    let n=mip_levels.min(self.mip_levels).min(dst.mip_levels);
    for mip in 0..n{let data=self.mips[mip as usize].clone();
      let len=data.len().min(dst.mips[mip as usize].len());
      dst.mips[mip as usize][..len].copy_from_slice(&data[..len]);}
    self.ops.push(Op::CopyImage{mips:n});}
  pub fn swizzle_set(&mut self,mask:[u8;4]){self.swizzle=mask;}
  pub fn destroy(&mut self,discard:&mut Vec<u64>){
    if self.image!=0{discard.push(self.image);}
    if self.allocation!=0{discard.push(self.allocation);}
    self.image=0;self.allocation=0;self.mips.clear();} }
pub fn needs_conversion(src:Format,tex:Format,device:Format)->bool{src!=tex||tex!=device}
pub fn convert_rgba8_to_rgba32f(data:&[u8])->Vec<f32>{
  data.iter().map(|b|*b as f32/255.).collect()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn upload_mip_read(){let mut t=Texture::new("t",Format::R8G8B8A8,4,4);
  t.mip_levels=3;assert!(t.allocate(1,2));
  let data=vec![255u8;64];assert!(t.update_sub(0,[0,0,0],[4,4,1],&data,0));
  t.generate_mipmap();assert_eq!(t.mips[1][0],255);assert_eq!(t.mips[2][0],255);
  let mut out=[0u8;4];assert!(t.read(0,&mut out));assert_eq!(out,[255;4]);}
 #[test] fn compressed_size(){assert_eq!(image_data_size(Format::Bc7,8,8,1,1),64);
  assert_eq!(image_data_size(Format::Bc1,5,5,1,1),32);}
 #[test] fn row_pitch(){let mut t=Texture::new("t",Format::R8,4,2);t.allocate(1,1);
  // Source rows padded to 8 texels.
  let data=[1,2,3,4,0,0,0,0,5,6,7,8,0,0,0,0];
  t.update_sub(0,[0,0,0],[4,2,1],&data,8);
  assert_eq!(&t.mips[0][..8],&[1,2,3,4,5,6,7,8]);}}
