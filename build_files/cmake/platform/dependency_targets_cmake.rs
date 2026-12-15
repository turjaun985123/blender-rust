//! bf::dependencies interface targets; optional ones always exist, populated only when enabled.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/platform/dependency_targets.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 577;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: add_library/target_* creation recorded as actions";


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

];
pub const FIND_PACKAGES: &[&str] = &[

];
pub const INCLUDES: &[&str] = &[

];
pub const SET_VARIABLES: &[&str] = &[

];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}
pub const TARGETS: &[DependencyTarget] = &[
    DependencyTarget { alias: "bf::dependencies::optional::tbb", target: "bf_deps_optional_tbb", optional: true, definitions: &["WITH_TBB"] },
    DependencyTarget { alias: "bf::dependencies::optional::manifold", target: "bf_deps_optional_manifold", optional: true, definitions: &["WITH_MANIFOLD"] },
    DependencyTarget { alias: "bf::dependencies::optional::openvdb", target: "bf_deps_optional_openvdb", optional: true, definitions: &["WITH_OPENVDB", "WITH_OPENVDB_BLOSC", "OPENVDB_3_ABI_COMPATIBLE"] },
    DependencyTarget { alias: "bf::dependencies::optional::ceres", target: "bf_deps_optional_ceres", optional: true, definitions: &["WITH_CERES"] },
    DependencyTarget { alias: "bf::dependencies::eigen", target: "bf_deps_eigen", optional: false, definitions: &["EIGEN_HAS_TBB"] },
    DependencyTarget { alias: "bf::dependencies::opencolorio", target: "OpenColorIO", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::zlib", target: "bf_deps_zlib", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::zstd", target: "bf_deps_zstd", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::freetype", target: "bf_deps_freetype", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::thorvg", target: "bf_deps_thorvg", optional: false, definitions: &["TVG_STATIC"] },
    DependencyTarget { alias: "bf::dependencies::jpeg", target: "bf_deps_jpeg", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::png", target: "bf_deps_png", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::openimageio", target: "OpenImageIO", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::optional::usd", target: "bf_deps_optional_usd", optional: true, definitions: &["WITH_USD"] },
    DependencyTarget { alias: "bf::dependencies::optional::materialx", target: "bf_deps_optional_materialx", optional: true, definitions: &["WITH_MATERIALX"] },
    DependencyTarget { alias: "bf::dependencies::optional::alembic", target: "bf_deps_optional_alembic", optional: true, definitions: &["WITH_ALEMBIC"] },
    DependencyTarget { alias: "bf::dependencies::optional::opensubdiv", target: "bf_deps_optional_opensubdiv", optional: true, definitions: &["WITH_OPENSUBDIV"] },
    DependencyTarget { alias: "bf::dependencies::openexr", target: "OpenEXR", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::optional::webp", target: "bf_deps_optional_webp", optional: true, definitions: &["WITH_IMAGE_WEBP"] },
    DependencyTarget { alias: "bf::dependencies::optional::openjpeg", target: "bf_deps_optional_openjpeg", optional: true, definitions: &["WITH_IMAGE_OPENJPEG"] },
    DependencyTarget { alias: "bf::dependencies::optional::sdl", target: "bf_deps_optional_sdl", optional: true, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::optional::ffmpeg", target: "bf_deps_optional_ffmpeg", optional: true, definitions: &["WITH_FFMPEG"] },
    DependencyTarget { alias: "bf::dependencies::optional::python", target: "bf_deps_optional_python", optional: true, definitions: &["WITH_PYTHON", "WITH_PYTHON_MODULE"] },
    DependencyTarget { alias: "bf::dependencies::optional::gmp", target: "bf_deps_optional_gmp", optional: true, definitions: &["WITH_GMP"] },
    DependencyTarget { alias: "bf::dependencies::optional::pugixml", target: "bf_deps_optional_pugixml", optional: true, definitions: &["WITH_PUGIXML"] },
    DependencyTarget { alias: "bf::dependencies::optional::haru", target: "bf_deps_optional_haru", optional: true, definitions: &["WITH_HARU"] },
    DependencyTarget { alias: "bf::dependencies::optional::vulkan", target: "bf_deps_optional_vulkan", optional: true, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::optional::shaderc", target: "bf_deps_optional_shaderc", optional: true, definitions: &["WITH_SHADERC"] },
    DependencyTarget { alias: "bf::dependencies::optional::embree", target: "bf_deps_optional_embree", optional: true, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::optional::openpgl", target: "bf_deps_optional_openpgl", optional: true, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::optional::nanovdb", target: "bf_deps_optional_nanovdb", optional: true, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::epoxy", target: "bf_deps_epoxy", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::gflags", target: "bf_deps_gflags", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::glog", target: "bf_deps_glog", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::optional::openimagedenoise", target: "bf_deps_optional_openimagedenoise", optional: true, definitions: &["WITH_OPENIMAGEDENOISE", "OIDN_STATIC_LIB"] },
    DependencyTarget { alias: "bf::dependencies::optional::fftw3", target: "bf_deps_optional_fftw3", optional: true, definitions: &["WITH_FFTW3"] },
    DependencyTarget { alias: "bf::dependencies::optional::bullet", target: "bf_deps_optional_bullet", optional: true, definitions: &["WITH_BULLET"] },
    DependencyTarget { alias: "bf::dependencies::optional::audaspace", target: "bf_deps_optional_audaspace", optional: true, definitions: &["WITH_AUDASPACE", "WITH_RUBBERBAND"] },
    DependencyTarget { alias: "bf::dependencies::optional::potrace", target: "bf_deps_optional_potrace", optional: true, definitions: &["WITH_POTRACE"] },
    DependencyTarget { alias: "bf::dependencies::pthreads", target: "bf_deps_pthreads", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::fmt", target: "fmt", optional: false, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::optional::osl", target: "bf_deps_optional_osl", optional: true, definitions: &[] },
    DependencyTarget { alias: "bf::dependencies::optional::draco", target: "bf_deps_optional_draco", optional: true, definitions: &["WITH_DRACO"] },
    DependencyTarget { alias: "bf::dependencies::optional::meshoptimizer", target: "bf_deps_optional_meshoptimizer", optional: true, definitions: &["WITH_MESHOPTIMIZER"] },
    DependencyTarget { alias: "bf::dependencies::optional::ktx", target: "bf_deps_optional_ktx", optional: true, definitions: &["WITH_KTX"] },
    DependencyTarget { alias: "bf::dependencies::optional::tracy_client", target: "bf_deps_optional_tracy_client", optional: true, definitions: &["WITH_TRACY"] },
    DependencyTarget { alias: "bf::dependencies::optional::jolt", target: "bf_deps_optional_jolt", optional: true, definitions: &["WITH_JOLT"] },
    DependencyTarget { alias: "bf::dependencies::optional::opentimelineio", target: "bf_deps_optional_opentimelineio", optional: true, definitions: &["WITH_OPENTIMELINEIO"] },
];

/// One `bf::dependencies::*` interface target.
#[derive(Clone, Copy, Debug)]
pub struct DependencyTarget {
    pub alias: &'static str,
    pub target: &'static str,
    /// True for the `optional::` namespace (exists even when disabled).
    pub optional: bool,
    /// Compile definitions added when the dependency is enabled.
    pub definitions: &'static [&'static str],
}
/// Whether a target is populated: optional targets need their WITH_*
/// option (or upstream target) present; required ones always are.
pub fn is_populated(t: &DependencyTarget, enabled: &dyn Fn(&str) -> bool) -> bool {
    if !t.optional { return true; }
    // The enabling switch is the first WITH_* definition, when present.
    match t.definitions.iter().find(|d| d.starts_with("WITH_")) {
        Some(switch) => enabled(switch),
        None => true,
    }
}
/// Definitions actually applied for a target in this configuration.
pub fn applied_definitions(t: &DependencyTarget,
                           enabled: &dyn Fn(&str) -> bool) -> Vec<&'static str> {
    if is_populated(t, enabled) { t.definitions.to_vec() } else { Vec::new() }
}
pub fn by_alias(alias: &str) -> Option<&'static DependencyTarget> {
    TARGETS.iter().find(|t| t.alias == alias)
}
/// Recorded creation actions for every target (alias always created).
pub fn creation_actions() -> Vec<Action> {
    TARGETS.iter().map(|t| Action::CreateTarget {
        name: t.alias.into(), kind: "interface" }).collect()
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
