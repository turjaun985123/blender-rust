//! Registry of static compositor caches with two-phase reset/free.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/static_cache_manager.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One named cache slot; `generation` counts how often it was reset, and a
/// slot is only actually dropped on the second consecutive reset.
#[derive(Clone, Debug, Default)]
pub struct CacheSlot {
    pub entries: usize,
    pub marked_stale: bool,
    pub generation: u64,
}
impl CacheSlot {
    pub fn insert(&mut self) { self.entries += 1; self.marked_stale = false; }
    pub fn reset(&mut self) {
        self.generation += 1;
        if self.marked_stale {
            self.entries = 0;
            self.marked_stale = false;
        } else {
            self.marked_stale = true;
        }
    }
    pub fn is_empty(&self) -> bool { self.entries == 0 }
}

/// All static caches the compositor keeps between evaluations.
#[derive(Clone, Debug, Default)]
pub struct StaticCacheManager {
    pub symmetric_blur_weights: CacheSlot,
    pub symmetric_separable_blur_weights: CacheSlot,
    pub morphological_distance_feather_weights: CacheSlot,
    pub cached_masks: CacheSlot,
    pub smaa_precomputed_textures: CacheSlot,
    pub ocio_color_space_conversion_shaders: CacheSlot,
    pub ocio_to_display_shaders: CacheSlot,
    pub distortion_grids: CacheSlot,
    pub keying_screens: CacheSlot,
    pub cached_shaders: CacheSlot,
    pub bokeh_kernels: CacheSlot,
    pub cached_images: CacheSlot,
    pub deriche_gaussian_coefficients: CacheSlot,
    pub van_vliet_gaussian_coefficients: CacheSlot,
    pub fog_glow_kernels: CacheSlot,
    pub image_coordinates: CacheSlot,
    pub string_images: CacheSlot,
}

impl StaticCacheManager {
    pub fn new() -> Self { Self::default() }

    fn slots_mut(&mut self) -> Vec<&mut CacheSlot> {
        vec![
            &mut self.symmetric_blur_weights,
            &mut self.symmetric_separable_blur_weights,
            &mut self.morphological_distance_feather_weights,
            &mut self.cached_masks,
            &mut self.smaa_precomputed_textures,
            &mut self.ocio_color_space_conversion_shaders,
            &mut self.ocio_to_display_shaders,
            &mut self.distortion_grids,
            &mut self.keying_screens,
            &mut self.cached_shaders,
            &mut self.bokeh_kernels,
            &mut self.cached_images,
            &mut self.deriche_gaussian_coefficients,
            &mut self.van_vliet_gaussian_coefficients,
            &mut self.fog_glow_kernels,
            &mut self.image_coordinates,
            &mut self.string_images,
        ]
    }

    pub fn slot_names() -> [&'static str; 17] {
        ["symmetric_blur_weights", "symmetric_separable_blur_weights",
         "morphological_distance_feather_weights", "cached_masks",
         "smaa_precomputed_textures", "ocio_color_space_conversion_shaders",
         "ocio_to_display_shaders", "distortion_grids", "keying_screens",
         "cached_shaders", "bokeh_kernels", "cached_images",
         "deriche_gaussian_coefficients", "van_vliet_gaussian_coefficients",
         "fog_glow_kernels", "image_coordinates", "string_images"]
    }

    /// Mark every cache as not needed; entries survive until the next reset.
    pub fn reset(&mut self) {
        for slot in self.slots_mut() { slot.reset(); }
    }

    /// Resetting twice frees everything: the first pass declares resources
    /// unneeded, the second deletes them.
    pub fn free(&mut self) {
        self.reset();
        self.reset();
    }

    pub fn total_entries(&self) -> usize {
        self.symmetric_blur_weights.entries + self.cached_shaders.entries
            + self.cached_images.entries + self.bokeh_kernels.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_needs_two_resets() {
        let mut manager = StaticCacheManager::new();
        manager.cached_shaders.insert();
        manager.reset();
        assert_eq!(manager.cached_shaders.entries, 1);
        manager.reset();
        assert_eq!(manager.cached_shaders.entries, 0);
        manager.cached_images.insert();
        manager.free();
        assert!(manager.cached_images.is_empty());
        assert_eq!(StaticCacheManager::slot_names().len(), 17);
    }
}
