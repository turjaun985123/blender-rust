//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_descriptor_set_layouts.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_descriptor_set_layouts.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 123;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Shader stage bits (VkShaderStageFlagBits values).
pub mod shader_stage {
    pub const VERTEX: u32 = 0x1;
    pub const TESSELLATION_CONTROL: u32 = 0x2;
    pub const TESSELLATION_EVALUATION: u32 = 0x4;
    pub const GEOMETRY: u32 = 0x8;
    pub const FRAGMENT: u32 = 0x10;
    pub const COMPUTE: u32 = 0x20;
    pub const ALL_GRAPHICS: u32 = 0x1f;
    pub const ALL: u32 = 0x7fff_ffff;
}

/// Cache key: ordered descriptor types plus stage visibility.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkDescriptorSetLayoutInfo {
    pub bindings: Vec<u32>,
    pub shader_stage_flags: u32,
}
impl VkDescriptorSetLayoutInfo {
    pub fn new(bindings: Vec<u32>, shader_stage_flags: u32) -> Self {
        Self { bindings, shader_stage_flags }
    }
    /// FNV-1a style hash over stage flags and binding types.
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |v: u64| { h ^= v; h = h.wrapping_mul(0x0000_0100_0000_01b3); };
        mix(self.shader_stage_flags as u64);
        for b in &self.bindings { mix(*b as u64 + 1); }
        h
    }
    /// Layout binding records: (binding, descriptor_type, count, stage_flags).
    pub fn layout_bindings(&self) -> Vec<(u32, u32, u32, u32)> {
        self.bindings.iter().enumerate()
            .map(|(i, ty)| (i as u32, *ty, 1, self.shader_stage_flags))
            .collect()
    }
}

/// Cache of created layouts keyed by info.
#[derive(Debug, Default)]
pub struct VkDescriptorSetLayouts {
    layouts: HashMap<VkDescriptorSetLayoutInfo, u64>,
    next_handle: u64,
    pub created_count: u64,
}
impl VkDescriptorSetLayouts {
    pub fn new() -> Self { Self { next_handle: 1, ..Self::default() } }
    /// Returns (handle, created, needed). `needed` is false for an empty
    /// binding list, where no layout object is required.
    pub fn get_or_create(&mut self, info: &VkDescriptorSetLayoutInfo) -> (u64, bool, bool) {
        if info.bindings.is_empty() { return (0, false, false); }
        if let Some(h) = self.layouts.get(info) { return (*h, false, true); }
        let handle = self.next_handle;
        self.next_handle += 1;
        self.created_count += 1;
        self.layouts.insert(info.clone(), handle);
        (handle, true, true)
    }
    pub fn size(&self) -> i64 { self.layouts.len() as i64 }
    pub fn deinit(&mut self) { self.layouts.clear(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caching() {
        let mut cache = VkDescriptorSetLayouts::new();
        let info = VkDescriptorSetLayoutInfo::new(vec![6, 1], shader_stage::FRAGMENT);
        let (h1, created, needed) = cache.get_or_create(&info);
        assert!(created && needed && h1 != 0);
        let (h2, created2, _) = cache.get_or_create(&info);
        assert_eq!(h1, h2);
        assert!(!created2);
        assert_eq!(cache.get_or_create(&VkDescriptorSetLayoutInfo::default()), (0, false, false));
        assert_eq!(info.layout_bindings()[1], (1, 1, 1, shader_stage::FRAGMENT));
    }
}
