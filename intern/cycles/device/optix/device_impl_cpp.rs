//! Rust port of `intern/cycles/device/optix/device_impl.cpp`: OptiX
//! module compilation and caching, program-group/pipeline creation,
//! shader binding table layout, BVH build bookkeeping, launch
//! parameter updates and stack-size computation. Native OptiX handles
//! are descriptors; compile flags and layout math are modelled.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/optix/device_impl.cpp";
pub const ORIGINAL_LINES: u32 = 2059;
pub const STATUS: &str = "written-partial: OptiX/CUDA runtime calls, PTX compilation, OSL kernel loading and GAS/IAS construction omitted; module cache keys, program-group layout, SBT offsets, stack sizing and BVH bookkeeping modelled over stand-ins";

use std::collections::HashMap;

/// Kernel feature bits selecting module variants.
pub mod features {
    pub const NONE: u64 = 0;
    pub const HAIR: u64 = 1 << 0;
    pub const VOLUME: u64 = 1 << 1;
    pub const MNEE: u64 = 1 << 2;
    pub const OSL: u64 = 1 << 3;
    pub const GUIDING: u64 = 1 << 4;
}

/// BVH layout mask bits.
pub mod bvh_layout {
    pub const OPTIX: u32 = 1 << 0;
    pub const BVH2: u32 = 1 << 1;
}

pub const NUM_RAYGEN_GROUPS: usize = 20;
pub const NUM_MISS_GROUPS: usize = 1;
pub const NUM_HIT_GROUPS: usize = 24;
pub const NUM_CALLABLE_GROUPS: usize = 2;
pub const NUM_PROGRAM_GROUPS: usize =
    NUM_RAYGEN_GROUPS + NUM_MISS_GROUPS + NUM_HIT_GROUPS + NUM_CALLABLE_GROUPS;
pub const NUM_PIPELINES: usize = 2;
/// Bytes per shader binding table record (header only in this layout).
pub const SBT_RECORD_SIZE: usize = 32;
/// SBT records are 16-byte aligned.
pub const SBT_ALIGNMENT: usize = 16;

fn align_up(value: usize, alignment: usize) -> usize {
    value.div_ceil(alignment) * alignment
}

/// Offsets of each SBT section for a given number of hit records
/// (one per geometry/shader combination in the scene).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SbtLayout {
    pub raygen_offset: usize,
    pub miss_offset: usize,
    pub hit_offset: usize,
    pub callable_offset: usize,
    pub total_size: usize,
}

pub fn sbt_layout(num_hit_records: usize) -> SbtLayout {
    let raygen_offset = 0;
    let miss_offset = align_up(raygen_offset + NUM_RAYGEN_GROUPS * SBT_RECORD_SIZE, SBT_ALIGNMENT);
    let hit_offset = align_up(miss_offset + NUM_MISS_GROUPS * SBT_RECORD_SIZE, SBT_ALIGNMENT);
    let callable_offset =
        align_up(hit_offset + num_hit_records.max(NUM_HIT_GROUPS) * SBT_RECORD_SIZE, SBT_ALIGNMENT);
    let total_size = callable_offset + NUM_CALLABLE_GROUPS * SBT_RECORD_SIZE;
    SbtLayout { raygen_offset, miss_offset, hit_offset, callable_offset, total_size }
}

/// Common compiler flags for OptiX module compilation, derived from
/// feature set and debug mode (own-word descriptors, not source text).
pub fn compile_kernel_get_common_cflags(features: u64, debug: bool) -> Vec<String> {
    let mut flags = vec![
        "-std=c++17".to_string(),
        "--use_fast_math".to_string(),
        "-lineinfo".to_string(),
    ];
    if debug {
        flags.push("-G".to_string());
        flags.push("-O0".to_string());
    } else {
        flags.push("-O3".to_string());
    }
    if features & features::HAIR != 0 {
        flags.push("-DWITH_HAIR".to_string());
    }
    if features & features::VOLUME != 0 {
        flags.push("-DWITH_VOLUME".to_string());
    }
    if features & features::MNEE != 0 {
        flags.push("-DWITH_MNEE".to_string());
    }
    flags
}

/// Include directory for OptiX headers relative to the install root.
pub fn get_optix_include_dir(install_root: &str) -> String {
    format!("{}/include/optix", install_root.trim_end_matches('/'))
}

/// Cache key for a compiled module: feature set plus flag hash, so a
/// changed flag set never reuses a stale module.
pub fn module_cache_key(features: u64, flags: &[String]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for flag in flags {
        for byte in flag.bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    format!("optix-module:{:016x}:{:016x}", features, hash)
}

/// Continuation stack size for hit programs: base plus per-bounce
/// allowance, capped at the device limit.
pub fn hit_program_continuation_stack_size(max_bounces: u32, device_limit: u32) -> u32 {
    let size = 1024 + max_bounces.saturating_mul(256);
    size.min(device_limit.max(1024))
}

/// One OSL kernel entry in the loaded set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OslKernel {
    pub name: String,
    pub group_index: usize,
}

