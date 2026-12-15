//! Auto-migrates stale CMake cache entries after precompiled-libs updates.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/platform/platform_old_libs_update.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 113;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: cache unset/message side effects recorded as actions";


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
    DeclaredCallable { kind: "function", name: "unset_cache_variables", args: "pattern" },
    DeclaredCallable { kind: "function", name: "unset_cached_variables_containing", args: "contents msg" },
];
pub const FIND_PACKAGES: &[&str] = &[

];
pub const INCLUDES: &[&str] = &[

];
pub const SET_VARIABLES: &[&str] = &[
    "_found",
    "_print_msg",
    "WITH_SDL_AUDIO",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

/// Cache variables whose name matches a `^PREFIX` pattern.
pub fn unset_cache_variables<'a>(cache: &[&'a str], pattern: &str) -> Vec<&'a str> {
    let prefix = pattern.strip_prefix('^').unwrap_or(pattern);
    cache.iter().copied().filter(|v| v.starts_with(prefix)).collect()
}
/// Cache variables (skipping `_`-prefixed bookkeeping) whose value
/// contains `contents`; returns (to-unset, whether to print `msg`).
pub fn unset_cached_variables_containing<'a>(
        cache: &[(&'a str, &str)], contents: &str) -> (Vec<&'a str>, bool) {
    let hits: Vec<&str> = cache.iter()
        .filter(|(name, _)| !name.starts_with('_'))
        .filter(|(_, value)| value.contains(contents))
        .map(|(name, _)| *name).collect();
    let print = !hits.is_empty();
    (hits, print)
}
/// One library-update migration rule.
#[derive(Clone, Copy, Debug)]
pub struct Migration {
    pub message: &'static str,
    pub unset_patterns: &'static [&'static str],
}
pub const MIGRATIONS: &[Migration] = &[
    Migration { message: "Auto updating CMake configuration for dynamic OpenImageDenoise",
                unset_patterns: &["^OPENIMAGEDENOISE"] },
    Migration { message: "Auto updating CMake configuration for dynamic OpenShadingLanguage",
                unset_patterns: &["^OSL_"] },
    Migration { message: "Auto updating CMake configuration for Python 3.11",
                unset_patterns: &["^PYTHON_"] },
    Migration { message: "Auto updating CMake configuration for Blender 4.4 libraries",
                unset_patterns: &["^BOOST", "^Boost", "^EMBREE", "^IMATH", "^MATERIALX",
                    "^NANOVDB", "^OPENCOLORIO", "^OPENEXR", "^OPENIMAGEDENOISE",
                    "^OPENIMAGEIO", "^OPENVDB", "^OSL_", "^PYTHON", "^SYCL", "^TBB", "^USD"] },
    Migration { message: "Auto updating CMake configuration for Blender 5.0 libraries",
                unset_patterns: &["^HARU"] },
    Migration { message: "Auto updating CMake configuration for Blender 5.2 libraries",
                unset_patterns: &["WITH_SDL"] },
];
/// Facts each migration rule tests (file existence / cache contents).
#[derive(Clone, Copy, Debug, Default)]
pub struct LibFacts {
    pub unix: bool,
    pub oidn_static_cached: bool,   // .a cached, shared lib now present
    pub osl_static_cached: bool,
    pub python311_present: bool,
    pub python_version_below_311: bool,
    pub tbb_oneapi_present: bool,
    pub boost_or_sycl7_cached: bool,
    pub haru_static_present: bool,  // libhpdf.a present, libhpdfs.a cached
    pub with_sdl_cached: bool,
}
/// Which migrations fire, by index into `MIGRATIONS`.
pub fn triggered(f: &LibFacts) -> Vec<usize> {
    let mut out = Vec::new();
    if f.unix && f.oidn_static_cached { out.push(0); }
    if f.unix && f.osl_static_cached { out.push(1); }
    if f.unix && f.python311_present && f.python_version_below_311 { out.push(2); }
    if f.tbb_oneapi_present && f.boost_or_sycl7_cached { out.push(3); }
    if f.unix && f.haru_static_present { out.push(4); }
    if f.with_sdl_cached { out.push(5); }
    out
}
/// The 5.2 rule also migrates the value: WITH_SDL_AUDIO := cached WITH_SDL.
pub fn sdl_audio_migration(cached_with_sdl: Option<bool>) -> Option<(&'static str, bool)> {
    cached_with_sdl.map(|v| ("WITH_SDL_AUDIO", v))
}
/// LIBDIR must be defined, else the original is a fatal error.
pub fn require_libdir(libdir: Option<&str>) -> Result<&str, &'static str> {
    libdir.ok_or("Logical error, expected 'LIBDIR' to be defined!")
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
