//! Rust port of `intern/cycles/device/cpu/kernel.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cpu/kernel.cpp";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

/// Film-convert pass names, each registered in float and half-RGBA
/// variants.
pub const FILM_CONVERT_PASSES: &[&str] = &[
    "depth", "mist", "volume_majorant", "sample_count", "float", "light_path", "rgbe",
    "float3", "motion", "cryptomatte", "shadow_catcher", "shadow_catcher_matte_with_shadow",
    "combined", "float4",
];

/// Non-film-convert kernel names in registration order.
pub const CORE_KERNELS: &[&str] = &[
    "integrator_init_from_camera",
    "integrator_init_from_bake",
    "integrator_megakernel",
    "shader_eval_displace",
    "shader_eval_background",
    "shader_eval_curve_shadow_transparency",
    "shader_eval_volume_density",
    "adaptive_sampling_convergence_check",
    "adaptive_sampling_filter_x",
    "adaptive_sampling_filter_y",
    "volume_guiding_filter_x",
    "volume_guiding_filter_y",
    "cryptomatte_postprocess",
];

/// One registered kernel: default and AVX2 symbol names.
#[derive(Clone, Debug, PartialEq)]
pub struct RegisteredKernel {
    pub name: String,
    pub default_symbol: String,
    pub avx2_symbol: String,
}

fn register(name: &str) -> RegisteredKernel {
    RegisteredKernel {
        name: name.to_string(),
        default_symbol: format!("kernel_cpu_{name}"),
        avx2_symbol: format!("kernel_cpu_avx2_{name}"),
    }
}

/// Constructor registration: core kernels, then each film-convert
/// pass in float and half-RGBA form.
#[derive(Clone, Debug, PartialEq)]
pub struct CpuKernels {
    pub kernels: Vec<RegisteredKernel>,
}

impl CpuKernels {
    pub fn new() -> Self {
        let mut kernels: Vec<RegisteredKernel> = CORE_KERNELS.iter().map(|n| register(n)).collect();
        for pass in FILM_CONVERT_PASSES {
            kernels.push(register(&format!("film_convert_{pass}")));
            kernels.push(register(&format!("film_convert_half_rgba_{pass}")));
        }
        Self { kernels }
    }
    pub fn get(&self, name: &str) -> Option<&RegisteredKernel> {
        self.kernels.iter().find(|k| k.name == name)
    }
}

impl Default for CpuKernels {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_symbols() {
        let kernels = CpuKernels::new();
        assert_eq!(kernels.kernels.len(), 13 + 28);
        let entry = kernels.get("integrator_megakernel").unwrap();
        assert_eq!(entry.default_symbol, "kernel_cpu_integrator_megakernel");
        assert_eq!(entry.avx2_symbol, "kernel_cpu_avx2_integrator_megakernel");
        assert!(kernels.get("film_convert_half_rgba_depth").is_some());
    }
}
