//! Rust port of `intern/cycles/device/cuda/queue.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/queue.cpp";
pub const ORIGINAL_LINES: u32 = 291;
pub const STATUS: &str = "written-partial: native stream/kernel-launch/copy calls omitted; concurrent-states sizing, sort partitioning, launch shape/shared-memory rules, error short-circuits and copy allocate-on-demand/shared-skip decisions modelled over stand-ins";

pub const GPU_PARALLEL_SORT_BLOCK_SIZE: i32 = 256;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConcurrentStatesParams {
    pub baseline: i32,
    pub min: i32,
    pub max: i32,
}

/// Baseline is total thread capacity (at least 65536) times 16,
/// only ever shrunk to fit memory, never grown.
pub fn concurrent_states_params(num_multiprocessors: i32, max_threads_per_mp: i32) -> ConcurrentStatesParams {
    let max_num_threads = num_multiprocessors * max_threads_per_mp;
    let baseline = max_num_threads.max(65536) * 16;
    ConcurrentStatesParams { baseline, min: baseline / 2, max: baseline }
}

/// Sort partitions only help while shader count fits the shared
/// memory budget (capped at 300 shaders).
pub fn num_sort_partitions(max_num_paths: i32, max_scene_shaders: u32, max_shared_mem_bytes: i32) -> i32 {
    let limit = 300.min(max_shared_mem_bytes / 4);
    if (max_scene_shaders as i32) < limit {
        (max_num_paths / 65536).max(1)
    } else {
        1
    }
}

pub fn supports_local_atomic_sort(debug_flag: bool) -> bool {
    debug_flag
}

/// Kernel launch shape decision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaunchShape {
    pub num_blocks: i32,
    pub num_threads_per_block: i32,
    pub shared_mem_bytes: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelKind {
    QueuedPathsArray,
    SortBucketPass,
    SortWritePass,
    Other,
}

pub fn launch_shape(
    kernel: KernelKind,
    work_size: i32,
    occupancy_threads_per_block: i32,
    scene_max_shaders: i32,
) -> LaunchShape {
    let (threads, shared) = match kernel {
        KernelKind::QueuedPathsArray => {
            (occupancy_threads_per_block, (occupancy_threads_per_block + 1) * 4)
        }
        KernelKind::SortBucketPass | KernelKind::SortWritePass => {
            (GPU_PARALLEL_SORT_BLOCK_SIZE, scene_max_shaders * 4)
        }
        KernelKind::Other => (occupancy_threads_per_block, 0),
    };
    let threads = threads.max(1);
    LaunchShape {
        num_blocks: (work_size + threads - 1) / threads,
        num_threads_per_block: threads,
        shared_mem_bytes: shared,
    }
}

