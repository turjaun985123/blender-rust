//! Rust port of `intern/cycles/device/cpu/device_impl.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cpu/device_impl.cpp";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written-partial: aligned allocation, kernel-globals const/global copies, Embree scene build/refit and OSL/guiding handles omitted; memory-type dispatch, stats accounting, image-info geometric growth, thread-globals and BVH layout decisions modelled over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryType {
    Global,
    ImageTexture,
    DeviceOnly,
    Host,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceMemoryStandIn {
    pub memory_type: MemoryType,
    pub host_pointer_set: bool,
    pub device_pointer_set: bool,
    pub size: usize,
    pub device_size: usize,
    pub image_info_id: usize,
}

impl DeviceMemoryStandIn {
    pub fn new(memory_type: MemoryType, size: usize) -> Self {
        Self {
            memory_type,
            host_pointer_set: true,
            device_pointer_set: false,
            size,
            device_size: 0,
            image_info_id: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemAction {
    AlignedAlloc,
    AliasHostPointer,
    GlobalAlloc,
    GlobalFreeThenAlloc,
    ImageAlloc,
    ImageFreeThenAlloc,
    NoOp,
    ZeroFill,
    AlignedFree,
    ClearPointer,
    Unsupported,
}

/// CPU device memory behaviour: host and device memory are the same,
/// so most copies are no-ops and allocations alias the host pointer
/// except device-only buffers, which get aligned allocations.
#[derive(Clone, Debug, PartialEq)]
pub struct CpuDeviceImpl {
    pub cpu_threads: i32,
    pub max_concurrency: i32,
    pub with_embree: bool,
    pub stats_allocated: usize,
    pub stats_freed: usize,
    pub image_info_size: usize,
    pub old_image_info_generations: usize,
    pub thread_globals_acquired: bool,
    pub const_copies: Vec<(String, usize, usize)>,
    pub guiding_device_created: bool,
}

impl CpuDeviceImpl {
    pub fn new(cpu_threads: i32, max_concurrency: i32, with_embree: bool) -> Self {
        Self {
            cpu_threads: if cpu_threads == 0 { max_concurrency } else { cpu_threads },
            max_concurrency,
            with_embree,
            stats_allocated: 0,
            stats_freed: 0,
            image_info_size: 0,
            old_image_info_generations: 0,
            thread_globals_acquired: false,
            const_copies: Vec::new(),
            guiding_device_created: false,
        }
    }

    pub fn get_bvh_layout_mask(&self) -> i32 {
        let mut mask = 1 << 1;
        if self.with_embree {
            mask |= 1 << 4;
        }
        mask
    }

    pub fn mem_alloc(&mut self, mem: &mut DeviceMemoryStandIn) -> MemAction {
        match mem.memory_type {
            MemoryType::ImageTexture | MemoryType::Global => MemAction::Unsupported,
            MemoryType::DeviceOnly => {
                mem.device_pointer_set = true;
                mem.device_size = mem.size;
                self.stats_allocated += mem.device_size;
                MemAction::AlignedAlloc
            }
            MemoryType::Host => {
                mem.device_pointer_set = mem.host_pointer_set;
                mem.device_size = mem.size;
                self.stats_allocated += mem.device_size;
                MemAction::AliasHostPointer
            }
        }
    }

    pub fn mem_copy_to(&mut self, mem: &mut DeviceMemoryStandIn) -> MemAction {
        match mem.memory_type {
            MemoryType::Global => {
                self.global_free(mem);
                self.global_alloc(mem);
                MemAction::GlobalFreeThenAlloc
            }
            MemoryType::ImageTexture => {
                self.image_free(mem);
                self.image_alloc(mem);
                MemAction::ImageFreeThenAlloc
            }
            _ => {
                if !mem.device_pointer_set {
                    self.mem_alloc(mem);
                }
                MemAction::NoOp
            }
        }
    }

    pub fn mem_move_to_host(&self) -> MemAction {
        MemAction::NoOp
    }
    pub fn mem_copy_from(&self) -> MemAction {
        MemAction::NoOp
    }
    pub fn mem_or_from_device(&self) -> MemAction {
        MemAction::NoOp
    }

    pub fn mem_zero(&mut self, mem: &mut DeviceMemoryStandIn) -> MemAction {
        if !mem.device_pointer_set {
            self.mem_alloc(mem);
        }
        if mem.device_pointer_set {
            MemAction::ZeroFill
        } else {
            MemAction::NoOp
        }
    }

    pub fn mem_free(&mut self, mem: &mut DeviceMemoryStandIn) -> MemAction {
        match mem.memory_type {
            MemoryType::Global => {
                self.global_free(mem);
                MemAction::ClearPointer
            }
            MemoryType::ImageTexture => {
                self.image_free(mem);
                MemAction::ClearPointer
            }
            _ => {
                if mem.device_pointer_set {
                    let action = if mem.memory_type == MemoryType::DeviceOnly {
                        MemAction::AlignedFree
                    } else {
                        MemAction::ClearPointer
                    };
                    mem.device_pointer_set = false;
                    self.stats_freed += mem.device_size;
                    mem.device_size = 0;
                    action
                } else {
                    MemAction::NoOp
                }
            }
        }
    }

    /// Sub-pointer is a byte offset into the same allocation.
    pub fn mem_alloc_sub_ptr(&self, mem: &DeviceMemoryStandIn, offset_elements: usize, elem_size: usize) -> usize {
        let _ = mem;
        offset_elements * elem_size
    }

    /// Const copy fans out to the main globals and every per-thread
    /// globals; the Embree scene handle rides along in "data".
    pub fn const_copy_to(&mut self, name: &str, size: usize, thread_globals: usize) -> bool {
        self.const_copies.push((name.to_string(), size, 1 + thread_globals));
        self.with_embree && name == "data"
    }

    pub fn global_alloc(&mut self, mem: &mut DeviceMemoryStandIn) {
        mem.device_pointer_set = mem.host_pointer_set;
        mem.device_size = mem.size;
        self.stats_allocated += mem.device_size;
    }
    pub fn global_free(&mut self, mem: &mut DeviceMemoryStandIn) {
        if mem.device_pointer_set {
            mem.device_pointer_set = false;
            self.stats_freed += mem.device_size;
            mem.device_size = 0;
        }
    }

    /// Image allocation grows the image-info table geometrically:
    /// max(id + 128, double), keeping the old generation alive.
    pub fn image_alloc(&mut self, mem: &mut DeviceMemoryStandIn) {
        mem.device_pointer_set = mem.host_pointer_set;
        mem.device_size = mem.size;
        self.stats_allocated += mem.device_size;
        if mem.image_info_id >= self.image_info_size {
            self.image_info_size = (mem.image_info_id + 128).max(self.image_info_size * 2);
            self.old_image_info_generations += 1;
        }
    }
    pub fn image_free(&mut self, mem: &mut DeviceMemoryStandIn) {
        if mem.device_pointer_set {
            mem.device_pointer_set = false;
            self.stats_freed += mem.device_size;
            mem.device_size = 0;
        }
    }

    pub fn has_unified_image_memory_all(&self) -> bool {
        true
    }

    /// BVH build/refit decision: Embree when available, packed BVH2
    /// otherwise; refit only for dynamic Embree scenes.
    pub fn build_bvh_action(&self, refit: bool, dynamic: bool) -> &'static str {
        if self.with_embree {
            if refit && dynamic { "embree_refit" } else { "embree_build" }
        } else {
            "packed_bvh2_build"
        }
    }

    pub fn get_guiding_device(&mut self, guiding_supported: bool) -> bool {
        if guiding_supported {
            self.guiding_device_created = true;
        }
        self.guiding_device_created
    }

    pub fn acquire_thread_globals(&mut self) -> bool {
        self.thread_globals_acquired = true;
        true
    }
    pub fn release_thread_globals(&mut self) {
        self.thread_globals_acquired = false;
    }

    /// CPU kernels are linked in; loading always succeeds.
    pub fn load_kernels(&self, _kernel_features: u64) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threads_default_to_concurrency() {
        assert_eq!(CpuDeviceImpl::new(0, 12, true).cpu_threads, 12);
        assert_eq!(CpuDeviceImpl::new(4, 12, true).cpu_threads, 4);
    }
    #[test]
    fn memory_dispatch_and_stats() {
        let mut device = CpuDeviceImpl::new(0, 8, false);
        let mut host = DeviceMemoryStandIn::new(MemoryType::Host, 100);
        assert_eq!(device.mem_alloc(&mut host), MemAction::AliasHostPointer);
        assert_eq!(device.mem_copy_to(&mut host), MemAction::NoOp);
        assert_eq!(device.mem_free(&mut host), MemAction::ClearPointer);
        assert_eq!(device.stats_allocated, 100);
        assert_eq!(device.stats_freed, 100);
        let mut global = DeviceMemoryStandIn::new(MemoryType::Global, 50);
        assert_eq!(device.mem_alloc(&mut global), MemAction::Unsupported);
        assert_eq!(device.mem_copy_to(&mut global), MemAction::GlobalFreeThenAlloc);
    }
    #[test]
    fn image_info_growth() {
        let mut device = CpuDeviceImpl::new(0, 8, true);
        let mut image = DeviceMemoryStandIn::new(MemoryType::ImageTexture, 10);
        image.image_info_id = 200;
        device.image_alloc(&mut image);
        assert_eq!(device.image_info_size, 328);
        assert_eq!(device.build_bvh_action(true, true), "embree_refit");
        assert!(device.const_copy_to("data", 64, 3));
        assert_eq!(device.const_copies[0].2, 4);
    }
}
