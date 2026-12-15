//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_to_string.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_to_string.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 983;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: generated struct printers cover the declared Vulkan structs with local stand-in types";

pub fn to_string_shader_type(t:u32)->&'static str{match t{
  0=>"float",1=>"vec2",2=>"vec3",3=>"vec4",4=>"int",5=>"ivec2",6=>"ivec3",7=>"ivec4",
  8=>"uint",9=>"uvec2",10=>"uvec3",11=>"uvec4",12=>"bool",13=>"mat3",14=>"mat4",
  _=>"unknown"}}
pub fn to_string_result(r:i32)->&'static str{match r{
  0=>"VK_SUCCESS",1=>"VK_NOT_READY",2=>"VK_TIMEOUT",3=>"VK_EVENT_SET",4=>"VK_EVENT_RESET",
  5=>"VK_INCOMPLETE",-1=>"VK_ERROR_OUT_OF_HOST_MEMORY",-2=>"VK_ERROR_OUT_OF_DEVICE_MEMORY",
  -3=>"VK_ERROR_INITIALIZATION_FAILED",-4=>"VK_ERROR_DEVICE_LOST",
  -5=>"VK_ERROR_MEMORY_MAP_FAILED",-6=>"VK_ERROR_LAYER_NOT_PRESENT",
  -7=>"VK_ERROR_EXTENSION_NOT_PRESENT",-8=>"VK_ERROR_FEATURE_NOT_PRESENT",
  -9=>"VK_ERROR_INCOMPATIBLE_DRIVER",-10=>"VK_ERROR_TOO_MANY_OBJECTS",
  -11=>"VK_ERROR_FORMAT_NOT_SUPPORTED",-12=>"VK_ERROR_FRAGMENTED_POOL",
  -13=>"VK_ERROR_UNKNOWN",-1000001004=>"VK_ERROR_SURFACE_LOST_KHR",
  -1000001001=>"VK_ERROR_NATIVE_WINDOW_IN_USE_KHR",-1000003001=>"VK_SUBOPTIMAL_KHR",
  -1000011001=>"VK_ERROR_OUT_OF_POOL_MEMORY",-1000012001=>"VK_ERROR_INVALID_EXTERNAL_HANDLE",
  -1000161000=>"VK_ERROR_FRAGMENTATION",-1000257000=>"VK_ERROR_INVALID_OPAQUE_CAPTURE_ADDRESS",
  -1000069000=>"VK_ERROR_PIPELINE_COMPILE_REQUIRED",
  _=>"VK_ERROR_UNKNOWN"}}
pub fn to_string_handle(handle:u64)->String{format!("0x{:x}",handle)}
pub fn to_string_buffer(h:u64)->String{to_string_handle(h)}
pub fn to_string_image(h:u64)->String{to_string_handle(h)}
pub fn to_string_image_view(h:u64)->String{to_string_handle(h)}
pub fn to_string_descriptor_set(h:u64)->String{to_string_handle(h)}
pub fn to_string_pipeline(h:u64)->String{to_string_handle(h)}
pub fn to_string_pipeline_layout(h:u64)->String{to_string_handle(h)}
pub fn to_string_render_pass(h:u64)->String{to_string_handle(h)}
pub fn to_string_framebuffer(h:u64)->String{to_string_handle(h)}
pub fn to_string_attachment_load_op(v:u32)->&'static str{match v{
  0=>"VK_ATTACHMENT_LOAD_OP_LOAD",1=>"VK_ATTACHMENT_LOAD_OP_CLEAR",
  2=>"VK_ATTACHMENT_LOAD_OP_DONT_CARE",_=>"VK_ATTACHMENT_LOAD_OP_UNKNOWN"}}
pub fn to_string_attachment_store_op(v:u32)->&'static str{match v{
  0=>"VK_ATTACHMENT_STORE_OP_STORE",1=>"VK_ATTACHMENT_STORE_OP_DONT_CARE",
  1000301000=>"VK_ATTACHMENT_STORE_OP_NONE_KHR",_=>"VK_ATTACHMENT_STORE_OP_UNKNOWN"}}
pub fn to_string_filter(v:u32)->&'static str{match v{0=>"VK_FILTER_NEAREST",
  1=>"VK_FILTER_LINEAR",_=>"VK_FILTER_UNKNOWN"}}