/// Recorded queue action.
#[derive(Clone, Debug, PartialEq)]
pub enum QueueAction {
    CreateStreamNonBlocking,
    DestroyStream,
    LoadImageInfo,
    ContextSynchronize,
    LaunchKernel { shape: LaunchShape },
    StreamSynchronize,
    GlobalAlloc,
    MemAlloc,
    MemsetAsync { size: usize },
    CopyHostToDeviceAsync { size: usize },
    CopyDeviceToHostAsync { size: usize },
    SetError { message: String },
    CreateGraphicsInterop,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CudaDeviceQueue {
    pub device: u32,
    pub stream_set: bool,
    pub device_has_error: bool,
    pub actions: Vec<QueueAction>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MemoryStandIn {
    pub is_global: bool,
    pub is_image: bool,
    pub size: usize,
    pub device_pointer_set: bool,
    pub host_pointer_set: bool,
    pub shared_aliases_host: bool,
}

impl CudaDeviceQueue {
    pub fn new(device: u32) -> Self {
        Self {
            device,
            stream_set: true,
            device_has_error: false,
            actions: vec![QueueAction::CreateStreamNonBlocking],
        }
    }
    pub fn destroy(&mut self) {
        self.stream_set = false;
        self.actions.push(QueueAction::DestroyStream);
    }
    pub fn init_execution(&mut self) {
        self.actions.push(QueueAction::LoadImageInfo);
        self.actions.push(QueueAction::ContextSynchronize);
    }
    pub fn load_image_info(&mut self) {
        self.actions.push(QueueAction::LoadImageInfo);
    }
    /// Enqueue refuses to run on an errored device; image-info reload
    /// may surface a fresh error before launch.
    pub fn enqueue(
        &mut self,
        kernel: KernelKind,
        work_size: i32,
        occupancy_threads: i32,
        scene_max_shaders: i32,
        image_info_reloaded: bool,
        error_after_reload: bool,
    ) -> bool {
        if self.device_has_error {
            return false;
        }
        if image_info_reloaded {
            self.actions.push(QueueAction::ContextSynchronize);
            if error_after_reload {
                self.device_has_error = true;
                return false;
            }
        }
        let shape = launch_shape(kernel, work_size, occupancy_threads, scene_max_shaders);
        self.actions.push(QueueAction::LaunchKernel { shape });
        !self.device_has_error
    }
    pub fn synchronize(&mut self) -> bool {
        if self.device_has_error {
            return false;
        }
        self.actions.push(QueueAction::StreamSynchronize);
        true
    }
    fn allocate_on_demand(&mut self, mem: &MemoryStandIn) {
        if !mem.device_pointer_set {
            self.actions.push(if mem.is_global {
                QueueAction::GlobalAlloc
            } else {
                QueueAction::MemAlloc
            });
        }
    }
    pub fn zero_to_device(&mut self, mem: &MemoryStandIn) {
        if mem.size == 0 {
            return;
        }
        self.allocate_on_demand(mem);
        self.actions.push(QueueAction::MemsetAsync { size: mem.size });
    }
    pub fn copy_to_device(&mut self, mem: &MemoryStandIn) {
        if mem.size == 0 {
            return;
        }
        self.allocate_on_demand(mem);
        if mem.shared_aliases_host {
            return;
        }
        self.actions.push(QueueAction::CopyHostToDeviceAsync { size: mem.size });
    }
    pub fn copy_from_device(&mut self, mem: &MemoryStandIn) {
        if mem.size == 0 || mem.shared_aliases_host {
            return;
        }
        self.actions.push(QueueAction::CopyDeviceToHostAsync { size: mem.size });
    }
    pub fn copy_from_device_synchronized(&mut self, mem: &MemoryStandIn) -> Option<usize> {
        if mem.size == 0 {
            return None;
        }
        self.actions.push(QueueAction::CopyDeviceToHostAsync { size: mem.size });
        self.synchronize();
        Some(mem.size)
    }
    pub fn assert_success(&mut self, success: bool, error_name: &str, operation: &str) {
        if !success {
            self.device_has_error = true;
            self.actions.push(QueueAction::SetError {
                message: format!("{error_name} in CUDA queue {operation}"),
            });
        }
    }
    pub fn graphics_interop_create(&mut self) {
        self.actions.push(QueueAction::CreateGraphicsInterop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizing_rules() {
        let params = concurrent_states_params(100, 2048);
        assert_eq!(params.baseline, 100 * 2048 * 16);
        assert_eq!(params.min, params.baseline / 2);
        assert_eq!(concurrent_states_params(1, 1).baseline, 65536 * 16);
        assert_eq!(num_sort_partitions(200000, 10, 49152), 3);
        assert_eq!(num_sort_partitions(200000, 400, 49152), 1);
    }
    #[test]
    fn launch_shapes() {
        let shape = launch_shape(KernelKind::QueuedPathsArray, 1000, 256, 10);
        assert_eq!(shape.shared_mem_bytes, 257 * 4);
        assert_eq!(shape.num_blocks, 4);
        let sort = launch_shape(KernelKind::SortBucketPass, 512, 128, 20);
        assert_eq!(sort.num_threads_per_block, GPU_PARALLEL_SORT_BLOCK_SIZE);
        assert_eq!(sort.shared_mem_bytes, 80);
    }
    #[test]
    fn queue_error_and_copy_paths() {
        let mut queue = CudaDeviceQueue::new(0);
        assert!(queue.enqueue(KernelKind::Other, 64, 64, 0, false, false));
        queue.assert_success(false, "CUDA_ERROR_X", "enqueue");
        assert!(!queue.enqueue(KernelKind::Other, 64, 64, 0, false, false));
        assert!(!queue.synchronize());
        let mem = MemoryStandIn {
            is_global: true, is_image: false, size: 32, device_pointer_set: false,
            host_pointer_set: true, shared_aliases_host: false,
        };
        let mut queue = CudaDeviceQueue::new(0);
        queue.zero_to_device(&mem);
        assert!(queue.actions.contains(&QueueAction::GlobalAlloc));
        let shared = MemoryStandIn { shared_aliases_host: true, device_pointer_set: true, ..mem };
        let before = queue.actions.len();
        queue.copy_to_device(&shared);
        assert_eq!(queue.actions.len(), before);
    }
}
