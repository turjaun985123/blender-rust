//! Rust port of upstream Blender file `intern/cycles/kernel/device/cpu/kernel_arch.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cpu/kernel_arch.h";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";

/// Per-architecture kernel declarations. The header is included once
/// per KERNEL_ARCH (cpu, cpu_avx2); names join as kernel_<arch>_<name>.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch { Cpu, CpuAvx2 }
impl Arch {
    pub fn name(self) -> &'static str { match self { Self::Cpu => "cpu", Self::CpuAvx2 => "cpu_avx2" } }
    pub fn full_name(self, kernel: &str) -> String { format!("kernel_{}_{}", self.name(), kernel) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelKind { IntegratorInit, IntegratorShade, FilmConvert, ShaderEval, Utility }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KernelDecl { pub name: &'static str, pub kind: KernelKind, pub returns_bool: bool }
pub const INTEGRATOR_INIT: &[&str] = &["integrator_init_from_camera", "integrator_init_from_bake"];
pub const INTEGRATOR_SHADE: &[&str] = &["integrator_megakernel"];
pub const FILM_CONVERT_VARIANTS: &[&str] = &["name", "depth", "mist", "sample_count", "volume_majorant", "float", "light_path", "rgbe", "float3", "motion", "cryptomatte", "shadow_catcher", "shadow_catcher_matte_with_shadow", "combined", "float4"];
pub const SHADER_AND_UTILITY: &[&str] = &["shader_eval_background", "shader_eval_displace", "shader_eval_curve_shadow_transparency", "shader_eval_volume_density", "adaptive_sampling_convergence_check", "adaptive_sampling_filter_x", "adaptive_sampling_filter_y", "cryptomatte_postprocess", "volume_guiding_filter_x", "volume_guiding_filter_y"];
pub fn declarations() -> Vec<KernelDecl> {
    let mut out = Vec::new();
    for n in INTEGRATOR_INIT { out.push(KernelDecl { name: n, kind: KernelKind::IntegratorInit, returns_bool: true }); }
    for n in INTEGRATOR_SHADE { out.push(KernelDecl { name: n, kind: KernelKind::IntegratorShade, returns_bool: false }); }
    out
}
/// Film convert declares both the float and half-rgba entry per variant.
pub fn film_convert_names(arch: Arch) -> Vec<String> {
    FILM_CONVERT_VARIANTS.iter().flat_map(|v| [
        arch.full_name(&format!("film_convert_{v}")),
        arch.full_name(&format!("film_convert_half_rgba_{v}")),
    ]).collect()
}
pub fn all_symbols(arch: Arch) -> Vec<String> {
    let mut out: Vec<String> = declarations().iter().map(|d| arch.full_name(d.name)).collect();
    out.extend(film_convert_names(arch));
    out.extend(SHADER_AND_UTILITY.iter().map(|n| arch.full_name(n)));
    out
}
pub fn is_declared(arch: Arch, symbol: &str) -> bool { all_symbols(arch).iter().any(|s| s == symbol) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn naming() {
        assert_eq!(Arch::CpuAvx2.full_name("integrator_megakernel"),
                   "kernel_cpu_avx2_integrator_megakernel");
        assert!(is_declared(Arch::Cpu, "kernel_cpu_film_convert_half_rgba_combined"));
        assert!(declarations()[0].returns_bool);
        assert_eq!(film_convert_names(Arch::Cpu).len(), FILM_CONVERT_VARIANTS.len() * 2);
    }
}
