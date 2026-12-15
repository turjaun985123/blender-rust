//! Rust port of `intern/cycles/device/metal/queue.h`: the Metal
//! device queue declaration — command buffer/encoder state, shared
//! event synchronisation, per-kernel timing, and capture state.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/queue.h";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written";

pub const BASE_CLASS: &str = "DeviceQueue";
pub const FORWARD_DECLS: [&str; 1] = ["MetalDevice"];
/// Counter sample buffer capacity.
pub const MAX_SAMPLE_BUFFER_LENGTH: usize = 4096;
/// Resources contiguously encoded into the ancillaries struct.
pub const ANCILLARY_SLOT_COUNT: usize = 12;

pub const OPERATIONS: [&str; 16] = [
    "num_sort_partitions",
    "supports_local_atomic_sort",
    "init_execution",
    "load_image_info",
    "enqueue",
    "synchronize",
    "zero_to_device",
    "copy_to_device",
    "copy_from_device",
    "copy_from_device_synchronized",
    "native_queue",
    "graphics_interop_create",
    "setup_capture",
    "update_capture",
    "begin_capture",
    "end_capture",
];

/// One labelled dispatch for profiling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimingData {
    pub kernel: String,
    pub work_size: i32,
    pub timing_id: u64,
}

/// Accumulated per-kernel timing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimingStats {
    pub total_time: f64,
    pub total_work_size: u64,
    pub num_dispatches: u64,
}

impl TimingStats {
    pub fn record(&mut self, time: f64, work_size: u64) {
        self.total_time += time;
        self.total_work_size += work_size;
        self.num_dispatches += 1;
    }
    pub fn average_work_size(&self) -> f64 {
        if self.num_dispatches == 0 {
            0.0
        } else {
            self.total_work_size as f64 / self.num_dispatches as f64
        }
    }
    pub fn percent_of(&self, total_time: f64) -> f64 {
        if total_time == 0.0 {
            0.0
        } else {
            self.total_time * 100.0 / total_time
        }
    }
}

/// Queue descriptor mirroring the header's members. Handles are
/// stand-in ids; 0 means no open encoder/buffer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MetalDeviceQueue {
    pub device_id: i32,
    pub mtl_device: u64,
    pub command_queue: u64,
    pub command_buffer: u64,
    pub compute_encoder: u64,
    pub blit_encoder: u64,
    pub shared_event: u64,
    pub shared_event_id: u64,
    pub command_buffers_submitted: u64,
    pub command_buffers_completed: u64,
    pub active_pipeline_count: usize,
    pub verbose_tracing: bool,
    pub label_command_encoders: bool,
    pub profiling_enabled: bool,
    pub current_encoder_idx: u64,
    pub capture_kernel: i32,
    pub capture_dispatch_counter: i32,
    pub capture_samples: bool,
    pub capture_reset_counter: i32,
    pub is_capturing: bool,
    pub is_capturing_to_disk: bool,
    pub has_captured_to_disk: bool,
}

impl MetalDeviceQueue {
    pub fn new(device_id: i32) -> Self {
        Self { device_id, capture_kernel: -1, ..Self::default() }
    }
    /// Submitted-but-not-completed command buffers.
    pub fn in_flight(&self) -> u64 {
        self.command_buffers_submitted.saturating_sub(self.command_buffers_completed)
    }
    pub fn has_open_encoder(&self) -> bool {
        self.compute_encoder != 0 || self.blit_encoder != 0
    }
    /// Capture is armed when a kernel or sample window was requested
    /// and not yet captured to disk.
    pub fn capture_armed(&self) -> bool {
        (self.capture_kernel >= 0 || self.capture_samples) && !self.has_captured_to_disk
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor_and_timing() {
        let mut queue = MetalDeviceQueue::new(0);
        assert_eq!(queue.capture_kernel, -1);
        assert!(!queue.capture_armed());
        queue.capture_kernel = 3;
        assert!(queue.capture_armed());
        queue.command_buffers_submitted = 5;
        queue.command_buffers_completed = 2;
        assert_eq!(queue.in_flight(), 3);
        assert!(!queue.has_open_encoder());
        queue.compute_encoder = 1;
        assert!(queue.has_open_encoder());
        let mut stats = TimingStats::default();
        stats.record(0.5, 1000);
        stats.record(0.5, 3000);
        assert_eq!(stats.average_work_size(), 2000.0);
        assert_eq!(stats.percent_of(4.0), 25.0);
        assert_eq!(MAX_SAMPLE_BUFFER_LENGTH, 4096);
        assert_eq!(ANCILLARY_SLOT_COUNT, 12);
    }
}
