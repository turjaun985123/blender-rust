//! Rust port of `intern/cycles/device/oneapi/device_impl.cpp`: the
//! oneAPI/SYCL device implementation — USM allocation bookkeeping,
//! host/device copies, kernel loading by feature set, BVH layout
//! choice, hardware-raytracing gating and error translation. Device
//! memory is a CPU arena stand-in with the same accounting.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/oneapi/device_impl.cpp";
pub const ORIGINAL_LINES: u32 = 1962;
pub const STATUS: &str = "written-partial: SYCL runtime calls, Embree GPU BVH build, SPIR-V kernel module loading and peer/USM pointer mechanics omitted; allocation accounting, copy semantics, feature gating and error handling modelled over stand-ins";

use std::collections::HashMap;

/// Kernel feature bits that select which kernel variant is loaded.
pub mod features {
    pub const NONE: u64 = 0;
    pub const HAIR: u64 = 1 << 0;
    pub const VOLUME: u64 = 1 << 1;
    pub const SUBSURFACE: u64 = 1 << 2;
    pub const MNEE: u64 = 1 << 3;
    pub const GUIDING: u64 = 1 << 4;
    pub const HARDWARE_RAYTRACING: u64 = 1 << 5;
}

/// BVH layout mask bits returned for a feature request.
pub mod bvh_layout {
    pub const NONE: u32 = 0;
    pub const EMBREE: u32 = 1 << 0;
    pub const BVH2: u32 = 1 << 1;
    pub const BVH8: u32 = 1 << 2;
}

/// Translate a SYCL error code into the message stored on the device.
pub fn oneapi_error_message(code: i32) -> String {
    match code {
        0 => String::new(),
        -1 => "oneAPI: out of device memory".into(),
        -2 => "oneAPI: kernel launch failed".into(),
        -3 => "oneAPI: device lost".into(),
        other => format!("oneAPI: unknown SYCL error {}", other),
    }
}

/// Queue error callback mirror: record the first error only, later
/// cascading failures do not overwrite the root cause.
pub fn queue_error_cb(error_slot: &mut String, code: i32) {
    if error_slot.is_empty() && code != 0 {
        *error_slot = oneapi_error_message(code);
    }
}

/// Whether hardware ray tracing may serve the requested features:
/// guiding and MNEE paths are not supported on the Embree GPU route.
pub fn can_use_hardware_raytracing_for_features(
    device_supports: bool,
    requested: u64,
) -> bool {
    device_supports
        && requested & features::GUIDING == 0
        && requested & features::MNEE == 0
}

/// One tracked allocation in the device arena.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allocation {
    pub name: String,
    pub device_offset: usize,
    pub size: usize,
    pub shared: bool,
    pub is_global: bool,
    pub is_image: bool,
}

/// Device implementation state.
#[derive(Clone, Debug, Default)]
pub struct OneapiDevice {
    pub device_id: String,
    pub headless: bool,
    pub total_memory: usize,
    pub supports_hardware_raytracing: bool,
    pub use_hardware_raytracing: bool,
    pub kernel_features: u64,
    pub kernels_loaded: bool,
    pub scene_max_shaders_value: i32,
    pub error_string: String,
    pub use_intel_copy_optimization: bool,
    arena: Vec<u8>,
    allocations: HashMap<String, Allocation>,
    host_side: HashMap<String, Vec<u8>>,
    next_offset: usize,
    pub private_memory_reserved: usize,
    pub bvh_built: bool,
    pub bvh_refit_count: u64,
}

