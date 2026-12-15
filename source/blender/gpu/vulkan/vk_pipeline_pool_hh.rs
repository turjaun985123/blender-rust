//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_pipeline_pool.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_pipeline_pool.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 520;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: pipeline cache keys and pool modelled; async compile modelled as pending set";

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkComputeInfo {
    pub shader_module: u64,
    pub pipeline_layout: u64,
}
impl VkComputeInfo {
    pub fn pipeline_layout_get(&self) -> u64 { self.pipeline_layout }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct VertexIn {
    pub topology: u32,
    pub bindings_hash: u64,
    pub attributes_hash: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Shaders {
    pub pipeline_layout: u64,
    pub vertex_module: u64,
    pub geometry_module: u64,
    pub fragment_module: u64,
    pub topology: u32,
    pub viewport_count: u32,
    pub viewports_hash: u64,
    pub scissors_hash: u64,
    pub has_depth: bool,
    pub has_stencil: bool,
    pub state_hash: u64,
}
impl Shaders {
    pub fn pipeline_layout_get(&self) -> u64 { self.pipeline_layout }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FragmentOut {
    pub depth_attachment_format: u32,
    pub stencil_attachment_format: u32,
    pub color_attachment_formats: Vec<u32>,
    pub blend_hash: u64,
    pub sample_count: u32,
}

/// Full graphics pipeline key, split for pipeline-library reuse.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct VkGraphicsInfo {
    pub vertex_in: VertexIn,
    pub shaders: Shaders,
    pub fragment_out: FragmentOut,
}
impl VkGraphicsInfo {
    pub fn pipeline_layout_get(&self) -> u64 { self.shaders.pipeline_layout }
    pub fn hash64(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }
}

/// Generic pipeline map with compile-on-miss and pending tracking.
#[derive(Debug)]
pub struct VkPipelineMap<K: Eq + Hash + Clone> {
    pipelines: HashMap<K, u64>,
    pending: HashSet<K>,
    next_handle: u64,
    pub compiled_since_last_reset: u64,
}
impl<K: Eq + Hash + Clone> Default for VkPipelineMap<K> {
    fn default() -> Self {
        Self { pipelines: HashMap::new(), pending: HashSet::new(),
               next_handle: 1, compiled_since_last_reset: 0 }
    }
}
impl<K: Eq + Hash + Clone> VkPipelineMap<K> {
    pub fn get_or_create(&mut self, info: &K) -> (u64, bool) {
        if let Some(h) = self.pipelines.get(info) { return (*h, false); }
        let handle = self.next_handle;
        self.next_handle += 1;
        self.pipelines.insert(info.clone(), handle);
        self.compiled_since_last_reset += 1;
        (handle, true)
    }
    pub fn request_async(&mut self, info: &K) {
        if !self.pipelines.contains_key(info) {
            self.pending.insert(info.clone());
        }
    }
    pub fn wait_for_completion(&mut self, info: &K) -> u64 {
        self.pending.remove(info);
        self.get_or_create(info).0
    }
    pub fn is_pending(&self, info: &K) -> bool { self.pending.contains(info) }
    pub fn discard(&mut self, layout: u64, layout_of: impl Fn(&K) -> u64) -> usize {
        let before = self.pipelines.len();
        self.pipelines.retain(|k, _| layout_of(k) != layout);
        before - self.pipelines.len()
    }
    pub fn free_data(&mut self) {
        self.pipelines.clear();
        self.pending.clear();
    }
    pub fn len(&self) -> usize { self.pipelines.len() }
    pub fn reset_compilation_tracking(&mut self) { self.compiled_since_last_reset = 0; }
}

/// Pool owning compute + graphics (full and library-part) maps.
#[derive(Debug, Default)]
pub struct VkPipelinePool {
    pub compute: VkPipelineMap<VkComputeInfo>,
    pub graphics: VkPipelineMap<VkGraphicsInfo>,
    pub vertex_input_libs: VkPipelineMap<VertexIn>,
    pub shaders_libs: VkPipelineMap<Shaders>,
    pub fragment_output_libs: VkPipelineMap<FragmentOut>,
    pub pipeline_cache: u64,
    pub use_libraries: bool,
}
impl VkPipelinePool {
    pub fn init(&mut self, pipeline_cache: u64, use_libraries: bool) {
        self.pipeline_cache = pipeline_cache;
        self.use_libraries = use_libraries;
    }
    pub fn get_or_create_compute_pipeline(&mut self, info: &VkComputeInfo) -> (u64, bool) {
        self.compute.get_or_create(info)
    }
    pub fn get_or_create_graphics_pipeline(&mut self, info: &VkGraphicsInfo) -> (u64, bool) {
        self.graphics.get_or_create(info)
    }
    pub fn get_or_create_vertex_input_lib(&mut self, info: &VertexIn) -> (u64, bool) {
        self.vertex_input_libs.get_or_create(info)
    }
    pub fn get_or_create_shaders_lib(&mut self, info: &Shaders) -> (u64, bool) {
        self.shaders_libs.get_or_create(info)
    }
    pub fn get_or_create_fragment_output_lib(&mut self, info: &FragmentOut) -> (u64, bool) {
        self.fragment_output_libs.get_or_create(info)
    }
    pub fn compiled_since_last_reset(&self) -> u64 {
        self.compute.compiled_since_last_reset + self.graphics.compiled_since_last_reset
            + self.vertex_input_libs.compiled_since_last_reset
            + self.shaders_libs.compiled_since_last_reset
            + self.fragment_output_libs.compiled_since_last_reset
    }
    pub fn reset_compilation_tracking(&mut self) {
        self.compute.reset_compilation_tracking();
        self.graphics.reset_compilation_tracking();
        self.vertex_input_libs.reset_compilation_tracking();
        self.shaders_libs.reset_compilation_tracking();
        self.fragment_output_libs.reset_compilation_tracking();
    }
    pub fn deinit(&mut self) {
        self.compute.free_data();
        self.graphics.free_data();
        self.vertex_input_libs.free_data();
        self.shaders_libs.free_data();
        self.fragment_output_libs.free_data();
        self.pipeline_cache = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pool_caching() {
        let mut pool = VkPipelinePool::default();
        pool.init(7, true);
        let info = VkGraphicsInfo::default();
        let (h1, created) = pool.get_or_create_graphics_pipeline(&info);
        assert!(created);
        assert_eq!(pool.get_or_create_graphics_pipeline(&info), (h1, false));
        assert_eq!(pool.compiled_since_last_reset(), 1);
        pool.reset_compilation_tracking();
        assert_eq!(pool.compiled_since_last_reset(), 0);
    }
}
