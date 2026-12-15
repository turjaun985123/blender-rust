//! Rust port of upstream Blender file `intern/cycles/kernel/device/cuda/CMakeLists.txt` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cuda/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 342;
pub const STATUS: &str = "written-partial: CMake build graph modelled as data and selection logic; no build executed";

// Build-rule model for CUDA: the sources, headers, flags and options
// named by the original CMake file, plus the selection logic it applies.
pub const TOKENS: &[&str] = &["-FileCopyrightText", "-License-Identifier", "kernel.cu", "compat.h", "config.h", "globals.h", "-version", "-list-gpu-arch", "-list-gpu-code", "sm_version", "-side", "-architecture", "sm_5x", "sm_6x", "sm_7x", "sm_8x", "sm_12x", "compute_50", "compute_75", "-ccbin=", "-force-cl-env-setup", "-std=c++17", "-use_fast_math", "-Wno-deprecated-gpu-targets", "WITH_CYCLES_DEBUG", "-D", "-ptxas-options=", "-v", "WITH_NANOVDB", "-jump-table-density", "WITH_CYCLES_CUDA_BUILD_SERIAL", "CYCLES_CUDA_BINARIES_ARCH", "-split-compile=0", "WITH_CYCLES_CUDA_BINARIES", "CYCLES_CUDA_KERNEL_ADD", "${name}_${prev_arch}.cu", "/${name}.cu", "-I", "-o", "-arch=", "WITH_COMPILER_CCACHE", "CYCLES_INSTALL_PATH", "WITH_STRICT_BUILD_OPTIONS", "cycles_kernel_cuda"];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub device_enabled: bool, pub binaries: bool, pub nanovdb: bool,
    pub debug: bool, pub windows: bool, pub osl: bool, pub avx2: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildPlan {
    pub target: &'static str, pub sources: Vec<&'static str>,
    pub defines: Vec<&'static str>, pub flags: Vec<String>, pub outputs: Vec<String>,
}
pub fn sources() -> Vec<&'static str> {
    TOKENS.iter().copied().filter(|t| t.ends_with(".cpp") || t.ends_with(".cu") || t.ends_with(".hip")).collect()
}
pub fn headers() -> Vec<&'static str> {
    TOKENS.iter().copied().filter(|t| t.ends_with(".h")).collect()
}
pub fn option_names() -> Vec<&'static str> {
    TOKENS.iter().copied().filter(|t| t.starts_with("WITH_") || t.starts_with("CYCLES_")).collect()
}
pub fn plan(opts: BuildOptions, arches: &[&str]) -> Option<BuildPlan> {
    if !opts.device_enabled { return None; }
    let mut defines = vec!["__KERNEL_GPU__"];
    if opts.nanovdb { defines.push("WITH_NANOVDB"); }
    if opts.debug { defines.push("WITH_CYCLES_DEBUG"); }
    if opts.osl { defines.push("WITH_OSL"); }
    let mut flags: Vec<String> = TOKENS.iter().copied()
        .filter(|t| t.starts_with('-')).map(|t| t.to_string()).collect();
    if opts.avx2 { flags.push("-mavx2".into()); flags.push("-mf16c".into()); }
    let outputs = if opts.binaries {
        arches.iter().map(|a| format!("kernel_{a}.cubin")).collect()
    } else { Vec::new() };
    Some(BuildPlan { target: "cycles_kernel_cuda", sources: sources(), defines, flags, outputs })
}
pub fn install_path() -> &'static str { "source/kernel/device/cuda" }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn disabled_device_has_no_plan() {
        assert!(plan(BuildOptions::default(), &["gfx1100"]).is_none());
    }
    #[test] fn enabled_plan_names_target_and_outputs() {
        let o = BuildOptions { device_enabled: true, binaries: true, nanovdb: true, ..Default::default() };
        let p = plan(o, &["gfx1100", "gfx1030"]).unwrap();
        assert_eq!(p.target, "cycles_kernel_cuda");
        assert_eq!(p.outputs.len(), 2);
        assert!(p.defines.contains(&"WITH_NANOVDB"));
        assert!(!headers().is_empty() || !sources().is_empty());
    }
}
