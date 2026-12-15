//! Rust model of upstream `extern/audaspace/CMakeLists.txt`.
//!
//! Audaspace is a third-party audio library by Jörg Müller, licensed
//! Apache-2.0 (see `extern/audaspace/LICENSE`); Blender vendors it and
//! builds it through `blender_config.cmake`, which pre-sets the options
//! below. The original is 1304 lines of CMake: options, dependency
//! probing, source lists, plugin targets, install rules. This module
//! captures the decision logic — options, dependent-option resolution,
//! shared-vs-static plugins, resulting defines — as typed data.

pub const ORIGINAL_PATH: &str = "extern/audaspace/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 1304;
pub const STATUS: &str = "written-partial: literal SRC/PRIVATE_HDR/PUBLIC_HDR file lists, per-plugin CMake target generation and install() rules modelled as data, not emitted";

pub const AUDASPACE_VERSION: &str = "1.10";
pub const AUDASPACE_LONG_VERSION: &str = "1.10.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CmakeOption {
    pub name: &'static str,
    pub default: bool,
    pub help: &'static str,
}

/// Options declared unconditionally in standalone mode (Blender pre-sets
/// them via its config fragment, so defaults then never apply).
pub const OPTIONS: &[CmakeOption] = &[
    CmakeOption { name: "BUILD_DEMOS", default: true, help: "Build and install demos" },
    CmakeOption { name: "SHARED_LIBRARY", default: true, help: "Build Shared Library" },
    CmakeOption { name: "WITH_C", default: true, help: "Build C Module" },
    CmakeOption { name: "WITH_DOCS", default: true, help: "Build C++ HTML Documentation with Doxygen" },
    CmakeOption { name: "WITH_FFMPEG", default: true, help: "Build With FFMPEG" },
    CmakeOption { name: "WITH_FFTW", default: true, help: "Build With FFTW" },
    CmakeOption { name: "WITH_JACK", default: true, help: "Build With Plugin" },
    CmakeOption { name: "WITH_LIBSNDFILE", default: true, help: "Build With LibSndFile" },
    CmakeOption { name: "WITH_OPENAL", default: true, help: "Build With OpenAL" },
    CmakeOption { name: "WITH_PYTHON", default: true, help: "Build With Python Library" },
    CmakeOption { name: "WITH_RUBBERBAND", default: true, help: "Build With Rubber Band Library" },
    CmakeOption { name: "WITH_SDL", default: true, help: "Build With SDL" },
    CmakeOption { name: "WITH_STRICT_DEPENDENCIES", default: false, help: "Error and abort instead of warning if a library is not found." },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Linux,
    MacOs,
    Windows,
    Other,
}

/// Platform-gated device options.
pub fn platform_options(os: Os) -> &'static [CmakeOption] {
    match os {
        Os::MacOs => &[CmakeOption { name: "WITH_COREAUDIO", default: true, help: "Build With CoreAudio" }],
        Os::Linux => &[
            CmakeOption { name: "WITH_PULSEAUDIO", default: true, help: "Build With PulseAudio" },
            CmakeOption { name: "WITH_PIPEWIRE", default: true, help: "Build With PipeWire" },
        ],
        Os::Windows => &[CmakeOption { name: "WITH_WASAPI", default: true, help: "Build With WASAPI" }],
        Os::Other => &[],
    }
}

/// A `cmake_dependent_option`: forced to `fallback` unless all conditions on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependentOption {
    pub name: &'static str,
    pub default: bool,
    pub conditions: &'static [&'static str],
    pub fallback: bool,
}

