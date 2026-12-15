//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_to_string.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_to_string.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type VkResult=i32;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Extent2D{pub width:u32,pub height:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Extent3D{pub width:u32,pub height:u32,pub depth:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Offset2D{pub x:i32,pub y:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Offset3D{pub x:i32,pub y:i32,pub z:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Rect2D{pub offset:Offset2D,pub extent:Extent2D}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct BufferCopy{pub src_offset:u64,pub dst_offset:u64,pub size:u64}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ImageSubresourceLayers{
  pub aspect_mask:u32,pub mip_level:u32,pub base_array_layer:u32,pub layer_count:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ImageSubresourceRange{
  pub aspect_mask:u32,pub base_mip_level:u32,pub level_count:u32,
  pub base_array_layer:u32,pub layer_count:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ClearDepthStencilValue{pub depth:f32,pub stencil:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct ClearAttachment{
  pub aspect_mask:u32,pub color_attachment:u32,pub clear_value:[f32;4]}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ClearRect{
  pub rect:Rect2D,pub base_array_layer:u32,pub layer_count:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct MemoryBarrier{
  pub src_access_mask:u32,pub dst_access_mask:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct BufferMemoryBarrier{
  pub src_access_mask:u32,pub dst_access_mask:u32,pub src_queue_family:u32,
  pub dst_queue_family:u32,pub buffer:u64,pub offset:u64,pub size:u64}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ImageMemoryBarrier{
  pub src_access_mask:u32,pub dst_access_mask:u32,pub old_layout:u32,pub new_layout:u32,
  pub src_queue_family:u32,pub dst_queue_family:u32,pub image:u64,
  pub subresource_range:ImageSubresourceRange}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct BufferImageCopy{
  pub buffer_offset:u64,pub buffer_row_length:u32,pub buffer_image_height:u32,
  pub image_subresource:ImageSubresourceLayers,pub image_offset:Offset3D,pub image_extent:Extent3D}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ImageCopy{
  pub src_subresource:ImageSubresourceLayers,pub src_offset:Offset3D,
  pub dst_subresource:ImageSubresourceLayers,pub dst_offset:Offset3D,pub extent:Extent3D}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct ImageBlit{
  pub src_subresource:ImageSubresourceLayers,pub src_offsets:[Offset3D;2],
  pub dst_subresource:ImageSubresourceLayers,pub dst_offsets:[Offset3D;2]}
#[derive(Clone,Debug,Default)] pub struct RenderingAttachmentInfo{pub image_view:u64,
  pub image_layout:u32,pub resolve_mode:u32,pub resolve_image_view:u64,
  pub resolve_image_layout:u32,pub load_op:u32,pub store_op:u32,pub clear_value:[f32;4]}
#[derive(Clone,Debug,Default)] pub struct RenderingInfo{pub flags:u32,pub render_area:Rect2D,
  pub layer_count:u32,pub view_mask:u32,pub color_attachments:Vec<RenderingAttachmentInfo>,
  pub depth_attachment:Option<RenderingAttachmentInfo>,
  pub stencil_attachment:Option<RenderingAttachmentInfo>}
#[derive(Clone,Debug,Default)] pub struct RenderPassBeginInfo{pub render_pass:u64,
  pub framebuffer:u64,pub render_area:Rect2D,pub clear_values:Vec<[f32;4]>}
pub fn indent(level:i32)->String{"  ".repeat(level.max(0)as usize)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn structs_default(){let r=Rect2D::default();assert_eq!(r.extent.width,0);
  assert_eq!(indent(2),"    ");assert_eq!(indent(-1),"");}}
