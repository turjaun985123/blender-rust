//! Rust port of `intern/cycles/device/hip/queue.cpp`: HIP stream
//! queue — concurrent-state sizing, kernel launch geometry with the
//! parallel-index shared-memory rule, and stream-ordered copies
//! recorded as backend actions.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hip/queue.cpp";
pub const ORIGINAL_LINES: u32 = 252;
pub const STATUS: &str = "written";

/// Kernels that need `(threads_per_block + 1) * sizeof(int)` bytes of
/// shared memory for the parallel active-index prefix sum.
pub const SHARED_MEM_KERNELS: [&str; 8] = [
    "integrator_queued_paths_array",
    "integrator_queued_shadow_paths_array",
    "integrator_active_paths_array",
    "integrator_terminated_paths_array",
    "integrator_sorted_paths_array",
    "integrator_compact_paths_array",
    "integrator_terminated_shadow_paths_array",
    "integrator_compact_shadow_paths_array",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConcurrentStatesParams {
    pub baseline: i32,
    pub min: i32,
    pub max: i32,
}

/// Baseline is sixteen states per hardware thread; when the device
/// reports no threads the fallback assumes 65536. Only shrink-to-fit
/// is allowed (min is half the baseline, max equals it) to avoid TDR
/// timeouts and memory pressure from growing further.
pub fn concurrent_states_params(
    num_multiprocessors: i32,
    max_threads_per_multiprocessor: i32,
) -> ConcurrentStatesParams {
    let max_num_threads = num_multiprocessors * max_threads_per_multiprocessor;
    let baseline = if max_num_threads == 0 { 65536 } else { max_num_threads } * 16;
    ConcurrentStatesParams { baseline, min: baseline / 2, max: baseline }
}

pub fn shared_mem_bytes(kernel_name: &str, num_threads_per_block: i32) -> i32 {
    if SHARED_MEM_KERNELS.contains(&kernel_name) {
        (num_threads_per_block + 1) * 4
    } else {
        0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind {
    ReadOnly,
    ReadWrite,
    DeviceOnly,
    Global,
    ImageTexture,
}

/// A memory block as the queue sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueMemory {
    pub kind: MemoryKind,
    pub size: usize,
    pub device_pointer: u64,
    pub has_host_pointer: bool,
}

#[derive(Clone, Debug, Default)]
pub struct HipDeviceQueue {
    pub stream: u64,
    pub device_has_error: bool,
    pub actions: Vec<String>,
    pub error: Option<String>,
}

impl HipDeviceQueue {
    pub fn new(stream: u64) -> Self {
        Self { stream, ..Self::default() }
    }

    /// Record a failed HIP call as the device error, naming the queue
    /// operation and the kernels active at the time.
    pub fn assert_success(&mut self, result: i32, error_name: &str, operation: &str, active: &str) {
        if result != 0 {
            self.error = Some(format!("{error_name} in HIP queue {operation} ({active})"));
            self.device_has_error = true;
        }
    }

    pub fn init_execution(&mut self) {
        self.actions.push("load_image_info".into());
        self.actions.push("hipDeviceSynchronize".into());
    }

    pub fn load_image_info(&mut self) {
        self.actions.push("load_image_info(queue)".into());
    }

    /// Launch geometry: blocks cover the work size at the kernel's
    /// occupancy block size. Refuses when the device is in error.
    pub fn enqueue(
        &mut self,
        kernel_name: &str,
        work_size: i32,
        num_threads_per_block: i32,
        image_info_moved: bool,
    ) -> bool {
        if self.device_has_error || num_threads_per_block <= 0 {
            return false;
        }
        if image_info_moved {
            self.actions.push("hipDeviceSynchronize".into());
            if self.device_has_error {
                return false;
            }
        }
        let num_blocks = (work_size + num_threads_per_block - 1) / num_threads_per_block;
        let shared = shared_mem_bytes(kernel_name, num_threads_per_block);
        self.actions.push(format!(
            "hipModuleLaunchKernel({kernel_name}, blocks={num_blocks}, threads={num_threads_per_block}, shared={shared}, stream={})",
            self.stream
        ));
        !self.device_has_error
    }

    pub fn synchronize(&mut self) -> bool {
        if self.device_has_error {
            return false;
        }
        self.actions.push(format!("hipStreamSynchronize({})", self.stream));
        !self.device_has_error
    }

    fn alloc_on_demand(&mut self, mem: &QueueMemory) {
        if mem.device_pointer == 0 {
            let how = if mem.kind == MemoryKind::Global { "global_alloc" } else { "mem_alloc" };
            self.actions.push(how.into());
        }
    }

    pub fn zero_to_device(&mut self, mem: &QueueMemory) {
        assert!(mem.kind != MemoryKind::ImageTexture);
        if mem.size == 0 {
            return;
        }
        self.alloc_on_demand(mem);
        self.actions.push(format!("hipMemsetD8Async(0, {} bytes)", mem.size));
    }

    pub fn copy_to_device(&mut self, mem: &QueueMemory) {
        assert!(mem.kind != MemoryKind::ImageTexture);
        if mem.size == 0 {
            return;
        }
        self.alloc_on_demand(mem);
        assert!(mem.has_host_pointer);
        self.actions.push(format!("hipMemcpyHtoDAsync({} bytes)", mem.size));
    }

    pub fn copy_from_device(&mut self, mem: &QueueMemory) {
        assert!(mem.kind != MemoryKind::Global && mem.kind != MemoryKind::ImageTexture);
        if mem.size == 0 {
            return;
        }
        assert!(mem.device_pointer != 0 && mem.has_host_pointer);
        self.actions.push(format!("hipMemcpyDtoHAsync({} bytes)", mem.size));
    }

    /// Copy into caller storage and synchronise; empty memory yields
    /// no storage.
    pub fn copy_from_device_synchronized(
        &mut self,
        mem: &QueueMemory,
        storage: &mut Vec<u8>,
    ) -> bool {
        if mem.size == 0 {
            return false;
        }
        storage.resize(mem.size, 0);
        self.actions.push(format!("hipMemcpyDtoHAsync({} bytes)", mem.size));
        self.synchronize()
    }

    pub fn graphics_interop_create(&self) -> &'static str {
        "HIPDeviceGraphicsInterop"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concurrent_states() {
        let p = concurrent_states_params(84, 2048);
        assert_eq!(p.baseline, 84 * 2048 * 16);
        assert_eq!(p.min, p.baseline / 2);
        assert_eq!(p.max, p.baseline);
        assert_eq!(concurrent_states_params(0, 0).baseline, 65536 * 16);
    }
    #[test]
    fn enqueue_and_copies() {
        let mut q = HipDeviceQueue::new(3);
        assert!(q.enqueue("integrator_active_paths_array", 1000, 256, false));
        assert!(q.actions[0].contains("blocks=4"));
        assert!(q.actions[0].contains("shared=1028"));
        assert!(q.enqueue("integrator_reset", 10, 128, true));
        let mem = QueueMemory {
            kind: MemoryKind::Global,
            size: 64,
            device_pointer: 0,
            has_host_pointer: true,
        };
        q.zero_to_device(&mem);
        assert!(q.actions.iter().any(|a| a == "global_alloc"));
        let mut storage = Vec::new();
        assert!(q.copy_from_device_synchronized(&mem, &mut storage));
        assert_eq!(storage.len(), 64);
        q.assert_success(2, "hipErrorOutOfMemory", "enqueue", "integrator_reset");
        assert!(!q.enqueue("integrator_reset", 1, 128, false));
        assert!(q.error.unwrap().contains("HIP queue enqueue"));
    }
}
