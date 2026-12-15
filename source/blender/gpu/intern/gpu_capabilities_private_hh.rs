//! Rust port of upstream Blender file `source/blender/gpu/intern/gpu_capabilities_private.hh`.
//! Upstream commit: 7d892b4e. Device capability record with upstream defaults.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_capabilities_private.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Capability values filled in by the active backend at init.
/// Defaults are the upstream zero/false state, with the storage
/// buffer alignment and parallel-compilation sentinel preserved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuCapabilities {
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
    pub max_shader_storage_buffer_bindings: i32,
    pub max_compute_shader_storage_blocks: i32,
    pub max_uniform_buffer_size: usize,
    pub max_storage_buffer_size: usize,
    pub storage_buffer_alignment: usize,
    pub extensions_len: i32,
    pub extensions: Vec<String>,
    pub mem_stats_support: bool,
    pub geometry_shader_support: bool,
    pub hdr_viewport_support: bool,
    pub multi_viewport_support: bool,
    pub stencil_export_support: bool,
    pub ray_query_support: bool,
    pub vertex_pipeline_stores_and_atomics_support: bool,
    pub srgb_write_direct_support: bool,
    pub srgb_write_view_support: bool,
    /// -1 until the subprocess override or backend sets it.
    pub max_parallel_compilations: i32,
    pub depth_blitting_workaround: bool,
    pub use_main_context_workaround: bool,
    pub use_hq_normals_workaround: bool,
    pub stencil_classify_buffer_workaround: bool,
    pub texture_pool_workaround: bool,
    pub frontbuffer_read_workaround: bool,
    pub use_subprocess_shader_compilations: bool,
    pub minimum_per_vertex_stride: i32,
}
impl Default for GpuCapabilities {
    fn default() -> Self {
        Self {
            max_texture_size: 0,
            max_texture_3d_size: 0,
            max_buffer_texture_size: 0,
            max_texture_layers: 0,
            max_textures: 0,
            max_images: 0,
            max_work_group_count: [0; 3],
            max_work_group_size: [0; 3],
            max_uniforms_vert: 0,
            max_uniforms_frag: 0,
            max_batch_indices: 0,
            max_batch_vertices: 0,
            max_vertex_attribs: 0,
            max_varying_floats: 0,
            max_shader_storage_buffer_bindings: 0,
            max_compute_shader_storage_blocks: 0,
            max_uniform_buffer_size: 0,
            max_storage_buffer_size: 0,
            storage_buffer_alignment: 256,
            extensions_len: 0,
            extensions: Vec::new(),
            mem_stats_support: false,
            geometry_shader_support: false,
            hdr_viewport_support: false,
            multi_viewport_support: false,
            stencil_export_support: false,
            ray_query_support: false,
            vertex_pipeline_stores_and_atomics_support: false,
            srgb_write_direct_support: false,
            srgb_write_view_support: false,
            max_parallel_compilations: -1,
            depth_blitting_workaround: false,
            use_main_context_workaround: false,
            use_hq_normals_workaround: false,
            stencil_classify_buffer_workaround: false,
            texture_pool_workaround: false,
            frontbuffer_read_workaround: false,
            use_subprocess_shader_compilations: false,
            minimum_per_vertex_stride: 1,
        }
    }
}
impl GpuCapabilities {
    pub fn extension_get(&self, index: i32) -> &str {
        usize::try_from(index).ok()
            .and_then(|i| self.extensions.get(i))
            .map(|s| s.as_str())
            .unwrap_or("")
    }
    pub fn has_extension(&self, name: &str) -> bool {
        self.extensions.iter().any(|e| e == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let caps = GpuCapabilities::default();
        assert_eq!(caps.storage_buffer_alignment, 256);
        assert_eq!(caps.max_parallel_compilations, -1);
        assert_eq!(caps.minimum_per_vertex_stride, 1);
        assert_eq!(caps.extension_get(0), "");
    }
}
