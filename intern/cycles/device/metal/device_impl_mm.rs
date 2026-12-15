//! Rust port of `intern/cycles/device/metal/device_impl.mm`: the
//! Metal device — environment-driven configuration, source
//! preprocessing defines, kernel loading decisions, allocation
//! accounting with residency/delayed-free, readiness status, BVH
//! limits, and scene optimisation triggers. Native Metal calls are
//! recorded as backend actions over stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/device_impl.mm";
pub const ORIGINAL_LINES: u32 = 1435;
pub const STATUS: &str = "written-partial: MTLDevice/library/buffer/texture creation, residency-set and sampler native calls, shader compilation and BVH acceleration-structure management omitted; configuration/env parsing, source-define construction, load/readiness decisions, allocation accounting with delayed free, const-copy routing and BVH-limit logic modelled over stand-ins";

use std::collections::{HashMap, HashSet};

pub const BVH_LAYOUT_BVH2: u32 = 1 << 1;
pub const BVH_LAYOUT_METAL: u32 = 1 << 4;
pub const MAX_THREADS_PER_THREADGROUP: i32 = 512;
pub const IMAGE_BINDINGS_BYTES: usize = 8192;
pub const RESIDENCY_SET_INITIAL_CAPACITY: usize = 512;
pub const WORKING_SET_SAFETY_MARGIN: usize = 8 * 1024 * 1024;
pub const GPU_RENDERING_DOCS: &str =
    "https://docs.blender.org/manual/en/latest/render/cycles/gpu_rendering.html";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MetalPipelineType {
    Generic,
    SpecializedIntersect,
    SpecializedShade,
}

