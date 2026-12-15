//! Rust model of upstream `extern/CMakeLists.txt` (Blender, GPL-2.0-or-later).
//!
//! The original is build-system logic: it selects which vendored
//! subdirectories enter the build, in what flag regime, based on `WITH_*`
//! options. This module reproduces that decision logic as data.

pub const ORIGINAL_PATH: &str = "extern/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written";

/// Built under strict flags, before flags relax; `ufbx` joins if FBX IO on.
pub const STRICT_FLAG_DIRS: &[&str] = &["curve_fit_nd", "fast_float", "json", "toml11"];
/// Always built, after strict flags are removed.
pub const ALWAYS_DIRS: &[&str] = &["rangetree", "wcwidth", "xxhash", "md4c"];

/// The `WITH_*` switches this file consults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_io_fbx: bool,
    pub with_bullet: bool,
    pub with_system_bullet: bool,
    pub with_binreloc: bool,
    pub with_cycles: bool,
    pub with_opensubdiv: bool,
    pub with_cycles_device_cuda: bool,
    pub with_cycles_device_optix: bool,
    pub with_cuda_dynload: bool,
    pub with_cycles_device_hip: bool,
    pub with_hip_dynload: bool,
    pub with_ghost_x11: bool,
    pub with_ghost_xdnd: bool,
    pub with_libmv: bool,
    pub with_gtests: bool,
    pub with_system_gflags: bool,
    pub with_audaspace: bool,
    pub with_system_audaspace: bool,
    pub with_quadriflow: bool,
    pub with_mod_fluid: bool,
    pub with_vulkan_backend: bool,
    pub with_tracy: bool,
    pub with_compiler_asan: bool,
    pub with_compiler_asan_extern: bool,
    pub msvc: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subdir {
    pub name: &'static str,
    pub strict_flags: bool,
}

/// Ordered subdirectory selection, mirroring the original top-to-bottom.
pub fn selected_subdirs(o: &BuildOptions) -> Vec<Subdir> {
    let mut out: Vec<Subdir> = STRICT_FLAG_DIRS
        .iter()
        .map(|&name| Subdir { name, strict_flags: true })
        .collect();
    if o.with_io_fbx {
        out.push(Subdir { name: "ufbx", strict_flags: true });
    }
    let mut push = |name: &'static str| out.push(Subdir { name, strict_flags: false });
    for &name in ALWAYS_DIRS {
        push(name);
    }
    if o.with_bullet && !o.with_system_bullet {
        push("bullet2");
    }
    if o.with_binreloc {
        push("binreloc");
    }
    if o.with_cycles || o.with_opensubdiv {
        if (o.with_cycles_device_cuda || o.with_cycles_device_optix) && o.with_cuda_dynload {
            push("cuew");
        }
        if o.with_cycles_device_hip && o.with_hip_dynload {
            push("hipew");
        }
    }
    if o.with_ghost_x11 && o.with_ghost_xdnd {
        push("xdnd");
    }
    if o.with_libmv || o.with_gtests {
        if !o.with_system_gflags {
            push("gflags");
        }
        push("glog");
    }
    if o.with_gtests {
        push("gtest");
        push("gmock");
    }
    if o.with_audaspace && !o.with_system_audaspace {
        push("audaspace");
    }
    if o.with_quadriflow {
        push("quadriflow");
    }
    if o.with_mod_fluid {
        push("mantaflow");
    }
    if o.with_vulkan_backend {
        push("vulkan_memory_allocator");
        push("volk");
    }
    if o.with_tracy {
        push("tracy_profiler");
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompilerId {
    Gnu,
    Clang,
    Other,
}

/// Warning flags stripped for vendored code we do not maintain.
pub fn removed_warning_flags(compiler: CompilerId) -> &'static [&'static str] {
    match compiler {
        CompilerId::Gnu => &["-Wextra", "-Wmisleading-indentation"],
        CompilerId::Clang => &[
            "-Weverything",
            "-Wextra",
            "-Wnull-pointer-subtraction",
            "-Wcast-function-type-mismatch",
            "-Wignored-qualifiers",
        ],
        CompilerId::Other => &[],
    }
}

/// ASAN disabled for extern via `-fno-sanitize=all` on Debug/RelWithDebInfo
/// C/C++ flags. MSVC exempt: no such flag, would fail to link (ODR).
pub fn disable_asan_for_extern(o: &BuildOptions) -> bool {
    o.with_compiler_asan && !o.with_compiler_asan_extern && !o.msvc
}

/// Config variable set before descending into a subdir with its own
/// Blender config fragment.
pub fn subdir_config_var(name: &str) -> Option<(&'static str, &'static str)> {
    match name {
        "audaspace" => Some(("AUDASPACE_CMAKE_CFG", "audaspace/blender_config.cmake")),
        "quadriflow" => Some(("QUADRIFLOW_CMAKE_CFG", "quadriflow/blender_config.cmake")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_build_only_unconditional_dirs() {
        let dirs = selected_subdirs(&BuildOptions::default());
        let names: Vec<_> = dirs.iter().map(|d| d.name).collect();
        assert_eq!(
            names,
            ["curve_fit_nd", "fast_float", "json", "toml11", "rangetree", "wcwidth", "xxhash", "md4c"]
        );
        assert!(dirs[..4].iter().all(|d| d.strict_flags));
        assert!(dirs[4..].iter().all(|d| !d.strict_flags));
    }

    #[test]
    fn system_variants_suppress_vendored_copies() {
        let o = BuildOptions {
            with_bullet: true,
            with_system_bullet: true,
            with_audaspace: true,
            with_system_audaspace: true,
            with_libmv: true,
            with_system_gflags: true,
            ..Default::default()
        };
        let names: Vec<_> = selected_subdirs(&o).iter().map(|d| d.name).collect();
        assert!(!names.contains(&"bullet2") && !names.contains(&"audaspace"));
        assert!(!names.contains(&"gflags") && names.contains(&"glog"));
    }

    #[test]
    fn gpu_dynload_helpers_need_cycles_or_opensubdiv() {
        let mut o = BuildOptions {
            with_cycles_device_cuda: true,
            with_cuda_dynload: true,
            with_cycles_device_hip: true,
            with_hip_dynload: true,
            ..Default::default()
        };
        let names: Vec<_> = selected_subdirs(&o).iter().map(|d| d.name).collect();
        assert!(!names.contains(&"cuew") && !names.contains(&"hipew"));
        o.with_opensubdiv = true;
        let names: Vec<_> = selected_subdirs(&o).iter().map(|d| d.name).collect();
        assert!(names.contains(&"cuew") && names.contains(&"hipew"));
    }

    #[test]
    fn asan_exemption_excludes_msvc() {
        let mut o = BuildOptions { with_compiler_asan: true, ..Default::default() };
        assert!(disable_asan_for_extern(&o));
        o.msvc = true;
        assert!(!disable_asan_for_extern(&o));
        o.msvc = false;
        o.with_compiler_asan_extern = true;
        assert!(!disable_asan_for_extern(&o));
    }
}
