//! Rust port of upstream Blender file `intern/cycles/kernel/device/hip/kernel.cpp` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/hip/kernel.cpp";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";

/// HIP kernel translation unit: under __HIP_DEVICE_COMPILE__ it pulls
/// in compat/config/globals, the GPU image code and the GPU kernels.
pub const INCLUDES: &[&str] = &[
    "kernel/device/hip/compat.h", "kernel/device/hip/config.h",
    "kernel/device/hip/globals.h", "kernel/device/gpu/image.h",
    "kernel/device/gpu/kernel.h",
];
pub fn translation_unit_active(hip_device_compile: bool) -> bool { hip_device_compile }
pub fn include_order() -> Vec<&'static str> { INCLUDES.to_vec() }
/// Fatbin symbol prefix for kernels in this unit.
pub fn kernel_symbol(name: &str) -> String { format!("kernel_gpu_{name}") }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tu() {
        assert!(translation_unit_active(true));
        assert!(!translation_unit_active(false));
        assert_eq!(include_order().len(), 5);
        assert_eq!(kernel_symbol("integrator_reset"), "kernel_gpu_integrator_reset");
    }
}