pub fn to_string_image_layout(v:u32)->&'static str{match v{
  0=>"VK_IMAGE_LAYOUT_UNDEFINED",1=>"VK_IMAGE_LAYOUT_GENERAL",
  2=>"VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL",
  1000241000=>"VK_IMAGE_LAYOUT_RENDERING_LOCAL_READ_KHR",
  3=>"VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL",
  4=>"VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL",
  5=>"VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL",
  6=>"VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL",7=>"VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL",
  8=>"VK_IMAGE_LAYOUT_PREINITIALIZED",
  1000117000=>"VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL",
  1000117001=>"VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL",
  1000241001=>"VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL",
  1000241002=>"VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_OPTIMAL",
  1000241003=>"VK_IMAGE_LAYOUT_STENCIL_ATTACHMENT_OPTIMAL",
  1000241004=>"VK_IMAGE_LAYOUT_STENCIL_READ_ONLY_OPTIMAL",
  1000001002=>"VK_IMAGE_LAYOUT_PRESENT_SRC_KHR",_=>"VK_IMAGE_LAYOUT_UNKNOWN"}}
pub fn to_string_index_type(v:u32)->&'static str{match v{0=>"VK_INDEX_TYPE_UINT16",
  1=>"VK_INDEX_TYPE_UINT32",1000165000=>"VK_INDEX_TYPE_UINT8_EXT",
  _=>"VK_INDEX_TYPE_UNKNOWN"}}
pub fn to_string_object_type(v:u32)->&'static str{match v{
  0=>"VK_OBJECT_TYPE_UNKNOWN",1=>"VK_OBJECT_TYPE_INSTANCE",
  2=>"VK_OBJECT_TYPE_PHYSICAL_DEVICE",3=>"VK_OBJECT_TYPE_DEVICE",
  4=>"VK_OBJECT_TYPE_QUEUE",5=>"VK_OBJECT_TYPE_SEMAPHORE",
  6=>"VK_OBJECT_TYPE_COMMAND_BUFFER",7=>"VK_OBJECT_TYPE_FENCE",
  8=>"VK_OBJECT_TYPE_DEVICE_MEMORY",9=>"VK_OBJECT_TYPE_BUFFER",
  10=>"VK_OBJECT_TYPE_IMAGE",11=>"VK_OBJECT_TYPE_EVENT",
  12=>"VK_OBJECT_TYPE_QUERY_POOL",13=>"VK_OBJECT_TYPE_BUFFER_VIEW",
  14=>"VK_OBJECT_TYPE_IMAGE_VIEW",15=>"VK_OBJECT_TYPE_SHADER_MODULE",
  16=>"VK_OBJECT_TYPE_PIPELINE_CACHE",17=>"VK_OBJECT_TYPE_PIPELINE_LAYOUT",
  18=>"VK_OBJECT_TYPE_RENDER_PASS",19=>"VK_OBJECT_TYPE_PIPELINE",
  20=>"VK_OBJECT_TYPE_DESCRIPTOR_SET_LAYOUT",21=>"VK_OBJECT_TYPE_SAMPLER",
  22=>"VK_OBJECT_TYPE_DESCRIPTOR_POOL",23=>"VK_OBJECT_TYPE_DESCRIPTOR_SET",
  24=>"VK_OBJECT_TYPE_FRAMEBUFFER",25=>"VK_OBJECT_TYPE_COMMAND_POOL",
  1000156000=>"VK_OBJECT_TYPE_SAMPLER_YCBCR_CONVERSION",
  1000085000=>"VK_OBJECT_TYPE_DESCRIPTOR_UPDATE_TEMPLATE",
  1000001000=>"VK_OBJECT_TYPE_SWAPCHAIN_KHR",_=>"VK_OBJECT_TYPE_UNKNOWN"}}
pub fn to_string_pipeline_bind_point(v:u32)->&'static str{match v{
  0=>"VK_PIPELINE_BIND_POINT_GRAPHICS",1=>"VK_PIPELINE_BIND_POINT_COMPUTE",
  1000165000=>"VK_PIPELINE_BIND_POINT_RAY_TRACING_KHR",_=>"VK_PIPELINE_BIND_POINT_UNKNOWN"}}
