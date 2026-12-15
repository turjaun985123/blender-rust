//! Rust port of `intern/cycles/device/metal/queue.mm`: the Metal
//! command queue — capture triggers, concurrent-state sizing, sort
//! partitioning, argument-buffer resource slots, dispatch geometry,
//! timing statistics, and shared-event synchronisation. Native
//! encoders are recorded as backend actions over stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/queue.mm";
pub const ORIGINAL_LINES: u32 = 895;
pub const STATUS: &str = "written-partial: MTLCommandBuffer/encoder creation, argument-buffer encoding, intersection-table binding and capture-manager calls omitted; capture state machine, concurrent-state and sort-partition sizing, resource-slot patching, dispatch geometry, timing accumulation and synchronisation logic modelled over stand-ins";

use std::collections::HashMap;

pub const BASELINE_CONCURRENT_STATES: i32 = 4_194_304;
/// Sort partitioning is disabled at or above this shader count.
pub const SORT_PARTITION_SHADER_LIMIT: u32 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConcurrentStatesParams {
    pub baseline: i32,
    pub min: i32,
    pub max: i32,
}

/// Baseline four million states. M1 gains nothing from growing, so
/// min and max pin to the baseline; newer parts may grow to 4x.
pub fn concurrent_states_params(is_m1: bool) -> ConcurrentStatesParams {
    let baseline = BASELINE_CONCURRENT_STATES;
    if is_m1 {
        ConcurrentStatesParams { baseline, min: baseline, max: baseline }
    } else {
        ConcurrentStatesParams { baseline, min: baseline, max: baseline * 4 }
    }
}

/// Total is the recommended working-set size; free subtracts current
/// use, clamped so it never underflows.
pub fn get_memory_info(recommended_max_working_set: usize, mem_used: usize) -> (usize, usize) {
    let total = recommended_max_working_set;
    (total, total - mem_used.min(total))
}

/// Sort partitions: paths per partition element count, at least one;
/// disabled (one partition) for many-shader scenes or a non-positive
/// partition size.
pub fn num_sort_partitions(
    max_num_paths: i32,
    max_scene_shaders: u32,
    sort_partition_elements: i32,
) -> i32 {
    if max_scene_shaders < SORT_PARTITION_SHADER_LIMIT && sort_partition_elements > 0 {
        (max_num_paths / sort_partition_elements).max(1)
    } else {
        1
    }
}

/// Argument-buffer resource slots: zeroing, writing a resource id or
/// buffer GPU address, and patching a memory-record placeholder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResourceSlots {
    pub slots: Vec<u64>,
}

impl ResourceSlots {
    pub fn new(count: usize) -> Self {
        Self { slots: vec![0; count] }
    }
    pub fn zero_resource(&mut self, index: usize) {
        if let Some(slot) = self.slots.get_mut(index) {
            *slot = 0;
        }
    }
    /// Write a resource id; a null resource leaves the slot zeroed.
    pub fn write_resource(&mut self, resource_id: u64, index: usize) {
        self.zero_resource(index);
        if resource_id != 0 {
            if let Some(slot) = self.slots.get_mut(index) {
                *slot = resource_id;
            }
        }
    }
    /// Buffers write their GPU address instead of a resource id.
    pub fn write_buffer(&mut self, gpu_address: u64, index: usize) {
        self.write_resource(gpu_address, index);
    }
    /// Patch a slot holding a memory-record placeholder with the
    /// record's buffer address; returns the buffer handle.
    pub fn patch_resource(&mut self, index: usize, records: &HashMap<u64, u64>) -> u64 {
        let placeholder = self.slots.get(index).copied().unwrap_or(0);
        if placeholder != 0 {
            if let Some(buffer_address) = records.get(&placeholder) {
                self.write_buffer(*buffer_address, index);
                return *buffer_address;
            }
        }
        0
    }
}

