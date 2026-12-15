//! Rust port of upstream Blender file `intern/cycles/util/debug.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/debug.h";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str = "written";

//! Registry of developer debug flags per device backend. Env-driven
//! reset logic lives in the debug.cpp port; defaults are as declared here.
use std::sync::OnceLock;
/// BVH layout request (bvh/params.h stand-in; AUTO = fastest for device).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BvhLayout { #[default] Auto = 0, Bvh2 = 1, Embree = 2, Optix = 3, Metal = 4, HipRt = 5 }
#[derive(Clone, Debug, PartialEq)]
pub struct CpuFlags { pub avx2: bool, pub sse42: bool, pub bvh_layout: BvhLayout }
impl Default for CpuFlags {
    fn default() -> Self { Self { avx2: true, sse42: true, bvh_layout: BvhLayout::Auto } }
}
impl CpuFlags {
    pub fn has_sse42(&self) -> bool { self.sse42 }
    pub fn has_avx2(&self) -> bool { self.has_sse42() && self.avx2 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CudaFlags { pub adaptive_compile: bool, pub use_local_atomic_sort: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HipFlags { pub adaptive_compile: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptixFlags { pub use_debug: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct MetalFlags {
    pub adaptive_compile: bool, pub use_local_atomic_sort: bool,
    pub use_nanovdb: bool, pub use_async_pso_creation: bool,
    pub use_metalrt_pcmi: bool, pub use_residency_sets_if_available: bool,
}
impl Default for MetalFlags {
    fn default() -> Self {
        Self { adaptive_compile: false, use_local_atomic_sort: true, use_nanovdb: true,
               use_async_pso_creation: true, use_metalrt_pcmi: true,
               use_residency_sets_if_available: true }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TextureCacheFlags {
    pub use_eviction: bool, pub preserve_unused: i32, pub min_tile_size: i32,
}
impl Default for TextureCacheFlags {
    fn default() -> Self { Self { use_eviction: true, preserve_unused: 0, min_tile_size: 64 } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebugFlags {
    pub cpu: CpuFlags, pub cuda: CudaFlags, pub optix: OptixFlags,
    pub hip: HipFlags, pub metal: MetalFlags, pub texture_cache: TextureCacheFlags,
}
impl DebugFlags {
    pub fn get() -> &'static DebugFlags {
        static INSTANCE: OnceLock<DebugFlags> = OnceLock::new();
        INSTANCE.get_or_init(DebugFlags::from_env)
    }
    pub fn from_env() -> Self { debug_env::reset_all() }
    pub fn reset(&mut self) { *self = Self::from_env(); }
}
pub fn debug_flags() -> &'static DebugFlags { DebugFlags::get() }
// Env reset logic is inlined here so this file stays self-contained; the
// debug.cpp port carries the same code as its own translation unit.
pub mod debug_env {
    use super::*;
    fn env_set(name: &str) -> bool { std::env::var_os(name).is_some() }
    fn env_atoi(name: &str) -> Option<bool> {
        std::env::var(name).ok().map(|s| s.trim().parse::<i32>().unwrap_or(0) != 0)
    }
    pub fn reset_cpu() -> CpuFlags {
        // Only AVX2 is env-gated upstream; sse42 keeps its default true.
        CpuFlags { avx2: !env_set("CYCLES_CPU_NO_AVX2"), ..CpuFlags::default() }
    }
    pub fn reset_cuda() -> CudaFlags {
        CudaFlags {
            adaptive_compile: env_set("CYCLES_CUDA_ADAPTIVE_COMPILE"),
            use_local_atomic_sort: env_atoi("CYCLES_CUDA_LOCAL_ATOMIC_SORT").unwrap_or(true),
        }
    }
    pub fn reset_hip() -> HipFlags {
        HipFlags { adaptive_compile: env_set("CYCLES_HIP_ADAPTIVE_COMPILE") }
    }
    pub fn reset_metal() -> MetalFlags {
        let d = MetalFlags::default();
        MetalFlags {
            adaptive_compile: env_set("CYCLES_METAL_ADAPTIVE_COMPILE"),
            use_local_atomic_sort: env_atoi("CYCLES_METAL_LOCAL_ATOMIC_SORT")
                .unwrap_or(d.use_local_atomic_sort),
            use_nanovdb: env_atoi("CYCLES_METAL_NANOVDB").unwrap_or(d.use_nanovdb),
            use_async_pso_creation: env_atoi("CYCLES_METAL_ASYNC_PSO_CREATION")
                .unwrap_or(d.use_async_pso_creation),
            use_metalrt_pcmi: env_atoi("CYCLES_METALRT_PCMI").unwrap_or(d.use_metalrt_pcmi),
            use_residency_sets_if_available: env_atoi("CYCLES_METAL_RESIDENCY_SETS")
                .unwrap_or(d.use_residency_sets_if_available),
        }
    }
    pub fn reset_all() -> DebugFlags {
        // Note: upstream DebugFlags::reset() does not reset hip.
        DebugFlags { cpu: reset_cpu(), cuda: reset_cuda(), optix: OptixFlags::default(),
                     hip: reset_hip(), metal: reset_metal(),
                     texture_cache: TextureCacheFlags::default() }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let d = DebugFlags::default();
        assert!(d.cpu.has_avx2());
        assert_eq!(d.texture_cache.min_tile_size, 64);
        assert!(d.metal.use_nanovdb);
        assert!(!d.cuda.adaptive_compile);
    }
}