pub fn to_string_resolve_mode(v:u32)->&'static str{match v{
  0=>"VK_RESOLVE_MODE_NONE",1=>"VK_RESOLVE_MODE_SAMPLE_ZERO_BIT",
  2=>"VK_RESOLVE_MODE_AVERAGE_BIT",4=>"VK_RESOLVE_MODE_MIN_BIT",
  8=>"VK_RESOLVE_MODE_MAX_BIT",_=>"VK_RESOLVE_MODE_UNKNOWN"}}
pub fn to_string_subpass_contents(v:u32)->&'static str{match v{
  0=>"VK_SUBPASS_CONTENTS_INLINE",1=>"VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS",
  _=>"VK_SUBPASS_CONTENTS_UNKNOWN"}}
fn flags_to_string(flags:u32,table:&[(u32,&str)])->String{
  if flags==0{return "0".into();}
  let mut parts=vec![];let mut rest=flags;
  for(bit,name)in table{if flags&bit!=0{parts.push(*name);rest&=!bit;}}
  if rest!=0{parts.push("UNKNOWN_BITS");}
  parts.join(" | ") }
pub fn to_string_vk_access_flags(f:u32)->String{flags_to_string(f,&[
  (0x1,"VK_ACCESS_INDIRECT_COMMAND_READ_BIT"),(0x2,"VK_ACCESS_INDEX_READ_BIT"),
  (0x4,"VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT"),(0x8,"VK_ACCESS_UNIFORM_READ_BIT"),
  (0x10,"VK_ACCESS_INPUT_ATTACHMENT_READ_BIT"),(0x20,"VK_ACCESS_SHADER_READ_BIT"),
  (0x40,"VK_ACCESS_SHADER_WRITE_BIT"),(0x80,"VK_ACCESS_COLOR_ATTACHMENT_READ_BIT"),
  (0x100,"VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT"),
  (0x200,"VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT"),
  (0x400,"VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT"),
  (0x800,"VK_ACCESS_TRANSFER_READ_BIT"),(0x1000,"VK_ACCESS_TRANSFER_WRITE_BIT"),
  (0x2000,"VK_ACCESS_HOST_READ_BIT"),(0x4000,"VK_ACCESS_HOST_WRITE_BIT"),
  (0x8000,"VK_ACCESS_MEMORY_READ_BIT"),(0x10000,"VK_ACCESS_MEMORY_WRITE_BIT")])}
pub fn to_string_vk_dependency_flags(f:u32)->String{flags_to_string(f,&[
  (0x1,"VK_DEPENDENCY_BY_REGION_BIT"),(0x2,"VK_DEPENDENCY_DEVICE_GROUP_BIT"),
  (0x4,"VK_DEPENDENCY_VIEW_LOCAL_BIT")])}
pub fn to_string_vk_image_aspect_flags(f:u32)->String{flags_to_string(f,&[
  (0x1,"VK_IMAGE_ASPECT_COLOR_BIT"),(0x2,"VK_IMAGE_ASPECT_DEPTH_BIT"),
  (0x4,"VK_IMAGE_ASPECT_STENCIL_BIT"),(0x8,"VK_IMAGE_ASPECT_METADATA_BIT"),
  (0x10,"VK_IMAGE_ASPECT_PLANE_0_BIT"),(0x20,"VK_IMAGE_ASPECT_PLANE_1_BIT"),
  (0x40,"VK_IMAGE_ASPECT_PLANE_2_BIT")])}
pub fn to_string_vk_pipeline_stage_flags(f:u32)->String{flags_to_string(f,&[
  (0x1,"VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT"),(0x2,"VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT"),
  (0x4,"VK_PIPELINE_STAGE_VERTEX_INPUT_BIT"),(0x8,"VK_PIPELINE_STAGE_VERTEX_SHADER_BIT"),
  (0x10,"VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT"),
  (0x20,"VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT"),
  (0x40,"VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT"),
  (0x80,"VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT"),
  (0x100,"VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT"),
  (0x200,"VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT"),
  (0x400,"VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT"),
  (0x800,"VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT"),(0x1000,"VK_PIPELINE_STAGE_TRANSFER_BIT"),
  (0x2000,"VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT"),(0x4000,"VK_PIPELINE_STAGE_HOST_BIT"),
  (0x8000,"VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT"),(0x10000,"VK_PIPELINE_STAGE_ALL_COMMANDS_BIT")])}
