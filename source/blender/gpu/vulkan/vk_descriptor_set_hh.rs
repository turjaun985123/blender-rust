//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_descriptor_set.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_descriptor_set.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 234;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: descriptor writes modelled as records; no vkUpdateDescriptorSets";

use std::collections::HashMap;

/// Location of one binding inside a descriptor set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Location { pub set: u32, pub binding: u32 }
impl Location {
    pub fn new(set: u32, binding: u32) -> Self { Self { set, binding } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKind {
    UniformBuffer, StorageBuffer, CombinedImageSampler, StorageImage,
    InputAttachment, AccelerationStructure, UniformTexelBuffer, StorageTexelBuffer,
}
impl ResourceKind {
    /// VkDescriptorType value.
    pub fn vk_descriptor_type(self) -> u32 {
        match self {
            Self::CombinedImageSampler => 1,
            Self::StorageImage => 3,
            Self::UniformTexelBuffer => 4,
            Self::StorageTexelBuffer => 5,
            Self::UniformBuffer => 6,
            Self::StorageBuffer => 7,
            Self::InputAttachment => 10,
            Self::AccelerationStructure => 1_000_150_000,
        }
    }
}

/// One bound resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceBinding {
    pub kind: ResourceKind,
    pub handle: u64,
    pub offset: u64,
    pub size: u64,
    pub sampler: u64,
    pub image_layout: u32,
}
impl ResourceBinding {
    pub fn buffer(kind: ResourceKind, handle: u64, offset: u64, size: u64) -> Self {
        Self { kind, handle, offset, size, sampler: 0, image_layout: 0 }
    }
    pub fn image(kind: ResourceKind, view: u64, sampler: u64, layout: u32) -> Self {
        Self { kind, handle: view, offset: 0, size: 0, sampler, image_layout: layout }
    }
}

/// A descriptor set under construction / uploaded.
#[derive(Debug, Default)]
pub struct VkDescriptorSet {
    pub handle: u64,
    pub bindings: HashMap<u32, ResourceBinding>,
    pub dirty: bool,
    pub uploaded: bool,
}
impl VkDescriptorSet {
    pub fn new(handle: u64) -> Self { Self { handle, ..Self::default() } }
    pub fn bind(&mut self, binding: u32, resource: ResourceBinding) {
        if self.bindings.get(&binding) != Some(&resource) {
            self.bindings.insert(binding, resource);
            self.dirty = true;
        }
    }
    pub fn bind_uniform_buffer(&mut self, binding: u32, buffer: u64, offset: u64, size: u64) {
        self.bind(binding, ResourceBinding::buffer(ResourceKind::UniformBuffer, buffer, offset, size));
    }
    pub fn bind_storage_buffer(&mut self, binding: u32, buffer: u64, offset: u64, size: u64) {
        self.bind(binding, ResourceBinding::buffer(ResourceKind::StorageBuffer, buffer, offset, size));
    }
    pub fn bind_texture(&mut self, binding: u32, view: u64, sampler: u64) {
        // VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL = 5.
        self.bind(binding, ResourceBinding::image(ResourceKind::CombinedImageSampler, view, sampler, 5));
    }
    pub fn bind_image(&mut self, binding: u32, view: u64) {
        // VK_IMAGE_LAYOUT_GENERAL = 1.
        self.bind(binding, ResourceBinding::image(ResourceKind::StorageImage, view, 0, 1));
    }
    pub fn bind_input_attachment(&mut self, binding: u32, view: u64) {
        self.bind(binding, ResourceBinding::image(ResourceKind::InputAttachment, view, 0, 5));
    }
    pub fn bind_acceleration_structure(&mut self, binding: u32, handle: u64) {
        self.bind(binding, ResourceBinding::buffer(ResourceKind::AccelerationStructure, handle, 0, 0));
    }
    /// Produce the write list and mark uploaded; empty when not dirty.
    pub fn update_descriptor_set(&mut self) -> Vec<(u32, ResourceBinding)> {
        if !self.dirty { return Vec::new(); }
        let mut writes: Vec<(u32, ResourceBinding)> =
            self.bindings.iter().map(|(b, r)| (*b, *r)).collect();
        writes.sort_by_key(|(b, _)| *b);
        self.dirty = false;
        self.uploaded = true;
        writes
    }
}

/// Tracks which set is current per shader, allocating on change.
#[derive(Debug, Default)]
pub struct VkDescriptorSetTracker {
    pub current_shader: u64,
    pub current_set: Option<VkDescriptorSet>,
    pub allocations: u64,
    next_handle: u64,
}
impl VkDescriptorSetTracker {
    pub fn new() -> Self { Self { next_handle: 1, ..Self::default() } }
    pub fn allocate_new_descriptor_set(&mut self, shader: u64) -> u64 {
        self.current_shader = shader;
        let handle = self.next_handle;
        self.next_handle += 1;
        self.current_set = Some(VkDescriptorSet::new(handle));
        self.allocations += 1;
        handle
    }
    pub fn ensure_shader(&mut self, shader: u64) -> u64 {
        if self.current_shader != shader || self.current_set.is_none() {
            self.allocate_new_descriptor_set(shader)
        } else {
            self.current_set.as_ref().map(|s| s.handle).unwrap_or(0)
        }
    }
    pub fn upload_descriptor_sets(&mut self) -> usize {
        match &mut self.current_set {
            Some(set) => set.update_descriptor_set().len(),
            None => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dirty_tracking() {
        let mut set = VkDescriptorSet::new(1);
        set.bind_uniform_buffer(0, 10, 0, 64);
        set.bind_texture(1, 20, 30);
        assert_eq!(set.update_descriptor_set().len(), 2);
        assert!(set.update_descriptor_set().is_empty());
        set.bind_uniform_buffer(0, 10, 0, 64);
        assert!(!set.dirty);
    }
    #[test]
    fn tracker_reallocates_on_shader_change() {
        let mut t = VkDescriptorSetTracker::new();
        let a = t.ensure_shader(1);
        assert_eq!(t.ensure_shader(1), a);
        assert_ne!(t.ensure_shader(2), a);
    }
}
