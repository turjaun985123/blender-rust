//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_fence.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_fence.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 26;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Timeline-based fence: signal records the next timeline value,
/// wait blocks (modelled) until that value completes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkFence {
    pub timeline_value: u64,
    pub signalled: bool,
}
impl VkFence {
    pub fn new() -> Self { Self::default() }
    pub fn signal(&mut self, next_timeline_value: u64) {
        self.timeline_value = next_timeline_value;
        self.signalled = true;
    }
    /// True when the completed timeline has reached the signalled value.
    pub fn is_complete(&self, completed_timeline: u64) -> bool {
        !self.signalled || completed_timeline >= self.timeline_value
    }
    pub fn wait(&mut self, completed_timeline: u64) -> bool {
        let done = self.is_complete(completed_timeline);
        if done { self.signalled = false; }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fence_waits() {
        let mut f = VkFence::new();
        assert!(f.is_complete(0));
        f.signal(5);
        assert!(!f.wait(4));
        assert!(f.wait(5));
        assert!(!f.signalled);
    }
}