pub fn to_string_vk_rendering_flags(f:u32)->String{flags_to_string(f,&[
  (0x1,"VK_RENDERING_CONTENTS_SECONDARY_COMMAND_BUFFERS_BIT"),
  (0x2,"VK_RENDERING_SUSPENDING_BIT"),(0x4,"VK_RENDERING_RESUMING_BIT"),
  (0x8,"VK_RENDERING_ENABLE_LEGACY_DITHERING_BIT_EXT")])}
pub fn to_string_vk_shader_stage_flags(f:u32)->String{flags_to_string(f,&[
  (0x1,"VK_SHADER_STAGE_VERTEX_BIT"),(0x2,"VK_SHADER_STAGE_TESSELLATION_CONTROL_BIT"),
  (0x4,"VK_SHADER_STAGE_TESSELLATION_EVALUATION_BIT"),(0x8,"VK_SHADER_STAGE_GEOMETRY_BIT"),
  (0x10,"VK_SHADER_STAGE_FRAGMENT_BIT"),(0x20,"VK_SHADER_STAGE_COMPUTE_BIT"),
  (0x1f,"VK_SHADER_STAGE_ALL_GRAPHICS"),(0x7fffffff,"VK_SHADER_STAGE_ALL")])}
fn ind(level:i32)->String{"  ".repeat(level.max(0)as usize)}
#[derive(Clone,Copy,Default)] pub struct Extent2D{pub width:u32,pub height:u32}
#[derive(Clone,Copy,Default)] pub struct Extent3D{pub width:u32,pub height:u32,pub depth:u32}
#[derive(Clone,Copy,Default)] pub struct Offset2D{pub x:i32,pub y:i32}
#[derive(Clone,Copy,Default)] pub struct Offset3D{pub x:i32,pub y:i32,pub z:i32}
#[derive(Clone,Copy,Default)] pub struct Rect2D{pub offset:Offset2D,pub extent:Extent2D}
pub fn to_string_extent2d(v:&Extent2D,level:i32)->String{format!(
  "{}VkExtent2D{{width={},height={}}}",ind(level),v.width,v.height)}
pub fn to_string_extent3d(v:&Extent3D,level:i32)->String{format!(
  "{}VkExtent3D{{width={},height={},depth={}}}",ind(level),v.width,v.height,v.depth)}
pub fn to_string_offset2d(v:&Offset2D,level:i32)->String{format!(
  "{}VkOffset2D{{x={},y={}}}",ind(level),v.x,v.y)}
pub fn to_string_offset3d(v:&Offset3D,level:i32)->String{format!(
  "{}VkOffset3D{{x={},y={},z={}}}",ind(level),v.x,v.y,v.z)}
pub fn to_string_rect2d(v:&Rect2D,level:i32)->String{format!(
  "{}VkRect2D{{offset={},extent={}}}",ind(level),
  to_string_offset2d(&v.offset,0),to_string_extent2d(&v.extent,0))}
#[derive(Clone,Copy,Default)] pub struct BufferCopy{pub src_offset:u64,pub dst_offset:u64,pub size:u64}
pub fn to_string_buffer_copy(v:&BufferCopy,level:i32)->String{format!(
  "{}VkBufferCopy{{srcOffset={},dstOffset={},size={}}}",ind(level),
  v.src_offset,v.dst_offset,v.size)}
#[derive(Clone,Copy,Default)] pub struct SubresourceLayers{pub aspect_mask:u32,
  pub mip_level:u32,pub base_array_layer:u32,pub layer_count:u32}
pub fn to_string_subresource_layers(v:&SubresourceLayers,level:i32)->String{format!(
  "{}VkImageSubresourceLayers{{aspectMask={},mipLevel={},baseArrayLayer={},layerCount={}}}",
  ind(level),to_string_vk_image_aspect_flags(v.aspect_mask),v.mip_level,
  v.base_array_layer,v.layer_count)}
#[derive(Clone,Copy,Default)] pub struct SubresourceRange{pub aspect_mask:u32,
  pub base_mip_level:u32,pub level_count:u32,pub base_array_layer:u32,pub layer_count:u32}
pub fn to_string_subresource_range(v:&SubresourceRange,level:i32)->String{format!(
  "{}VkImageSubresourceRange{{aspectMask={},baseMipLevel={},levelCount={},baseArrayLayer={},layerCount={}}}",
  ind(level),to_string_vk_image_aspect_flags(v.aspect_mask),v.base_mip_level,
  v.level_count,v.base_array_layer,v.layer_count)}
