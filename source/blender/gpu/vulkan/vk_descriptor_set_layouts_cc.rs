//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_descriptor_set_layouts.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_descriptor_set_layouts.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 95;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: layout creation modelled as handle allocation; mutex modelled by &mut access";

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LayoutKey { pub descriptor_types: Vec<u32>, pub stage_flags: u32 }

/// Implementation-side cache with creation/destruction accounting.
#[derive(Debug, Default)]
pub struct LayoutCacheImpl {
    map: HashMap<LayoutKey, u64>,
    next: u64,
    pub created: u64,
    pub destroyed: u64,
    pub lookups: u64,
    pub hits: u64,
}
impl LayoutCacheImpl {
    pub fn new() -> Self { Self { next: 1, ..Self::default() } }
    pub fn get_or_create(&mut self, key: LayoutKey) -> (u64, bool) {
        self.lookups += 1;
        if let Some(h) = self.map.get(&key) {
            self.hits += 1;
            return (*h, false);
        }
        let h = self.next;
        self.next += 1;
        self.created += 1;
        self.map.insert(key, h);
        (h, true)
    }
    /// Rebuild the binding records a creation call would receive.
    pub fn update_layout_bindings(key: &LayoutKey) -> Vec<(u32, u32, u32)> {
        key.descriptor_types.iter().enumerate()
            .map(|(i, ty)| (i as u32, *ty, key.stage_flags))
            .collect()
    }
    pub fn deinit(&mut self) {
        self.destroyed += self.map.len() as u64;
        self.map.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hit_rate() {
        let mut c = LayoutCacheImpl::new();
        let key = LayoutKey { descriptor_types: vec![7], stage_flags: 0x20 };
        c.get_or_create(key.clone());
        c.get_or_create(key);
        assert_eq!((c.lookups, c.hits, c.created), (2, 1, 1));
        c.deinit();
        assert_eq!(c.destroyed, 1);
    }
}
