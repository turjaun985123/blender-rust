//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_texture.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_texture.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 197;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: image/view handles stand-ins; Texture base fields modelled locally";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct VkImageViewFlags(pub u32);
impl VkImageViewFlags{pub const DEFAULT:Self=Self(0);
  pub const NO_SWIZZLING:Self=Self(1<<0);pub const FOR_STORAGE_IMAGE:Self=Self(1<<1);
  pub fn contains(&self,other:Self)->bool{self.0&other.0==other.0}}
impl std::ops::BitOr for VkImageViewFlags{type Output=Self;
  fn bitor(self,rhs:Self)->Self{Self(self.0|rhs.0)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ImageViewArrayed{DontCare,Arrayed,NonArrayed}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum TextureKind{Texture1D,Texture2D,Texture3D,
  Cube,Texture1DArray,Texture2DArray,CubeArray}
impl TextureKind{pub fn vk_image_type(&self)->u32{match self{
    TextureKind::Texture1D|TextureKind::Texture1DArray=>0,
    TextureKind::Texture3D=>2,_=>1}}
  pub fn is_arrayed(&self)->bool{matches!(self,TextureKind::Texture1DArray
    |TextureKind::Texture2DArray|TextureKind::CubeArray|TextureKind::Cube)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum TextureFormat{Invalid,R8,R8G8,R8G8B8A8,
  R16Float,R16G16B16A16Float,R32Float,R32G32B32A32Float,Depth16,Depth24,Depth32Float,
  Depth24Stencil8,Depth32FloatStencil8,Stencil8,Bc1,Bc3,Bc7}
impl TextureFormat{
  pub fn bytes_per_texel(&self)->usize{match self{TextureFormat::Invalid=>0,
    TextureFormat::R8|TextureFormat::Stencil8=>1,
    TextureFormat::R8G8|TextureFormat::R16Float|TextureFormat::Depth16=>2,
    TextureFormat::R8G8B8A8|TextureFormat::R32Float|TextureFormat::Depth24
      |TextureFormat::Depth32Float|TextureFormat::Depth24Stencil8=>4,
    TextureFormat::R16G16B16A16Float|TextureFormat::Depth32FloatStencil8=>8,
    TextureFormat::R32G32B32A32Float=>16,
    TextureFormat::Bc1=>0,TextureFormat::Bc3|TextureFormat::Bc7=>0}}
  pub fn is_depth(&self)->bool{matches!(self,TextureFormat::Depth16|TextureFormat::Depth24
    |TextureFormat::Depth32Float|TextureFormat::Depth24Stencil8
    |TextureFormat::Depth32FloatStencil8)}
  pub fn has_stencil(&self)->bool{matches!(self,TextureFormat::Depth24Stencil8
    |TextureFormat::Depth32FloatStencil8|TextureFormat::Stencil8)}
  pub fn is_compressed(&self)->bool{matches!(self,TextureFormat::Bc1|TextureFormat::Bc3|TextureFormat::Bc7)}
  pub fn aspect_flags(&self)->u32{let mut f=0;
    if self.is_depth(){f|=0x2;} if self.has_stencil(){f|=0x4;}
    if f==0{f=0x1;} f} }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Extent3D{pub width:u32,pub height:u32,pub depth:u32}
#[derive(Clone,Debug)] pub struct ImageView{pub handle:u64,pub arrayed:ImageViewArrayed,
  pub flags:VkImageViewFlags,pub base_mip:u32,pub mip_count:u32,pub base_layer:u32,pub layer_count:u32}
#[derive(Clone,Debug)] pub struct VkTexture{pub name:String,pub kind:TextureKind,
  pub format:TextureFormat,pub device_format:TextureFormat,pub extent:Extent3D,
  pub mip_levels:u32,pub layers:u32,pub samples:u32,pub usage:u32,
  pub image_handle:u64,pub resource_handle:u64,pub allocation:u64,
  pub swizzle:[u8;4],pub views:Vec<ImageView>,pub is_swapchain:bool,pub data:Vec<u8>}
impl VkTexture{
  pub fn new(name:&str)->Self{Self{name:name.into(),kind:TextureKind::Texture2D,
    format:TextureFormat::Invalid,device_format:TextureFormat::Invalid,
    extent:Default::default(),mip_levels:1,layers:1,samples:1,usage:0,
    image_handle:0,resource_handle:0,allocation:0,swizzle:[0,1,2,3],
    views:vec![],is_swapchain:false,data:vec![]}}
  pub fn mip_size(&self,mip:u32)->Extent3D{Extent3D{
    width:(self.extent.width>>mip).max(1),height:(self.extent.height>>mip).max(1),
    depth:(self.extent.depth>>mip).max(1)}}
  pub fn vk_extent_3d(&self,mip:u32)->Extent3D{self.mip_size(mip)}
  pub fn swizzle_set(&mut self,mask:[u8;4]){self.swizzle=mask;
    self.views.retain(|v|v.flags.contains(VkImageViewFlags::NO_SWIZZLING));}
  pub fn image_view_get(&mut self,arrayed:ImageViewArrayed,flags:VkImageViewFlags,
      next_handle:u64)->&ImageView{
    if let Some(i)=self.views.iter().position(|v|v.arrayed==arrayed&&v.flags==flags){
      return &self.views[i];}
    self.views.push(ImageView{handle:next_handle,arrayed,flags,base_mip:0,
      mip_count:self.mip_levels,base_layer:0,layer_count:self.layers});
    self.views.last().unwrap()}
  pub fn init_swapchain(&mut self,image:u64,resource:u64,format:TextureFormat){
    self.image_handle=image;self.resource_handle=resource;
    self.format=format;self.device_format=format;self.is_swapchain=true;}
  pub fn max_mip_levels(extent:Extent3D)->u32{
    let m=extent.width.max(extent.height).max(extent.depth).max(1);
    32-m.leading_zeros()} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn formats_and_mips(){assert_eq!(TextureFormat::R8G8B8A8.bytes_per_texel(),4);
  assert_eq!(TextureFormat::Depth24Stencil8.aspect_flags(),0x6);
  assert_eq!(VkTexture::max_mip_levels(Extent3D{width:256,height:128,depth:1}),9);
  let mut t=VkTexture::new("t");t.extent=Extent3D{width:64,height:32,depth:1};
  assert_eq!(t.mip_size(2).width,16);
  let h=t.image_view_get(ImageViewArrayed::DontCare,VkImageViewFlags::DEFAULT,5).handle;
  assert_eq!(h,5);assert_eq!(t.views.len(),1);}}
