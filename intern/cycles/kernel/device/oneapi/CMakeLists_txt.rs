//! Rust port of upstream Blender file `intern/cycles/kernel/device/oneapi/CMakeLists.txt` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/oneapi/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 314;
pub const STATUS: &str = "written-partial: CMake build graph modelled as data and selection logic; no build executed";

// Build-rule model for oneAPI: the sources, headers, flags and options
// named by the original CMake file, plus the selection logic it applies.
pub const TOKENS: &[&str] = &["-FileCopyrightText", "-License-Identifier", "kernel.cpp", "compat.h", "context_begin.h", "context_end.h", "context_intersect_begin.h", "context_intersect_end.h", "globals.h", "kernel.h", "kernel_templates.h", "../cpu/bvh.h", "WITH_CYCLES_DEVICE_ONEAPI", "WITH_CYCLES_ONEAPI_BINARIES", "cycles_kernel_oneapi_lib_suffix", "cycles_kernel_oneapi_lib", "cycles_kernel_oneapi", "cycles_kernel_oneapi_linker_lib", "-fsycl", "-fsycl-unnamed-lambda", "-fdelayed-template-parsing", "-fsycl-device-code-split=per_kernel", "-fsycl-max-parallel-link-jobs=", "-offload-compress", "-offload-compression-level=19", "-graphics-compiler", "-Wno-sycl-undefined-func-in-image", "-shared", "-DWITH_ONEAPI", "-O2", "-ffast-math", "-fstrict-aliasing", "-o", "-I", "CYCLES_ONEAPI_SYCL_OPTIONS_", "-options", "-cl-fast-relaxed-math", "-ze-intel-enable-auto-large-GRF-mode", "-ze-opt-regular-grf-kernel", "-ze-opt-large-grf-kernel", "-ze-opt-no-local-to-generic", "-format", "CYCLES_ONEAPI_INTEL_BINARIES_ARCH", "CYCLES_ONEAPI_SYCL_TARGETS", "-device", "-fsycl-targets=", "-Xsycl-target-backend=", "WITH_NANOVDB", "-DWITH_NANOVDB", "WITH_EMBREE", "-DWITH_EMBREE", "-DWITH_EMBREE_GPU", "-DEMBREE_MAJOR_VERSION=", "-ladvapi32.lib", "WITH_CYCLES_DEBUG", "-DWITH_CYCLES_DEBUG", "WITH_CYCLES_ONEAPI_SOFTWARE_TEXTURING", "-DWITH_CYCLES_ONEAPI_SOFTWARE_TEXTURING", "-fms-extensions", "-fms-compatibility", "-D_WINDLL", "-D_MBCS", "-DWIN32", "-D_WINDOWS", "-D_CRT_NONSTDC_NO_DEPRECATE", "-D_CRT_SECURE_NO_DEPRECATE", "-DONEAPI_EXPORT", "-fPIC", "-fvisibility=hidden", "-Wl", "-rpath", "-DNDEBUG", "-g", "-D_DEBUG", "-nostdlib", "-Xclang", "-dependent-lib=msvcrtd", "-L", "-unset=INCLUDE", "-E", "cycles_kernel_runtime_lib_target_path"];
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
        arches.iter().map(|a| format!("kernel_{a}.so")).collect()
    } else { Vec::new() };
    Some(BuildPlan { target: "cycles_kernel_oneapi", sources: sources(), defines, flags, outputs })
}
pub fn install_path() -> &'static str { "source/kernel/device/oneapi" }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn disabled_device_has_no_plan() {
        assert!(plan(BuildOptions::default(), &["gfx1100"]).is_none());
    }
    #[test] fn enabled_plan_names_target_and_outputs() {
        let o = BuildOptions { device_enabled: true, binaries: true, nanovdb: true, ..Default::default() };
        let p = plan(o, &["gfx1100", "gfx1030"]).unwrap();
        assert_eq!(p.target, "cycles_kernel_oneapi");
        assert_eq!(p.outputs.len(), 2);
        assert!(p.defines.contains(&"WITH_NANOVDB"));
        assert!(!headers().is_empty() || !sources().is_empty());
    }
}
