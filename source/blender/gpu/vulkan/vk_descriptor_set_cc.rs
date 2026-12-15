//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_descriptor_set.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_descriptor_set.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 757;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: resource-access/barrier bookkeeping modelled; no render-graph node emission";

/// Access flags (VkAccessFlagBits2 values, low bits).
pub mod access {
    pub const SHADER_READ: u64 = 0x20;
    pub const SHADER_WRITE: u64 = 0x40;
    pub const UNIFORM_READ: u64 = 0x8;
    pub const INPUT_ATTACHMENT_READ: u64 = 0x10;
    pub const ACCELERATION_STRUCTURE_READ: u64 = 0x0020_0000;
}
/// Pipeline stage flags (VkPipelineStageFlagBits2 values, low bits).
pub mod stage {
    pub const VERTEX_SHADER: u64 = 0x8;
    pub const FRAGMENT_SHADER: u64 = 0x80;
    pub const COMPUTE_SHADER: u64 = 0x800;
    pub const ALL_GRAPHICS: u64 = 0x8000;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingKind {
    UniformBuffer, StorageBuffer, Texture, Image, InputAttachment, AccelerationStructure,
}

/// Recorded access for one binding, used to derive barriers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccessInfo {
    pub binding: u32,
    pub kind: BindingKind,
    pub handle: u64,
    pub access_mask: u64,
    pub stage_mask: u64,
    pub image_layout: u32,
    pub write: bool,
}

pub fn access_for(kind: BindingKind, write: bool) -> (u64, u64, u32) {
    match kind {
        BindingKind::UniformBuffer => (access::UNIFORM_READ, stage::ALL_GRAPHICS | stage::COMPUTE_SHADER, 0),
        BindingKind::StorageBuffer => (
            access::SHADER_READ | if write { access::SHADER_WRITE } else { 0 },
            stage::ALL_GRAPHICS | stage::COMPUTE_SHADER, 0),
        BindingKind::Texture => (access::SHADER_READ, stage::FRAGMENT_SHADER | stage::COMPUTE_SHADER, 5),
        BindingKind::Image => (
            access::SHADER_READ | if write { access::SHADER_WRITE } else { 0 },
            stage::FRAGMENT_SHADER | stage::COMPUTE_SHADER, 1),
        BindingKind::InputAttachment => (access::INPUT_ATTACHMENT_READ, stage::FRAGMENT_SHADER, 5),
        BindingKind::AccelerationStructure => (
            access::ACCELERATION_STRUCTURE_READ, stage::COMPUTE_SHADER, 0),
    }
}

/// Accumulates binding access records for one draw/dispatch.
#[derive(Debug, Default)]
pub struct ResourceAccessTracker {
    pub records: Vec<AccessInfo>,
}
impl ResourceAccessTracker {
    fn push(&mut self, binding: u32, kind: BindingKind, handle: u64, write: bool) {
        let (access_mask, stage_mask, image_layout) = access_for(kind, write);
        self.records.retain(|r| r.binding != binding);
        self.records.push(AccessInfo { binding, kind, handle, access_mask, stage_mask, image_layout, write });
    }
    pub fn bind_uniform_buffer_resource(&mut self, binding: u32, handle: u64) {
        self.push(binding, BindingKind::UniformBuffer, handle, false);
    }
    pub fn bind_storage_buffer_resource(&mut self, binding: u32, handle: u64, write: bool) {
        self.push(binding, BindingKind::StorageBuffer, handle, write);
    }
    pub fn bind_texture_resource(&mut self, binding: u32, view: u64) {
        self.push(binding, BindingKind::Texture, view, false);
    }
    pub fn bind_image_resource(&mut self, binding: u32, view: u64, write: bool) {
        self.push(binding, BindingKind::Image, view, write);
    }
    pub fn bind_input_attachment_resource(&mut self, binding: u32, view: u64) {
        self.push(binding, BindingKind::InputAttachment, view, false);
    }
    pub fn bind_acceleration_structure_resource(&mut self, binding: u32, handle: u64) {
        self.push(binding, BindingKind::AccelerationStructure, handle, false);
    }
    pub fn has_writes(&self) -> bool { self.records.iter().any(|r| r.write) }
    /// Merged stage mask over all records.
    pub fn combined_stage_mask(&self) -> u64 {
        self.records.iter().fold(0u64, |acc, r| acc | r.stage_mask)
    }
    pub fn clear(&mut self) { self.records.clear(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn access_masks() {
        let mut t = ResourceAccessTracker::default();
        t.bind_uniform_buffer_resource(0, 1);
        t.bind_image_resource(1, 2, true);
        assert!(t.has_writes());
        assert_eq!(t.records[0].access_mask, access::UNIFORM_READ);
        assert_eq!(t.records[1].image_layout, 1);
        t.bind_uniform_buffer_resource(0, 9);
        assert_eq!(t.records.len(), 2);
    }
}
