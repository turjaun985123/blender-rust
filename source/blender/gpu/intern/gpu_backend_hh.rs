//! Rust port of upstream Blender file `source/blender/gpu/intern/gpu_backend.hh`.
//! Upstream commit: 7d892b4e. Backend interface (trait) plus debug-group colors.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_backend.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 136;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Object kinds a backend can allocate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AllocKind {
    Context, Batch, Fence, WorkInFlight, FrameBuffer, IndexBuf,
    PixelBuffer, QueryPool, Shader, Texture, TexturePool, UniformBuf,
    StorageBuf, VertBuf, TopLevelAs, BottomLevelAs,
}

/// Backend interface. Allocation methods return an opaque id, or
/// `None` where the backend cannot provide the object (the dummy
/// backend's contract). Default methods mirror upstream defaults.
pub trait GpuBackend {
    fn init_resources(&mut self);
    fn delete_resources(&mut self);
    fn compiler_id(&self) -> Option<u32> { None }
    fn compute_dispatch(&mut self, groups: [i32; 3]);
    fn compute_dispatch_indirect(&mut self, indirect_buf: u32);
    fn context_alloc(&mut self, ghost_window: u32, ghost_context: u32)
        -> Option<u32>;
    fn batch_alloc(&mut self) -> Option<u32>;
    fn fence_alloc(&mut self) -> Option<u32>;
    fn work_in_flight_alloc(&mut self, max_in_flight: u32) -> Option<u32>;
    fn framebuffer_alloc(&mut self, name: &str) -> Option<u32>;
    fn indexbuf_alloc(&mut self) -> Option<u32>;
    fn pixelbuf_alloc(&mut self, size: usize) -> Option<u32>;
    fn querypool_alloc(&mut self) -> Option<u32>;
    fn shader_alloc(&mut self, name: &str) -> Option<u32>;
    fn texture_alloc(&mut self, name: &str) -> Option<u32>;
    fn texturepool_alloc(&mut self) -> Option<u32>;
    fn uniformbuf_alloc(&mut self, size: usize, name: &str) -> Option<u32>;
    fn storagebuf_alloc(&mut self, size: usize, usage: u32, name: &str)
        -> Option<u32>;
    fn vertbuf_alloc(&mut self) -> Option<u32>;
    fn tlas_alloc(&mut self, name: &str) -> Option<u32>;
    fn blas_alloc(&mut self, name: &str) -> Option<u32>;
    fn shader_cache_dir_clear_old(&mut self);
    fn pipelines_compiled_since_last_reset(&self) -> bool { false }
    fn reset_pipeline_compilation_tracking(&mut self) {}
    fn render_begin(&mut self);
    fn render_end(&mut self);
    fn render_step(&mut self, force_resource_release: bool);
}

/// Debug-group colors by well-known group name; unknown groups get the
/// default (all-zero) color.
pub const DEBUG_GROUP_COLOR_DEFAULT: [f32; 4] = [0.0, 0.0, 0.0, 0.0];
pub fn debug_group_color(name: &str) -> [f32; 4] {
    match name {
        "EEVEE" => [1.0, 0.5, 0.0, 1.0],
        "External" => [0.0, 0.0, 1.0, 1.0],
        "GpencilMode" => [1.0, 1.0, 0.0, 1.0],
        "UV/Image" => [0.0, 1.0, 1.0, 1.0],
        "Overlay" => [0.0, 1.0, 0.5, 1.0],
        "Workbench" => [0.0, 0.7, 1.0, 1.0],
        "Cycles" => [0.0, 0.5, 1.0, 1.0],
        "BackBuffer.Blit" => [0.5, 0.7, 1.0, 1.0],
        "Compositor" => [1.0, 0.5, 0.7, 1.0],
        _ => DEBUG_GROUP_COLOR_DEFAULT,
    }
}

