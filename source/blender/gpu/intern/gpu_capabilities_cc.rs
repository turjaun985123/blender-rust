//! Rust port of upstream Blender file `source/blender/gpu/intern/gpu_capabilities.cc`.
//! Upstream commit: 7d892b4e. Capability query functions over the global capability record.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_capabilities.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 257;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: context memory statistics and stereo front-buffer probe supplied by caller";

/// Capability record (mirror of the private struct; kept local so the
/// file is self-contained).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    pub max_texture_size: i32,
    pub max_texture_3d_size: i32,
    pub max_buffer_texture_size: u32,
    pub max_texture_layers: i32,
    pub max_textures: i32,
    pub max_images: i32,
    pub max_work_group_count: [i32; 3],
    pub max_work_group_size: [i32; 3],
    pub max_uniforms_vert: i32,
    pub max_uniforms_frag: i32,
    pub max_batch_indices: i32,
    pub max_batch_vertices: i32,
    pub max_vertex_attribs: i32,
    pub max_varying_floats: i32,
    pub extensions: Vec<String>,
    pub use_subprocess_shader_compilations: bool,
    pub max_parallel_compilations: i32,
    pub depth_blitting_workaround: bool,
    pub use_main_context_workaround: bool,
    pub use_hq_normals_workaround: bool,
    pub frontbuffer_read_workaround: bool,
    pub stencil_classify_buffer_workaround: bool,
    pub geometry_shader_support: bool,
    pub hdr_viewport_support: bool,
    pub multi_viewport_support: bool,
    pub stencil_export_support: bool,
    pub ray_query_support: bool,
    pub vertex_pipeline_stores_and_atomics_support: bool,
    pub max_shader_storage_buffer_bindings: i32,
    pub max_compute_shader_storage_blocks: i32,
    pub minimum_per_vertex_stride: i32,
    pub max_uniform_buffer_size: usize,
    pub max_storage_buffer_size: usize,
    pub storage_buffer_alignment: usize,
    pub mem_stats_support: bool,
}
impl Capabilities {
    pub fn new() -> Self {
        Self {
            max_parallel_compilations: -1,
            minimum_per_vertex_stride: 1,
            storage_buffer_alignment: 256,
            ..Self::default()
        }
    }
    pub fn max_texture_size(&self) -> i32 { self.max_texture_size }
    pub fn max_texture_3d_size(&self) -> i32 { self.max_texture_3d_size }
    pub fn max_buffer_texture_size(&self) -> u32 { self.max_buffer_texture_size }
    /// Clamp a requested texture resolution by the user limit
    /// (`glreslimit`, 0 = unset) and the device maximum.
    pub fn texture_size_with_limit(&self, res: i32, glreslimit: i32) -> i32 {
        let size = self.max_texture_size;
        let reslimit = if glreslimit != 0 { glreslimit.min(size) } else { size };
        reslimit.min(res)
    }
    /// Area must fit in a quarter of the maximum square texture.
    pub fn is_safe_texture_size(&self, width: i32, height: i32) -> bool {
        let max = self.max_texture_size as i64;
        i64::from(width) * i64::from(height) <= max * max / 4
    }
    pub fn max_texture_layers(&self) -> i32 { self.max_texture_layers }
    pub fn max_textures(&self) -> i32 { self.max_textures }
    pub fn max_images(&self) -> i32 { self.max_images }
    pub fn max_work_group_count(&self, index: usize) -> i32 {
        self.max_work_group_count.get(index).copied().unwrap_or(0)
    }
    pub fn max_work_group_size(&self, index: usize) -> i32 {
        self.max_work_group_size.get(index).copied().unwrap_or(0)
    }
    pub fn max_uniforms_vert(&self) -> i32 { self.max_uniforms_vert }
    pub fn max_uniforms_frag(&self) -> i32 { self.max_uniforms_frag }
    pub fn max_batch_indices(&self) -> i32 { self.max_batch_indices }
    pub fn max_batch_vertices(&self) -> i32 { self.max_batch_vertices }
    pub fn max_vertex_attribs(&self) -> i32 { self.max_vertex_attribs }
    pub fn max_varying_floats(&self) -> i32 { self.max_varying_floats }
    pub fn extensions_len(&self) -> i32 { self.extensions.len() as i32 }
    pub fn extension_get(&self, index: i32) -> &str {
        usize::try_from(index).ok()
            .and_then(|i| self.extensions.get(i))
            .map(|s| s.as_str())
            .unwrap_or("")
    }
    pub fn use_subprocess_compilation(&self) -> bool {
        self.use_subprocess_shader_compilations
    }
    pub fn max_parallel_compilations(&self) -> i32 {
        self.max_parallel_compilations
    }
    pub fn depth_blitting_workaround(&self) -> bool {
        self.depth_blitting_workaround
    }
    pub fn use_main_context_workaround(&self) -> bool {
        self.use_main_context_workaround
    }
    pub fn use_hq_normals_workaround(&self) -> bool {
        self.use_hq_normals_workaround
    }
    pub fn frontbuffer_read_workaround(&self) -> bool {
        self.frontbuffer_read_workaround
    }
    pub fn stencil_classify_buffer_workaround(&self) -> bool {
        self.stencil_classify_buffer_workaround
    }
    pub fn geometry_shader_support(&self) -> bool {
        self.geometry_shader_support
    }
    pub fn hdr_support(&self) -> bool { self.hdr_viewport_support }
    pub fn multi_viewport_support(&self) -> bool {
        self.multi_viewport_support
    }
    pub fn stencil_export_support(&self) -> bool {
        self.stencil_export_support
    }
    pub fn ray_query_support(&self) -> bool { self.ray_query_support }
    pub fn vertex_pipeline_stores_and_atomics_support(&self) -> bool {
        self.vertex_pipeline_stores_and_atomics_support
    }
    pub fn max_shader_storage_buffer_bindings(&self) -> i32 {
        self.max_shader_storage_buffer_bindings
    }
    pub fn max_compute_shader_storage_blocks(&self) -> i32 {
        self.max_compute_shader_storage_blocks
    }
    pub fn minimum_per_vertex_stride(&self) -> i32 {
        self.minimum_per_vertex_stride
    }
    pub fn max_uniform_buffer_size(&self) -> usize {
        self.max_uniform_buffer_size
    }
    pub fn max_storage_buffer_size(&self) -> usize {
        self.max_storage_buffer_size
    }
    pub fn storage_buffer_alignment(&self) -> usize {
        self.storage_buffer_alignment
    }
    pub fn mem_stats_supported(&self) -> bool { self.mem_stats_support }
    /// Memory statistics come from the context upstream; the caller
    /// supplies the pair, gated on support.
    pub fn mem_stats_get(&self, context_stats: (i32, i32)) -> (i32, i32) {
        if self.mem_stats_support { context_stats } else { (0, 0) }
    }
    /// Stereo quad-buffer exists when a front-right buffer exists.
    pub fn stereo_quadbuffer_support(&self, has_front_right: bool) -> bool {
        has_front_right
    }
    /// Set the parallel-compilation override; only valid while the
    /// sentinel (-1) is still in place.
    pub fn compilation_subprocess_override_set(&mut self, count: i32) -> bool {
        if self.max_parallel_compilations != -1 { return false; }
        self.max_parallel_compilations = count;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queries() {
        let mut caps = Capabilities::new();
        caps.max_texture_size = 16384;
        assert_eq!(caps.texture_size_with_limit(8192, 0), 8192);
        assert_eq!(caps.texture_size_with_limit(8192, 4096), 4096);
        assert_eq!(caps.texture_size_with_limit(32768, 0), 16384);
        assert!(caps.is_safe_texture_size(8192, 8192));
        assert!(!caps.is_safe_texture_size(16384, 16384));
        assert!(caps.compilation_subprocess_override_set(4));
        assert!(!caps.compilation_subprocess_override_set(8));
        assert_eq!(caps.max_parallel_compilations(), 4);
        assert_eq!(caps.mem_stats_get((100, 40)), (0, 0));
        caps.mem_stats_support = true;
        assert_eq!(caps.mem_stats_get((100, 40)), (100, 40));
        assert!(caps.stereo_quadbuffer_support(true));
    }
}
