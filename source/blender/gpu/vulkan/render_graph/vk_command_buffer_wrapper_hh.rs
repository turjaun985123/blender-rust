// Command-buffer recording interface plus the real wrapper's shape.
// Nodes record through the interface so tests can log instead of calling
// the driver; capability flags come from extensions/workarounds.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_command_buffer_wrapper.hh";
pub const ORIGINAL_LINES: u32 = 300;
pub const STATUS: &str = "written-partial: Vulkan structs as plain records, pointer+count params as slices; wrapper records calls instead of vkCmd* FFI";

pub type VkHandle = u64;
pub type VkDeviceSize = u64;
pub const VK_NULL_HANDLE: VkHandle = 0;
pub const VK_WHOLE_SIZE: u64 = u64::MAX;
pub const VK_QUEUE_FAMILY_IGNORED: u32 = u32::MAX;
pub const VK_STENCIL_FACE_FRONT_AND_BACK: u32 = 0x3;
pub const VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT: u32 = 0x1;
pub const VK_DEPENDENCY_BY_REGION_BIT: u32 = 0x1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkPipelineBindPoint { Graphics = 0, Compute = 1, RayTracingKhr = 1000165000 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkIndexType { Uint16 = 0, Uint32 = 1, NoneKhr = 1000165000, Uint8Ext = 1000265000 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkImageLayout {
    Undefined = 0, General = 1, ColorAttachmentOptimal = 2,
    DepthStencilAttachmentOptimal = 3, ShaderReadOnlyOptimal = 5,
    TransferSrcOptimal = 6, TransferDstOptimal = 7,
    PresentSrcKhr = 1000001002, RenderingLocalReadKhr = 1000232000,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkFilter { Nearest = 0, Linear = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkFrontFace { CounterClockwise = 0, Clockwise = 1 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkBufferCopy { pub src_offset: VkDeviceSize, pub dst_offset: VkDeviceSize, pub size: VkDeviceSize }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkImageSubresourceLayers {
    pub aspect_mask: u32, pub mip_level: u32, pub base_array_layer: u32, pub layer_count: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkOffset3d { pub x: i32, pub y: i32, pub z: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkExtent3d { pub width: u32, pub height: u32, pub depth: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkImageCopy {
    pub src_subresource: VkImageSubresourceLayers,
    pub src_offset: VkOffset3d,
    pub dst_subresource: VkImageSubresourceLayers,
    pub dst_offset: VkOffset3d,
    pub extent: VkExtent3d,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkImageBlit {
    pub src_subresource: VkImageSubresourceLayers,
    pub src_offsets: [VkOffset3d; 2],
    pub dst_subresource: VkImageSubresourceLayers,
    pub dst_offsets: [VkOffset3d; 2],
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkBufferImageCopy {
    pub buffer_offset: VkDeviceSize,
    pub buffer_row_length: u32,
    pub buffer_image_height: u32,
    pub image_subresource: VkImageSubresourceLayers,
    pub image_offset: VkOffset3d,
    pub image_extent: VkExtent3d,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkClearColorValue { pub float32: [f32; 4] }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkClearDepthStencilValue { pub depth: f32, pub stencil: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkImageSubresourceRange {
    pub aspect_mask: u32, pub base_mip_level: u32, pub level_count: u32,
    pub base_array_layer: u32, pub layer_count: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkClearAttachment {
    pub aspect_mask: u32,
    pub color_attachment: u32,
    pub clear_color: [f32; 4],
    pub clear_depth_stencil: VkClearDepthStencilValue,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkRect2d { pub offset: (i32, i32), pub extent: (u32, u32) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkClearRect { pub rect: VkRect2d, pub base_array_layer: u32, pub layer_count: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkMemoryBarrier { pub src_access_mask: u32, pub dst_access_mask: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkBufferMemoryBarrier {
    pub src_access_mask: u32, pub dst_access_mask: u32,
    pub src_queue_family_index: u32, pub dst_queue_family_index: u32,
    pub buffer: VkHandle, pub offset: VkDeviceSize, pub size: VkDeviceSize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkImageMemoryBarrier {
    pub src_access_mask: u32, pub dst_access_mask: u32,
    pub old_layout: VkImageLayout, pub new_layout: VkImageLayout,
    pub src_queue_family_index: u32, pub dst_queue_family_index: u32,
    pub image: VkHandle, pub subresource_range: VkImageSubresourceRange,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VkViewport {
    pub x: f32, pub y: f32, pub width: f32, pub height: f32,
    pub min_depth: f32, pub max_depth: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkVertexInputBindingDescription2Ext {
    pub binding: u32, pub stride: u32, pub input_rate: u32, pub divisor: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkVertexInputAttributeDescription2Ext {
    pub location: u32, pub binding: u32, pub format: i32, pub offset: u32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VkRenderingAttachmentInfo {
    pub image_view: VkHandle,
    pub image_layout: Option<VkImageLayout>,
    pub resolve_mode: u32,
    pub resolve_image_view: VkHandle,
    pub resolve_image_layout: Option<VkImageLayout>,
    pub load_op: u32,
    pub store_op: u32,
    pub clear_color: [f32; 4],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VkRenderingInfo {
    pub flags: u32,
    pub render_area: VkRect2d,
    pub layer_count: u32,
    pub view_mask: u32,
    pub color_attachments: Vec<VkRenderingAttachmentInfo>,
    pub depth_attachment: Option<VkRenderingAttachmentInfo>,
    pub stencil_attachment: Option<VkRenderingAttachmentInfo>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VkDebugUtilsLabelExt {
    pub label_name: String,
    pub color: [f32; 4],
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkAccelerationStructureBuildGeometryInfoKhr {
    pub structure_type: u32,
    pub build_type: u32,
    pub flags: u32,
    pub mode: u32,
    pub src_acceleration_structure: VkHandle,
    pub dst_acceleration_structure: VkHandle,
    pub geometry_count: u32,
    pub scratch_data_address: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkAccelerationStructureBuildRangeInfoKhr {
    pub primitive_count: u32,
    pub primitive_offset: u32,
    pub first_vertex: u32,
    pub transform_offset: u32,
}

/// Device extension switches the wrapper consults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkExtensions {
    pub multi_draw_indirect: bool,
}
/// Driver workarounds the wrapper consults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkWorkarounds {
    pub static_viewport_scissor: bool,
}

/// Recording interface used by render-graph nodes. The real wrapper
/// forwards to `vkCmd*`; tests substitute a logging implementation.
pub trait VkCommandBufferInterface {
    fn use_multi_draw_indirect(&self) -> bool { true }
    fn use_dynamic_state_viewport_scissor(&self) -> bool { true }

    fn begin_recording(&mut self);
    fn end_recording(&mut self);
    fn bind_pipeline(&mut self, bind_point: VkPipelineBindPoint, pipeline: VkHandle);
    fn bind_descriptor_sets(
        &mut self,
        bind_point: VkPipelineBindPoint,
        layout: VkHandle,
        first_set: u32,
        descriptor_sets: &[VkHandle],
        dynamic_offsets: &[u32],
    );
    fn bind_index_buffer(&mut self, buffer: VkHandle, offset: VkDeviceSize, index_type: VkIndexType);
    fn bind_vertex_buffers(&mut self, first_binding: u32, buffers: &[VkHandle], offsets: &[VkDeviceSize]);
    fn draw(&mut self, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32);
    fn draw_indexed(&mut self, index_count: u32, instance_count: u32, first_index: u32, vertex_offset: i32, first_instance: u32);
    fn draw_indirect(&mut self, buffer: VkHandle, offset: VkDeviceSize, draw_count: u32, stride: u32);
    fn draw_indexed_indirect(&mut self, buffer: VkHandle, offset: VkDeviceSize, draw_count: u32, stride: u32);
    fn dispatch(&mut self, group_count_x: u32, group_count_y: u32, group_count_z: u32);
    fn dispatch_indirect(&mut self, buffer: VkHandle, offset: VkDeviceSize);
    fn update_buffer(&mut self, dst_buffer: VkHandle, dst_offset: VkDeviceSize, data: &[u8]);
    fn copy_buffer(&mut self, src_buffer: VkHandle, dst_buffer: VkHandle, regions: &[VkBufferCopy]);
    fn copy_image(&mut self, src_image: VkHandle, src_layout: VkImageLayout, dst_image: VkHandle, dst_layout: VkImageLayout, regions: &[VkImageCopy]);
    fn blit_image(&mut self, src_image: VkHandle, src_layout: VkImageLayout, dst_image: VkHandle, dst_layout: VkImageLayout, regions: &[VkImageBlit], filter: VkFilter);
    fn copy_buffer_to_image(&mut self, src_buffer: VkHandle, dst_image: VkHandle, dst_layout: VkImageLayout, regions: &[VkBufferImageCopy]);
    fn copy_image_to_buffer(&mut self, src_image: VkHandle, src_layout: VkImageLayout, dst_buffer: VkHandle, regions: &[VkBufferImageCopy]);
    fn fill_buffer(&mut self, dst_buffer: VkHandle, dst_offset: VkDeviceSize, size: VkDeviceSize, data: u32);
    fn clear_color_image(&mut self, image: VkHandle, layout: VkImageLayout, color: &VkClearColorValue, ranges: &[VkImageSubresourceRange]);
    fn clear_depth_stencil_image(&mut self, image: VkHandle, layout: VkImageLayout, value: &VkClearDepthStencilValue, ranges: &[VkImageSubresourceRange]);
    fn clear_attachments(&mut self, attachments: &[VkClearAttachment], rects: &[VkClearRect]);
    fn pipeline_barrier(
        &mut self,
        src_stage_mask: u32,
        dst_stage_mask: u32,
        dependency_flags: u32,
        memory_barriers: &[VkMemoryBarrier],
        buffer_memory_barriers: &[VkBufferMemoryBarrier],
        image_memory_barriers: &[VkImageMemoryBarrier],
    );
    fn push_constants(&mut self, layout: VkHandle, stage_flags: u32, offset: u32, values: &[u8]);
    fn begin_query(&mut self, query_pool: VkHandle, query_index: u32, control_flags: u32);
    fn end_query(&mut self, query_pool: VkHandle, query_index: u32);
    fn reset_query_pool(&mut self, query_pool: VkHandle, first_query: u32, query_count: u32);
    fn set_viewport(&mut self, viewports: &[VkViewport]);
    fn set_scissor(&mut self, scissors: &[VkRect2d]);
    fn set_line_width(&mut self, line_width: f32);
    fn set_stencil_compare_mask(&mut self, compare_mask: u32);
    fn set_stencil_write_mask(&mut self, write_mask: u32);
    fn set_stencil_reference(&mut self, reference: u32);
    fn set_front_face(&mut self, front_face: VkFrontFace);
    fn set_vertex_input(
        &mut self,
        binding_descriptions: &[VkVertexInputBindingDescription2Ext],
        attribute_descriptions: &[VkVertexInputAttributeDescription2Ext],
    );
    fn begin_rendering(&mut self, rendering_info: &VkRenderingInfo);
    fn end_rendering(&mut self);
    fn begin_debug_utils_label(&mut self, label: &VkDebugUtilsLabelExt);
    fn end_debug_utils_label(&mut self);
    fn build_acceleration_structure(
        &mut self,
        infos: &[VkAccelerationStructureBuildGeometryInfoKhr],
        build_range_infos: &[VkAccelerationStructureBuildRangeInfoKhr],
    );
}

/// One recorded driver call: entry-point name plus formatted arguments.
/// Stands in for the Volk function table in this port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedCall {
    pub function: &'static str,
    pub arguments: String,
}

/// Which optional entry points the device provided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceFunctions {
    pub cmd_set_front_face_ext: bool,
    pub cmd_set_vertex_input_ext: bool,
    pub cmd_begin_rendering_khr: bool,
    pub cmd_end_rendering_khr: bool,
    pub cmd_begin_debug_utils_label_ext: bool,
    pub cmd_end_debug_utils_label_ext: bool,
}
impl Default for DeviceFunctions {
    fn default() -> Self {
        Self {
            cmd_set_front_face_ext: true,
            cmd_set_vertex_input_ext: true,
            cmd_begin_rendering_khr: true,
            cmd_end_rendering_khr: true,
            cmd_begin_debug_utils_label_ext: true,
            cmd_end_debug_utils_label_ext: true,
        }
    }
}

/// Wrapper around a `VkCommandBuffer`; every interface call forwards to
/// the matching `vkCmd*` entry point (recorded here instead of called).
pub struct VkCommandBufferWrapper {
    vk_command_buffer: VkHandle,
    pub functions: DeviceFunctions,
    pub calls: Vec<RecordedCall>,
    multi_draw_indirect: bool,
    dynamic_state_viewport_scissor: bool,
}

impl VkCommandBufferWrapper {
    pub fn new(
        vk_command_buffer: VkHandle,
        functions: DeviceFunctions,
        extensions: &VkExtensions,
        workarounds: &VkWorkarounds,
    ) -> Self {
        Self {
            vk_command_buffer,
            functions,
            calls: Vec::new(),
            multi_draw_indirect: extensions.multi_draw_indirect,
            dynamic_state_viewport_scissor: !workarounds.static_viewport_scissor,
        }
    }
    pub fn command_buffer(&self) -> VkHandle { self.vk_command_buffer }
    fn record(&mut self, function: &'static str, arguments: String) {
        self.calls.push(RecordedCall { function, arguments });
    }
}

impl VkCommandBufferInterface for VkCommandBufferWrapper {
    fn use_multi_draw_indirect(&self) -> bool { self.multi_draw_indirect }
    fn use_dynamic_state_viewport_scissor(&self) -> bool { self.dynamic_state_viewport_scissor }

    fn begin_recording(&mut self) {
        // One-time-submit begin info, no inheritance info.
        self.record("vkBeginCommandBuffer", format!(
            "command_buffer={:#x}, flags={:#x}",
            self.vk_command_buffer, VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT
        ));
    }
    fn end_recording(&mut self) {
        self.record("vkEndCommandBuffer", format!("command_buffer={:#x}", self.vk_command_buffer));
    }
    fn bind_pipeline(&mut self, bind_point: VkPipelineBindPoint, pipeline: VkHandle) {
        self.record("vkCmdBindPipeline", format!("bind_point={bind_point:?}, pipeline={pipeline:#x}"));
    }
    fn bind_descriptor_sets(&mut self, bind_point: VkPipelineBindPoint, layout: VkHandle, first_set: u32, descriptor_sets: &[VkHandle], dynamic_offsets: &[u32]) {
        self.record("vkCmdBindDescriptorSets", format!(
            "bind_point={bind_point:?}, layout={layout:#x}, first_set={first_set}, sets={descriptor_sets:?}, dynamic_offsets={dynamic_offsets:?}"
        ));
    }
    fn bind_index_buffer(&mut self, buffer: VkHandle, offset: VkDeviceSize, index_type: VkIndexType) {
        self.record("vkCmdBindIndexBuffer", format!("buffer={buffer:#x}, offset={offset}, index_type={index_type:?}"));
    }
    fn bind_vertex_buffers(&mut self, first_binding: u32, buffers: &[VkHandle], offsets: &[VkDeviceSize]) {
        self.record("vkCmdBindVertexBuffers", format!("first_binding={first_binding}, buffers={buffers:?}, offsets={offsets:?}"));
    }
    fn draw(&mut self, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) {
        self.record("vkCmdDraw", format!("vertex_count={vertex_count}, instance_count={instance_count}, first_vertex={first_vertex}, first_instance={first_instance}"));
    }
    fn draw_indexed(&mut self, index_count: u32, instance_count: u32, first_index: u32, vertex_offset: i32, first_instance: u32) {
        self.record("vkCmdDrawIndexed", format!("index_count={index_count}, instance_count={instance_count}, first_index={first_index}, vertex_offset={vertex_offset}, first_instance={first_instance}"));
    }
    fn draw_indirect(&mut self, buffer: VkHandle, offset: VkDeviceSize, draw_count: u32, stride: u32) {
        self.record("vkCmdDrawIndirect", format!("buffer={buffer:#x}, offset={offset}, draw_count={draw_count}, stride={stride}"));
    }
    fn draw_indexed_indirect(&mut self, buffer: VkHandle, offset: VkDeviceSize, draw_count: u32, stride: u32) {
        self.record("vkCmdDrawIndexedIndirect", format!("buffer={buffer:#x}, offset={offset}, draw_count={draw_count}, stride={stride}"));
    }
    fn dispatch(&mut self, x: u32, y: u32, z: u32) {
        self.record("vkCmdDispatch", format!("group_count=({x}, {y}, {z})"));
    }
    fn dispatch_indirect(&mut self, buffer: VkHandle, offset: VkDeviceSize) {
        self.record("vkCmdDispatchIndirect", format!("buffer={buffer:#x}, offset={offset}"));
    }
    fn update_buffer(&mut self, dst_buffer: VkHandle, dst_offset: VkDeviceSize, data: &[u8]) {
        self.record("vkCmdUpdateBuffer", format!("dst_buffer={dst_buffer:#x}, dst_offset={dst_offset}, data_size={}", data.len()));
    }
    fn copy_buffer(&mut self, src: VkHandle, dst: VkHandle, regions: &[VkBufferCopy]) {
        self.record("vkCmdCopyBuffer", format!("src={src:#x}, dst={dst:#x}, regions={regions:?}"));
    }
    fn copy_image(&mut self, src: VkHandle, src_layout: VkImageLayout, dst: VkHandle, dst_layout: VkImageLayout, regions: &[VkImageCopy]) {
        self.record("vkCmdCopyImage", format!("src={src:#x}, src_layout={src_layout:?}, dst={dst:#x}, dst_layout={dst_layout:?}, regions={regions:?}"));
    }
    fn blit_image(&mut self, src: VkHandle, src_layout: VkImageLayout, dst: VkHandle, dst_layout: VkImageLayout, regions: &[VkImageBlit], filter: VkFilter) {
        self.record("vkCmdBlitImage", format!("src={src:#x}, src_layout={src_layout:?}, dst={dst:#x}, dst_layout={dst_layout:?}, regions={regions:?}, filter={filter:?}"));
    }
    fn copy_buffer_to_image(&mut self, src: VkHandle, dst: VkHandle, dst_layout: VkImageLayout, regions: &[VkBufferImageCopy]) {
        self.record("vkCmdCopyBufferToImage", format!("src={src:#x}, dst={dst:#x}, dst_layout={dst_layout:?}, regions={regions:?}"));
    }
    fn copy_image_to_buffer(&mut self, src: VkHandle, src_layout: VkImageLayout, dst: VkHandle, regions: &[VkBufferImageCopy]) {
        self.record("vkCmdCopyImageToBuffer", format!("src={src:#x}, src_layout={src_layout:?}, dst={dst:#x}, regions={regions:?}"));
    }
    fn fill_buffer(&mut self, dst: VkHandle, dst_offset: VkDeviceSize, size: VkDeviceSize, data: u32) {
        self.record("vkCmdFillBuffer", format!("dst={dst:#x}, dst_offset={dst_offset}, size={size}, data={data}"));
    }
    fn clear_color_image(&mut self, image: VkHandle, layout: VkImageLayout, color: &VkClearColorValue, ranges: &[VkImageSubresourceRange]) {
        self.record("vkCmdClearColorImage", format!("image={image:#x}, layout={layout:?}, color={:?}, ranges={ranges:?}", color.float32));
    }
    fn clear_depth_stencil_image(&mut self, image: VkHandle, layout: VkImageLayout, value: &VkClearDepthStencilValue, ranges: &[VkImageSubresourceRange]) {
        self.record("vkCmdClearDepthStencilImage", format!("image={image:#x}, layout={layout:?}, depth={}, stencil={}, ranges={ranges:?}", value.depth, value.stencil));
    }
    fn clear_attachments(&mut self, attachments: &[VkClearAttachment], rects: &[VkClearRect]) {
        self.record("vkCmdClearAttachments", format!("attachments={attachments:?}, rects={rects:?}"));
    }
    fn pipeline_barrier(&mut self, src: u32, dst: u32, dependency_flags: u32, memory: &[VkMemoryBarrier], buffer: &[VkBufferMemoryBarrier], image: &[VkImageMemoryBarrier]) {
        self.record("vkCmdPipelineBarrier", format!(
            "src_stage_mask={src:#x}, dst_stage_mask={dst:#x}, dependency_flags={dependency_flags:#x}, memory_barriers={memory:?}, buffer_barriers={buffer:?}, image_barriers={image:?}"
        ));
    }
    fn push_constants(&mut self, layout: VkHandle, stage_flags: u32, offset: u32, values: &[u8]) {
        self.record("vkCmdPushConstants", format!("layout={layout:#x}, stage_flags={stage_flags:#x}, offset={offset}, size={}", values.len()));
    }
    fn begin_query(&mut self, pool: VkHandle, index: u32, flags: u32) {
        self.record("vkCmdBeginQuery", format!("query_pool={pool:#x}, query={index}, flags={flags:#x}"));
    }
    fn end_query(&mut self, pool: VkHandle, index: u32) {
        self.record("vkCmdEndQuery", format!("query_pool={pool:#x}, query={index}"));
    }
    fn reset_query_pool(&mut self, pool: VkHandle, first: u32, count: u32) {
        self.record("vkCmdResetQueryPool", format!("query_pool={pool:#x}, first_query={first}, query_count={count}"));
    }
    fn set_viewport(&mut self, viewports: &[VkViewport]) {
        if !self.dynamic_state_viewport_scissor {
            return; // baked into the pipeline by the workaround
        }
        self.record("vkCmdSetViewport", format!("first_viewport=0, viewports={viewports:?}"));
    }
    fn set_scissor(&mut self, scissors: &[VkRect2d]) {
        if !self.dynamic_state_viewport_scissor {
            return;
        }
        self.record("vkCmdSetScissor", format!("first_scissor=0, scissors={scissors:?}"));
    }
    fn set_line_width(&mut self, line_width: f32) {
        self.record("vkCmdSetLineWidth", format!("line_width={line_width}"));
    }
    fn set_stencil_compare_mask(&mut self, mask: u32) {
        self.record("vkCmdSetStencilCompareMask", format!("face_mask={VK_STENCIL_FACE_FRONT_AND_BACK:#x}, compare_mask={mask:#x}"));
    }
    fn set_stencil_write_mask(&mut self, mask: u32) {
        self.record("vkCmdSetStencilWriteMask", format!("face_mask={VK_STENCIL_FACE_FRONT_AND_BACK:#x}, write_mask={mask:#x}"));
    }
    fn set_stencil_reference(&mut self, reference: u32) {
        self.record("vkCmdSetStencilReference", format!("face_mask={VK_STENCIL_FACE_FRONT_AND_BACK:#x}, reference={reference}"));
    }
    fn set_front_face(&mut self, front_face: VkFrontFace) {
        debug_assert!(self.functions.cmd_set_front_face_ext);
        self.record("vkCmdSetFrontFaceEXT", format!("front_face={front_face:?}"));
    }
    fn set_vertex_input(&mut self, bindings: &[VkVertexInputBindingDescription2Ext], attributes: &[VkVertexInputAttributeDescription2Ext]) {
        debug_assert!(self.functions.cmd_set_vertex_input_ext);
        self.record("vkCmdSetVertexInputEXT", format!("bindings={bindings:?}, attributes={attributes:?}"));
    }
    fn begin_rendering(&mut self, info: &VkRenderingInfo) {
        debug_assert!(self.functions.cmd_begin_rendering_khr);
        self.record("vkCmdBeginRenderingKHR", format!("rendering_info={info:?}"));
    }
    fn end_rendering(&mut self) {
        debug_assert!(self.functions.cmd_end_rendering_khr);
        self.record("vkCmdEndRenderingKHR", String::new());
    }
    fn begin_debug_utils_label(&mut self, label: &VkDebugUtilsLabelExt) {
        if self.functions.cmd_begin_debug_utils_label_ext {
            self.record("vkCmdBeginDebugUtilsLabelEXT", format!("label={label:?}"));
        }
    }
    fn end_debug_utils_label(&mut self) {
        if self.functions.cmd_end_debug_utils_label_ext {
            self.record("vkCmdEndDebugUtilsLabelEXT", String::new());
        }
    }
    fn build_acceleration_structure(&mut self, infos: &[VkAccelerationStructureBuildGeometryInfoKhr], ranges: &[VkAccelerationStructureBuildRangeInfoKhr]) {
        // Upstream always builds exactly one structure per call.
        debug_assert_eq!(infos.len(), 1);
        self.record("vkCmdBuildAccelerationStructuresKHR", format!("info_count=1, infos={infos:?}, build_range_infos={ranges:?}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructor_flags_and_forwarding() {
        let extensions = VkExtensions { multi_draw_indirect: false };
        let workarounds = VkWorkarounds { static_viewport_scissor: true };
        let mut wrapper = VkCommandBufferWrapper::new(9, DeviceFunctions::default(), &extensions, &workarounds);
        assert!(!wrapper.use_multi_draw_indirect());
        assert!(!wrapper.use_dynamic_state_viewport_scissor());
        wrapper.begin_recording();
        wrapper.set_viewport(&[VkViewport::default()]); // suppressed by workaround
        wrapper.draw(4, 1, 0, 0);
        wrapper.set_stencil_reference(3);
        wrapper.end_recording();
        let names: Vec<&str> = wrapper.calls.iter().map(|c| c.function).collect();
        // Upstream end_recording calls vkEndCommandBuffer (no "Cmd",
        // like vkBeginCommandBuffer); only recording commands are vkCmd*.
        assert_eq!(names, ["vkBeginCommandBuffer", "vkCmdDraw", "vkCmdSetStencilReference", "vkEndCommandBuffer"]);
        assert!(wrapper.calls[0].arguments.contains("flags=0x1"));
    }

    #[test]
    fn debug_labels_are_optional() {
        let mut functions = DeviceFunctions::default();
        functions.cmd_begin_debug_utils_label_ext = false;
        functions.cmd_end_debug_utils_label_ext = false;
        let mut wrapper = VkCommandBufferWrapper::new(1, functions, &VkExtensions::default(), &VkWorkarounds::default());
        wrapper.begin_debug_utils_label(&VkDebugUtilsLabelExt::default());
        wrapper.end_debug_utils_label();
        assert!(wrapper.calls.is_empty());
    }
}
