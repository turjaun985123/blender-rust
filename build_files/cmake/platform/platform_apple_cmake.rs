//! macOS dependency discovery, roots, link flags and rpath policy.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/platform/platform_apple.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 517;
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
    DeclaredCallable { kind: "function", name: "find_package_wrapper", args: "" },
    DeclaredCallable { kind: "function", name: "print_found_status", args: "lib_name lib_path" },
];
pub const FIND_PACKAGES: &[&str] = &[
    "ZLIB",
    "BZip2",
    "OpenAL",
    "PythonLibsUnix",
    "Alembic",
    "USD",
    "MaterialX",
    "OpenSubdiv",
    "SndFile",
    "Fftw3",
    "ThorVG",
    "Freetype",
    "Harfbuzz",
    "Fribidi",
    "OpenEXR",
    "FFmpeg",
    "OpenJPEG",
    "ShaderC",
    "Vulkan",
    "SDL3",
    "Epoxy",
    "PNG",
    "JPEG",
    "fmt",
    "WebP",
    "PugiXML",
    "OpenImageIO",
    "OpenColorIO",
    "OpenVDB",
    "NanoVDB",
    "sse2neon",
    "LLVM",
    "Clang",
    "OSL",
    "Embree",
    "OpenImageDenoise",
    "TBB",
    "Potrace",
    "XR_OpenXR_SDK",
    "GMP",
    "Haru",
    "manifold",
    "Rubberband",
    "openpgl",
    "Eigen3",
    "Ceres",
    "Zstd",
    "draco",
    "meshoptimizer",
    "Ktx",
    "Tracy",
    "Jolt",
    "OpenTimelineIO",
];
pub const INCLUDES: &[&str] = &[
    "${CMAKE_CURRENT_LIST_DIR}/platform_old_libs_update.cmake",
];
pub const SET_VARIABLES: &[&str] = &[
    "ZLIB_ROOT",
    "JACK_INCLUDE_DIRS",
    "LIBDIR",
    "CMAKE_FIND_FRAMEWORK",
    "CMAKE_PREFIX_PATH",
    "BROTLI_LIBRARIES",
    "PLATFORM_LINKFLAGS",
    "FFMPEG_ROOT_DIR",
    "FFMPEG_FIND_COMPONENTS",
    "EPOXY_ROOT_DIR",
    "PNG_ROOT",
    "JPEG_ROOT",
    "fmt_ROOT",
    "WEBP_ROOT_DIR",
    "OPENVDB_DEFINITIONS",
    "WITH_CYCLES_PATH_GUIDING",
    "ZSTD_ROOT_DIR",
    "EXETYPE",
    "PLATFORM_SYMBOLS_MAP",
    "PLATFORM_LINKFLAGS_SYMBOL_HIDING",
    "CMAKE_C_ARCHIVE_CREATE",
    "CMAKE_CXX_ARCHIVE_CREATE",
    "CMAKE_C_ARCHIVE_FINISH",
    "CMAKE_CXX_ARCHIVE_FINISH",
    "CMAKE_C_COMPILER_LAUNCHER",
    "CMAKE_CXX_COMPILER_LAUNCHER",
    "WITH_COMPILER_CCACHE",
    "CMAKE_SKIP_INSTALL_RPATH",
    "CMAKE_SKIP_BUILD_RPATH",
    "PLATFORM_ENV_BUILD",
    "PLATFORM_ENV_INSTALL",
    "CMAKE_XCODE_ATTRIBUTE_PRODUCT_BUNDLE_IDENTIFIER",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

/// Facts the Apple platform file branches on.
#[derive(Clone, Copy, Debug, Default)]
pub struct AppleFacts {
    pub with_libs_precompiled: bool,
    pub with_cycles: bool,
    pub with_openvdb: bool,
    pub with_compiler_ccache: bool,
    pub xcode_generator: bool,
}
/// `LIBDIR` layout under the precompiled-libs tree.
pub fn libdir(source_dir: &str, arch: &str) -> String {
    format!("{}/../lib/macos_{}", source_dir.trim_end_matches('/'), arch)
}
/// Root variables pointed into LIBDIR for precompiled dependencies.
pub const LIBDIR_ROOT_VARS: &[&str] = &[
    "ZLIB_ROOT", "FFMPEG_ROOT_DIR", "EPOXY_ROOT_DIR", "PNG_ROOT", "JPEG_ROOT",
    "fmt_ROOT", "WEBP_ROOT_DIR", "ZSTD_ROOT_DIR",
];
pub fn root_var_value(var: &str, libdir: &str) -> Option<String> {
    if LIBDIR_ROOT_VARS.contains(&var) {
        Some(libdir.into())
    } else {
        None
    }
}
/// Framework search policy: precompiled libs win over system frameworks.
pub fn find_framework_policy(with_libs_precompiled: bool) -> &'static str {
    if with_libs_precompiled { "LAST" } else { "FIRST" }
}
/// Executable/bundle naming and symbol-hiding link flags.
pub fn exetype() -> &'static str { "MACOSX_BUNDLE" }
pub fn symbol_hiding_flags() -> &'static [&'static str] {
    &["-Wl,-exported_symbols_list"]
}
/// RPATH policy: skip build/install rpath, bundle-relative at install.
pub fn rpath_policy() -> (bool, bool) { (true, true) } // (skip_build, skip_install)
/// `print_found_status` decision: status line only when a path was found.
pub fn found_status(lib_name: &str, lib_path: Option<&str>) -> Option<String> {
    lib_path.map(|p| format!("Found {}: {}", lib_name, p))
}
/// Archive creation commands (libtool-style, deterministic).
pub fn archive_create() -> &'static str { "<CMAKE_AR> qc <TARGET> <LINK_FLAGS> <OBJECTS>" }
pub fn archive_finish() -> &'static str { "<CMAKE_RANLIB> -no_warning_for_no_symbols <TARGET>" }
/// Bundle identifier attribute set for Xcode builds.
pub fn bundle_identifier() -> &'static str { "org.blenderfoundation.blender" }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for c in CALLABLES { assert!(declares(c.name)); }
        assert_eq!(top_level_actions().len(), INCLUDES.len() + FIND_PACKAGES.len());
    }
}
