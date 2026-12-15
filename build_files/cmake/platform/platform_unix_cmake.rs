//! Linux/Unix dependency discovery, linker choice, Wayland/X11 and static-lib policy.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/platform/platform_unix.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1170;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: find_package/pkg-config/compiler probes recorded as actions";


/// A recorded build-system action (execution is the caller's job).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    FindPackage { name: &'static str, required: bool },
    Include { path: &'static str },
    SetVariable { name: String, value: String },
    Message { level: &'static str, text: String },
    RunCommand { argv: Vec<String> },
    CreateTarget { name: String, kind: &'static str },
}
/// One function/macro declared by the original file.
#[derive(Clone, Copy, Debug)]
pub struct DeclaredCallable {
    pub kind: &'static str, // "function" or "macro"
    pub name: &'static str,
    pub args: &'static str,
}
pub const CALLABLES: &[DeclaredCallable] = &[
    DeclaredCallable { kind: "macro", name: "find_package_wrapper", args: "" },
    DeclaredCallable { kind: "function", name: "check_freetype_for_brotli", args: "" },
    DeclaredCallable { kind: "function", name: "configure_atomic_lib_if_needed", args: "" },
];
pub const FIND_PACKAGES: &[&str] = &[
    "PkgConfig",
    "Harfbuzz",
    "Fribidi",
    "PythonLibs",
    "PythonLibsUnix",
    "FFmpeg",
    "OpenVDB",
    "Embree",
    "OpenSubdiv",
    "XR_OpenXR_SDK",
    "manifold",
    "Threads",
    "X11",
];
pub const INCLUDES: &[&str] = &[
    "${CMAKE_CURRENT_LIST_DIR}/platform_old_libs_update.cmake",
    "CheckSymbolExists",
    "CheckCXXSourceCompiles",
];
pub const SET_VARIABLES: &[&str] = &[
    "LIBDIR_GLIBC228_ABI",
    "LIBDIR",
    "WITH_LIBC_MALLOC_HOOK_WORKAROUND",
    "WITH_LIBS_PRECOMPILED",
    "WITH_STATIC_LIBS_INIT",
    "CMAKE_PREFIX_PATH",
    "WITH_STATIC_LIBS",
    "OPENEXR_ROOT_DIR",
    "CLANG_ROOT_DIR",
    "MaterialX_DIR",
    "fmt_ROOT",
    "OSL_ROOT",
    "OpenImageIO_ROOT",
    "OpenColorIO_ROOT",
    "OpenEXR_ROOT",
    "Imath_ROOT",
    "openjph_ROOT",
    "absl_ROOT",
    "Ceres_ROOT",
    "Eigen3_ROOT",
    "meshoptimizer_ROOT",
    "draco_ROOT",
    "Ktx_ROOT",
    "VULKAN_ROOT_DIR",
    "SHADERC_ROOT_DIR",
    "CMAKE_REQUIRED_INCLUDES",
    "HAVE_BROTLI_INC",
    "BROTLI_LIBRARIES",
    "FFMPEG_ROOT_DIR",
    "FFMPEG_FIND_COMPONENTS",
    "NDOF_INCLUDE_DIRS",
    "NDOF_LIBRARIES",
    "CYCLES_OSL",
    "CYCLES_LEVEL_ZERO",
    "LEVEL_ZERO_ROOT_DIR",
    "CYCLES_SYCL",
    "SYCL_ROOT_DIR",
    "OPENVDB_DEFINITIONS",
    "WEBP_ROOT_DIR",
    "LLVM_STATIC",
    "OPENSUBDIV_LIBPATH",
    "MANIFOLD_FOUND",
    "WITH_CYCLES_PATH_GUIDING",
    "JOLT_FOUND",
    "OPENTIMELINEIO_FOUND",
    "PTHREADS_LIBRARIES",
    "BINRELOC_INCLUDE_DIRS",
    "WITH_BINRELOC",
    "DRACO_FOUND",
    "MESHOPTIMIZER_FOUND",
    "KTX_FOUND",
    "AUDASPACE_FOUND",
    "_use_system_wayland",
    "_wayland_protocols_reference_file",
    "wayland",
    "WAYLAND_SCANNER",
    "_IS_LINKER_DEFAULT",
    "PLATFORM_CFLAGS",
    "GCC_EXTRA_FLAGS_RELEASE",
    "CMAKE_C_FLAGS_RELEASE",
    "CMAKE_C_FLAGS_RELWITHDEBINFO",
    "CMAKE_CXX_FLAGS_RELEASE",
    "WITH_LINKER_MOLD",
    "_mold_args",
    "LD_VERSION",
    "WITH_LINKER_LLD",
    "CMAKE_AR",
    "CMAKE_LINKER",
    "PLATFORM_SYMBOLS_MAP",
    "PLATFORM_LINKFLAGS_SYMBOL_HIDING",
    "CMAKE_C_COMPILER_LAUNCHER",
    "CMAKE_CXX_COMPILER_LAUNCHER",
    "WITH_COMPILER_CCACHE",
    "_source",
    "CMAKE_REQUIRED_LIBRARIES",
    "PLATFORM_LINKFLAGS",
    "CMAKE_SKIP_INSTALL_RPATH",
    "CMAKE_SKIP_BUILD_RPATH",
    "PLATFORM_ENV_BUILD",
    "PLATFORM_ENV_INSTALL",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

#[derive(Clone, Copy, Debug, Default)]
pub struct UnixFacts {
    pub with_libs_precompiled: bool,
    pub with_static_libs: bool,
    pub with_ghost_wayland: bool,
    pub with_ghost_x11: bool,
    pub linker_mold_available: bool,
    pub system_wayland: bool,
}
/// Precompiled-libs directory name for an architecture/glibc ABI.
pub fn libdir_name(arch: &str, glibc228_abi: bool) -> String {
    if glibc228_abi {
        format!("linux_{}_glibc_228", arch)
    } else {
        format!("linux_{}", arch)
    }
}
/// Large-file compile definitions always added on Unix.
pub const PLATFORM_DEFINITIONS: &[&str] =
    &["_LARGEFILE_SOURCE", "_FILE_OFFSET_BITS=64", "_LARGEFILE64_SOURCE"];
/// Linker selection: mold when requested and available, else default.
pub fn linker_choice(with_linker_mold: bool, mold_available: bool) -> &'static str {
    if with_linker_mold && mold_available { "mold" } else { "default" }
}
/// Static-library suffix preference under WITH_STATIC_LIBS.
pub fn find_library_suffixes(with_static_libs: bool) -> &'static [&'static str] {
    if with_static_libs { &[".a", ".so"] } else { &[".so", ".a"] }
}
/// Wayland protocol/codegen need: only with the Wayland GHOST backend,
/// and system wayland only when not using precompiled libs.
pub fn use_system_wayland(f: &UnixFacts) -> bool {
    f.with_ghost_wayland && !f.with_libs_precompiled && f.system_wayland
}
/// Root variables pointed into LIBDIR for precompiled dependencies.
pub const LIBDIR_ROOT_VARS: &[&str] = &[
    "OPENEXR_ROOT_DIR", "CLANG_ROOT_DIR", "MaterialX_DIR", "fmt_ROOT",
    "OpenImageIO_ROOT", "OpenColorIO_ROOT", "OpenEXR_ROOT", "Imath_ROOT",
    "openjph_ROOT", "absl_ROOT", "Ceres_ROOT", "Eigen3_ROOT",
    "meshoptimizer_ROOT", "draco_ROOT", "Ktx_ROOT", "VULKAN_ROOT_DIR",
    "SHADERC_ROOT_DIR", "FFMPEG_ROOT_DIR", "OSL_ROOT", "SYCL_ROOT_DIR",
];
/// Brotli is linked only when FreeType was built with it.
pub fn brotli_libraries(have_brotli_inc: bool) -> Vec<&'static str> {
    if have_brotli_inc { vec!["brotlidec", "brotlicommon"] } else { Vec::new() }
}
/// Atomic lib is linked only when a test compile needs -latomic.
pub fn atomic_lib_if_needed(needs_atomic: bool) -> Option<&'static str> {
    if needs_atomic { Some("atomic") } else { None }
}
/// malloc-hook workaround applies to glibc builds without jemalloc.
pub fn malloc_hook_workaround(glibc: bool, with_mem_jemalloc: bool) -> bool {
    glibc && !with_mem_jemalloc
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for c in CALLABLES { assert!(declares(c.name)); }
        assert_eq!(top_level_actions().len(), INCLUDES.len() + FIND_PACKAGES.len());
    }
}
