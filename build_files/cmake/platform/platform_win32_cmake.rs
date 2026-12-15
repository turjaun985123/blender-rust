//! Windows/MSVC dependency discovery, CRT bundling, manifests and link policy.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/platform/platform_win32.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1231;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: find_package probing and cache mutation recorded as actions";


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
    DeclaredCallable { kind: "function", name: "warn_hardcoded_paths", args: "package_name" },
    DeclaredCallable { kind: "macro", name: "windows_find_package", args: "package_name" },
    DeclaredCallable { kind: "macro", name: "find_package_wrapper", args: "" },
];
pub const FIND_PACKAGES: &[&str] = &[
    "fmt",
    "Eigen3",
    "Ceres",
    "draco",
    "meshoptimizer",
    "Ktx",
    "ZLIB",
    "PNG",
    "JPEG",
    "Epoxy",
    "ThorVG",
    "Freetype",
    "Harfbuzz",
    "Fribidi",
    "FFmpeg",
    "IMATH",
    "OpenEXR",
    "OpenImageIO",
    "OpenColorIO",
    "OpenVDB",
    "OpenImageDenoise",
    "OpenSubdiv",
    "SDL3",
    "TBB",
    "sse2neon",
    "OSL",
    "Embree",
    "USD",
    "openpgl",
    "Tracy",
    "Jolt",
    "OpenTimelineIO",
];
pub const INCLUDES: &[&str] = &[
    "InstallRequiredSystemLibraries",
    "${CMAKE_CURRENT_LIST_DIR}/platform_old_libs_update.cmake",
    "${LIBDIR}/MaterialX/lib/cmake/MaterialX/MaterialXTargets.cmake",
];
pub const SET_VARIABLES: &[&str] = &[
    "CMAKE_MAP_IMPORTED_CONFIG_MINSIZEREL",
    "CMAKE_MAP_IMPORTED_CONFIG_RELWITHDEBINFO",
    "CMAKE_MAP_IMPORTED_CONFIG_RELEASE",
    "MSVC_CLANG",
    "VC_TOOLS_DIR",
    "MSVC_REDIST_DIR",
    "WINDOWS_ARM64_MIN_VSCMD_VER",
    "VC_VSCMD_VER",
    "VSCMD_VER",
    "CMAKE_INSTALL_SYSTEM_RUNTIME_LIBS_SKIP",
    "CMAKE_INSTALL_UCRT_LIBRARIES",
    "BUNDLECRT",
    "MSVC_ASAN",
    "CMAKE_CXX_FLAGS",
    "CMAKE_C_FLAGS",
    "WITH_WINDOWS_SCCACHE",
    "CMAKE_C_COMPILER_LAUNCHER",
    "CMAKE_CXX_COMPILER_LAUNCHER",
    "SYMBOL_FORMAT",
    "SYMBOL_FORMAT_RELEASE",
    "PDB_INFO_OVERRIDE_FLAGS",
    "PDB_INFO_OVERRIDE_LINKER_FLAGS",
    "PLATFORM_LINKFLAGS_RELEASE",
    "LIBDIR_BASE",
    "LIBDIR",
    "CMAKE_VS_GLOBALS",
    "VS_CLANG_TIDY",
    "MATERIALX_LIB_FOLDER_EXISTS",
    "PUGIXML_LIBRARIES",
    "PUGIXML_INCLUDE_DIR",
    "ZLIB_INCLUDE_DIRS",
    "ZLIB_LIBRARIES",
    "ZLIB_INCLUDE_DIR",
    "ZLIB_LIBRARY",
    "ZLIB_DIR",
    "fmt_DIR",
    "Eigen3_DIR",
    "absl_DIR",
    "Ceres_DIR",
    "PNG_PNG_INCLUDE_DIR",
    "PNG_LIBRARIES",
    "PNG",
    "PNG_INCLUDE_DIRS",
    "PNG_LIBPATH",
    "JPEG_NAMES",
    "JPEG_INCLUDE_DIR",
    "JPEG_LIBRARIES",
    "EPOXY_ROOT_DIR",
    "EPOXY_INCLUDE_DIRS",
    "EPOXY_LIBRARIES",
    "PTHREADS_INCLUDE_DIRS",
    "PTHREADS_LIBRARIES",
    "THORVG_INCLUDE_DIRS",
    "THORVG_LIBRARIES",
    "FREETYPE",
    "FREETYPE_INCLUDE_DIRS",
    "FREETYPE_LIBRARIES",
    "BROTLI_LIBRARIES",
    "LIBHARFBUZZ_INCLUDE_DIRS",
    "LIBHARFBUZZ_LIBRARIES",
    "Harfbuzz_FOUND",
    "LIBFRIBIDI_INCLUDE_DIRS",
    "LIBFRIBIDI_LIBRARIES",
    "Fribidi_FOUND",
    "FFTW3",
    "FFTW3_LIBRARIES",
    "FFTW3_INCLUDE_DIRS",
    "FFTW3_LIBPATH",
    "WEBP_INCLUDE_DIRS",
    "WEBP_ROOT_DIR",
    "WEBP_LIBRARIES",
    "WEBP_FOUND",
    "FFMPEG_INCLUDE_DIRS",
    "FFMPEG_LIBRARIES",
    "openjph_ROOT",
    "IMATH_ROOT",
    "OpenEXR_ROOT",
    "JACK_INCLUDE_DIRS",
    "JACK_LIBRARIES",
    "_PYTHON_VERSION",
    "PYTHON_EXECUTABLE",
    "PYTHON_VERSION",
    "PYTHON_LIBRARY",
    "PYTHON_LIBRARY_DEBUG",
    "PYTHON_INCLUDE_DIR",
    "PYTHON_LIBPATH",
    "PYTHON_NUMPY_INCLUDE_DIRS",
    "NUMPY_FOUND",
    "PYTHON_INCLUDE_DIRS",
    "PYTHON_LIBRARIES",
    "OpenImageIO_ROOT",
    "LLVM_ROOT_DIR",
    "LLVM_INCLUDE_DIRS",
    "LLVM_LIBRARY",
    "OPENVDB",
    "OPENVDB_LIBPATH",
    "OPENVDB_INCLUDE_DIRS",
    "OPENVDB_LIBRARIES",
    "OPENVDB_DEFINITIONS",
    "NANOVDB",
    "NANOVDB_INCLUDE_DIR",
    "OPENIMAGEDENOISE_LIBRARIES",
    "WITH_OPENIMAGEDENOISE",
    "OPENIMAGEDENOISE",
    "OPENIMAGEDENOISE_LIBPATH",
    "OPENIMAGEDENOISE_INCLUDE_DIRS",
    "OPENIMAGEDENOISE_DEFINITIONS",
    "MANIFOLD",
    "MANIFOLD_INCLUDE_DIR",
    "MANIFOLD_INCLUDE_DIRS",
    "MANIFOLD_LIBDIR",
    "MANIFOLD_LIBRARIES",
    "MANIFOLD_FOUND",
    "WITH_MANIFOLD",
    "ALEMBIC",
    "ALEMBIC_INCLUDE_DIR",
    "ALEMBIC_INCLUDE_DIRS",
    "ALEMBIC_LIBPATH",
    "ALEMBIC_LIBRARIES",
    "ALEMBIC_FOUND",
    "OPENJPEG",
    "OPENJPEG_INCLUDE_DIRS",
    "OPENJPEG_LIBRARIES",
    "OPENSUBDIV",
    "OPENSUBDIV_INCLUDE_DIRS",
    "OPENSUBDIV_LIBPATH",
    "OPENSUBDIV_LIBRARIES",
    "RUBBERBAND_FOUND",
    "RUBBERBAND_INCLUDE_DIRS",
    "RUBBERBAND_LIBRARIES",
    "AUDASPACE_INCLUDE_DIRS",
    "AUDASPACE_LIBRARIES",
    "AUDASPACE_C_INCLUDE_DIRS",
    "AUDASPACE_C_LIBRARIES",
    "AUDASPACE_PY_INCLUDE_DIRS",
    "AUDASPACE_PY_LIBRARIES",
    "TBB_LIBRARIES",
    "TBB_INCLUDE_DIR",
    "TBB_INCLUDE_DIRS",
    "TBB_MALLOC_LIBRARIES",
    "WINTAB_INC",
    "OPENAL",
    "OPENALDIR",
    "OPENAL_INCLUDE_DIR",
    "OPENAL_LIBPATH",
    "OPENAL_LIBRARY",
    "LIBSNDFILE",
    "LIBSNDFILE_INCLUDE_DIRS",
    "LIBSNDFILE_LIBPATH",
    "LIBSNDFILE_LIBRARIES",
    "SSE2NEON_ROOT_DIR",
    "SSE2NEON_INCLUDE_DIRS",
    "SSE2NEON_FOUND",
    "CYCLES_OSL",
    "OSL_ROOT",
    "EMBREE_ROOT_DIR",
    "EMBREE_INCLUDE_DIRS",
    "EMBREE_MAJOR_VERSION",
    "EMBREE_STATIC_LIB",
    "EMBREE_SYCL_SUPPORT",
    "EMBREE_LIBRARIES",
    "USD_INCLUDE_DIRS",
    "USD_RELEASE_LIB",
    "USD_DEBUG_LIB",
    "USD_LIBRARY_DIR",
    "USD_LIBRARIES",
    "USER_SCRIPTS_ROOT",
    "USER_PROPS_FILE",
    "XR_OPENXR_SDK",
    "XR_OPENXR_SDK_LIBPATH",
    "XR_OPENXR_SDK_INCLUDE_DIR",
    "XR_OPENXR_SDK_LIBRARIES",
    "GMP_INCLUDE_DIRS",
    "GMP_DLL_LIB_NAME",
    "GMP_LIBRARIES",
    "GMP_ROOT_DIR",
    "GMP_FOUND",
    "POTRACE_INCLUDE_DIRS",
    "POTRACE_LIBRARIES",
    "POTRACE_FOUND",
    "HARU_FOUND",
    "HARU_ROOT_DIR",
    "HARU_INCLUDE_DIRS",
    "HARU_LIBRARIES",
    "VULKAN_FOUND",
    "VULKAN_ROOT_DIR",
    "VULKAN_INCLUDE_DIR",
    "VULKAN_INCLUDE_DIRS",
    "WITH_VULKAN_BACKEND",
    "SHADERC_FOUND",
    "SHADERC_ROOT_DIR",
    "SHADERC_INCLUDE_DIR",
    "SHADERC_INCLUDE_DIRS",
    "SHADERC_LIBRARY",
    "SHADERC_LIBRARIES",
    "OPENPGL_LIBRARIES",
    "WITH_CYCLES_PATH_GUIDING",
    "ZSTD_INCLUDE_DIRS",
    "ZSTD_LIBRARIES",
    "LEVEL_ZERO_ROOT_DIR",
    "CYCLES_SYCL",
    "SYCL_ROOT_DIR",
    "sycl_unified_runtime_library_release",
    "sycl_unified_runtime_library_debug",
    "SYCL_LIBRARIES",
    "PLATFORM_ENV_BUILD_DIRS",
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
pub struct WinFacts {
    pub arm64: bool,
    pub with_windows_bundle_crt: bool,
    pub with_tbb_malloc_proxy: bool,
    pub release_build: bool,
}
/// Precompiled-libs directory for the target architecture.
pub fn libdir_name(arm64: bool) -> &'static str {
    if arm64 { "windows_arm64" } else { "windows_x64" }
}
/// Compile definitions always added on Windows.
pub const PLATFORM_DEFINITIONS: &[&str] = &[
    "WIN32", "_CRT_NONSTDC_NO_DEPRECATE", "_CRT_SECURE_NO_DEPRECATE",
    "_SCL_SECURE_NO_DEPRECATE", "_CONSOLE", "_LIB", "_USE_MATH_DEFINES",
    "WIN32_LEAN_AND_MEAN", "NOMINMAX", "_ALLOW_KEYWORD_MACROS",
];
/// `_WIN32_WINNT` floor (Windows 10).
pub const WIN32_WINNT: &str = "0x0A00";
/// Imported-config mapping: MinSizeRel/RelWithDebInfo fall back to Release.
pub fn mapped_imported_config(config: &str) -> &str {
    match config {
        "MinSizeRel" | "RelWithDebInfo" => "Release",
        other => other,
    }
}
/// Debug symbol format by configuration.
pub fn symbol_format(release: bool) -> &'static str {
    if release { "PDB" } else { "Embedded" }
}
/// CRT bundling: only when requested (never for the bpy module).
pub fn bundle_crt(f: &WinFacts, python_module: bool) -> bool {
    f.with_windows_bundle_crt && !python_module
}
/// `warn_hardcoded_paths`: a package path escaping LIBDIR is suspicious.
pub fn hardcoded_path_warning(package: &str, path: &str, libdir: &str) -> Option<String> {
    if path.starts_with(libdir) {
        None
    } else {
        Some(format!("{} found outside LIBDIR: {}", package, path))
    }
}
/// Minimum vcvars version for ARM64 targets.
pub const WINDOWS_ARM64_MIN_VSCMD_VER: &str = "17.0";
pub fn vscmd_version_ok(arm64: bool, version: &str) -> bool {
    if !arm64 { return true; }
    let parse = |v: &str| v.split('.').map(|p| p.parse::<u32>().unwrap_or(0))
        .collect::<Vec<_>>();
    parse(version) >= parse(WINDOWS_ARM64_MIN_VSCMD_VER)
}
/// TBB malloc proxy is unavailable on ARM64.
pub fn tbb_malloc_proxy(f: &WinFacts) -> bool {
    f.with_tbb_malloc_proxy && !f.arm64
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
