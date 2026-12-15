//! Rust port of `intern/cycles/device/oneapi/queue.cpp`: SYCL queue
//! execution — kernel enqueue with work-group sizing, synchronisation,
//! host/device copies and image-info upload. Device memory is a named
//! byte-buffer stand-in; enqueued kernels run on synchronise.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/oneapi/queue.cpp";
pub const ORIGINAL_LINES: u32 = 205;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Record of one enqueued kernel launch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KernelExecutionInfo {
    pub kernel: String,
    pub work_size: i32,
    pub work_group_size: i32,
    pub num_work_groups: i32,
}

/// Work-group size chosen for a launch: the device's preferred multiple,
/// clamped so small launches do not pad excessively.
pub fn choose_work_group_size(work_size: i32, preferred: i32, max_group: i32) -> i32 {
    if work_size <= 0 {
        return 1;
    }
    let preferred = preferred.max(1);
    let mut size = preferred.min(max_group.max(1));
    while size > work_size && size > 1 {
        size /= 2;
    }
    size.max(1)
}

pub fn num_work_groups(work_size: i32, work_group_size: i32) -> i32 {
    if work_size <= 0 || work_group_size <= 0 {
        return 0;
    }
    (work_size + work_group_size - 1) / work_group_size
}

/// Queue over named device allocations.
#[derive(Clone, Debug, Default)]
pub struct OneapiDeviceQueue {
    pub device_id: String,
    pub total_memory: usize,
    pub preferred_work_group: i32,
    pub max_work_group: i32,
    pub execution_initialised: bool,
    pub image_info_loaded: bool,
    device_memory: HashMap<String, Vec<u8>>,
    host_memory: HashMap<String, Vec<u8>>,
    pending: Vec<KernelExecutionInfo>,
    pub completed: Vec<KernelExecutionInfo>,
    pub error: String,
}

impl OneapiDeviceQueue {
    pub fn new(device_id: impl Into<String>, total_memory: usize) -> Self {
        Self {
            device_id: device_id.into(),
            total_memory,
            preferred_work_group: 256,
            max_work_group: 1024,
            ..Self::default()
        }
    }
    /// Pool sizing parameters for this backend.
    pub fn concurrent_states_params(&self) -> (i32, i32, i32, i32, i32) {
        // (baseline, min, max, grow_percent, reserve_percent)
        (0, 65536, i32::MAX, 50, 10)
    }
    pub fn get_memory_info(&self) -> (usize, usize) {
        let used: usize = self.device_memory.values().map(|v| v.len()).sum();
        (self.total_memory, self.total_memory.saturating_sub(used))
    }
    pub fn num_sort_partitions(&self, max_num_paths: i32, max_scene_shaders: u32) -> i32 {
        if max_num_paths <= 0 || max_scene_shaders == 0 {
            return 1;
        }
        (max_scene_shaders as i32).min(max_num_paths).max(1)
    }
    pub fn init_execution(&mut self) {
        self.execution_initialised = true;
    }
    pub fn load_image_info(&mut self) {
        self.image_info_loaded = true;
    }
    pub fn alloc(&mut self, name: &str, size: usize) {
        self.device_memory.insert(name.to_string(), vec![0u8; size]);
        self.host_memory.entry(name.to_string()).or_insert_with(|| vec![0u8; size]);
    }
    pub fn host_write(&mut self, name: &str, data: &[u8]) {
        let host = self.host_memory.entry(name.to_string()).or_default();
        host.clear();
        host.extend_from_slice(data);
    }
    /// Enqueue a kernel; fails before init or on empty work.
    pub fn enqueue(&mut self, kernel: &str, work_size: i32) -> bool {
        if !self.execution_initialised || work_size <= 0 {
            if !self.execution_initialised {
                self.error = "oneAPI queue used before init_execution".into();
            }
            return false;
        }
        let group = choose_work_group_size(work_size, self.preferred_work_group, self.max_work_group);
        self.pending.push(KernelExecutionInfo {
            kernel: kernel.to_string(),
            work_size,
            work_group_size: group,
            num_work_groups: num_work_groups(work_size, group),
        });
        true
    }
    /// Wait for all pending kernels; they complete in enqueue order.
    pub fn synchronize(&mut self) -> bool {
        self.completed.append(&mut self.pending);
        self.error.is_empty()
    }
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
    pub fn zero_to_device(&mut self, name: &str) {
        if let Some(mem) = self.device_memory.get_mut(name) {
            mem.iter_mut().for_each(|b| *b = 0);
        }
    }
    pub fn copy_to_device(&mut self, name: &str) {
        if let Some(host) = self.host_memory.get(name).cloned() {
            self.device_memory.insert(name.to_string(), host);
        }
    }
    pub fn copy_from_device(&mut self, name: &str) {
        if let Some(dev) = self.device_memory.get(name).cloned() {
            self.host_memory.insert(name.to_string(), dev);
        }
    }
    /// Synchronise, then hand back a copy of the device contents.
    pub fn copy_from_device_synchronized(&mut self, name: &str) -> Vec<u8> {
        self.synchronize();
        self.copy_from_device(name);
        self.host_memory.get(name).cloned().unwrap_or_default()
    }
    pub fn device_contents(&self, name: &str) -> Option<&[u8]> {
        self.device_memory.get(name).map(Vec::as_slice)
    }
    /// Graphics interop is available on this backend.
    pub fn graphics_interop_create(&self) -> Option<String> {
        Some(format!("oneapi-interop:{}", self.device_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enqueue_and_synchronize() {
        let mut q = OneapiDeviceQueue::new("ONEAPI_0", 1 << 30);
        assert!(!q.enqueue("shade", 100));
        q.init_execution();
        q.load_image_info();
        assert!(q.enqueue("shade", 1000));
        assert_eq!(q.pending_count(), 1);
        assert!(q.synchronize());
        assert_eq!(q.completed[0].num_work_groups, 4);
        assert_eq!(q.completed[0].work_group_size, 256);
    }
    #[test]
    fn copies_and_memory_info() {
        let mut q = OneapiDeviceQueue::new("ONEAPI_0", 1024);
        q.alloc("film", 4);
        q.host_write("film", &[1, 2, 3, 4]);
        q.copy_to_device("film");
        assert_eq!(q.device_contents("film"), Some(&[1, 2, 3, 4][..]));
        q.zero_to_device("film");
        assert_eq!(q.copy_from_device_synchronized("film"), vec![0, 0, 0, 0]);
        assert_eq!(q.get_memory_info(), (1024, 1020));
        assert!(q.graphics_interop_create().is_some());
    }
    #[test]
    fn work_group_sizing() {
        assert_eq!(choose_work_group_size(64, 256, 1024), 64);
        assert_eq!(choose_work_group_size(100000, 256, 1024), 256);
        assert_eq!(num_work_groups(1000, 256), 4);
        assert_eq!(num_work_groups(0, 256), 0);
    }
}
