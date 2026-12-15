//! Rust port of `intern/cycles/device/queue.h`: the abstract device
//! queue interface, kernel argument packing, and the parameters that
//! size the concurrent path-state pool.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/queue.h";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written";

/// Forward-declared collaborators.
pub const FORWARD_DECLS: [&str; 3] = ["Device", "device_memory", "KernelWorkTile"];

/// Kind of a packed kernel argument, mirroring the argument type tags
/// the backends use to marshal values into launch parameter buffers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelArgType {
    FilmConvert,
    DevicePtr,
    Int32,
    Float,
    Raw,
}

impl KernelArgType {
    pub fn byte_size(&self) -> usize {
        match self {
            Self::FilmConvert => 64,
            Self::DevicePtr => 8,
            Self::Int32 | Self::Float => 4,
            Self::Raw => 0,
        }
    }
}

/// One packed argument: tag plus its bytes (values are copied, unlike
/// the original pointer table, so lifetimes cannot dangle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KernelArgument {
    pub arg_type: KernelArgType,
    pub bytes: Vec<u8>,
}

/// Argument list for one kernel launch, capped like the original.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceKernelArguments {
    pub args: Vec<KernelArgument>,
}

impl DeviceKernelArguments {
    pub const MAX_ARGS: usize = 23;

    pub fn new() -> Self {
        Self::default()
    }
    pub fn count(&self) -> usize {
        self.args.len()
    }
    fn push(&mut self, arg_type: KernelArgType, bytes: Vec<u8>) -> bool {
        if self.args.len() >= Self::MAX_ARGS {
            return false;
        }
        self.args.push(KernelArgument { arg_type, bytes });
        true
    }
    pub fn add_device_ptr(&mut self, value: u64) -> bool {
        self.push(KernelArgType::DevicePtr, value.to_le_bytes().to_vec())
    }
    pub fn add_int32(&mut self, value: i32) -> bool {
        self.push(KernelArgType::Int32, value.to_le_bytes().to_vec())
    }
    pub fn add_float(&mut self, value: f32) -> bool {
        self.push(KernelArgType::Float, value.to_le_bytes().to_vec())
    }
    pub fn add_film_convert(&mut self, bytes: &[u8]) -> bool {
        self.push(KernelArgType::FilmConvert, bytes.to_vec())
    }
    pub fn add_raw(&mut self, bytes: &[u8]) -> bool {
        self.push(KernelArgType::Raw, bytes.to_vec())
    }
    /// Total packed size, each argument aligned up to 8 bytes as launch
    /// parameter buffers require.
    pub fn packed_size(&self) -> usize {
        self.args.iter().map(|a| a.bytes.len().div_ceil(8) * 8).sum()
    }
}

/// Parameters sizing the pool of concurrent path states: a baseline
/// count, hard min/max clamps, and growth/reserve percentages used when
/// free memory allows a larger pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConcurrentStatesParams {
    pub baseline: i32,
    pub min: i32,
    pub max: i32,
    pub grow_percent: i32,
    pub reserve_percent: i32,
}

impl Default for ConcurrentStatesParams {
    fn default() -> Self {
        Self { baseline: 0, min: 65536, max: i32::MAX, grow_percent: 50, reserve_percent: 10 }
    }
}

impl ConcurrentStatesParams {
    pub fn clamp_count(&self, count: i64) -> i32 {
        count.clamp(self.min as i64, self.max as i64) as i32
    }
}

/// Abstract queue interface every backend implements. Memory arguments
/// are identified by name in this stand-in; copies move byte buffers.
pub trait DeviceQueue {
    fn init_execution(&mut self);
    fn load_image_info(&mut self);
    fn enqueue(&mut self, kernel: &str, work_size: i32, args: &DeviceKernelArguments) -> bool;
    fn synchronize(&mut self) -> bool;
    fn zero_to_device(&mut self, mem_name: &str);
    fn copy_to_device(&mut self, mem_name: &str);
    fn copy_from_device(&mut self, mem_name: &str);
    fn copy_from_device_synchronized(&mut self, mem_name: &str) -> Vec<u8>;
    fn concurrent_states_params(&self) -> ConcurrentStatesParams;
    /// (total, free) device memory in bytes.
    fn get_memory_info(&self) -> (usize, usize);
    /// Native queue handle descriptor; `None` for the generic queue.
    fn native_queue(&self) -> Option<String> {
        None
    }
    fn supports_local_atomic_sort(&self) -> bool {
        false
    }
    /// Default sort partition count: one partition per shader bucket,
    /// bounded by the path count. Backends may override.
    fn num_sort_partitions(&self, max_num_paths: i32, max_scene_shaders: u32) -> i32 {
        if max_num_paths <= 0 || max_scene_shaders == 0 {
            return 1;
        }
        (max_scene_shaders as i32).min(max_num_paths).max(1)
    }
    fn graphics_interop_create(&self) -> Option<String> {
        None
    }
}

/// Debug/performance bookkeeping the base class keeps for every queue:
/// which kernels were enqueued last and whether per-kernel timing is on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueueDebugState {
    pub last_kernels_enqueued: Vec<String>,
    pub is_per_kernel_performance: bool,
}

impl QueueDebugState {
    pub fn note_enqueue(&mut self, kernel: &str) {
        if !self.last_kernels_enqueued.iter().any(|k| k == kernel) {
            self.last_kernels_enqueued.push(kernel.to_string());
        }
    }
    pub fn clear(&mut self) {
        self.last_kernels_enqueued.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn argument_packing_and_cap() {
        let mut args = DeviceKernelArguments::new();
        assert!(args.add_device_ptr(0x1000));
        assert!(args.add_int32(-3));
        assert!(args.add_float(1.5));
        assert_eq!(args.count(), 3);
        assert_eq!(args.packed_size(), 24);
        for _ in 0..30 {
            args.add_int32(0);
        }
        assert_eq!(args.count(), DeviceKernelArguments::MAX_ARGS);
    }
    #[test]
    fn params_defaults_and_clamp() {
        let p = ConcurrentStatesParams::default();
        assert_eq!(p.min, 65536);
        assert_eq!(p.clamp_count(10), 65536);
        assert_eq!(p.clamp_count(1_000_000), 1_000_000);
    }
}
