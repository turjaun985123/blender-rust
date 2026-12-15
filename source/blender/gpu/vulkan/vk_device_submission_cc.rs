//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_device_submission.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_device_submission.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 344;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: submission thread modelled as a task queue; no Vulkan queue submit";

use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitKind { RenderGraph, Wait, Present }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubmitTask {
    pub kind: SubmitKind,
    pub timeline_value: u64,
    pub wait_semaphore: u64,
    pub signal_semaphore: u64,
    pub signal_fence: u64,
    pub resource_count: usize,
}

/// Queue of render-graph submissions drained by the submission runner.
/// Resource locking is modelled by counting locked resources per task.
#[derive(Debug, Default)]
pub struct SubmissionRunner {
    queue: VecDeque<SubmitTask>,
    pub next_timeline: u64,
    pub finished_timeline: u64,
    pub submitted: u64,
    pub waited: u64,
    pub locked_resources: u64,
    pub should_exit: bool,
}
impl SubmissionRunner {
    pub fn new() -> Self { Self { next_timeline: 1, ..Self::default() } }
    pub fn enqueue(&mut self, kind: SubmitKind, resource_count: usize) -> u64 {
        let value = self.next_timeline;
        self.next_timeline += 1;
        self.queue.push_back(SubmitTask {
            kind, timeline_value: value, wait_semaphore: 0,
            signal_semaphore: 0, signal_fence: 0, resource_count,
        });
        value
    }
    pub fn enqueue_with_sync(
        &mut self, kind: SubmitKind, resource_count: usize,
        wait_semaphore: u64, signal_semaphore: u64, signal_fence: u64,
    ) -> u64 {
        let value = self.enqueue(kind, resource_count);
        if let Some(task) = self.queue.back_mut() {
            task.wait_semaphore = wait_semaphore;
            task.signal_semaphore = signal_semaphore;
            task.signal_fence = signal_fence;
        }
        value
    }
    /// Drain all queued tasks in order; returns how many ran.
    pub fn run_pending(&mut self) -> usize {
        let mut ran = 0;
        while let Some(task) = self.queue.pop_front() {
            self.locked_resources += task.resource_count as u64;
            match task.kind {
                SubmitKind::Wait => self.waited += 1,
                _ => self.submitted += 1,
            }
            self.finished_timeline = self.finished_timeline.max(task.timeline_value);
            ran += 1;
        }
        ran
    }
    pub fn wait_for_timeline(&mut self, value: u64) {
        self.run_pending();
        if self.finished_timeline < value {
            self.finished_timeline = value.min(self.next_timeline.saturating_sub(1));
        }
    }
    pub fn pending(&self) -> usize { self.queue.len() }
    pub fn stop(&mut self) {
        self.run_pending();
        self.should_exit = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordering_and_timeline() {
        let mut r = SubmissionRunner::new();
        let a = r.enqueue(SubmitKind::RenderGraph, 3);
        let b = r.enqueue(SubmitKind::Wait, 0);
        assert!(b > a);
        assert_eq!(r.run_pending(), 2);
        assert_eq!(r.finished_timeline, b);
        assert_eq!(r.locked_resources, 3);
    }
}
