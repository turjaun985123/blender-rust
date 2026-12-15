//! Rust mirror of Blender's `GPU_capabilities.hh`: the reported
//! implementation limits of the active backend, the driver workarounds
//! that are switched on, and the optional features code may rely on.
//! Upstream these are free functions reading global backend state; here
//! the state is an explicit [`Capabilities`] value and every query is a
//! method on it, so limits can be fabricated in tests and the derived
//! heuristics (safe texture size, clamped resolution) stay pure.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_capabilities.hh";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written";

/// Driver workarounds enabled for the active device. Each flag switches
/// some code path to a slower but correct variant on affected drivers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Workarounds {
    /// Stencil classify buffer needs the alternate path.
    pub stencil_classify_buffer: bool,
    /// Depth blitting is broken; copy through another route.
    pub depth_blitting: bool,
    /// Work must be issued on the main context.
    pub use_main_context: bool,
    /// High-quality normals need the workaround encoding.
    pub use_hq_normals: bool,
    /// The front buffer cannot be read back in this configuration.
    pub frontbuffer_read: bool,
}

/// Optional features the active context may or may not support.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeatureSupport {
    pub geometry_shader: bool,
    pub hdr: bool,
    pub multi_viewport: bool,
    pub stencil_export: bool,
    pub ray_query: bool,
    pub vertex_pipeline_stores_and_atomics: bool,
    /// Quad-buffer stereo for the active context + window.
    pub stereo_quadbuffer: bool,
    /// Device memory statistics can be queried.
    pub mem_stats: bool,
}

/// Reported device memory, in megabytes as upstream reports it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemStats {
    pub total_mb: i32,
    pub free_mb: i32,
}

/// Everything `GPU_capabilities.hh` exposes about one backend device.
#[derive(Clone, Debug, PartialEq)]
pub struct Capabilities {
    pub max_texture_size: i32,
    pub max_texture_3d_size: i32,
    pub max_buffer_texture_size: u32,
    pub max_texture_layers: i32,
    pub max_textures: i32,
    pub max_images: i32,
    /// Per-dimension compute work-group count limits (x, y, z).
    pub max_work_group_count: [i32; 3],
    /// Per-dimension compute work-group size limits (x, y, z).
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
    /// Alignment, in bytes, required for SSBO sub-range binding offsets.
    pub storage_buffer_alignment: usize,
    pub extensions: Vec<String>,
    pub workarounds: Workarounds,
    pub support: FeatureSupport,
    pub mem_stats: Option<MemStats>,
    /// Minimum stride, in bytes, between per-vertex attributes.
    pub minimum_per_vertex_stride: i32,
    /// Whether shader compilation may run in subprocesses, and how many
    /// compilations may run in parallel.
    pub use_subprocess_compilation: bool,
    pub max_parallel_compilations: i32,
    /// Startup-only override of the parallel-compilation count
    /// (`GPU_compilation_subprocess_override_set`); `None` until set.
    compilation_subprocess_override: Option<i32>,
}

impl Default for Capabilities {
    /// Conservative floor values: what code may assume before a real
    /// backend has reported in. Not a claim about any actual device.
    fn default() -> Self {
        Self {
            max_texture_size: 8192,
            max_texture_3d_size: 2048,
            max_buffer_texture_size: 1 << 27,
            max_texture_layers: 2048,
            max_textures: 32,
            max_images: 8,
            max_work_group_count: [65535, 65535, 65535],
            max_work_group_size: [1024, 1024, 64],
            max_uniforms_vert: 1024,
            max_uniforms_frag: 1024,
            max_batch_indices: 1 << 24,
            max_batch_vertices: 1 << 24,
            max_vertex_attribs: 16,
            max_varying_floats: 128,
            max_shader_storage_buffer_bindings: 16,
            max_compute_shader_storage_blocks: 16,
            max_uniform_buffer_size: 64 * 1024,
            max_storage_buffer_size: 128 * 1024 * 1024,
            storage_buffer_alignment: 256,
            extensions: Vec::new(),
            workarounds: Workarounds::default(),
            support: FeatureSupport::default(),
            mem_stats: None,
            minimum_per_vertex_stride: 1,
            use_subprocess_compilation: false,
            max_parallel_compilations: 1,
            compilation_subprocess_override: None,
        }
    }
}

