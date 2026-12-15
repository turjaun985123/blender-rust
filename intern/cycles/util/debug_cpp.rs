//! Rust port of upstream Blender file `intern/cycles/util/debug.cpp` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/debug.cpp";
pub const ORIGINAL_LINES: u32 = 128;
pub const STATUS: &str = "written";

//! Environment-variable driven reset of the debug flags. Presence of a
//! CYCLES_* variable enables/disables as noted; numeric ones parse as atoi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BvhLayout { #[default] Auto = 0, Bvh2 = 1, Embree = 2, Optix = 3, Metal = 4, HipRt = 5 }
#[derive(Clone, Debug, PartialEq)]
pub struct CpuFlags { pub avx2: bool, pub sse42: bool, pub bvh_layout: BvhLayout }
#[derive(Clone, Debug, PartialEq)]
pub struct CudaFlags { pub adaptive_compile: bool, pub use_local_atomic_sort: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct HipFlags { pub adaptive_compile: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct OptixFlags { pub use_debug: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct MetalFlags {
    pub adaptive_compile: bool, pub use_local_atomic_sort: bool, pub use_nanovdb: bool,
    pub use_async_pso_creation: bool, pub use_metalrt_pcmi: bool,
    pub use_residency_sets_if_available: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TextureCacheFlags { pub use_eviction: bool, pub preserve_unused: i32, pub min_tile_size: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct DebugFlags {
    pub cpu: CpuFlags, pub cuda: CudaFlags, pub optix: OptixFlags,
    pub hip: HipFlags, pub metal: MetalFlags, pub texture_cache: TextureCacheFlags,
}
fn env_set(name: &str) -> bool { std::env::var_os(name).is_some() }
fn env_atoi(name: &str) -> Option<bool> {
    std::env::var(name).ok().map(|s| atoi(&s) != 0)
}
/// C atoi: leading whitespace/sign, digits until first non-digit.
pub fn atoi(s: &str) -> i32 {
    let t = s.trim_start();
    let (sign, rest) = match t.strip_prefix('-') {
        Some(r) => (-1, r),
        None => (1, t.strip_prefix('+').unwrap_or(t)),
    };
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    sign * digits.parse::<i32>().unwrap_or(0)
}
impl CpuFlags {
    pub fn reset() -> Self {
        // CHECK_CPU_FLAGS(avx2, "CYCLES_CPU_NO_AVX2"); sse42 untouched (true).
        Self { avx2: !env_set("CYCLES_CPU_NO_AVX2"), sse42: true, bvh_layout: BvhLayout::Auto }
    }
}
impl CudaFlags {
    pub fn reset() -> Self {
        Self { adaptive_compile: env_set("CYCLES_CUDA_ADAPTIVE_COMPILE"),
               use_local_atomic_sort: env_atoi("CYCLES_CUDA_LOCAL_ATOMIC_SORT").unwrap_or(true) }
    }
}
impl HipFlags {
    pub fn reset() -> Self { Self { adaptive_compile: env_set("CYCLES_HIP_ADAPTIVE_COMPILE") } }
}
impl MetalFlags {
    pub fn reset() -> Self {
        Self {
            adaptive_compile: env_set("CYCLES_METAL_ADAPTIVE_COMPILE"),
            use_local_atomic_sort: env_atoi("CYCLES_METAL_LOCAL_ATOMIC_SORT").unwrap_or(true),
            use_nanovdb: env_atoi("CYCLES_METAL_NANOVDB").unwrap_or(true),
            use_async_pso_creation: env_atoi("CYCLES_METAL_ASYNC_PSO_CREATION").unwrap_or(true),
            use_metalrt_pcmi: env_atoi("CYCLES_METALRT_PCMI").unwrap_or(true),
            use_residency_sets_if_available:
                env_atoi("CYCLES_METAL_RESIDENCY_SETS").unwrap_or(true),
        }
    }
}
impl TextureCacheFlags {
    pub fn reset() -> Self { Self { use_eviction: true, preserve_unused: 0, min_tile_size: 64 } }
}
impl OptixFlags {
    pub fn reset() -> Self { Self { use_debug: false } }
}
impl DebugFlags {
    /// Upstream reset() covers cpu/cuda/optix/metal/texture_cache, not hip;
    /// hip is only reset by its constructor. Preserved here.
    pub fn reset(&mut self) {
        self.cpu = CpuFlags::reset();
        self.cuda = CudaFlags::reset();
        self.optix = OptixFlags::reset();
        self.metal = MetalFlags::reset();
        self.texture_cache = TextureCacheFlags::reset();
    }
    pub fn new() -> Self {
        Self { cpu: CpuFlags::reset(), cuda: CudaFlags::reset(), optix: OptixFlags::reset(),
               hip: HipFlags::reset(), metal: MetalFlags::reset(),
               texture_cache: TextureCacheFlags::reset() }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn atoi_semantics() {
        assert_eq!(atoi("  -12x"), -12);
        assert_eq!(atoi("x"), 0);
        assert_eq!(atoi("+3"), 3);
        let d = DebugFlags::new();
        assert_eq!(d.texture_cache.min_tile_size, 64);
        assert!(!d.optix.use_debug);
    }
}
