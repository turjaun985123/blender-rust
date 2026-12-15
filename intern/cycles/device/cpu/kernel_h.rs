//! Rust port of `intern/cycles/device/cpu/kernel.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cpu/kernel.h";
pub const ORIGINAL_LINES: u32 = 137;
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

/// Signature family of a CPU kernel entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelSignature {
    IntegratorInit,
    IntegratorShade,
    ShaderEval,
    AdaptiveCheck,
    FilterX,
    FilterY,
    VolumeGuidingFilterX,
    CryptomattePostprocess,
    FilmConvert,
    FilmConvertHalfRgba,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CpuKernelEntry {
    pub name: String,
    pub signature: KernelSignature,
}

/// The CPU kernel table declaration: every entry exists in default
/// and AVX2 variants behind the microarchitecture wrapper.
#[derive(Clone, Debug, PartialEq)]
pub struct CpuKernels {
    pub entries: Vec<CpuKernelEntry>,
}

impl CpuKernels {
    pub fn declared() -> Self {
        let mut entries = Vec::new();
        let mut push = |name: &str, signature: KernelSignature| {
            entries.push(CpuKernelEntry { name: name.to_string(), signature });
        };
        push("integrator_init_from_camera", KernelSignature::IntegratorInit);
        push("integrator_init_from_bake", KernelSignature::IntegratorInit);
        push("integrator_megakernel", KernelSignature::IntegratorShade);
        for name in [
            "shader_eval_displace",
            "shader_eval_background",
            "shader_eval_curve_shadow_transparency",
            "shader_eval_volume_density",
        ] {
            push(name, KernelSignature::ShaderEval);
        }
        push("adaptive_sampling_convergence_check", KernelSignature::AdaptiveCheck);
        push("adaptive_sampling_filter_x", KernelSignature::FilterX);
        push("adaptive_sampling_filter_y", KernelSignature::FilterY);
        push("volume_guiding_filter_x", KernelSignature::VolumeGuidingFilterX);
        push("volume_guiding_filter_y", KernelSignature::FilterY);
        push("cryptomatte_postprocess", KernelSignature::CryptomattePostprocess);
        for pass in FILM_CONVERT_PASSES {
            push(&format!("film_convert_{pass}"), KernelSignature::FilmConvert);
            push(&format!("film_convert_half_rgba_{pass}"), KernelSignature::FilmConvertHalfRgba);
        }
        Self { entries }
    }
    pub fn get(&self, name: &str) -> Option<&CpuKernelEntry> {
        self.entries.iter().find(|e| e.name == name)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_shape() {
        let kernels = CpuKernels::declared();
        assert_eq!(kernels.len(), CORE_KERNELS.len() + FILM_CONVERT_PASSES.len() * 2);
        assert_eq!(
            kernels.get("film_convert_half_rgba_combined").unwrap().signature,
            KernelSignature::FilmConvertHalfRgba
        );
        assert!(kernels.get("nope").is_none());
    }
}