impl OneapiDevice {
    pub fn new(device_id: impl Into<String>, headless: bool, total_memory: usize) -> Self {
        Self {
            device_id: device_id.into(),
            headless,
            total_memory,
            use_intel_copy_optimization: true,
            ..Self::default()
        }
    }
    pub fn set_error(&mut self, message: impl Into<String>) {
        if self.error_string.is_empty() {
            self.error_string = message.into();
        }
    }
    pub fn has_error(&self) -> bool {
        !self.error_string.is_empty()
    }
    pub fn oneapi_error_message(&self) -> &str {
        &self.error_string
    }
    /// Peer access is only possible between oneAPI devices (USM
    /// pointers are not portable across backends).
    pub fn check_peer_access(&self, peer_backend: &str) -> bool {
        peer_backend == "ONEAPI"
    }
    pub fn get_bvh_layout_mask(&self, requested_features: u64) -> u32 {
        if can_use_hardware_raytracing_for_features(
            self.supports_hardware_raytracing,
            requested_features,
        ) {
            bvh_layout::EMBREE
        } else {
            bvh_layout::BVH2
        }
    }
    /// Build (or refit) the acceleration structure descriptor.
    pub fn build_bvh(&mut self, refit: bool) -> bool {
        if refit && !self.bvh_built {
            self.set_error("oneAPI: BVH refit before build");
            return false;
        }
        if refit {
            self.bvh_refit_count += 1;
        }
        self.bvh_built = true;
        true
    }
    pub fn allocated_bytes(&self) -> usize {
        self.allocations.values().map(|a| a.size).sum()
    }
    pub fn get_free_mem(&self) -> usize {
        self.total_memory
            .saturating_sub(self.allocated_bytes())
            .saturating_sub(self.private_memory_reserved)
    }
    /// (total, free) as reported to the session.
    pub fn get_device_memory_info(&self) -> (usize, usize) {
        (self.total_memory, self.get_free_mem())
    }
    /// Load kernels for a feature set; reloading with identical
    /// features is a no-op, a changed set reloads.
    pub fn load_kernels(&mut self, requested_features: u64) -> bool {
        if self.kernels_loaded && self.kernel_features == requested_features {
            return true;
        }
        self.kernel_features = requested_features;
        self.use_hardware_raytracing = can_use_hardware_raytracing_for_features(
            self.supports_hardware_raytracing,
            requested_features,
        );
        self.reserve_private_memory(requested_features);
        self.kernels_loaded = true;
        true
    }
    /// Private (per-work-item) memory grows with feature complexity.
    pub fn reserve_private_memory(&mut self, kernel_features: u64) {
        let mut bytes = 1usize << 20;
        if kernel_features & features::VOLUME != 0 {
            bytes += 1 << 20;
        }
        if kernel_features & features::SUBSURFACE != 0 {
            bytes += 512 << 10;
        }
        if kernel_features & features::HAIR != 0 {
            bytes += 256 << 10;
        }
        self.private_memory_reserved = bytes;
    }
    fn alloc_inner(
        &mut self,
        name: &str,
        size: usize,
        shared: bool,
        is_global: bool,
        is_image: bool,
    ) -> Option<usize> {
        if size == 0 {
            return None;
        }
        if size > self.get_free_mem() {
            self.set_error(oneapi_error_message(-1));
            return None;
        }
        self.mem_free(name);
        let offset = self.next_offset;
        self.next_offset += size.div_ceil(256) * 256;
        if self.arena.len() < offset + size {
            self.arena.resize(offset + size, 0);
        }
        self.allocations.insert(
            name.to_string(),
            Allocation { name: name.to_string(), device_offset: offset, size, shared, is_global, is_image },
        );
        self.host_side.entry(name.to_string()).or_insert_with(|| vec![0u8; size]);
        Some(offset)
    }
    pub fn mem_alloc(&mut self, name: &str, size: usize) -> Option<usize> {
        self.alloc_inner(name, size, false, false, false)
    }
    pub fn global_alloc(&mut self, name: &str, size: usize) -> Option<usize> {
        self.alloc_inner(name, size, false, true, false)
    }
    pub fn image_alloc(&mut self, name: &str, size: usize) -> Option<usize> {
        self.alloc_inner(name, size, false, false, true)
    }
    /// Shared (USM) allocation visible to host and device alike.
    pub fn shared_alloc(&mut self, name: &str, size: usize) -> Option<usize> {
        self.alloc_inner(name, size, true, false, false)
    }
    pub fn shared_free(&mut self, name: &str) {
        self.mem_free(name);
    }
    /// Device pointer for a shared allocation is its arena offset.
    pub fn shared_to_device_pointer(&self, name: &str) -> Option<usize> {
        self.allocations.get(name).filter(|a| a.shared).map(|a| a.device_offset)
    }
    pub fn mem_free(&mut self, name: &str) {
        self.allocations.remove(name);
    }
    pub fn free_device(&mut self, name: &str) {
        self.mem_free(name);
    }
    pub fn alloc_device(&mut self, name: &str, size: usize) -> Option<usize> {
        self.mem_alloc(name, size)
    }
    /// Sub-pointer into an existing allocation, bounds-checked.
    pub fn mem_alloc_sub_ptr(&self, name: &str, offset: usize, size: usize) -> Option<usize> {
        let alloc = self.allocations.get(name)?;
        if offset + size <= alloc.size {
            Some(alloc.device_offset + offset)
        } else {
            None
        }
    }
    pub fn host_write(&mut self, name: &str, data: &[u8]) {
        self.host_side.insert(name.to_string(), data.to_vec());
    }
    pub fn host_read(&self, name: &str) -> Option<&[u8]> {
        self.host_side.get(name).map(Vec::as_slice)
    }
    pub fn device_read(&self, name: &str) -> Option<&[u8]> {
        let alloc = self.allocations.get(name)?;
        self.arena.get(alloc.device_offset..alloc.device_offset + alloc.size)
    }
    /// Host -> device copy of the whole allocation.
    pub fn mem_copy_to(&mut self, name: &str) -> bool {
        let Some(alloc) = self.allocations.get(name).cloned() else { return false };
        let Some(host) = self.host_side.get(name).cloned() else { return false };
        let n = host.len().min(alloc.size);
        self.arena[alloc.device_offset..alloc.device_offset + n].copy_from_slice(&host[..n]);
        true
    }
    pub fn copy_host_to_device(&mut self, name: &str, data: &[u8]) -> bool {
        self.host_write(name, data);
        self.mem_copy_to(name)
    }
    /// Device -> host copy of a row range (y, width, height, elem size),
    /// as used for partial film readback.
    pub fn mem_copy_from_region(
        &mut self,
        name: &str,
        y: usize,
        w: usize,
        h: usize,
        elem: usize,
    ) -> bool {
        let Some(alloc) = self.allocations.get(name).cloned() else { return false };
        let row_bytes = w * elem;
        let start = y * row_bytes;
        let len = row_bytes * h;
        if start + len > alloc.size {
            return false;
        }
        let data =
            self.arena[alloc.device_offset + start..alloc.device_offset + start + len].to_vec();
        let host = self.host_side.entry(name.to_string()).or_insert_with(|| vec![0u8; alloc.size]);
        if host.len() < start + len {
            host.resize(start + len, 0);
        }
        host[start..start + len].copy_from_slice(&data);
        true
    }
    pub fn mem_copy_from(&mut self, name: &str) -> bool {
        let Some(alloc) = self.allocations.get(name).cloned() else { return false };
        let data =
            self.arena[alloc.device_offset..alloc.device_offset + alloc.size].to_vec();
        self.host_side.insert(name.to_string(), data);
        true
    }
    /// Move to host and release the device allocation.
    pub fn mem_move_to_host(&mut self, name: &str) -> bool {
        let ok = self.mem_copy_from(name);
        if ok {
            self.mem_free(name);
        }
        ok
    }
    pub fn mem_zero(&mut self, name: &str) -> bool {
        let Some(alloc) = self.allocations.get(name).cloned() else { return false };
        for byte in &mut self.arena[alloc.device_offset..alloc.device_offset + alloc.size] {
            *byte = 0;
        }
        true
    }
    /// Host allocation descriptor: pinned memory for staging copies.
    pub fn host_alloc(&self, size: usize) -> Vec<u8> {
        vec![0u8; size]
    }
    pub fn host_free(&self, _buffer: Vec<u8>) {}
    pub fn scene_max_shaders(&self) -> i32 {
        self.scene_max_shaders_value
    }
    pub fn set_scene_max_shaders(&mut self, value: i32) {
        self.scene_max_shaders_value = value.max(0);
    }
    /// Kernel parameter block pointer descriptor; valid after load.
    pub fn kernel_params_device_pointer(&self) -> Option<usize> {
        if self.kernels_loaded {
            Some(0)
        } else {
            None
        }
    }
    /// SYCL queue descriptor for the device's single queue.
    pub fn sycl_queue(&self) -> String {
        format!("sycl-queue:{}", self.device_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocation_accounting_and_copies() {
        let mut d = OneapiDevice::new("ONEAPI_0", false, 1 << 20);
        assert!(d.mem_alloc("film", 4096).is_some());
        d.host_write("film", &[7u8; 4096]);
        assert!(d.mem_copy_to("film"));
        assert_eq!(d.device_read("film").unwrap()[0], 7);
        assert!(d.mem_zero("film"));
        assert_eq!(d.device_read("film").unwrap()[0], 0);
        assert!(d.mem_alloc_sub_ptr("film", 4000, 96).is_some());
        assert!(d.mem_alloc_sub_ptr("film", 4000, 97).is_none());
        assert_eq!(d.get_free_mem(), (1 << 20) - 4096);
        assert!(d.mem_alloc("huge", 1 << 30).is_none());
        assert!(d.has_error());
    }
    #[test]
    fn feature_gating_and_bvh_layout() {
        let mut d = OneapiDevice::new("ONEAPI_0", false, 1 << 30);
        d.supports_hardware_raytracing = true;
        assert_eq!(d.get_bvh_layout_mask(features::NONE), bvh_layout::EMBREE);
        assert_eq!(d.get_bvh_layout_mask(features::GUIDING), bvh_layout::BVH2);
        assert!(d.load_kernels(features::VOLUME));
        assert!(d.use_hardware_raytracing);
        assert!(d.private_memory_reserved > (1 << 20));
        assert!(d.kernel_params_device_pointer().is_some());
        assert!(d.check_peer_access("ONEAPI"));
        assert!(!d.check_peer_access("CUDA"));
    }
    #[test]
    fn region_copy_and_move() {
        let mut d = OneapiDevice::new("ONEAPI_0", false, 1 << 20);
        d.mem_alloc("img", 64);
        d.copy_host_to_device("img", &(0u8..64).collect::<Vec<_>>());
        assert!(d.mem_copy_from_region("img", 1, 4, 2, 4));
        assert_eq!(d.host_read("img").unwrap()[16], 16);
        assert!(!d.mem_copy_from_region("img", 10, 4, 2, 4));
        assert!(d.mem_move_to_host("img"));
        assert!(d.device_read("img").is_none());
    }
    #[test]
    fn error_callback_keeps_first() {
        let mut slot = String::new();
        queue_error_cb(&mut slot, -1);
        queue_error_cb(&mut slot, -3);
        assert!(slot.contains("out of device memory"));
    }
}