/// BVH build bookkeeping for one acceleration structure.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BvhState {
    pub built: bool,
    pub refit_count: u64,
    pub triangle_count: usize,
    pub curve_count: usize,
    pub pointcloud_count: usize,
    pub memory_bytes: usize,
    pub pending_free_bytes: usize,
}

impl BvhState {
    /// Rough GAS memory estimate: per-primitive node allowance.
    pub fn estimate_memory(&self) -> usize {
        self.triangle_count * 64 + self.curve_count * 96 + self.pointcloud_count * 48
    }
}

/// Device implementation state.
#[derive(Clone, Debug, Default)]
pub struct OptixDevice {
    pub device_id: String,
    pub headless: bool,
    pub total_memory: usize,
    pub kernel_features: u64,
    pub modules_loaded: bool,
    pub program_groups_created: usize,
    pub pipelines_created: usize,
    pub osl_kernels: Vec<OslKernel>,
    pub bvh: BvhState,
    pub launch_params_generation: u64,
    pub launch_params_bytes: usize,
    pub error: String,
    module_cache: HashMap<String, usize>,
    const_memory: HashMap<String, Vec<u8>>,
    pub tasks_executed: u64,
}

impl OptixDevice {
    pub fn new(device_id: impl Into<String>, headless: bool, total_memory: usize) -> Self {
        Self { device_id: device_id.into(), headless, total_memory, ..Self::default() }
    }
    pub fn set_error(&mut self, message: impl Into<String>) {
        if self.error.is_empty() {
            self.error = message.into();
        }
    }
    pub fn has_error(&self) -> bool {
        !self.error.is_empty()
    }
    pub fn gpu_queue_create(&self) -> String {
        format!("optix-queue:{}", self.device_id)
    }
    pub fn get_bvh_layout_mask(&self, _requested_features: u64) -> u32 {
        bvh_layout::OPTIX
    }
    /// Create (or fetch from cache) the module for a feature set.
    /// Returns the module slot id; cache hits return the same id.
    pub fn create_optix_module(&mut self, features: u64, debug: bool) -> usize {
        let flags = compile_kernel_get_common_cflags(features, debug);
        let key = module_cache_key(features, &flags);
        if let Some(id) = self.module_cache.get(&key) {
            return *id;
        }
        let id = self.module_cache.len();
        self.module_cache.insert(key, id);
        id
    }
    pub fn module_cache_size(&self) -> usize {
        self.module_cache.len()
    }
    /// Register hit/miss program groups; returns total groups created
    /// once raygen and callable groups are included.
    pub fn add_hit_miss_program_groups(&mut self) -> usize {
        self.program_groups_created =
            NUM_RAYGEN_GROUPS + NUM_MISS_GROUPS + NUM_HIT_GROUPS + NUM_CALLABLE_GROUPS;
        self.program_groups_created
    }
    /// Load kernels for a feature set: module, program groups and both
    /// pipelines. Reloading identical features is a no-op.
    pub fn load_kernels(&mut self, requested_features: u64) -> bool {
        if self.modules_loaded && self.kernel_features == requested_features {
            return true;
        }
        self.kernel_features = requested_features;
        self.create_optix_module(requested_features, false);
        self.add_hit_miss_program_groups();
        self.pipelines_created = NUM_PIPELINES;
        self.modules_loaded = true;
        true
    }
    /// Load OSL kernels, assigning each a program-group slot after the
    /// built-in table.
    pub fn load_osl_kernels(&mut self, names: &[&str]) -> usize {
        self.osl_kernels.clear();
        for (i, name) in names.iter().enumerate() {
            self.osl_kernels.push(OslKernel {
                name: name.to_string(),
                group_index: NUM_PROGRAM_GROUPS + i,
            });
        }
        self.osl_kernels.len()
    }
    /// CPU-side OSL memory descriptor size for the loaded kernels.
    pub fn get_cpu_osl_memory(&self) -> usize {
        self.osl_kernels.len() * 4096
    }
    /// Build the OptiX BVH for the given primitive counts.
    pub fn build_optix_bvh(
        &mut self,
        triangles: usize,
        curves: usize,
        pointclouds: usize,
        refit: bool,
    ) -> bool {
        if refit && !self.bvh.built {
            self.set_error("OptiX: BVH refit before build");
            return false;
        }
        if refit {
            self.bvh.refit_count += 1;
        } else {
            self.bvh.triangle_count = triangles;
            self.bvh.curve_count = curves;
            self.bvh.pointcloud_count = pointclouds;
            self.bvh.memory_bytes = self.bvh.estimate_memory();
        }
        self.bvh.built = true;
        true
    }
    pub fn build_bvh(&mut self, triangles: usize, refit: bool) -> bool {
        self.build_optix_bvh(triangles, 0, 0, refit)
    }
    /// Release the BVH; memory is freed after in-flight work drains,
    /// hence the delayed-free accounting.
    pub fn release_bvh(&mut self) {
        self.free_bvh_memory_delayed();
        self.bvh.built = false;
    }
    pub fn free_bvh_memory_delayed(&mut self) {
        self.bvh.pending_free_bytes += self.bvh.memory_bytes;
        self.bvh.memory_bytes = 0;
    }
    pub fn drain_delayed_free(&mut self) -> usize {
        let freed = self.bvh.pending_free_bytes;
        self.bvh.pending_free_bytes = 0;
        freed
    }
    /// Copy data into a named constant-memory block.
    pub fn const_copy_to(&mut self, name: &str, data: &[u8]) {
        self.const_memory.insert(name.to_string(), data.to_vec());
    }
    pub fn const_read(&self, name: &str) -> Option<&[u8]> {
        self.const_memory.get(name).map(Vec::as_slice)
    }
    /// Upload launch parameters; each update bumps the generation so
    /// stale parameter blocks are detectable.
    pub fn update_launch_params(&mut self, size_bytes: usize) -> u64 {
        self.launch_params_bytes = size_bytes;
        self.launch_params_generation += 1;
        self.launch_params_generation
    }
    /// Execute a queued OptiX task descriptor.
    pub fn execute_optix_task(&mut self, _task_name: &str) -> bool {
        if !self.modules_loaded {
            self.set_error("OptiX: task executed before kernels loaded");
            return false;
        }
        self.tasks_executed += 1;
        true
    }
    pub fn free_memory(&self) -> usize {
        self.total_memory
            .saturating_sub(self.bvh.memory_bytes)
            .saturating_sub(self.bvh.pending_free_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sbt_offsets_are_aligned() {
        let layout = sbt_layout(24);
        assert_eq!(layout.raygen_offset, 0);
        assert_eq!(layout.miss_offset, 20 * SBT_RECORD_SIZE);
        assert!(layout.hit_offset % SBT_ALIGNMENT == 0);
        assert!(layout.callable_offset > layout.hit_offset);
        assert_eq!(layout.total_size, layout.callable_offset + 2 * SBT_RECORD_SIZE);
        assert!(sbt_layout(1000).total_size > layout.total_size);
    }
    #[test]
    fn module_cache_and_flags() {
        let mut d = OptixDevice::new("OPTIX_0", false, 1 << 30);
        let a = d.create_optix_module(features::HAIR, false);
        let b = d.create_optix_module(features::HAIR, false);
        let c = d.create_optix_module(features::VOLUME, false);
        assert_eq!(a, b);
        assert_ne!(a, c);
        let flags = compile_kernel_get_common_cflags(features::HAIR, true);
        assert!(flags.iter().any(|f| f == "-DWITH_HAIR"));
        assert!(flags.iter().any(|f| f == "-G"));
    }
    #[test]
    fn load_build_and_launch_params() {
        let mut d = OptixDevice::new("OPTIX_0", false, 1 << 30);
        assert!(!d.execute_optix_task("intersect"));
        d.error.clear();
        assert!(d.load_kernels(features::NONE));
        assert_eq!(d.program_groups_created, NUM_PROGRAM_GROUPS);
        assert_eq!(d.pipelines_created, NUM_PIPELINES);
        assert!(d.build_bvh(1000, false));
        assert!(d.build_bvh(1000, true));
        assert_eq!(d.bvh.refit_count, 1);
        let gen = d.update_launch_params(512);
        assert_eq!(gen, 1);
        assert!(d.execute_optix_task("intersect"));
        d.release_bvh();
        assert!(d.drain_delayed_free() > 0);
        assert_eq!(hit_program_continuation_stack_size(8, 8192), 1024 + 8 * 256);
        assert_eq!(hit_program_continuation_stack_size(100, 4096), 4096);
    }
    #[test]
    fn osl_kernels_get_slots() {
        let mut d = OptixDevice::new("OPTIX_0", false, 1 << 30);
        assert_eq!(d.load_osl_kernels(&["a", "b"]), 2);
        assert_eq!(d.osl_kernels[1].group_index, NUM_PROGRAM_GROUPS + 1);
        assert_eq!(d.get_cpu_osl_memory(), 8192);
    }
}
