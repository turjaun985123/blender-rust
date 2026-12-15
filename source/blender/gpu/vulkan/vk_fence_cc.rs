//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_fence.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_fence.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: wait modelled against a completed-timeline value; no semaphore wait call";

/// Implementation-side fence behaviour tied to a device timeline.
#[derive(Debug, Default)]
pub struct FenceImpl {
    pub timeline_value: u64,
    pub signal_count: u64,
    pub wait_count: u64,
}
impl FenceImpl {
    /// Signal: capture the value the next submission will signal.
    pub fn signal(&mut self, next_submission_value: u64) {
        self.timeline_value = next_submission_value;
        self.signal_count += 1;
    }
    /// Wait: in the real backend this blocks on the timeline semaphore;
    /// here it reports whether `completed` already covers the value.
    pub fn wait(&mut self, completed: u64) -> bool {
        self.wait_count += 1;
        completed >= self.timeline_value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signal_wait() {
        let mut f = FenceImpl::default();
        f.signal(10);
        assert!(!f.wait(9));
        assert!(f.wait(10));
        assert_eq!((f.signal_count, f.wait_count), (1, 2));
    }
}