impl Capabilities {
    pub fn max_texture_size(&self) -> i32 {
        self.max_texture_size
    }
    pub fn max_texture_3d_size(&self) -> i32 {
        self.max_texture_3d_size
    }
    pub fn max_buffer_texture_size(&self) -> u32 {
        self.max_buffer_texture_size
    }
    pub fn max_texture_layers(&self) -> i32 {
        self.max_texture_layers
    }
    pub fn max_textures(&self) -> i32 {
        self.max_textures
    }
    pub fn max_images(&self) -> i32 {
        self.max_images
    }

    /// Work-group limit for dimension `index` (0, 1 or 2); other indices
    /// report 0 rather than reading out of bounds.
    pub fn max_work_group_count(&self, index: i32) -> i32 {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.max_work_group_count.get(i).copied())
            .unwrap_or(0)
    }

    pub fn max_work_group_size(&self, index: i32) -> i32 {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.max_work_group_size.get(i).copied())
            .unwrap_or(0)
    }

    pub fn max_uniforms_vert(&self) -> i32 {
        self.max_uniforms_vert
    }
    pub fn max_uniforms_frag(&self) -> i32 {
        self.max_uniforms_frag
    }
    pub fn max_batch_indices(&self) -> i32 {
        self.max_batch_indices
    }
    pub fn max_batch_vertices(&self) -> i32 {
        self.max_batch_vertices
    }
    pub fn max_vertex_attribs(&self) -> i32 {
        self.max_vertex_attribs
    }
    pub fn max_varying_floats(&self) -> i32 {
        self.max_varying_floats
    }
    pub fn max_shader_storage_buffer_bindings(&self) -> i32 {
        self.max_shader_storage_buffer_bindings
    }
    pub fn max_compute_shader_storage_blocks(&self) -> i32 {
        self.max_compute_shader_storage_blocks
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

    pub fn extensions_len(&self) -> i32 {
        self.extensions.len() as i32
    }

    /// Extension name by index, `None` when out of range.
    pub fn extension_get(&self, index: i32) -> Option<&str> {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.extensions.get(i))
            .map(String::as_str)
    }

    pub fn has_extension(&self, name: &str) -> bool {
        self.extensions.iter().any(|e| e == name)
    }

    /// `GPU_texture_size_with_limit`: clamp a requested resolution to the
    /// largest texture the device accepts.
    pub fn texture_size_with_limit(&self, res: i32) -> i32 {
        res.min(self.max_texture_size)
    }

    /// `GPU_is_safe_texture_size`: heuristic that allocating a texture
    /// covering at most a quarter of the maximum texture area should be
    /// safe. Creation can still fail (memory pressure, format), as the
    /// upstream documentation warns.
    pub fn is_safe_texture_size(&self, width: i32, height: i32) -> bool {
        if width <= 0 || height <= 0 {
            return false;
        }
        if width > self.max_texture_size || height > self.max_texture_size {
            return false;
        }
        let area = i64::from(width) * i64::from(height);
        let max_area = i64::from(self.max_texture_size) * i64::from(self.max_texture_size);
        area * 4 <= max_area
    }

    pub fn use_subprocess_compilation(&self) -> bool {
        self.use_subprocess_compilation
    }

    /// Parallel compilations allowed, honouring the startup override.
    pub fn max_parallel_compilations(&self) -> i32 {
        self.compilation_subprocess_override
            .unwrap_or(self.max_parallel_compilations)
    }

    /// `GPU_compilation_subprocess_override_set`. Upstream this must only
    /// be called at startup from argument parsing, never at runtime; the
    /// value is simply recorded here.
    pub fn compilation_subprocess_override_set(&mut self, count: i32) {
        self.compilation_subprocess_override = Some(count);
    }

    pub fn stencil_classify_buffer_workaround(&self) -> bool {
        self.workarounds.stencil_classify_buffer
    }
    pub fn depth_blitting_workaround(&self) -> bool {
        self.workarounds.depth_blitting
    }
    pub fn use_main_context_workaround(&self) -> bool {
        self.workarounds.use_main_context
    }
    pub fn use_hq_normals_workaround(&self) -> bool {
        self.workarounds.use_hq_normals
    }
    pub fn frontbuffer_read_workaround(&self) -> bool {
        self.workarounds.frontbuffer_read
    }

    pub fn geometry_shader_support(&self) -> bool {
        self.support.geometry_shader
    }
    pub fn hdr_support(&self) -> bool {
        self.support.hdr
    }
    pub fn multi_viewport_support(&self) -> bool {
        self.support.multi_viewport
    }
    pub fn stencil_export_support(&self) -> bool {
        self.support.stencil_export
    }
    pub fn ray_query_support(&self) -> bool {
        self.support.ray_query
    }
    pub fn vertex_pipeline_stores_and_atomics_support(&self) -> bool {
        self.support.vertex_pipeline_stores_and_atomics
    }
    pub fn stereo_quadbuffer_support(&self) -> bool {
        self.support.stereo_quadbuffer
    }

    pub fn mem_stats_supported(&self) -> bool {
        self.support.mem_stats && self.mem_stats.is_some()
    }

    /// `GPU_mem_stats_get`: total/free device memory when supported.
    pub fn mem_stats_get(&self) -> Option<MemStats> {
        if self.mem_stats_supported() {
            self.mem_stats
        } else {
            None
        }
    }

    pub fn minimum_per_vertex_stride(&self) -> i32 {
        self.minimum_per_vertex_stride
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texture_size_clamps_to_limit() {
        let caps = Capabilities::default();
        assert_eq!(caps.texture_size_with_limit(4096), 4096);
        assert_eq!(caps.texture_size_with_limit(65536), caps.max_texture_size());
    }

    #[test]
    fn safe_texture_size_uses_quarter_area_heuristic() {
        let caps = Capabilities {
            max_texture_size: 8192,
            ..Default::default()
        };
        // Half the max edge each way is exactly a quarter of the area.
        assert!(caps.is_safe_texture_size(4096, 4096));
        assert!(!caps.is_safe_texture_size(8192, 8192));
        assert!(!caps.is_safe_texture_size(16384, 16));
        assert!(!caps.is_safe_texture_size(0, 16));
    }

    #[test]
    fn work_group_limits_are_per_dimension() {
        let caps = Capabilities::default();
        assert_eq!(caps.max_work_group_size(0), 1024);
        assert_eq!(caps.max_work_group_size(2), 64);
        assert_eq!(caps.max_work_group_size(3), 0);
        assert_eq!(caps.max_work_group_count(-1), 0);
    }

    #[test]
    fn extensions_are_indexed_and_searchable() {
        let caps = Capabilities {
            extensions: vec!["GL_ARB_compute_shader".to_string()],
            ..Default::default()
        };
        assert_eq!(caps.extensions_len(), 1);
        assert_eq!(caps.extension_get(0), Some("GL_ARB_compute_shader"));
        assert_eq!(caps.extension_get(1), None);
        assert!(caps.has_extension("GL_ARB_compute_shader"));
    }

    #[test]
    fn compilation_override_wins_over_reported_count() {
        let mut caps = Capabilities {
            max_parallel_compilations: 4,
            ..Default::default()
        };
        assert_eq!(caps.max_parallel_compilations(), 4);
        caps.compilation_subprocess_override_set(1);
        assert_eq!(caps.max_parallel_compilations(), 1);
    }

    #[test]
    fn mem_stats_require_support_and_data() {
        let mut caps = Capabilities::default();
        assert_eq!(caps.mem_stats_get(), None);
        caps.support.mem_stats = true;
        caps.mem_stats = Some(MemStats {
            total_mb: 8192,
            free_mb: 4096,
        });
        assert!(caps.mem_stats_supported());
        assert_eq!(caps.mem_stats_get().map(|m| m.free_mb), Some(4096));
    }
}
