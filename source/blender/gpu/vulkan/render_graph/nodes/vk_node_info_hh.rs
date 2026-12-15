//! Render-graph node type registry and node-info traits.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_node_info.hh";
pub const ORIGINAL_LINES: u32 = 281;
pub const STATUS: &str = "written";

pub const NODE_TYPES: &[&str] = &["UNUSED", "BEGIN_QUERY", "BEGIN_RENDERING", "BLIT_IMAGE", "BUILD_ACCELERATION_STRUCTURE", "CLEAR_ATTACHMENTS", "CLEAR_COLOR_IMAGE", "CLEAR_DEPTH_STENCIL_IMAGE", "COPY_BUFFER", "COPY_IMAGE", "COPY_IMAGE_TO_BUFFER", "COPY_BUFFER_TO_IMAGE", "DISPATCH", "DISPATCH_INDIRECT", "DRAW", "DRAW_INDEXED", "DRAW_INDEXED_INDIRECT", "DRAW_INDIRECT", "END_QUERY", "END_RENDERING", "FILL_BUFFER", "RESET_QUERY_POOL", "SYNCHRONIZATION", "SYNCHRONIZE_READBACK", "UPDATE_BUFFER", "UPDATE_MIPMAPS"];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VkNodeType { UNUSED, BEGIN_QUERY, BEGIN_RENDERING, BLIT_IMAGE, BUILD_ACCELERATION_STRUCTURE, CLEAR_ATTACHMENTS, CLEAR_COLOR_IMAGE, CLEAR_DEPTH_STENCIL_IMAGE, COPY_BUFFER, COPY_IMAGE, COPY_IMAGE_TO_BUFFER, COPY_BUFFER_TO_IMAGE, DISPATCH, DISPATCH_INDIRECT, DRAW, DRAW_INDEXED, DRAW_INDEXED_INDIRECT, DRAW_INDIRECT, END_QUERY, END_RENDERING, FILL_BUFFER, RESET_QUERY_POOL, SYNCHRONIZATION, SYNCHRONIZE_READBACK, UPDATE_BUFFER, UPDATE_MIPMAPS }
impl VkNodeType {
    pub fn name(self) -> &'static str { NODE_TYPES[self as usize] }
}
pub fn node_type_is_within_rendering(node_type: VkNodeType) -> bool {
    matches!(node_type, VkNodeType::CLEAR_ATTACHMENTS | VkNodeType::DRAW
        | VkNodeType::DRAW_INDEXED | VkNodeType::DRAW_INDEXED_INDIRECT
        | VkNodeType::DRAW_INDIRECT)
}
pub fn node_type_is_rendering(node_type: VkNodeType) -> bool {
    matches!(node_type, VkNodeType::BEGIN_RENDERING | VkNodeType::END_RENDERING)
        || node_type_is_within_rendering(node_type)
}
/// Stand-in for the templated node-info base: associated create-info/data
/// types plus compile-time stage and resource-usage descriptors.
pub trait VkNodeInfo {
    type CreateInfo;
    type Data;
    const NODE_TYPE: VkNodeType;
    const PIPELINE_STAGE: &'static str;
    const RESOURCE_USAGES: &'static str;
    fn build_links(&self, links: &mut Vec<&'static str>, create_info: &Self::CreateInfo);
    fn build_commands(&self, commands: &mut Vec<&'static str>, data: &mut Self::Data,
                      storage_push_constants: &[u8]);
}
/// Draw-node variant: data is allocated in place and build_links also
/// receives the already-written data slot.
pub trait VkDrawNodeInfo {
    type CreateInfo;
    type Data;
    const NODE_TYPE: VkNodeType;
    const PIPELINE_STAGE: &'static str;
    const RESOURCE_USAGES: &'static str;
    fn build_links(&self, links: &mut Vec<&'static str>, create_info: &Self::CreateInfo,
                   data: &Self::Data);
    fn build_commands(&self, commands: &mut Vec<&'static str>, data: &mut Self::Data,
                      storage_push_constants: &[u8]);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rendering_classification() {
        assert!(node_type_is_within_rendering(VkNodeType::DRAW));
        assert!(node_type_is_rendering(VkNodeType::BEGIN_RENDERING));
        assert!(!node_type_is_rendering(VkNodeType::DISPATCH));
        assert_eq!(VkNodeType::UPDATE_MIPMAPS.name(), "UPDATE_MIPMAPS");
    }
}