pub const DEPENDENT_OPTIONS: &[DependentOption] = &[
    DependentOption { name: "SEPARATE_C", default: true, conditions: &["WITH_C"], fallback: false },
    DependentOption { name: "PLUGIN_COREAUDIO", default: true, conditions: &["WITH_COREAUDIO", "SHARED_LIBRARY"], fallback: false },
    DependentOption { name: "PLUGIN_FFMPEG", default: true, conditions: &["WITH_FFMPEG", "SHARED_LIBRARY"], fallback: false },
    DependentOption { name: "PLUGIN_JACK", default: true, conditions: &["WITH_JACK", "SHARED_LIBRARY"], fallback: false },
    DependentOption { name: "PLUGIN_LIBSNDFILE", default: true, conditions: &["WITH_LIBSNDFILE", "SHARED_LIBRARY"], fallback: false },
    DependentOption { name: "PLUGIN_OPENAL", default: true, conditions: &["WITH_OPENAL", "SHARED_LIBRARY"], fallback: false },
    DependentOption { name: "PLUGIN_PULSEAUDIO", default: true, conditions: &["WITH_PULSEAUDIO", "SHARED_LIBRARY"], fallback: false },
    DependentOption { name: "PLUGIN_PIPEWIRE", default: true, conditions: &["WITH_PIPEWIRE", "SHARED_LIBRARY"], fallback: false },
    DependentOption { name: "PLUGIN_SDL", default: true, conditions: &["WITH_SDL", "SHARED_LIBRARY"], fallback: false },
    DependentOption { name: "PLUGIN_WASAPI", default: true, conditions: &["WITH_WASAPI", "SHARED_LIBRARY"], fallback: false },
    DependentOption { name: "WITH_PYTHON_MODULE", default: true, conditions: &["WITH_PYTHON"], fallback: false },
    DependentOption { name: "USE_SDL3", default: true, conditions: &["WITH_SDL"], fallback: false },
    DependentOption { name: "DYNLOAD_JACK", default: false, conditions: &["WITH_JACK"], fallback: false },
    DependentOption { name: "DYNLOAD_PULSEAUDIO", default: false, conditions: &["WITH_PULSEAUDIO"], fallback: false },
    DependentOption { name: "DYNLOAD_PIPEWIRE", default: false, conditions: &["WITH_PIPEWIRE"], fallback: false },
    DependentOption { name: "WITH_BINDING_DOCS", default: true, conditions: &["WITH_PYTHON_MODULE"], fallback: false },
    DependentOption { name: "WITH_VERSIONED_PLUGINS", default: true, conditions: &["SHARED_LIBRARY"], fallback: false },
];

/// Unknown condition names count as off (CMake unset variable).
pub fn resolve_dependent(opt: &DependentOption, value_of: impl Fn(&str) -> bool) -> bool {
    if opt.conditions.iter().all(|c| value_of(c)) {
        opt.default
    } else {
        opt.fallback
    }
}

/// Optional dependency: switch, plugin target, define when compiled in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Feature {
    pub option: &'static str,
    pub plugin_option: Option<&'static str>,
    pub plugin_target: Option<&'static str>,
    pub define: Option<&'static str>,
}

/// Device/format backends, in probe order.
pub const FEATURES: &[Feature] = &[
    Feature { option: "WITH_COREAUDIO", plugin_option: Some("PLUGIN_COREAUDIO"), plugin_target: Some("audcoreaudio"), define: None },
    Feature { option: "WITH_FFMPEG", plugin_option: Some("PLUGIN_FFMPEG"), plugin_target: Some("audffmpeg"), define: None },
    Feature { option: "WITH_FFTW", plugin_option: None, plugin_target: None, define: Some("WITH_CONVOLUTION") },
    Feature { option: "WITH_JACK", plugin_option: Some("PLUGIN_JACK"), plugin_target: Some("audjack"), define: None },
    Feature { option: "WITH_LIBSNDFILE", plugin_option: Some("PLUGIN_LIBSNDFILE"), plugin_target: Some("audlibsndfile"), define: None },
    Feature { option: "WITH_OPENAL", plugin_option: Some("PLUGIN_OPENAL"), plugin_target: Some("audopenal"), define: None },
    Feature { option: "WITH_PULSEAUDIO", plugin_option: Some("PLUGIN_PULSEAUDIO"), plugin_target: Some("audpulseaudio"), define: None },
    Feature { option: "WITH_PIPEWIRE", plugin_option: Some("PLUGIN_PIPEWIRE"), plugin_target: Some("audpipewire"), define: None },
    Feature { option: "WITH_RUBBERBAND", plugin_option: None, plugin_target: None, define: Some("WITH_RUBBERBAND") },
    Feature { option: "WITH_SDL", plugin_option: Some("PLUGIN_SDL"), plugin_target: Some("audsdl"), define: None },
    Feature { option: "WITH_WASAPI", plugin_option: Some("PLUGIN_WASAPI"), plugin_target: Some("audwasapi"), define: None },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureMode {
    /// Switch off, or dependency not found (and not strict).
    Disabled,
    /// Compiled into main library; registered via generated
    /// `STATIC_PLUGIN_CLASS`/`STATIC_PLUGIN_REGISTER` list.
    Static,
    /// Separate shared plugin installed to the plugin path.
    SharedPlugin,
}

pub fn feature_mode(feature: &Feature, enabled: bool, plugin: bool, found: bool) -> FeatureMode {
    if !enabled || !found {
        return FeatureMode::Disabled;
    }
    match feature.plugin_option {
        Some(_) if plugin => FeatureMode::SharedPlugin,
        _ => FeatureMode::Static,
    }
}

/// Missing library: warning + feature off, unless strict dependencies.
pub fn missing_dependency_is_fatal(strict_dependencies: bool) -> bool {
    strict_dependencies
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryType {
    Shared,
    Static,
}

pub fn library_type(shared_library: bool) -> LibraryType {
    if shared_library { LibraryType::Shared } else { LibraryType::Static }
}

/// `SHARED_LIBRARY` also defines `AUD_BUILD_SHARED_LIBRARY`.
pub fn library_defines(shared_library: bool) -> &'static [&'static str] {
    if shared_library { &["AUD_BUILD_SHARED_LIBRARY"] } else { &[] }
}

/// Defines from enabled features (convolution←FFTW, stretch←Rubber Band).
pub fn feature_defines(enabled: impl Fn(&str) -> bool) -> Vec<&'static str> {
    FEATURES.iter().filter(|f| enabled(f.option)).filter_map(|f| f.define).collect()
}