/// GPU-trace capture configuration from the environment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CaptureConfig {
    pub capture_kernel: i32,
    pub dispatch_counter: i32,
    pub capture_samples: bool,
    pub reset_counter: i32,
    pub capture_url: Option<String>,
}

impl CaptureConfig {
    /// Single-kernel capture wins over sample-window capture.
    pub fn setup(
        capture_kernel: Option<i32>,
        capture_dispatch: Option<i32>,
        capture_samples: Option<i32>,
        capture_limit: Option<i32>,
        capture_url: Option<String>,
    ) -> Self {
        if let Some(kernel) = capture_kernel {
            Self {
                capture_kernel: kernel,
                dispatch_counter: capture_dispatch.unwrap_or(0),
                capture_samples: false,
                reset_counter: 0,
                capture_url,
            }
        } else if let Some(samples) = capture_samples {
            Self {
                capture_kernel: -1,
                dispatch_counter: capture_limit.unwrap_or(i32::MAX),
                capture_samples: true,
                reset_counter: samples,
                capture_url,
            }
        } else {
            Self { capture_kernel: -1, capture_url, ..Self::default() }
        }
    }
    pub fn armed(&self) -> bool {
        self.capture_kernel >= 0 || self.capture_samples
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureAction {
    None,
    Begin,
    End,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimingStats {
    pub total_time: f64,
    pub total_work_size: u64,
    pub num_dispatches: u64,
}

#[derive(Clone, Debug)]
pub struct MetalDeviceQueue {
    pub device_has_error: bool,
    pub profiling_enabled: bool,
    pub capture: CaptureConfig,
    pub is_capturing: bool,
    pub has_captured_to_disk: bool,
    pub command_buffer_open: bool,
    pub compute_encoder_open: bool,
    pub blit_encoder_open: bool,
    pub shared_event_id: u64,
    pub command_buffers_submitted: u64,
    pub encoder_labels: Vec<(String, i32, u64)>,
    pub timing_stats: HashMap<String, TimingStats>,
    pub actions: Vec<String>,
}

impl Default for MetalDeviceQueue {
    fn default() -> Self {
        Self {
            device_has_error: false,
            profiling_enabled: false,
            capture: CaptureConfig { capture_kernel: -1, ..CaptureConfig::default() },
            is_capturing: false,
            has_captured_to_disk: false,
            command_buffer_open: false,
            compute_encoder_open: false,
            blit_encoder_open: false,
            shared_event_id: 0,
            command_buffers_submitted: 0,
            encoder_labels: Vec::new(),
            timing_stats: HashMap::new(),
            actions: Vec::new(),
        }
    }
}

impl MetalDeviceQueue {
    pub fn new() -> Self {
        Self::default()
    }

    fn begin_capture(&mut self) -> CaptureAction {
        self.is_capturing = true;
        self.actions.push("begin_capture".into());
        CaptureAction::Begin
    }
    fn end_capture(&mut self) -> CaptureAction {
        self.is_capturing = false;
        if self.capture.capture_url.is_some() {
            self.has_captured_to_disk = true;
        }
        self.actions.push("end_capture".into());
        CaptureAction::End
    }

    /// Capture trigger state machine, evaluated per dispatch:
    /// capturing ends on the dispatch limit or a reset kernel;
    /// single-kernel capture starts on the Nth matching dispatch;
    /// sample capture starts after N resets.
    pub fn update_capture(&mut self, kernel_name: &str, kernel_ordinal: i32) -> CaptureAction {
        if self.is_capturing {
            self.capture.dispatch_counter -= 1;
            if self.capture.dispatch_counter <= 0 || kernel_name == "integrator_reset" {
                return self.end_capture();
            }
            return CaptureAction::None;
        }
        if self.capture.dispatch_counter < 0 {
            return CaptureAction::None;
        }
        if kernel_ordinal == self.capture.capture_kernel {
            let action = if self.capture.dispatch_counter == 0 {
                self.begin_capture()
            } else {
                CaptureAction::None
            };
            self.capture.dispatch_counter -= 1;
            return action;
        }
        if self.capture.capture_samples {
            if self.capture.reset_counter == 0 {
                return self.begin_capture();
            }
            if kernel_name == "integrator_reset" {
                self.capture.reset_counter -= 1;
            }
            return CaptureAction::None;
        }
        CaptureAction::None
    }

    pub fn close_compute_encoder(&mut self) {
        if self.compute_encoder_open {
            self.actions.push("close_compute_encoder".into());
            self.compute_encoder_open = false;
        }
    }
    pub fn close_blit_encoder(&mut self) {
        if self.blit_encoder_open {
            self.actions.push("close_blit_encoder".into());
            self.blit_encoder_open = false;
        }
    }
    /// Compute encoder: profiling closes the current encoder per
    /// dispatch for timing; opening one closes any blit encoder.
    pub fn get_compute_encoder(&mut self) {
        if self.profiling_enabled {
            self.close_compute_encoder();
        }
        if !self.compute_encoder_open {
            self.close_blit_encoder();
            self.command_buffer_open = true;
            self.compute_encoder_open = true;
            self.actions.push("get_compute_encoder".into());
        }
    }
    pub fn get_blit_encoder(&mut self) {
        if !self.blit_encoder_open {
            self.close_compute_encoder();
            self.command_buffer_open = true;
            self.blit_encoder_open = true;
            self.actions.push("get_blit_encoder".into());
        }
    }

    /// Resource preparation is skipped entirely with residency sets.
    pub fn prepare_resources(&mut self, residency_set_enabled: bool, resource_count: usize) {
        if residency_set_enabled {
            return;
        }
        self.actions.push(format!("useResource x{resource_count}"));
    }

    pub fn init_execution(&mut self, blas_slots: usize) {
        self.actions.push(format!("populate blas_array ({blas_slots} slots)"));
        self.load_image_info();
        self.synchronize();
    }

    pub fn load_image_info(&mut self) {
        self.synchronize();
        self.actions.push("load_image_info".into());
    }

    /// Dispatch a kernel: one thread per work item, threadgroups at
    /// the pipeline's block size. Refuses on device error or when
    /// the pipeline is not ready.
    pub fn enqueue(
        &mut self,
        kernel_name: &str,
        kernel_ordinal: i32,
        work_size: i32,
        num_threads_per_block: i32,
        pipeline_ready: bool,
    ) -> bool {
        if self.device_has_error {
            return false;
        }
        self.update_capture(kernel_name, kernel_ordinal);
        self.get_compute_encoder();
        if self.profiling_enabled {
            let idx = self.encoder_labels.len() as u64;
            self.encoder_labels.push((kernel_name.to_string(), work_size, idx));
        }
        if !pipeline_ready {
            return false;
        }
        self.actions.push(format!(
            "dispatchThreads({kernel_name}, threads={work_size}, threadgroup={num_threads_per_block})"
        ));
        !self.device_has_error
    }

    /// Fold encoder labels into per-kernel timing totals.
    pub fn flush_timing_stats(&mut self, encoder_times: &[f64]) {
        for ((kernel, work_size, _), time) in self.encoder_labels.drain(..).zip(encoder_times) {
            let stat = self.timing_stats.entry(kernel).or_default();
            stat.total_time += time;
            stat.total_work_size += work_size.max(0) as u64;
            stat.num_dispatches += 1;
        }
    }

    /// Close encoders, signal the shared event, commit, and wait.
    /// After a capture to disk (or on error) synchronisation fails.
    pub fn synchronize(&mut self) -> bool {
        if self.has_captured_to_disk || self.device_has_error {
            return false;
        }
        self.close_compute_encoder();
        self.close_blit_encoder();
        if self.command_buffer_open {
            let event_id = self.shared_event_id;
            self.shared_event_id += 1;
            self.actions.push(format!("encodeSignalEvent({event_id}); commit; wait"));
            self.command_buffers_submitted += 1;
            self.command_buffer_open = false;
        }
        !self.device_has_error
    }

    /// Zero on device via a blit fill of the buffer range.
    pub fn zero_to_device(&mut self, size: usize, offset: u64, has_buffer: bool) {
        if self.device_has_error || size == 0 {
            return;
        }
        if has_buffer {
            self.get_blit_encoder();
            self.actions.push(format!("fillBuffer(range={offset}..{}, 0)", offset + size as u64));
        } else {
            self.actions.push("mem_zero".into());
        }
    }

    /// Unified memory: copies to/from device are no-ops once the
    /// allocation exists.
    pub fn copy_to_device(&mut self, size: usize, allocated: bool) {
        if self.device_has_error || size == 0 {
            return;
        }
        if !allocated {
            self.actions.push("mem_alloc".into());
        }
    }
    pub fn copy_from_device(&mut self) {}

    /// Synchronised copy waits for kernels, then returns the unified
    /// host pointer; empty memory returns nothing.
    pub fn copy_from_device_synchronized(&mut self, size: usize, host_ptr: u64) -> Option<u64> {
        if size == 0 {
            return None;
        }
        self.synchronize();
        (host_ptr != 0).then_some(host_ptr)
    }

    pub fn native_queue(&self) -> &'static str {
        "MTLCommandQueue"
    }
    pub fn graphics_interop_create(&self) -> &'static str {
        "MetalDeviceGraphicsInterop"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizing() {
        assert_eq!(concurrent_states_params(true).max, BASELINE_CONCURRENT_STATES);
        assert_eq!(concurrent_states_params(false).max, BASELINE_CONCURRENT_STATES * 4);
        assert_eq!(get_memory_info(1000, 250), (1000, 750));
        assert_eq!(get_memory_info(1000, 2000), (1000, 0));
        assert_eq!(num_sort_partitions(1_000_000, 100, 65536), 15);
        assert_eq!(num_sort_partitions(1_000_000, 300, 65536), 1);
        assert_eq!(num_sort_partitions(100, 100, 65536), 1);
        assert_eq!(num_sort_partitions(100, 100, 0), 1);
    }
    #[test]
    fn resource_slots() {
        let mut slots = ResourceSlots::new(3);
        slots.write_resource(42, 0);
        slots.write_resource(0, 1);
        assert_eq!(slots.slots, [42, 0, 0]);
        slots.slots[2] = 99;
        let records = HashMap::from([(99, 0xBEEF)]);
        assert_eq!(slots.patch_resource(2, &records), 0xBEEF);
        assert_eq!(slots.slots[2], 0xBEEF);
        assert_eq!(slots.patch_resource(1, &records), 0);
    }
    #[test]
    fn capture_and_dispatch() {
        let mut queue = MetalDeviceQueue::new();
        queue.capture = CaptureConfig::setup(Some(2), Some(1), None, None, None);
        assert_eq!(queue.update_capture("integrator_intersect_closest", 2), CaptureAction::None);
        assert_eq!(queue.update_capture("integrator_intersect_closest", 2), CaptureAction::Begin);
        queue.capture.dispatch_counter = 1;
        assert_eq!(queue.update_capture("integrator_reset", 31), CaptureAction::End);

        let mut queue = MetalDeviceQueue::new();
        queue.profiling_enabled = true;
        assert!(queue.enqueue("integrator_shade_surface", 11, 1000, 256, true));
        assert!(!queue.enqueue("integrator_shade_surface", 11, 1000, 256, false));
        queue.flush_timing_stats(&[0.25]);
        let stat = &queue.timing_stats["integrator_shade_surface"];
        assert_eq!(stat.num_dispatches, 1);
        assert_eq!(stat.total_work_size, 1000);
        assert!(queue.synchronize());
        assert_eq!(queue.command_buffers_submitted, 1);
        assert_eq!(queue.copy_from_device_synchronized(0, 5), None);
        assert_eq!(queue.copy_from_device_synchronized(8, 5), Some(5));
    }
}
