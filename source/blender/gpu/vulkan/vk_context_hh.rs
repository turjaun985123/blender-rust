//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_context.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_context.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 187;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: no real Vulkan/GHOST handles; render-graph execution modelled as state only";

use std::time::{Duration, Instant};

/// Bit flags controlling how a recorded render graph is flushed.
/// Values match the upstream enum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderGraphFlushFlags(pub u32);
impl RenderGraphFlushFlags {
    pub const NONE: Self = Self(0);
    pub const RENEW_RENDER_GRAPH: Self = Self(1 << 0);
    pub const SUBMIT: Self = Self(1 << 1);
    pub const WAIT_FOR_SUBMISSION: Self = Self(1 << 2);
    pub const WAIT_FOR_COMPLETION: Self = Self(1 << 3);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn insert(&mut self, other: Self) { self.0 |= other.0; }
}
impl std::ops::BitOr for RenderGraphFlushFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

/// One named timing scope inside a frame.
#[derive(Clone, Debug)]
pub struct ScopeTimings {
    pub name: String,
    pub start: Option<Instant>,
    pub end: Option<Instant>,
    pub finished: bool,
}
impl ScopeTimings {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), start: None, end: None, finished: false }
    }
    pub fn begin(&mut self) { self.start = Some(Instant::now()); self.finished = false; }
    pub fn finish(&mut self) { self.end = Some(Instant::now()); self.finished = true; }
    pub fn duration(&self) -> Option<Duration> {
        match (self.start, self.end) { (Some(s), Some(e)) => Some(e.duration_since(s)), _ => None }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Extent2d { pub width: u32, pub height: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SurfaceFormat { pub format: u32, pub color_space: u32 }

/// Stand-in identifiers for objects owned elsewhere in the backend.
pub type FrameBufferId = u64;
pub type ShaderId = u64;
pub type BatchId = u64;

/// Per-window Vulkan context state.
#[derive(Debug, Default)]
pub struct VkContext {
    pub extent: Extent2d,
    pub swap_chain_format: SurfaceFormat,
    pub active: bool,
    pub in_frame: bool,
    pub active_framebuffer: Option<FrameBufferId>,
    pub descriptor_pool: u64,
    pub streaming_buffer_count: usize,
    pub scope_timings: Vec<ScopeTimings>,
    pub debug_groups: Vec<(String, i32)>,
    pub capture_title: Option<String>,
    pub frame_index: u64,
    pub flush_count: u64,
    pub last_flush_flags: RenderGraphFlushFlags,
    pub specialization_constants_dirty: bool,
    pub backbuffer_synced: bool,
}
impl VkContext {
    pub fn new(width: u32, height: u32) -> Self {
        Self { extent: Extent2d { width, height }, ..Self::default() }
    }
    pub fn activate(&mut self) { self.active = true; }
    pub fn deactivate(&mut self) {
        self.active = false;
        self.active_framebuffer = None;
        self.debug_groups.clear();
    }
    pub fn begin_frame(&mut self) {
        self.in_frame = true;
        self.scope_timings.clear();
        self.backbuffer_synced = false;
    }
    pub fn end_frame(&mut self) {
        self.in_frame = false;
        self.frame_index += 1;
        self.process_frame_timings();
    }
    pub fn process_frame_timings(&mut self) {
        for scope in &mut self.scope_timings {
            if !scope.finished { scope.finish(); }
        }
    }
    pub fn flush(&mut self) {
        self.flush_render_graph(RenderGraphFlushFlags::SUBMIT | RenderGraphFlushFlags::RENEW_RENDER_GRAPH);
    }
    pub fn flush_render_graph(&mut self, flags: RenderGraphFlushFlags) {
        self.last_flush_flags = flags;
        if flags.contains(RenderGraphFlushFlags::SUBMIT) { self.flush_count += 1; }
    }
    pub fn finish(&mut self) {
        self.flush_render_graph(
            RenderGraphFlushFlags::SUBMIT
                | RenderGraphFlushFlags::WAIT_FOR_SUBMISSION
                | RenderGraphFlushFlags::WAIT_FOR_COMPLETION,
        );
    }
    pub fn has_active_framebuffer(&self) -> bool { self.active_framebuffer.is_some() }
    pub fn activate_framebuffer(&mut self, id: FrameBufferId) { self.active_framebuffer = Some(id); }
    pub fn deactivate_framebuffer(&mut self) { self.active_framebuffer = None; }
    pub fn rendering_end(&mut self) { self.active_framebuffer = None; }
    pub fn update_pipeline_data(&mut self) { self.specialization_constants_dirty = false; }
    pub fn specialization_constants_set(&mut self) { self.specialization_constants_dirty = true; }
    pub fn sync_backbuffer(&mut self) { self.backbuffer_synced = true; }
    pub fn memory_statistics_get(&self, total_kb: u64, used_kb: u64) -> (i32, i32) {
        (total_kb as i32, total_kb.saturating_sub(used_kb) as i32)
    }
    pub fn debug_group_begin(&mut self, name: impl Into<String>, index: i32) {
        self.debug_groups.push((name.into(), index));
    }
    pub fn debug_group_end(&mut self) { self.debug_groups.pop(); }
    pub fn debug_capture_begin(&mut self, title: impl Into<String>) -> bool {
        self.capture_title = Some(title.into());
        true
    }
    pub fn debug_capture_end(&mut self) { self.capture_title = None; }
    pub fn debug_unbind_all_ubo(&mut self) {}
    pub fn debug_unbind_all_ssbo(&mut self) {}
    pub fn resize(&mut self, width: u32, height: u32) {
        self.extent = Extent2d { width, height };
    }
    /// Callback entry points used by the windowing layer; modelled as
    /// state transitions rather than function pointers.
    pub fn swap_buffer_draw_handler(&mut self) { self.sync_backbuffer(); }
    pub fn swap_buffer_acquired_handler(&mut self) { self.backbuffer_synced = false; }
    pub fn openxr_acquire_framebuffer_image_handler(&mut self, id: FrameBufferId) {
        self.activate_framebuffer(id);
    }
    pub fn openxr_release_framebuffer_image_handler(&mut self) { self.deactivate_framebuffer(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_combine() {
        let f = RenderGraphFlushFlags::SUBMIT | RenderGraphFlushFlags::WAIT_FOR_COMPLETION;
        assert!(f.contains(RenderGraphFlushFlags::SUBMIT));
        assert_eq!(f.0, 0b1010);
    }
    #[test]
    fn frame_lifecycle() {
        let mut c = VkContext::new(800, 600);
        c.activate(); c.begin_frame(); c.activate_framebuffer(7);
        assert!(c.has_active_framebuffer());
        c.end_frame();
        assert_eq!(c.frame_index, 1);
    }
}