impl MetalPipelineType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Generic => "PSO_GENERIC",
            Self::SpecializedIntersect => "PSO_SPECIALIZED_INTERSECT",
            Self::SpecializedShade => "PSO_SPECIALIZED_SHADE",
        }
    }
    pub fn from_env_value(value: i32) -> Self {
        match value {
            1 => Self::SpecializedIntersect,
            2 => Self::SpecializedShade,
            _ => Self::Generic,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelOptimizationLevel {
    Off,
    Intersect,
    Full,
}

pub fn specialization_level(level: KernelOptimizationLevel) -> MetalPipelineType {
    match level {
        KernelOptimizationLevel::Off => MetalPipelineType::Generic,
        KernelOptimizationLevel::Intersect => MetalPipelineType::SpecializedIntersect,
        KernelOptimizationLevel::Full => MetalPipelineType::SpecializedShade,
    }
}

/// Environment overrides applied at construction. `CYCLES_METALRT`
/// and friends parse as integers; non-zero enables.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceConfig {
    pub use_metalrt: bool,
    pub use_metalrt_extended_limits: bool,
    pub use_pcmi: bool,
    pub capture_enabled: bool,
    pub profiling_enabled: bool,
    pub kernel_specialization_level: MetalPipelineType,
}

impl Default for MetalPipelineType {
    fn default() -> Self {
        Self::Generic
    }
}

fn env_flag(value: Option<&str>) -> Option<bool> {
    value.map(|text| text.trim().parse::<i32>().unwrap_or(0) != 0)
}

#[allow(clippy::too_many_arguments)]
pub fn device_config(
    info_use_hardware_raytracing: bool,
    optimization_level: KernelOptimizationLevel,
    env_metalrt: Option<&str>,
    env_extended_limits: Option<&str>,
    env_specialization_level: Option<&str>,
    capture_kernel_env: bool,
    profiling_env: Option<&str>,
    supports_apple9: bool,
    macos_at_least_15_6: bool,
    pcmi_debug_flag: bool,
) -> DeviceConfig {
    let use_metalrt = env_flag(env_metalrt).unwrap_or(info_use_hardware_raytracing);
    let level = match env_specialization_level {
        Some(text) => MetalPipelineType::from_env_value(text.trim().parse().unwrap_or(0)),
        None => specialization_level(optimization_level),
    };
    DeviceConfig {
        use_metalrt,
        use_metalrt_extended_limits: env_flag(env_extended_limits).unwrap_or(false),
        // Per-component motion interpolation needs Apple9 and the
        // macOS 15.6 bounding fix.
        use_pcmi: use_metalrt && supports_apple9 && macos_at_least_15_6 && pcmi_debug_flag,
        capture_enabled: capture_kernel_env,
        profiling_enabled: env_flag(profiling_env).unwrap_or(false),
        kernel_specialization_level: level,
    }
}

/// Global defines prepended to the Metal kernel source, in own-word
/// descriptor form: adaptive feature set, MetalRT mode, motion blur,
/// extended limits, and NanoVDB availability per pipeline type.
pub fn preprocess_defines(
    adaptive_compilation: bool,
    kernel_features: u64,
    use_metalrt: bool,
    motion_blur: bool,
    extended_limits: bool,
    pso_type: MetalPipelineType,
    using_nanovdb: bool,
    nanovdb_debug_flag: bool,
) -> String {
    let mut defines = String::new();
    if adaptive_compilation {
        defines += &format!("#define __KERNEL_FEATURES__ {kernel_features}\n");
    }
    if use_metalrt {
        defines += "#define __METALRT__\n";
        if motion_blur {
            defines += "#define __METALRT_MOTION__\n";
        }
        if extended_limits {
            defines += "#define __METALRT_EXTENDED_LIMITS__\n";
        }
    }
    // NanoVDB code is compiled into generic kernels always, and into
    // specialised ones only when the scene uses it.
    if (pso_type == MetalPipelineType::Generic || using_nanovdb) && nanovdb_debug_flag {
        defines += "#define WITH_NANOVDB\n";
    }
    defines
}

/// Kernel source assembly: the single Metal translation unit include,
/// with defines prepended.
pub fn make_source(defines: &str) -> String {
    format!("{defines}\n#include \"kernel/device/metal/kernel.metal\"\n")
}

/// Whether the source must be rebuilt: the defines hash changed.
pub fn source_needs_rebuild(old_defines_md5: &str, new_defines_md5: &str) -> bool {
    old_defines_md5 != new_defines_md5
}

/// Images with height are textures; 1D images are buffers.
pub fn is_texture(image_height: usize) -> bool {
    image_height > 0
}

/// Working-set guard: used memory beyond the recommended maximum
/// minus the safety margin.
pub fn max_working_set_exceeded(
    mem_used: usize,
    recommended_max_working_set: usize,
    safety_margin: usize,
) -> bool {
    let available = recommended_max_working_set.saturating_sub(safety_margin);
    mem_used > available
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind {
    ReadOnly,
    ReadWrite,
    DeviceOnly,
    Global,
    ImageTexture,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetalMem {
    pub pointer_index: i32,
    pub mtl_buffer: u64,
    pub mtl_texture: u64,
    pub offset: u64,
    pub size: u64,
    pub storage_private: bool,
}

impl Default for MetalMem {
    fn default() -> Self {
        Self { pointer_index: -1, mtl_buffer: 0, mtl_texture: 0, offset: 0, size: 0, storage_private: false }
    }
}

/// Registry of live devices for async-compilation cancellation.
#[derive(Clone, Debug, Default)]
pub struct ActiveDevices {
    pub ids: HashSet<i32>,
    next_id: i32,
}

impl ActiveDevices {
    pub fn register(&mut self) -> i32 {
        self.next_id += 1;
        self.ids.insert(self.next_id);
        self.next_id
    }
    pub fn get_device_by_id(&self, id: i32) -> bool {
        self.ids.contains(&id)
    }
    pub fn is_device_cancelled(&self, id: i32) -> bool {
        !self.get_device_by_id(id)
    }
    pub fn cancel(&mut self, id: i32) {
        self.ids.remove(&id);
    }
}

#[derive(Clone, Debug, Default)]
pub struct MetalDevice {
    pub config: DeviceConfig,
    pub device_id: i32,
    pub mtl_dev_id: i32,
    pub has_error: bool,
    pub error: Option<String>,
    pub kernel_features: u64,
    pub motion_blur: bool,
    pub using_nanovdb: bool,
    pub allocations: HashMap<String, MetalMem>,
    pub residency_set: HashSet<u64>,
    pub residency_dirty: bool,
    pub delayed_free_list: Vec<u64>,
    pub mem_used: usize,
    pub recommended_max_working_set: usize,
    pub actions: Vec<String>,
    next_buffer: u64,
}

impl MetalDevice {
    pub fn new(mtl_dev_id: i32, config: DeviceConfig) -> Self {
        Self { mtl_dev_id, config, next_buffer: 1, ..Self::default() }
    }

    pub fn get_bvh_layout_mask(&self) -> u32 {
        if self.config.use_metalrt {
            BVH_LAYOUT_METAL
        } else {
            BVH_LAYOUT_BVH2
        }
    }

    /// First error carries the documentation hint.
    pub fn set_error(&mut self, error: &str) -> String {
        let message = if !self.has_error {
            self.has_error = true;
            format!("{error}\nRefer to the Cycles GPU rendering documentation: {GPU_RENDERING_DOCS}")
        } else {
            error.to_string()
        };
        self.error = Some(message.clone());
        message
    }

    pub fn support_device(&self) -> bool {
        true
    }
    /// Peer access does not apply to unified-memory Metal devices.
    pub fn check_peer_access(&self) -> bool {
        false
    }
    pub fn should_use_graphics_interop(&self, headless: bool) -> bool {
        !headless
    }
    pub fn mem_alloc_sub_ptr(&self) -> u64 {
        0
    }
    pub fn mem_move_to_host_supported(&self) -> bool {
        false
    }

    pub fn add_to_residency_set(&mut self, allocation: u64) {
        if allocation != 0 && self.residency_set.insert(allocation) {
            self.residency_dirty = true;
        }
    }
    pub fn remove_from_residency_set(&mut self, allocation: u64) {
        if allocation != 0 && self.residency_set.remove(&allocation) {
            self.residency_dirty = true;
        }
    }
    /// Commit residency changes once, at enqueue time.
    pub fn prepare_residency(&mut self) {
        if self.residency_dirty {
            self.residency_dirty = false;
            self.actions.push("residency_set.commit".into());
        }
    }

    pub fn metal_mem_alloc(&mut self, allocation: u64, allocated_size: usize) {
        if allocation != 0 {
            self.mem_used += allocated_size;
            self.add_to_residency_set(allocation);
        }
    }
    /// Removal from residency is immediate; the release itself is
    /// deferred so in-flight command buffers keep the resource alive.
    pub fn metal_mem_free(&mut self, allocation: u64, allocated_size: usize) {
        if allocation != 0 {
            self.mem_used = self.mem_used.saturating_sub(allocated_size);
            self.remove_from_residency_set(allocation);
            self.delayed_free_list.push(allocation);
        }
    }
    pub fn flush_delayed_free_list(&mut self) -> usize {
        let count = self.delayed_free_list.len();
        self.delayed_free_list.clear();
        count
    }

    /// Generic allocation: device-only memory uses private storage
    /// unless capture is enabled; double allocation is rejected;
    /// exceeding the working set fails the allocation.
    pub fn generic_alloc(
        &mut self,
        name: &str,
        kind: MemoryKind,
        size: usize,
        buffer_created: bool,
    ) -> Option<u64> {
        if self.allocations.contains_key(name) {
            return None;
        }
        if size == 0 {
            self.allocations.insert(name.to_string(), MetalMem::default());
            return Some(0);
        }
        if !buffer_created {
            return None;
        }
        let buffer = self.next_buffer;
        self.next_buffer += 1;
        let storage_private = kind == MemoryKind::DeviceOnly && !self.config.capture_enabled;
        self.allocations.insert(
            name.to_string(),
            MetalMem {
                pointer_index: -1,
                mtl_buffer: buffer,
                mtl_texture: 0,
                offset: 0,
                size: size as u64,
                storage_private,
            },
        );
        self.metal_mem_alloc(buffer, size);
        if max_working_set_exceeded(
            self.mem_used,
            self.recommended_max_working_set,
            WORKING_SET_SAFETY_MARGIN,
        ) && self.recommended_max_working_set != 0
        {
            return None;
        }
        Some(buffer)
    }

    pub fn erase_allocation(&mut self, name: &str) {
        if let Some(mem) = self.allocations.remove(name) {
            if mem.pointer_index >= 0 {
                self.actions.push(format!("clear launch_params slot {}", mem.pointer_index));
            }
            if mem.mtl_buffer != 0 {
                self.metal_mem_free(mem.mtl_buffer, mem.size as usize);
            }
            if mem.mtl_texture != 0 {
                self.metal_mem_free(mem.mtl_texture, mem.size as usize);
            }
        }
    }

    pub fn generic_free(&mut self, name: &str, shared_counter: &mut i32) {
        if !self.allocations.contains_key(name) {
            return;
        }
        // Shared allocations free only when the last reference drops.
        if *shared_counter > 0 {
            *shared_counter -= 1;
            if *shared_counter > 0 {
                return;
            }
        }
        self.erase_allocation(name);
    }

    /// Memory operation dispatch by kind.
    pub fn mem_alloc(&mut self, name: &str, kind: MemoryKind, size: usize) -> Option<u64> {
        match kind {
            MemoryKind::ImageTexture => None,
            MemoryKind::Global => self.global_alloc(name, size),
            _ => self.generic_alloc(name, kind, size, true),
        }
    }
    pub fn mem_copy_to(&mut self, name: &str, kind: MemoryKind, size: usize) {
        if !self.allocations.contains_key(name) {
            match kind {
                MemoryKind::Global => {
                    self.global_alloc(name, size);
                }
                MemoryKind::ImageTexture => self.actions.push(format!("image_alloc({name})")),
                _ => {
                    self.generic_alloc(name, kind, size, true);
                }
            }
        } else if kind == MemoryKind::ImageTexture {
            self.actions.push(format!("image_copy_to({name})"));
        }
        // Unified memory: no copy needed for buffers.
    }
    pub fn mem_zero(&mut self, name: &str, kind: MemoryKind, size: usize) {
        if !self.allocations.contains_key(name) {
            self.mem_alloc(name, kind, size);
        }
        self.actions.push(format!("mem_zero({name})"));
    }
    pub fn mem_free(&mut self, name: &str, kind: MemoryKind) {
        match kind {
            MemoryKind::Global => self.global_free(name),
            MemoryKind::ImageTexture => self.actions.push(format!("image_free({name})")),
            _ => {
                let mut counter = 0;
                self.generic_free(name, &mut counter);
            }
        }
    }
    pub fn global_alloc(&mut self, name: &str, size: usize) -> Option<u64> {
        self.generic_alloc(name, MemoryKind::Global, size, true)
    }
    pub fn global_free(&mut self, name: &str) {
        self.erase_allocation(name);
    }
    pub fn image_alloc_as_buffer(&mut self, name: &str, size: usize) -> Option<u64> {
        self.generic_alloc(name, MemoryKind::ImageTexture, size, true)
    }

    /// Constant copies route by name: kernel data and integrator
    /// state go to launch params, textures to image bindings.
    pub fn const_copy_to(&mut self, name: &str, size: usize) {
        let route = match name {
            "data" | "integrator_state" => "launch_params",
            _ => "image_bindings",
        };
        self.actions.push(format!("const_copy_to({name}, {size}) -> {route}"));
    }

    /// Load generic kernels asynchronously when not already cached.
    pub fn load_kernels(&mut self, kernel_features: u64, should_load_generic: bool) -> bool {
        self.kernel_features |= kernel_features;
        if !self.support_device() {
            return false;
        }
        self.actions.push("refresh_source_and_kernels_md5(PSO_GENERIC)".into());
        if should_load_generic {
            self.actions.push("compile_and_load(PSO_GENERIC) async".into());
        }
        true
    }

    /// Readiness: errors report ready (to surface them), missing
    /// generic kernels report loading, pending specialisations
    /// report their count.
    pub fn is_ready(
        &self,
        loaded_kernels: usize,
        total_kernels: usize,
        incomplete_specialization_requests: i32,
    ) -> (bool, String) {
        if self.error.is_some() {
            return (true, String::new());
        }
        if loaded_kernels < total_kernels {
            return (false, "Loading render kernels".to_string());
        }
        let status = if incomplete_specialization_requests != 0 {
            format!("{incomplete_specialization_requests} kernels to optimize")
        } else {
            match self.config.kernel_specialization_level {
                MetalPipelineType::SpecializedIntersect => {
                    "Using optimized intersection kernels".to_string()
                }
                MetalPipelineType::SpecializedShade => "Using optimized kernels".to_string(),
                MetalPipelineType::Generic => String::new(),
            }
        };
        (true, status)
    }

    /// Extended BVH limits engage when instance or primitive counts
    /// exceed standard limits; returns whether the setting changed.
    pub fn set_bvh_limits(
        &mut self,
        instance_count: usize,
        max_prim_count: usize,
        standard_max_instances: usize,
        standard_max_prims: usize,
    ) -> bool {
        let before = self.config.use_metalrt_extended_limits;
        if instance_count > standard_max_instances || max_prim_count > standard_max_prims {
            self.config.use_metalrt_extended_limits = true;
        }
        before != self.config.use_metalrt_extended_limits
    }

    /// Scene optimisation: specialised kernels compile in the
    /// background unless profiling/warm-up wants them synchronously
    /// or a request is already in flight.
    pub fn optimize_for_scene(
        &mut self,
        has_background: bool,
        incomplete_specialization_requests: i32,
        benchmark_warmup: bool,
    ) -> &'static str {
        if !has_background {
            return "skip";
        }
        if benchmark_warmup || self.config.profiling_enabled {
            self.actions.push("load specialised kernels (blocking)".into());
            return "blocking";
        }
        if incomplete_specialization_requests == 0 {
            self.actions.push("load specialised kernels (background)".into());
            "background"
        } else {
            "already_in_flight"
        }
    }

    pub fn create_sampler_table(&mut self) {
        self.actions.push("create_sampler_table(8)".into());
    }
    pub fn free_sampler_table(&mut self) {
        self.actions.push("free_sampler_table".into());
    }
    pub fn free_bvh(&mut self) {
        self.actions.push("free_bvh".into());
    }
    pub fn update_bvh(&mut self) {
        self.actions.push("update_bvh".into());
    }
    pub fn gpu_queue_create(&self) -> &'static str {
        "MetalDeviceQueue"
    }
    pub fn get_native_buffer(&self, name: &str) -> u64 {
        self.allocations.get(name).map(|m| m.mtl_buffer).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_and_defines() {
        let config = device_config(
            true,
            KernelOptimizationLevel::Full,
            Some("0"),
            Some("1"),
            None,
            false,
            None,
            true,
            true,
            true,
        );
        assert!(!config.use_metalrt);
        assert!(config.use_metalrt_extended_limits);
        assert!(!config.use_pcmi);
        assert_eq!(config.kernel_specialization_level, MetalPipelineType::SpecializedShade);
        let defines = preprocess_defines(
            true, 7, true, true, false, MetalPipelineType::Generic, false, true,
        );
        assert!(defines.contains("__KERNEL_FEATURES__ 7"));
        assert!(defines.contains("__METALRT_MOTION__"));
        assert!(defines.contains("WITH_NANOVDB"));
        let specialised = preprocess_defines(
            false, 0, false, false, false, MetalPipelineType::SpecializedShade, false, true,
        );
        assert!(!specialised.contains("WITH_NANOVDB"));
        assert!(make_source(&defines).contains("kernel.metal"));
        assert!(source_needs_rebuild("a", "b"));
        assert!(is_texture(10) && !is_texture(0));
    }
    #[test]
    fn allocation_accounting() {
        let mut device = MetalDevice::new(0, DeviceConfig::default());
        device.recommended_max_working_set = 1 << 30;
        let buffer = device.generic_alloc("data", MemoryKind::DeviceOnly, 1024, true).unwrap();
        assert!(device.allocations["data"].storage_private);
        assert_eq!(device.mem_used, 1024);
        assert!(device.generic_alloc("data", MemoryKind::ReadWrite, 8, true).is_none());
        device.prepare_residency();
        assert!(device.actions.iter().any(|a| a == "residency_set.commit"));
        device.erase_allocation("data");
        assert_eq!(device.mem_used, 0);
        assert_eq!(device.flush_delayed_free_list(), 1);
        assert_eq!(device.get_native_buffer("data"), 0);
        let _ = buffer;
        assert!(max_working_set_exceeded(100, 90, 8));
        assert!(!max_working_set_exceeded(80, 90, 8));
    }
    #[test]
    fn readiness_limits_optimise() {
        let mut device = MetalDevice::new(0, DeviceConfig::default());
        assert_eq!(device.is_ready(10, 81, 0).0, false);
        assert_eq!(device.is_ready(81, 81, 3), (true, "3 kernels to optimize".to_string()));
        device.set_error("boom");
        assert!(device.is_ready(0, 81, 0).0);
        assert!(device.set_bvh_limits(100, 10, 50, 50));
        assert!(!device.set_bvh_limits(100, 10, 50, 50));
        assert_eq!(device.optimize_for_scene(false, 0, false), "skip");
        assert_eq!(device.optimize_for_scene(true, 0, false), "background");
        assert_eq!(device.optimize_for_scene(true, 2, false), "already_in_flight");
        assert_eq!(device.optimize_for_scene(true, 0, true), "blocking");
        let mut active = ActiveDevices::default();
        let id = active.register();
        assert!(!active.is_device_cancelled(id));
        active.cancel(id);
        assert!(active.is_device_cancelled(id));
    }
}
