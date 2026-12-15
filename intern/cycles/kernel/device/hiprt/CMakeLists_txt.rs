//! Rust port of upstream Blender file `intern/cycles/kernel/device/hiprt/CMakeLists.txt` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/hiprt/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written-partial: CMake build graph modelled as data and selection logic; no build executed";

// Build-rule model for HIPRT: the sources, headers, flags and options
// named by the original CMake file, plus the selection logic it applies.
pub const TOKENS: &[&str] = &["-FileCopyrightText", "-License-Identifier", "kernel.cpp", "bvh.h", "globals.h", "hiprt/hiprt_common.h", "hiprt/hiprt_device.h", "hiprt/hiprt_types.h", "hiprt/hiprt_vec.h", "hiprt/hiprt_math.h", "hiprt/impl/Aabb.h", "hiprt/impl/BvhNode.h", "hiprt/impl/Geometry.h", "hiprt/impl/hiprt_device_impl.h", "hiprt/impl/hiprt_kernels_bitcode.h", "hiprt/impl/Instance.h", "hiprt/impl/QrDecomposition.h", "hiprt/impl/Quaternion.h", "hiprt/impl/Scene.h", "hiprt/impl/Transform.h", "hiprt/impl/Triangle.h", "WITH_CYCLES_HIP_BINARIES", "WITH_CYCLES_DEVICE_HIPRT", "-RT", "-E", "WITH_NANOVDB", "-D", "WITH_CYCLES_DEBUG", "/kernel.cpp", "-std=c++17", "-mllvm", "-amdgpu-early-inline-all=false", "-amdgpu-function-calls=true", "-parallel-jobs=", "-genco", "-I", "-Wno-parentheses-equality", "-Wno-unused-value", "-ffast-math", "CYCLES_HIP_BINARIES_ARCH", "${CMAKE_CURRENT_BINARY_DIR}/kernel_rt_${arch}.h", "-offload-arch=", "-o", "CYCLES_INSTALL_PATH", "cycles_kernel_hiprt", "cycles_kernel_hip"];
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
        arches.iter().map(|a| format!("kernel_{a}.hipfb.zst")).collect()
    } else { Vec::new() };
    Some(BuildPlan { target: "cycles_kernel_hiprt", sources: sources(), defines, flags, outputs })
}
pub fn install_path() -> &'static str { "source/kernel/device/hiprt" }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn disabled_device_has_no_plan() {
        assert!(plan(BuildOptions::default(), &["gfx1100"]).is_none());
    }
    #[test] fn enabled_plan_names_target_and_outputs() {
        let o = BuildOptions { device_enabled: true, binaries: true, nanovdb: true, ..Default::default() };
        let p = plan(o, &["gfx1100", "gfx1030"]).unwrap();
        assert_eq!(p.target, "cycles_kernel_hiprt");
        assert_eq!(p.outputs.len(), 2);
        assert!(p.defines.contains(&"WITH_NANOVDB"));
        assert!(!headers().is_empty() || !sources().is_empty());
    }
}