#[derive(Clone,Copy,Default)] pub struct BufferImageCopy{pub buffer_offset:u64,
  pub buffer_row_length:u32,pub buffer_image_height:u32,
  pub image_subresource:SubresourceLayers,pub image_offset:Offset3D,pub image_extent:Extent3D}
pub fn to_string_buffer_image_copy(v:&BufferImageCopy,level:i32)->String{format!(
  "{}VkBufferImageCopy{{bufferOffset={},bufferRowLength={},bufferImageHeight={},imageSubresource={},imageOffset={},imageExtent={}}}",
  ind(level),v.buffer_offset,v.buffer_row_length,v.buffer_image_height,
  to_string_subresource_layers(&v.image_subresource,0),
  to_string_offset3d(&v.image_offset,0),to_string_extent3d(&v.image_extent,0))}
#[derive(Clone,Copy,Default)] pub struct MemoryBarrier{pub src_access:u32,pub dst_access:u32}
pub fn to_string_memory_barrier(v:&MemoryBarrier,level:i32)->String{format!(
  "{}VkMemoryBarrier{{srcAccessMask={},dstAccessMask={}}}",ind(level),
  to_string_vk_access_flags(v.src_access),to_string_vk_access_flags(v.dst_access))}
#[derive(Clone,Copy,Default)] pub struct BufferMemoryBarrier{pub src_access:u32,
  pub dst_access:u32,pub src_queue:u32,pub dst_queue:u32,pub buffer:u64,
  pub offset:u64,pub size:u64}
pub fn to_string_buffer_memory_barrier(v:&BufferMemoryBarrier,level:i32)->String{format!(
  "{}VkBufferMemoryBarrier{{srcAccessMask={},dstAccessMask={},buffer={},offset={},size={}}}",
  ind(level),to_string_vk_access_flags(v.src_access),
  to_string_vk_access_flags(v.dst_access),to_string_handle(v.buffer),v.offset,v.size)}
#[derive(Clone,Copy,Default)] pub struct ImageMemoryBarrier{pub src_access:u32,
  pub dst_access:u32,pub old_layout:u32,pub new_layout:u32,pub image:u64,
  pub range:SubresourceRange}
pub fn to_string_image_memory_barrier(v:&ImageMemoryBarrier,level:i32)->String{format!(
  "{}VkImageMemoryBarrier{{srcAccessMask={},dstAccessMask={},oldLayout={},newLayout={},image={},subresourceRange={}}}",
  ind(level),to_string_vk_access_flags(v.src_access),
  to_string_vk_access_flags(v.dst_access),to_string_image_layout(v.old_layout),
  to_string_image_layout(v.new_layout),to_string_handle(v.image),
  to_string_subresource_range(&v.range,0))}
#[derive(Clone,Copy,Default)] pub struct ClearDepthStencil{pub depth:f32,pub stencil:u32}
pub fn to_string_clear_depth_stencil(v:&ClearDepthStencil,level:i32)->String{format!(
  "{}VkClearDepthStencilValue{{depth={},stencil={}}}",ind(level),v.depth,v.stencil)}
#[derive(Clone,Copy,Default)] pub struct ClearAttachment{pub aspect_mask:u32,
  pub color_attachment:u32,pub clear_value:[f32;4]}
pub fn to_string_clear_attachment(v:&ClearAttachment,level:i32)->String{format!(
  "{}VkClearAttachment{{aspectMask={},colorAttachment={},clearValue=[{},{},{},{}]}}",
  ind(level),to_string_vk_image_aspect_flags(v.aspect_mask),v.color_attachment,
  v.clear_value[0],v.clear_value[1],v.clear_value[2],v.clear_value[3])}
#[derive(Clone,Copy,Default)] pub struct ClearRect{pub rect:Rect2D,pub base_layer:u32,pub layers:u32}
pub fn to_string_clear_rect(v:&ClearRect,level:i32)->String{format!(
  "{}VkClearRect{{rect={},baseArrayLayer={},layerCount={}}}",ind(level),
  to_string_rect2d(&v.rect,0),v.base_layer,v.layers)}
#[derive(Clone,Copy,Default)] pub struct ImageCopy{pub src:SubresourceLayers,
  pub src_offset:Offset3D,pub dst:SubresourceLayers,pub dst_offset:Offset3D,pub extent:Extent3D}