/// Default plugin path: `.` on Windows, `<prefix>/share/audaspace/plugins`.
pub fn default_plugin_path(os: Os, install_prefix: &str) -> String {
    match os {
        Os::Windows => ".".to_string(),
        _ => format!("{install_prefix}/share/audaspace/plugins"),
    }
}

/// Library install destination, honouring Blender's `LIB_SUFFIX`.
pub fn lib_destination(lib_suffix: &str) -> String {
    format!("lib{lib_suffix}")
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExtraTargets {
    pub c_binding: bool,
    pub python_module: bool,
    pub demos: bool,
    pub docs: bool,
}

pub fn extra_targets(value_of: impl Fn(&str) -> bool) -> ExtraTargets {
    ExtraTargets {
        c_binding: value_of("WITH_C") && value_of("SEPARATE_C"),
        python_module: value_of("WITH_PYTHON_MODULE"),
        demos: value_of("BUILD_DEMOS"),
        docs: value_of("WITH_DOCS") || value_of("WITH_BINDING_DOCS"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn plugin_requires_shared_library() {
        let opt = DEPENDENT_OPTIONS.iter().find(|o| o.name == "PLUGIN_FFMPEG").unwrap();
        let v: HashMap<&str, bool> = [("WITH_FFMPEG", true), ("SHARED_LIBRARY", false)].into_iter().collect();
        assert!(!resolve_dependent(opt, |n| v.get(n).copied().unwrap_or(false)));
        let v: HashMap<&str, bool> = [("WITH_FFMPEG", true), ("SHARED_LIBRARY", true)].into_iter().collect();
        assert!(resolve_dependent(opt, |n| v.get(n).copied().unwrap_or(false)));
    }

    #[test]
    fn missing_dependency_disables_unless_strict() {
        let f = FEATURES.iter().find(|f| f.option == "WITH_FFMPEG").unwrap();
        assert_eq!(feature_mode(f, true, true, false), FeatureMode::Disabled);
        assert_eq!(feature_mode(f, true, true, true), FeatureMode::SharedPlugin);
        assert_eq!(feature_mode(f, true, false, true), FeatureMode::Static);
        assert!(missing_dependency_is_fatal(true) && !missing_dependency_is_fatal(false));
    }

    #[test]
    fn fftw_and_rubberband_gate_defines() {
        let v: HashMap<&str, bool> = [("WITH_FFTW", true)].into_iter().collect();
        assert_eq!(feature_defines(|n| v.get(n).copied().unwrap_or(false)), ["WITH_CONVOLUTION"]);
    }

    #[test]
    fn paths_follow_platform_rules() {
        assert_eq!(default_plugin_path(Os::Windows, "C:/aud"), ".");
        assert_eq!(default_plugin_path(Os::Linux, "/usr"), "/usr/share/audaspace/plugins");
        assert_eq!(lib_destination("64"), "lib64");
    }
}
