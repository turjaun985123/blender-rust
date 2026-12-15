//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_context.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_context.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 663;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: submission, swapchain acquire/present and discard-pool GPU work modelled as counters";

use std::collections::VecDeque;

/// Flush flag bits (mirrors the header enum values).
pub const FLUSH_NONE: u32 = 0;
pub const FLUSH_RENEW_RENDER_GRAPH: u32 = 1 << 0;
pub const FLUSH_SUBMIT: u32 = 1 << 1;
pub const FLUSH_WAIT_FOR_SUBMISSION: u32 = 1 << 2;
pub const FLUSH_WAIT_FOR_COMPLETION: u32 = 1 << 3;

/// A resource queued for deferred destruction once the GPU timeline passes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiscardEntry { pub handle: u64, pub timeline_value: u64 }

/// Deferred-destruction pool: entries become collectable when the
/// completed timeline value reaches their recorded value.
#[derive(Debug, Default)]
pub struct DiscardPool {
    entries: VecDeque<DiscardEntry>,
    pub destroyed: u64,
}
impl DiscardPool {
    pub fn discard(&mut self, handle: u64, timeline_value: u64) {
        if handle != 0 { self.entries.push_back(DiscardEntry { handle, timeline_value }); }
    }
    pub fn collect(&mut self, completed_timeline: u64) -> usize {
        let mut n = 0;
        while let Some(front) = self.entries.front() {
            if front.timeline_value > completed_timeline { break; }
            self.entries.pop_front();
            self.destroyed += 1;
            n += 1;
        }
        n
    }
    pub fn pending(&self) -> usize { self.entries.len() }
    pub fn clear(&mut self) {
        self.destroyed += self.entries.len() as u64;
        self.entries.clear();
    }
}

/// Simple growable pool of push-constant staging buffers.
#[derive(Debug, Default)]
pub struct PushConstantsPool {
    pub buffer_sizes: Vec<u64>,
    pub in_use: usize,
}
impl PushConstantsPool {
    pub fn acquire(&mut self, bytes: u64) -> usize {
        if let Some(i) = self.buffer_sizes.iter().position(|s| *s >= bytes) {
            self.in_use += 1;
            return i;
        }
        self.buffer_sizes.push(bytes.next_power_of_two().max(256));
        self.in_use += 1;
        self.buffer_sizes.len() - 1
    }
    pub fn release_all(&mut self) { self.in_use = 0; }
}

/// Behavioural model of the context implementation file.
#[derive(Debug, Default)]
pub struct VkContextImpl {
    pub active: bool,
    pub in_frame: bool,
    pub frame_index: u64,
    pub timeline_next: u64,
    pub timeline_completed: u64,
    pub discard_pool: DiscardPool,
    pub push_constants_pool: PushConstantsPool,
    pub swap_chain_image_count: u32,
    pub swap_chain_acquired: bool,
    pub present_count: u64,
    pub debug_group_depth: usize,
    pub capture_active: bool,
    pub unbound_ubo: u64,
    pub unbound_ssbo: u64,
}
impl VkContextImpl {
    pub fn new(swap_chain_image_count: u32) -> Self {
        Self { swap_chain_image_count, timeline_next: 1, ..Self::default() }
    }
    pub fn activate(&mut self) { self.active = true; }
    pub fn deactivate(&mut self) {
        self.finish();
        self.active = false;
    }
    pub fn begin_frame(&mut self) {
        self.in_frame = true;
        self.discard_pool.collect(self.timeline_completed);
        self.push_constants_pool.release_all();
    }
    pub fn end_frame(&mut self) {
        self.in_frame = false;
        self.frame_index += 1;
        if self.swap_chain_acquired {
            self.present_count += 1;
            self.swap_chain_acquired = false;
        }
    }
    /// Returns the timeline value assigned to this submission, if any.
    pub fn flush_render_graph(&mut self, flags: u32) -> Option<u64> {
        if flags & FLUSH_SUBMIT == 0 { return None; }
        let value = self.timeline_next;
        self.timeline_next += 1;
        if flags & FLUSH_WAIT_FOR_COMPLETION != 0 {
            self.timeline_completed = value;
            self.discard_pool.collect(self.timeline_completed);
        }
        Some(value)
    }
    pub fn flush(&mut self) {
        self.flush_render_graph(FLUSH_SUBMIT | FLUSH_RENEW_RENDER_GRAPH);
    }
    pub fn finish(&mut self) {
        self.flush_render_graph(FLUSH_SUBMIT | FLUSH_WAIT_FOR_SUBMISSION | FLUSH_WAIT_FOR_COMPLETION);
        self.timeline_completed = self.timeline_next.saturating_sub(1);
        self.discard_pool.collect(self.timeline_completed);
    }
    pub fn swap_buffer_acquired(&mut self) { self.swap_chain_acquired = true; }
    pub fn swap_buffer_draw(&mut self) {
        if !self.swap_chain_acquired { self.swap_buffer_acquired(); }
    }
    pub fn debug_group_begin(&mut self) { self.debug_group_depth += 1; }
    pub fn debug_group_end(&mut self) {
        self.debug_group_depth = self.debug_group_depth.saturating_sub(1);
    }
    pub fn debug_capture_begin(&mut self) -> bool { self.capture_active = true; true }
    pub fn debug_capture_end(&mut self) { self.capture_active = false; }
    pub fn debug_unbind_all_ubo(&mut self) { self.unbound_ubo += 1; }
    pub fn debug_unbind_all_ssbo(&mut self) { self.unbound_ssbo += 1; }
    pub fn memory_statistics(&self, total_kb: i64, used_kb: i64) -> (i32, i32) {
        (total_kb as i32, (total_kb - used_kb).max(0) as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discard_waits_for_timeline() {
        let mut p = DiscardPool::default();
        p.discard(1, 5); p.discard(2, 9);
        assert_eq!(p.collect(5), 1);
        assert_eq!(p.pending(), 1);
        assert_eq!(p.collect(100), 1);
    }
    #[test]
    fn finish_completes_timeline() {
        let mut c = VkContextImpl::new(3);
        c.activate(); c.begin_frame(); c.flush(); c.finish();
        assert_eq!(c.timeline_completed, c.timeline_next - 1);
    }
    #[test]
    fn pool_grows_to_power_of_two() {
        let mut p = PushConstantsPool::default();
        let i = p.acquire(300);
        assert_eq!(p.buffer_sizes[i], 512);
    }
}
