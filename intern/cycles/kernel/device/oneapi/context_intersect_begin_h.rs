//! Rust port of upstream Blender file `intern/cycles/kernel/device/oneapi/context_intersect_begin.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/oneapi/context_intersect_begin.h";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

/// With Embree GPU ray tracing, intersect kernels become SYCL
/// parallel_for launches named oneapi_kernel_<name> with a named
/// kernel class ccl_gpu_kernel_<name>; kg carries params + handler.
pub fn kernel_class_name(name: &str) -> String { format!("ccl_gpu_kernel_{name}") }
pub fn launcher_name(name: &str) -> String { format!("oneapi_kernel_{name}") }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NdRange { pub global: usize, pub local: usize }
impl NdRange {
    pub fn new(global: usize, local: usize) -> Self { Self { global, local } }
    pub fn groups(&self) -> usize { self.global.div_ceil(self.local.max(1)) }
    pub fn padded_global(&self) -> usize { self.groups() * self.local }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct KernelGlobalsGpu { pub has_params: bool, pub embree_features: u32 }
pub fn signature_active(with_embree_gpu: bool) -> bool { with_embree_gpu }
pub fn kg_is_null(with_embree_gpu: bool) -> bool { !with_embree_gpu }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn intersect_signature() {
        assert_eq!(kernel_class_name("integrator_intersect_closest"),
                   "ccl_gpu_kernel_integrator_intersect_closest");
        assert_eq!(launcher_name("integrator_intersect_closest"),
                   "oneapi_kernel_integrator_intersect_closest");
        assert_eq!(NdRange::new(1000, 256).padded_global(), 1024);
        assert!(kg_is_null(false) && !kg_is_null(true));
    }
}
