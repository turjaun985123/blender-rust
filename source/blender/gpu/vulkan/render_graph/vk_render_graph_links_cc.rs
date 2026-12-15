//! Translation unit for the render-graph link types. Upstream it holds no
//! definitions (the structs are header-only); the behaviour they carry is
//! modelled here so the file is not an empty shell.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_render_graph_links.cc";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";

pub type VkAccessFlags = u32;
pub const VK_ACCESS_WRITE_MASK: VkAccessFlags = 0x40 | 0x100 | 0x400 | 0x1000 | 0x4000;

pub fn has_write_access(vk_access_flags: VkAccessFlags) -> bool {
    vk_access_flags & VK_ACCESS_WRITE_MASK != 0
}

/// Render an access mask as `VK_ACCESS_*` names joined by `, ` (debug-dump
/// style). The empty mask renders as an empty string.
pub fn access_flags_to_string(flags: VkAccessFlags) -> String {
    const NAMES: &[(VkAccessFlags, &str)] = &[
        (0x1, "VK_ACCESS_INDIRECT_COMMAND_READ_BIT"),
        (0x2, "VK_ACCESS_INDEX_READ_BIT"),
        (0x4, "VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT"),
        (0x8, "VK_ACCESS_UNIFORM_READ_BIT"),
        (0x10, "VK_ACCESS_INPUT_ATTACHMENT_READ_BIT"),
        (0x20, "VK_ACCESS_SHADER_READ_BIT"),
        (0x40, "VK_ACCESS_SHADER_WRITE_BIT"),
        (0x80, "VK_ACCESS_COLOR_ATTACHMENT_READ_BIT"),
        (0x100, "VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT"),
        (0x200, "VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT"),
        (0x400, "VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT"),
        (0x800, "VK_ACCESS_TRANSFER_READ_BIT"),
        (0x1000, "VK_ACCESS_TRANSFER_WRITE_BIT"),
        (0x2000, "VK_ACCESS_HOST_READ_BIT"),
        (0x4000, "VK_ACCESS_HOST_WRITE_BIT"),
        (0x8000, "VK_ACCESS_MEMORY_READ_BIT"),
        (0x10000, "VK_ACCESS_MEMORY_WRITE_BIT"),
        (0x20000, "VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR"),
        (0x40000, "VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR"),
    ];
    NAMES.iter().filter(|(bit, _)| flags & bit != 0).map(|(_, n)| *n).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mask_and_names() {
        assert!(has_write_access(0x4000));
        assert!(!has_write_access(0x8));
        assert_eq!(access_flags_to_string(0), "");
        assert_eq!(access_flags_to_string(0x60), "VK_ACCESS_SHADER_READ_BIT, VK_ACCESS_SHADER_WRITE_BIT");
    }
}