/// Recording backend used to exercise the trait contract.
#[derive(Clone, Debug, Default)]
pub struct RecordingBackend {
    pub next_id: u32,
    pub allocations: Vec<AllocKind>,
    pub compiler: Option<u32>,
    pub pipelines_compiled: bool,
}
impl RecordingBackend {
    pub fn new() -> Self { Self { next_id: 1, ..Self::default() } }
    fn alloc(&mut self, kind: AllocKind) -> Option<u32> {
        self.allocations.push(kind);
        let id = self.next_id;
        self.next_id += 1;
        Some(id)
    }
}
impl GpuBackend for RecordingBackend {
    fn init_resources(&mut self) {}
    fn delete_resources(&mut self) {}
    fn compiler_id(&self) -> Option<u32> { self.compiler }
    fn compute_dispatch(&mut self, _groups: [i32; 3]) {}
    fn compute_dispatch_indirect(&mut self, _indirect_buf: u32) {}
    fn context_alloc(&mut self, _w: u32, _c: u32) -> Option<u32> {
        self.alloc(AllocKind::Context)
    }
    fn batch_alloc(&mut self) -> Option<u32> { self.alloc(AllocKind::Batch) }
    fn fence_alloc(&mut self) -> Option<u32> { self.alloc(AllocKind::Fence) }
    fn work_in_flight_alloc(&mut self, _max: u32) -> Option<u32> {
        self.alloc(AllocKind::WorkInFlight)
    }
    fn framebuffer_alloc(&mut self, _name: &str) -> Option<u32> {
        self.alloc(AllocKind::FrameBuffer)
    }
    fn indexbuf_alloc(&mut self) -> Option<u32> {
        self.alloc(AllocKind::IndexBuf)
    }
    fn pixelbuf_alloc(&mut self, _size: usize) -> Option<u32> {
        self.alloc(AllocKind::PixelBuffer)
    }
    fn querypool_alloc(&mut self) -> Option<u32> {
        self.alloc(AllocKind::QueryPool)
    }
    fn shader_alloc(&mut self, _name: &str) -> Option<u32> {
        self.alloc(AllocKind::Shader)
    }
    fn texture_alloc(&mut self, _name: &str) -> Option<u32> {
        self.alloc(AllocKind::Texture)
    }
    fn texturepool_alloc(&mut self) -> Option<u32> {
        self.alloc(AllocKind::TexturePool)
    }
    fn uniformbuf_alloc(&mut self, _size: usize, _name: &str) -> Option<u32> {
        self.alloc(AllocKind::UniformBuf)
    }
    fn storagebuf_alloc(&mut self, _size: usize, _usage: u32,
                        _name: &str) -> Option<u32> {
        self.alloc(AllocKind::StorageBuf)
    }
    fn vertbuf_alloc(&mut self) -> Option<u32> { self.alloc(AllocKind::VertBuf) }
    fn tlas_alloc(&mut self, _name: &str) -> Option<u32> {
        self.alloc(AllocKind::TopLevelAs)
    }
    fn blas_alloc(&mut self, _name: &str) -> Option<u32> {
        self.alloc(AllocKind::BottomLevelAs)
    }
    fn shader_cache_dir_clear_old(&mut self) {}
    fn pipelines_compiled_since_last_reset(&self) -> bool {
        self.pipelines_compiled
    }
    fn reset_pipeline_compilation_tracking(&mut self) {
        self.pipelines_compiled = false;
    }
    fn render_begin(&mut self) {}
    fn render_end(&mut self) {}
    fn render_step(&mut self, _force: bool) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colors_and_allocations() {
        assert_eq!(debug_group_color("EEVEE"), [1.0, 0.5, 0.0, 1.0]);
        assert_eq!(debug_group_color("nope"), DEBUG_GROUP_COLOR_DEFAULT);
        let mut backend = RecordingBackend::new();
        assert!(backend.batch_alloc().is_some());
        assert!(backend.shader_alloc("s").is_some());
        assert_eq!(backend.allocations.len(), 2);
        assert!(!backend.pipelines_compiled_since_last_reset());
    }
}