pub fn to_string_image_copy(v:&ImageCopy,level:i32)->String{format!(
  "{}VkImageCopy{{srcSubresource={},srcOffset={},dstSubresource={},dstOffset={},extent={}}}",
  ind(level),to_string_subresource_layers(&v.src,0),to_string_offset3d(&v.src_offset,0),
  to_string_subresource_layers(&v.dst,0),to_string_offset3d(&v.dst_offset,0),
  to_string_extent3d(&v.extent,0))}
#[derive(Clone,Copy,Default)] pub struct ImageBlit{pub src:SubresourceLayers,
  pub src_offsets:[Offset3D;2],pub dst:SubresourceLayers,pub dst_offsets:[Offset3D;2]}
pub fn to_string_image_blit(v:&ImageBlit,level:i32)->String{format!(
  "{}VkImageBlit{{srcSubresource={},dstSubresource={}}}",ind(level),
  to_string_subresource_layers(&v.src,0),to_string_subresource_layers(&v.dst,0))}
#[derive(Clone,Default)] pub struct RenderingAttachment{pub image_view:u64,pub layout:u32,
  pub resolve_mode:u32,pub resolve_view:u64,pub resolve_layout:u32,
  pub load_op:u32,pub store_op:u32,pub clear:[f32;4]}
pub fn to_string_rendering_attachment(v:&RenderingAttachment,level:i32)->String{format!(
  "{}VkRenderingAttachmentInfo{{imageView={},imageLayout={},resolveMode={},loadOp={},storeOp={}}}",
  ind(level),to_string_handle(v.image_view),to_string_image_layout(v.layout),
  to_string_resolve_mode(v.resolve_mode),to_string_attachment_load_op(v.load_op),
  to_string_attachment_store_op(v.store_op))}
#[derive(Clone,Default)] pub struct RenderingInfo{pub flags:u32,pub area:Rect2D,
  pub layers:u32,pub view_mask:u32,pub colors:Vec<RenderingAttachment>,
  pub depth:Option<RenderingAttachment>,pub stencil:Option<RenderingAttachment>}
pub fn to_string_rendering_info(v:&RenderingInfo,level:i32)->String{
  let colors=v.colors.iter().map(|c|to_string_rendering_attachment(c,level+1))
    .collect::<Vec<_>>().join(",\n");
  format!("{}VkRenderingInfo{{flags={},renderArea={},layerCount={},viewMask={},colorAttachments=[\n{}\n{}]}}",
    ind(level),to_string_vk_rendering_flags(v.flags),to_string_rect2d(&v.area,0),
    v.layers,v.view_mask,colors,ind(level))}
#[derive(Clone,Default)] pub struct RenderPassBegin{pub render_pass:u64,pub framebuffer:u64,
  pub area:Rect2D,pub clear_count:u32}
pub fn to_string_render_pass_begin(v:&RenderPassBegin,level:i32)->String{format!(
  "{}VkRenderPassBeginInfo{{renderPass={},framebuffer={},renderArea={},clearValueCount={}}}",
  ind(level),to_string_handle(v.render_pass),to_string_handle(v.framebuffer),
  to_string_rect2d(&v.area,0),v.clear_count)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn enum_strings(){assert_eq!(to_string_result(0),"VK_SUCCESS");
  assert_eq!(to_string_result(-4),"VK_ERROR_DEVICE_LOST");
  assert_eq!(to_string_image_layout(5),"VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL");
  assert_eq!(to_string_object_type(10),"VK_OBJECT_TYPE_IMAGE");
  assert_eq!(to_string_filter(1),"VK_FILTER_LINEAR");}
 #[test] fn flag_strings(){assert_eq!(to_string_vk_image_aspect_flags(0x3),
   "VK_IMAGE_ASPECT_COLOR_BIT | VK_IMAGE_ASPECT_DEPTH_BIT");
  assert_eq!(to_string_vk_access_flags(0),"0");
  assert!(to_string_vk_pipeline_stage_flags(0x80).contains("FRAGMENT"));}
 #[test] fn struct_strings(){let e=Extent3D{width:4,height:2,depth:1};
  assert!(to_string_extent3d(&e,1).contains("width=4"));
  let info=RenderingInfo{layers:1,..Default::default()};
  assert!(to_string_rendering_info(&info,0).contains("layerCount=1"));}}
