//! Rust port of upstream Blender file `source/creator/CMakeLists.txt`
//! (self-contained stand-ins; no module wiring).
//!
//! This CMake file builds the `blender` executable (or the `bpy`
//! Python module), the Windows `blender-launcher`, and the whole
//! install tree: include directories and compile definitions per
//! feature, the link library list (with TBB forced to the front),
//! build-info header generation, per-platform install destinations,
//! scripts/fonts/locale/color-management/icon/studio-light/asset
//! installs, the bundled Python and VFX library installs, the long
//! Windows shared-library manifest list, macOS app-bundle setup,
//! USD/MaterialX data installs, PDB handling, the man-page generation
//! step and the optional post-install script.
//!
//! CMake itself is not executed: configuration inputs are the
//! [`CreatorCmakeConfig`] record (options, platform, paths, and which
//! optional library files exist), and each decision the file makes is
//! a function returning data — include dirs, definitions, libraries,
//! sources, target properties and ordered [`InstallRule`]s — that a
//! build driver could act on.

pub const ORIGINAL_PATH: &str = "source/creator/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 2297;
pub const STATUS: &str = "written-partial: CMake execution, file copying and generator expressions modelled as data/decision functions; option logic, target setup and install rules implemented";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Linux,
    Windows,
    MacOs,
}

/// Build configuration inputs (CMake cache variables and probes).
#[derive(Clone, Debug)]
pub struct CreatorCmakeConfig {
    pub platform: Platform,
    pub blender_version: String,
    pub version_major: u32,
    pub version_minor: u32,
    pub version_patch: u32,
    pub python_version: String,
    pub generator: String,
    pub build_type: String,
    pub install_prefix: String,
    pub cmake_install_libdir: Option<String>,
    pub python_site_packages: String,
    /// Precompiled-libraries directory, when defined.
    pub libdir: Option<String>,
    pub have_feenableexcept: bool,
    pub with_strsize_debug: bool,
    pub with_tbb: bool,
    pub with_tbb_malloc_proxy: bool,
    pub with_libmv: bool,
    pub with_cycles: bool,
    pub with_opengl_backend: bool,
    pub with_vulkan_backend: bool,
    pub with_renderdoc: bool,
    pub with_codec_ffmpeg: bool,
    pub with_usd: bool,
    pub with_materialx: bool,
    pub with_python: bool,
    pub with_python_security: bool,
    pub with_python_module: bool,
    pub with_python_install: bool,
    pub with_python_install_numpy: bool,
    pub with_python_install_zstandard: bool,
    pub with_python_install_requests: bool,
    pub with_python_framework: bool,
    pub with_headless: bool,
    pub with_sdl: bool,
    pub with_input_ndof: bool,
    pub with_binreloc: bool,
    pub with_freestyle: bool,
    pub with_xr_openxr: bool,
    pub with_gmp: bool,
    pub with_buildinfo: bool,
    pub with_compiler_short_file_macro: bool,
    pub with_windows_external_manifest: bool,
    pub with_cpu_check: bool,
    pub with_install_copyright: bool,
    pub with_install_portable: bool,
    pub with_international: bool,
    pub with_blender_thumbnailer: bool,
    pub with_draco: bool,
    pub with_meshoptimizer: bool,
    pub with_ktx: bool,
    pub with_system_audaspace: bool,
    pub with_cycles_device_hiprt: bool,
    pub with_windows_release_pdb: bool,
    pub with_windows_release_stripped_pdb: bool,
    pub with_doc_manpage: bool,
    pub usd_python_support: bool,
    pub platform_bundled_libraries: bool,
    pub postinstall_script: Option<String>,
    /// Relative paths (under `libdir`) of optional files that exist,
    /// standing in for CMake `EXISTS` probes.
    pub existing_lib_files: Vec<String>,
    pub asset_bundle_exists: bool,
    pub buildinfo_fake_header_exists: bool,
}

impl Default for CreatorCmakeConfig {
    fn default() -> Self {
        CreatorCmakeConfig {
            platform: Platform::Linux,
            blender_version: "5.0".into(),
            version_major: 5,
            version_minor: 0,
            version_patch: 0,
            python_version: "3.13".into(),
            generator: "Ninja".into(),
            build_type: "Release".into(),
            install_prefix: "/usr/local".into(),
            cmake_install_libdir: None,
            python_site_packages: "lib/python3.13/site-packages".into(),
            libdir: None,
            have_feenableexcept: false,
            with_strsize_debug: false,
            with_tbb: false,
            with_tbb_malloc_proxy: false,
            with_libmv: false,
            with_cycles: false,
            with_opengl_backend: false,
            with_vulkan_backend: false,
            with_renderdoc: false,
            with_codec_ffmpeg: false,
            with_usd: false,
            with_materialx: false,
            with_python: true,
            with_python_security: true,
            with_python_module: false,
            with_python_install: false,
            with_python_install_numpy: false,
            with_python_install_zstandard: false,
            with_python_install_requests: false,
            with_python_framework: false,
            with_headless: false,
            with_sdl: false,
            with_input_ndof: false,
            with_binreloc: false,
            with_freestyle: false,
            with_xr_openxr: false,
            with_gmp: false,
            with_buildinfo: true,
            with_compiler_short_file_macro: false,
            with_windows_external_manifest: false,
            with_cpu_check: false,
            with_install_copyright: false,
            with_install_portable: false,
            with_international: false,
            with_blender_thumbnailer: false,
            with_draco: false,
            with_meshoptimizer: false,
            with_ktx: false,
            with_system_audaspace: false,
            with_cycles_device_hiprt: false,
            with_windows_release_pdb: false,
            with_windows_release_stripped_pdb: false,
            with_doc_manpage: false,
            usd_python_support: false,
            platform_bundled_libraries: false,
            postinstall_script: None,
            existing_lib_files: Vec::new(),
            asset_bundle_exists: false,
            buildinfo_fake_header_exists: false,
        }
    }
}

impl CreatorCmakeConfig {
    pub fn is_windows(&self) -> bool {
        self.platform == Platform::Windows
    }
    pub fn is_macos(&self) -> bool {
        self.platform == Platform::MacOs
    }
    pub fn is_unix_not_apple(&self) -> bool {
        self.platform == Platform::Linux
    }
    /// `EXISTS ${LIBDIR}/<relative>` probe.
    pub fn lib_file_exists(&self, relative: &str) -> bool {
        self.libdir.is_some() && self.existing_lib_files.iter().any(|f| f == relative)
    }
    pub fn python_version_no_dots(&self) -> String {
        self.python_version.replace('.', "")
    }
}

// ---------------------------------------------------------------------
// Include directories, definitions, libraries, sources
// ---------------------------------------------------------------------

pub const BASE_INCLUDE_DIRS: &[&str] = &[
    "../blender/compositor",
    "../blender/compositor/algorithms",
    "../blender/compositor/cached_resources",
    "../blender/compositor/derived_resources",
    "../blender/compositor/utilities",
    "../blender/editors/include",
    "../blender/io/usd",
    "../blender/makesrna",
];

/// `INC` after all conditional appends, in order.
pub fn include_dirs(cfg: &CreatorCmakeConfig) -> Vec<String> {
    let mut inc: Vec<String> = BASE_INCLUDE_DIRS.iter().map(|s| s.to_string()).collect();
    if cfg.is_windows() {
        inc.push("../../intern/utfconv".into());
    }
    if cfg.with_libmv {
        inc.push("../../intern/libmv".into());
    }
    if cfg.with_cycles {
        inc.push("../../intern/cycles/blender".into());
    }
    if cfg.with_tbb || cfg.with_tbb_malloc_proxy {
        inc.push("${TBB_INCLUDE_DIRS}".into());
    }
    if cfg.with_python {
        inc.push("../blender/python".into());
    }
    if cfg.with_binreloc {
        inc.push("${BINRELOC_INCLUDE_DIRS}".into());
    }
    if cfg.with_freestyle {
        inc.push("../blender/freestyle".into());
    }
    if cfg.with_gmp {
        inc.push("${GMP_INCLUDE_DIRS}".into());
    }
    if cfg.with_buildinfo {
        // Generated buildinfo.h lives in the binary dir.
        inc.push("${CMAKE_CURRENT_BINARY_DIR}".into());
    }
    inc
}

/// Compile definitions added by this file, in order.
pub fn compile_definitions(cfg: &CreatorCmakeConfig) -> Vec<String> {
    let mut defs = Vec::new();
    let mut push = |cond: bool, name: &str| {
        if cond {
            defs.push(name.to_string());
        }
    };
    push(cfg.have_feenableexcept, "HAVE_FEENABLEEXCEPT");
    push(cfg.with_strsize_debug, "WITH_STRSIZE_DEBUG");
    push(cfg.with_libmv, "WITH_LIBMV");
    push(cfg.with_cycles, "WITH_CYCLES");
    push(cfg.with_opengl_backend, "WITH_OPENGL_BACKEND");
    push(cfg.with_vulkan_backend, "WITH_VULKAN_BACKEND");
    push(cfg.with_renderdoc, "WITH_RENDERDOC");
    // Note the rename: WITH_CODEC_FFMPEG defines WITH_FFMPEG here.
    push(cfg.with_codec_ffmpeg, "WITH_FFMPEG");
    push(cfg.with_python, "WITH_PYTHON");
    push(cfg.with_python && cfg.with_python_security, "WITH_PYTHON_SECURITY");
    push(cfg.with_headless, "WITH_HEADLESS");
    push(cfg.with_sdl, "WITH_SDL");
    push(cfg.with_input_ndof, "WITH_INPUT_NDOF");
    push(cfg.with_binreloc, "WITH_BINRELOC");
    push(cfg.with_freestyle, "WITH_FREESTYLE");
    push(cfg.with_xr_openxr, "WITH_XR_OPENXR");
    push(cfg.with_gmp, "WITH_GMP");
    // The malloc-proxy option defines WITH_TBB_MALLOC for creator.cc.
    push(cfg.with_tbb_malloc_proxy, "WITH_TBB_MALLOC");
    if cfg.is_windows() {
        defs.push(format!("BLEN_VER_RC_STR=\"{}\"", cfg.blender_version));
        defs.push(format!("BLEN_VER_RC_1={}", cfg.version_major));
        defs.push(format!("BLEN_VER_RC_2={}", cfg.version_minor));
        defs.push(format!("BLEN_VER_RC_3={}", cfg.version_patch));
        defs.push("BLEN_VER_RC_4=0".into());
    }
    push(cfg.with_buildinfo, "WITH_BUILDINFO");
    push(cfg.with_buildinfo, "WITH_BUILDINFO_HEADER");
    push(cfg.with_python_module, "WITH_PYTHON_MODULE");
    // Added late, at the USD registry section.
    push(cfg.with_usd, "WITH_USD");
    defs
}

pub const BASE_LIBRARIES: &[&str] = &[
    "bf::blenkernel",
    "bf::blenlib",
    "bf::bmesh",
    "bf_compositor",
    "bf::depsgraph",
    "bf::dna",
    "bf::functions",
    "bf::gpu",
    "bf::imbuf",
    "bf::imbuf::movie",
    "bf::intern::clog",
    "bf::intern::guardedalloc",
    "bf::render",
    "bf::sequencer",
    "bf::windowmanager",
    "bf::dependencies::opencolorio",
];

/// `LIB` in link order. With TBB, `bf_blenkernel` and the TBB
/// libraries are inserted at the very front so TBB initialises before
/// MKL (via OpenImageDenoise); the CPU-check library, when enabled,
/// links before everything else in the executable target.
pub fn link_libraries(cfg: &CreatorCmakeConfig) -> Vec<String> {
    let mut lib: Vec<String> = Vec::new();
    if cfg.with_cpu_check && !cfg.with_python_module {
        lib.push("blender_cpu_check".into());
    }
    if cfg.with_tbb {
        lib.push("bf_blenkernel".into());
        lib.push("${TBB_LIBRARIES}".into());
    }
    lib.extend(BASE_LIBRARIES.iter().map(|s| s.to_string()));
    if cfg.is_windows() && cfg.with_tbb_malloc_proxy {
        lib.push("${TBB_MALLOC_LIBRARIES}".into());
    }
    lib
}

/// Extra link directories: TBB (for the `tbbmalloc_proxy.lib` pragma)
/// and MaterialX (so `usd_ms` finds it before install copies it).
pub fn link_directories(cfg: &CreatorCmakeConfig) -> Vec<String> {
    let mut dirs = Vec::new();
    if cfg.with_tbb && cfg.is_windows() {
        dirs.push("${LIBDIR}/tbb/lib".into());
    }
    if cfg.with_usd && cfg.libdir.is_some() {
        dirs.push("${LIBDIR}/materialx/lib".into());
    }
    dirs
}

/// `SRC` for the blender target.
pub fn target_sources(cfg: &CreatorCmakeConfig) -> Vec<String> {
    let mut src = vec![
        "creator.cc".to_string(),
        "creator_args.cc".into(),
        "creator_signals.cc".into(),
        "creator_intern.h".into(),
    ];
    if cfg.generator.starts_with("Visual Studio") {
        src.push("${CMAKE_SOURCE_DIR}/tools/utils_ide/natvis/Blender.natvis".into());
    }
    if cfg.is_windows() {
        src.push("${CMAKE_SOURCE_DIR}/release/windows/icons/winblender.rc".into());
        if !cfg.with_windows_external_manifest {
            src.push("${CMAKE_BINARY_DIR}/blender.exe.manifest".into());
        }
    }
    if cfg.with_buildinfo {
        src.push("buildinfo.c".into());
    }
    src
}

// ---------------------------------------------------------------------
// Build-info generation
// ---------------------------------------------------------------------

/// The build-info header generation plan. A fatal configure error
/// when the fake header exists (it must never be created; its
/// perpetual absence is what forces regeneration every build).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildInfoPlan {
    Disabled,
    FatalFakeHeaderExists,
    Generate {
        /// Static header from `buildinfo_static.h.in` (platform, type,
        /// flags, system), with short-file-macro prefix stripping.
        static_header: &'static str,
        /// Per-build header from `buildinfo.cmake` (date/time/hash).
        dynamic_header: &'static str,
        strip_file_macro_prefix: bool,
        /// Also build `buildinfoobj` object library for tests.
        object_library: bool,
        target_depends_on_buildinfo: bool,
    },
}

pub fn buildinfo_plan(cfg: &CreatorCmakeConfig) -> BuildInfoPlan {
    if !cfg.with_buildinfo {
        return BuildInfoPlan::Disabled;
    }
    if cfg.buildinfo_fake_header_exists {
        return BuildInfoPlan::FatalFakeHeaderExists;
    }
    BuildInfoPlan::Generate {
        static_header: "buildinfo_static.h",
        dynamic_header: "buildinfo.h",
        strip_file_macro_prefix: cfg.with_compiler_short_file_macro,
        object_library: true,
        target_depends_on_buildinfo: true,
    }
}

// ---------------------------------------------------------------------
// Targets
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind {
    Executable,
    /// `bpy/__init__` shared module (MODULE, not SHARED: macOS).
    PythonModule,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetPlan {
    pub kind: TargetKind,
    pub output_name: String,
    pub prefix: String,
    pub suffix: Option<String>,
    pub output_directory: Option<String>,
    pub macos_bundle: bool,
    pub properties: Vec<(String, String)>,
}

pub fn blender_target(cfg: &CreatorCmakeConfig, multi_config_generator: bool) -> TargetPlan {
    if cfg.with_python_module {
        let dir = if multi_config_generator {
            "${CMAKE_BINARY_DIR}/bin/$<CONFIG>/bpy"
        } else {
            "${CMAKE_BINARY_DIR}/bin/bpy"
        };
        TargetPlan {
            kind: TargetKind::PythonModule,
            output_name: "__init__".into(),
            prefix: String::new(),
            suffix: if cfg.is_windows() { Some(".pyd".into()) } else { None },
            output_directory: Some(dir.into()),
            macos_bundle: cfg.is_macos(),
            properties: Vec::new(),
        }
    } else {
        let mut properties = Vec::new();
        if cfg.is_macos() {
            properties.push(("OUTPUT_NAME".into(), "Blender".into()));
            properties.push((
                "MACOSX_BUNDLE_SHORT_VERSION_STRING".into(),
                format!("{}.{}", cfg.blender_version, cfg.version_patch),
            ));
            properties.push(("XCODE_ATTRIBUTE_SKIP_INSTALL".into(), "NO".into()));
        }
        if cfg.is_windows() {
            properties.push(("VS_GLOBAL_VcpkgEnabled".into(), "false".into()));
            properties.push(("PDB_NAME".into(), "blender_private".into()));
            properties.push(("VS_USER_PROPS".into(), "blender.Cpp.user.props".into()));
        }
        TargetPlan {
            kind: TargetKind::Executable,
            output_name: if cfg.is_macos() { "Blender".into() } else { "blender".into() },
            prefix: String::new(),
            suffix: None,
            output_directory: None,
            macos_bundle: cfg.is_macos(),
            properties,
        }
    }
}

/// The Windows launcher target (not built for the Python module).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherPlan {
    pub sources: Vec<String>,
    pub compile_definitions: Vec<String>,
    pub link_libraries: Vec<String>,
}

pub fn launcher_target(cfg: &CreatorCmakeConfig) -> Option<LauncherPlan> {
    if !cfg.is_windows() || cfg.with_python_module {
        return None;
    }
    let mut sources = vec![
        "blender_launcher_win32.c".to_string(),
        "${CMAKE_SOURCE_DIR}/release/windows/icons/winblender.rc".into(),
    ];
    if !cfg.with_windows_external_manifest {
        sources.push("${CMAKE_BINARY_DIR}/blender.exe.manifest".into());
    }
    Some(LauncherPlan {
        sources,
        compile_definitions: vec!["_UNICODE".into(), "UNICODE".into()],
        link_libraries: vec!["Pathcch.lib".into()],
    })
}

/// Post-build hint telling the developer how to install runtime
/// files, for Makefile/Ninja generators only.
pub fn post_build_install_hint(cfg: &CreatorCmakeConfig) -> Option<String> {
    let cmd = if cfg.generator.contains("Makefiles") {
        "make install"
    } else if cfg.generator.contains("Ninja") {
        "ninja install"
    } else {
        return None;
    };
    Some(format!(
        "Run: \"{cmd}\" to copy runtime files and scripts to: {}/{}",
        cfg.install_prefix,
        target_dirs(cfg).ver
    ))
}

// ---------------------------------------------------------------------
// Install destinations
// ---------------------------------------------------------------------

/// `TARGETDIR_*` values for this platform/configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetDirs {
    pub bpy: Option<String>,
    pub ver: String,
    pub lib: Option<String>,
    pub text: Option<String>,
    pub exe: Option<String>,
    pub ver_libs: String,
    pub site_packages: String,
}

pub fn target_dirs(cfg: &CreatorCmakeConfig) -> TargetDirs {
    let v = &cfg.blender_version;
    let (bpy, ver, lib, text, exe, ver_libs) = match cfg.platform {
        Platform::Linux => {
            if cfg.with_python_module {
                if cfg.with_install_portable {
                    (Some("bpy".into()), format!("bpy/{v}"), Some("bpy/lib".into()), None, None, None)
                } else {
                    (
                        Some(format!("{}/bpy", cfg.python_site_packages)),
                        format!("{}/bpy/{v}", cfg.python_site_packages),
                        Some(format!("{}/bpy/lib", cfg.python_site_packages)),
                        None,
                        None,
                        None,
                    )
                }
            } else if cfg.with_install_portable {
                (None, v.clone(), Some("lib".into()), Some(".".into()), None, None)
            } else {
                let ver_libs = match &cfg.cmake_install_libdir {
                    Some(libdir) => format!("{libdir}/blender/{v}"),
                    None => format!("lib/blender/{v}"),
                };
                (
                    None,
                    format!("share/blender/{v}"),
                    None,
                    Some("share/doc/blender".into()),
                    None,
                    Some(ver_libs),
                )
            }
        }
        Platform::Windows => {
            if cfg.with_python_module {
                let prefix = "${CMAKE_INSTALL_PREFIX_WITH_CONFIG}";
                (
                    Some(format!("{prefix}/bpy")),
                    format!("{prefix}/bpy/{v}"),
                    // DLLs sit beside __init__.pyd or it will not load.
                    Some(format!("{prefix}/bpy")),
                    None,
                    Some(format!("{prefix}/bpy")),
                    None,
                )
            } else {
                (
                    None,
                    v.clone(),
                    Some("blender.shared".into()),
                    Some(".".into()),
                    Some(".".into()),
                    None,
                )
            }
        }
        Platform::MacOs => {
            if cfg.with_python_module {
                if cfg.with_install_portable {
                    (Some("bpy".into()), format!("bpy/{v}"), Some("bpy/lib".into()), None, None, None)
                } else {
                    (
                        Some(format!("{}/bpy", cfg.python_site_packages)),
                        format!("{}/bpy/{v}", cfg.python_site_packages),
                        Some(format!("{}/bpy/lib", cfg.python_site_packages)),
                        None,
                        None,
                        None,
                    )
                }
            } else {
                (
                    None,
                    format!("Blender.app/Contents/Resources/{v}"),
                    Some("Blender.app/Contents/Resources/lib".into()),
                    Some("Blender.app/Contents/Resources/text".into()),
                    None,
                    None,
                )
            }
        }
    };
    let site_packages = if cfg.is_windows() {
        format!("{ver}/python/lib/site-packages")
    } else {
        format!("{ver}/python/lib/python{}/site-packages", cfg.python_version)
    };
    TargetDirs {
        bpy,
        ver_libs: ver_libs.unwrap_or_else(|| ver.clone()),
        ver,
        lib,
        text,
        exe,
        site_packages,
    }
}

/// `BLENDER_BIN` relative path used by the man-page step.
pub fn blender_bin(cfg: &CreatorCmakeConfig) -> Option<&'static str> {
    match cfg.platform {
        Platform::Windows if !cfg.with_python_module => Some("blender.exe"),
        Platform::MacOs => Some("bin/blender"),
        Platform::Linux if cfg.with_install_portable && !cfg.with_python_module => Some("blender"),
        Platform::Linux if !cfg.with_python_module => Some("bin/blender"),
        _ => None,
    }
}

/// Exclusion patterns of the `install_dir` helper function.
pub const INSTALL_DIR_EXCLUDES: &[&str] = &[
    ".git", ".gitignore", ".gitea", ".github", ".arcconfig", "*.pyc", "*.pyo",
    "*.orig", "*.rej", "__pycache__", "__MACOSX", ".DS_Store",
    "config-${PYTHON_VERSION}/*.a", "lib2to3", "tkinter",
    "lib-dynload/_tkinter.*", "idlelib", "test", "turtledemo", "turtle.py",
    "wininst*.exe",
];

// ---------------------------------------------------------------------
// Install rules
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallKind {
    Directory,
    Files,
    Programs,
    Targets,
    /// Windows shared-library manifest entry (side-by-side assembly).
    WindowsSharedManifest,
    Script,
    Code,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallConfig {
    All,
    Release,
    Debug,
    ReleaseLike, // Release;RelWithDebInfo;MinSizeRel
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallRule {
    pub kind: InstallKind,
    pub source: String,
    pub destination: String,
    pub config: InstallConfig,
    pub excludes: Vec<String>,
    pub rename: Option<String>,
    pub optional: bool,
}

impl InstallRule {
    fn new(kind: InstallKind, source: impl Into<String>, destination: impl Into<String>) -> Self {
        InstallRule {
            kind,
            source: source.into(),
            destination: destination.into(),
            config: InstallConfig::All,
            excludes: Vec::new(),
            rename: None,
            optional: false,
        }
    }
    fn config(mut self, config: InstallConfig) -> Self {
        self.config = config;
        self
    }
}

/// Generic (all-platform) install rules: scripts, fonts, locale,
/// color management, extensions, icons, studio lights, assets, text
/// files, plus the glTF bridge programs beside their dependencies.
pub fn generic_install_rules(cfg: &CreatorCmakeConfig) -> Vec<InstallRule> {
    let dirs = target_dirs(cfg);
    let mut rules = Vec::new();
    if cfg.with_python {
        let freestyle_exclude = if cfg.with_freestyle { "_freestyle/*" } else { "freestyle/*" };
        let mut scripts = InstallRule::new(
            InstallKind::Directory,
            "${CMAKE_SOURCE_DIR}/scripts",
            dirs.ver.clone(),
        );
        scripts.excludes = [
            ".git", ".gitignore", ".gitea", ".github", ".arcconfig", "__pycache__",
            "site", freestyle_exclude, "addons_core/bl_pkg/Makefile",
            "addons_core/bl_pkg/tests", "addons_core/bl_pkg/example_extension",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        rules.push(scripts);
        if cfg.with_python_module {
            let mut rule = InstallRule::new(
                InstallKind::Files,
                "${CMAKE_SOURCE_DIR}/scripts/site/sitecustomize.py",
                format!("{}/scripts/startup", dirs.ver),
            );
            rule.rename = Some("bpy_site_customize.py".into());
            rules.push(rule);
        } else if cfg.with_python_install {
            rules.push(InstallRule::new(
                InstallKind::Files,
                "${CMAKE_SOURCE_DIR}/scripts/site/sitecustomize.py",
                dirs.site_packages.clone(),
            ));
        }
        // glTF bridge libraries: portable/module installs bundle them
        // with the other libraries, system installs beside the add-on.
        let bridge_dir = if cfg.with_install_portable || cfg.with_python_module {
            dirs.lib.clone().unwrap_or_else(|| dirs.ver.clone())
        } else {
            format!("{}/scripts/addons_core/io_scene_gltf2", dirs.ver_libs)
        };
        for (enabled, target) in [
            (cfg.with_draco, "bf_intern_draco_bridge"),
            (cfg.with_meshoptimizer, "bf_intern_meshopt_bridge"),
            (cfg.with_ktx, "bf_intern_ktx_bridge"),
        ] {
            if enabled {
                rules.push(InstallRule::new(
                    InstallKind::Programs,
                    format!("$<TARGET_FILE:{target}>"),
                    bridge_dir.clone(),
                ));
            }
        }
    }
    rules.push(InstallRule::new(
        InstallKind::Directory,
        "${CMAKE_SOURCE_DIR}/release/datafiles/fonts",
        format!("{}/datafiles", dirs.ver),
    ));
    if cfg.with_international {
        rules.push(InstallRule::new(
            InstallKind::Files,
            "${CMAKE_SOURCE_DIR}/locale/languages",
            format!("{}/datafiles/locale", dirs.ver),
        ));
        rules.push(InstallRule::new(
            InstallKind::Files,
            "${CMAKE_SOURCE_DIR}/locale/<lang>.mo (per language, msgfmt)",
            format!("{}/datafiles/locale/<lang>/LC_MESSAGES", dirs.ver),
        ));
    }
    rules.push(InstallRule::new(
        InstallKind::Directory,
        "${CMAKE_SOURCE_DIR}/release/datafiles/colormanagement",
        format!("{}/datafiles", dirs.ver),
    ));
    if let Some(text_dir) = &dirs.text {
        let mut text_files = vec!["${CMAKE_BINARY_DIR}/release/text/readme.html".to_string()];
        if cfg.with_install_copyright {
            text_files.push("${CMAKE_SOURCE_DIR}/release/text/copyright.txt".into());
        }
        for file in text_files {
            rules.push(InstallRule::new(InstallKind::Files, file, text_dir.clone()));
        }
        rules.push(InstallRule::new(
            InstallKind::Directory,
            "${CMAKE_SOURCE_DIR}/release/license",
            text_dir.clone(),
        ));
    }
    rules.push(InstallRule::new(
        InstallKind::Directory,
        "${CMAKE_SOURCE_DIR}/release/extensions",
        dirs.ver.clone(),
    ));
    rules.push(InstallRule::new(
        InstallKind::Files,
        "${CMAKE_SOURCE_DIR}/release/datafiles/icons/<ICON_GEOM_NAMES>.dat",
        format!("{}/datafiles/icons", dirs.ver),
    ));
    rules.push(InstallRule::new(
        InstallKind::Directory,
        "${CMAKE_SOURCE_DIR}/release/datafiles/studiolights",
        format!("{}/datafiles", dirs.ver),
    ));
    if cfg.asset_bundle_exists {
        rules.push(InstallRule::new(
            InstallKind::Directory,
            "${CMAKE_SOURCE_DIR}/assets/",
            format!("{}/datafiles/assets", dirs.ver),
        ));
    }
    rules
}

/// USD registry/data and MaterialX library installs. USD data is
/// installed whenever a library dir exists, even if Blender itself
/// does not use USD (the bundled Python module needs it).
pub fn usd_materialx_install_rules(cfg: &CreatorCmakeConfig) -> Vec<InstallRule> {
    let dirs = target_dirs(cfg);
    let mut rules = Vec::new();
    let Some(lib) = &dirs.lib else { return rules };
    if cfg.libdir.is_none() {
        return rules;
    }
    if cfg.with_usd {
        let usd_dll = cfg.lib_file_exists("usd/lib/usd_usd_ms.dll")
            || cfg.lib_file_exists("usd/lib/usd_ms.dll");
        if cfg.is_windows() && usd_dll {
            rules.push(InstallRule::new(InstallKind::Directory, "${USD_LIBRARY_DIR}/usd", lib.clone()));
            rules.push(InstallRule::new(
                InstallKind::Directory,
                "${LIBDIR}/usd/plugin/usd/",
                "blender.shared/usd",
            ));
        } else if cfg.usd_python_support {
            rules.push(InstallRule::new(InstallKind::Directory, "${USD_LIBRARY_DIR}/usd", lib.clone()));
            rules.push(InstallRule::new(
                InstallKind::Directory,
                "${LIBDIR}/usd/plugin/usd/",
                format!("{lib}/usd"),
            ));
        } else {
            rules.push(InstallRule::new(
                InstallKind::Directory,
                "${USD_LIBRARY_DIR}/usd",
                format!("{}/datafiles", dirs.ver),
            ));
            rules.push(InstallRule::new(
                InstallKind::Directory,
                "${LIBDIR}/usd/plugin/usd/",
                format!("{}/datafiles/usd", dirs.ver),
            ));
        }
        if cfg.is_windows() {
            for (probe, release, debug) in [
                ("usd/lib/usd_usd_ms.dll", "usd/lib/usd_usd_ms.dll", "usd/lib/usd_usd_ms_d.dll"),
                ("usd/lib/usd_ms.dll", "usd/lib/usd_ms.dll", "usd/lib/usd_ms_d.dll"),
            ] {
                if cfg.lib_file_exists(probe) {
                    rules.push(windows_dll_rule(release, InstallConfig::Release));
                    rules.push(windows_dll_rule(debug, InstallConfig::Debug));
                }
            }
        }
    }
    if cfg.with_materialx {
        rules.push(InstallRule::new(
            InstallKind::Directory,
            "${LIBDIR}/materialx/libraries",
            format!("{lib}/materialx"),
        ));
    }
    if cfg.is_windows() && cfg.with_cycles_device_hiprt {
        rules.push(windows_dll_rule("hiprt/bin/hiprt${HIPRT_VERSION}64.dll", InstallConfig::All));
    }
    rules
}

fn windows_dll_rule(relative: &str, config: InstallConfig) -> InstallRule {
    InstallRule::new(
        InstallKind::WindowsSharedManifest,
        format!("${{LIBDIR}}/{relative}"),
        "blender.shared",
    )
    .config(config)
}

/// One Windows shared-library manifest entry: release/debug file pair
/// (either may be absent), gated on an `EXISTS` probe of the release
/// file when `probe` is set.
pub struct WindowsDllGroup {
    pub probe: Option<&'static str>,
    pub release: &'static [&'static str],
    pub debug: &'static [&'static str],
    /// Install both sets for every configuration (`ALL` upstream).
    pub all_configs: bool,
}

const fn dll(
    probe: Option<&'static str>,
    release: &'static [&'static str],
    debug: &'static [&'static str],
) -> WindowsDllGroup {
    WindowsDllGroup { probe, release, debug, all_configs: false }
}

/// The Windows DLL manifest table (generic section plus the main
/// Windows install section), in upstream order.
pub const WINDOWS_DLL_GROUPS: &[WindowsDllGroup] = &[
    dll(Some("jolt/bin/jolt.dll"), &["jolt/bin/jolt.dll"], &["jolt/bin/jolt_d.dll"]),
    dll(
        Some("opentimelineio/lib/opentime.dll"),
        &["opentimelineio/lib/opentime.dll", "opentimelineio/lib/opentimelineio.dll"],
        &["opentimelineio/lib/opentime_d.dll", "opentimelineio/lib/opentimelineio_d.dll"],
    ),
    dll(Some("ceres/bin/ceres.dll"), &["ceres/bin/ceres.dll"], &["ceres/bin/ceres-debug.dll"]),
    dll(
        Some("osl/bin/oslquery.dll"),
        &["osl/bin/oslquery.dll", "osl/bin/oslcomp.dll", "osl/bin/oslexec.dll", "osl/bin/oslnoise.dll"],
        &["osl/bin/oslquery_d.dll", "osl/bin/oslcomp_d.dll", "osl/bin/oslexec_d.dll", "osl/bin/oslnoise_d.dll"],
    ),
    dll(
        Some("opencolorio/bin/opencolorio_2_4.dll"),
        &["opencolorio/bin/opencolorio_2_4.dll"],
        &["opencolorio/bin/opencolorio_d_2_4.dll"],
    ),
    dll(
        Some("opencolorio/bin/opencolorio_2_5.dll"),
        &["opencolorio/bin/opencolorio_2_5.dll"],
        &["opencolorio/bin/opencolorio_d_2_5.dll"],
    ),
    dll(Some("openjph/bin/openjph.0.25.dll"), &["openjph/bin/openjph.0.25.dll"], &["openjph/bin/openjph.0.25d.dll"]),
    WindowsDllGroup {
        probe: Some("aom/bin/aom.dll"),
        release: &["aom/bin/aom.dll"],
        debug: &[],
        all_configs: true,
    },
    dll(
        Some("OpenImageDenoise/bin/openimagedenoise.dll"),
        &[
            "OpenImageDenoise/bin/OpenImageDenoise.dll",
            "OpenImageDenoise/bin/OpenImageDenoise_core.dll",
            "OpenImageDenoise/bin/OpenImageDenoise_device_cpu.dll",
        ],
        &[],
    ),
    dll(Some("OpenImageDenoise/bin/OpenImageDenoise_device_sycl.dll"),
        &["OpenImageDenoise/bin/OpenImageDenoise_device_sycl.dll"], &[]),
    dll(Some("OpenImageDenoise/bin/OpenImageDenoise_device_hip.dll"),
        &["OpenImageDenoise/bin/OpenImageDenoise_device_hip.dll"], &[]),
    dll(Some("OpenImageDenoise/bin/OpenImageDenoise_device_cuda.dll"),
        &["OpenImageDenoise/bin/OpenImageDenoise_device_cuda.dll"], &[]),
    // Main Windows section.
    dll(None, &["vulkan/bin/vulkan-1.dll"], &[]),
    dll(Some("fftw3/lib/fftw3.dll"), &["fftw3/lib/fftw3.dll", "fftw3/lib/fftw3f.dll"], &[]),
    dll(
        Some("openexr/bin/Iex.dll"),
        &[
            "openexr/bin/Iex.dll", "openexr/bin/IlmThread.dll", "openexr/bin/OpenEXR.dll",
            "openexr/bin/OpenEXRCore.dll", "openexr/bin/OpenEXRUtil.dll", "imath/bin/imath.dll",
        ],
        &[
            "openexr/bin/Iex_d.dll", "openexr/bin/IlmThread_d.dll", "openexr/bin/OpenEXR_d.dll",
            "openexr/bin/OpenEXRCore_d.dll", "openexr/bin/OpenEXRUtil_d.dll", "imath/bin/imath_d.dll",
        ],
    ),
    dll(
        Some("openimageio/bin/openimageio.dll"),
        &["openimageio/bin/openimageio.dll", "openimageio/bin/openimageio_util.dll"],
        &["openimageio/bin/openimageio_d.dll", "openimageio/bin/openimageio_util_d.dll"],
    ),
    dll(None, &["gmp/lib/gmp-10.dll", "gmp/lib/libgmpxx.dll"], &["gmp/lib/libgmpxx_d.dll"]),
    dll(None, &["draco/bin/draco.dll"], &["draco/bin/draco_d.dll"]),
    dll(None, &["epoxy/bin/epoxy-0.dll"], &[]),
    dll(
        Some("materialx/bin/MaterialXRender.dll"),
        &[
            "materialx/bin/MaterialXCore.dll", "materialx/bin/MaterialXFormat.dll",
            "materialx/bin/MaterialXGenGlsl.dll", "materialx/bin/MaterialXGenMdl.dll",
            "materialx/bin/MaterialXGenOsl.dll", "materialx/bin/MaterialXGenShader.dll",
            "materialx/bin/MaterialXRender.dll", "materialx/bin/MaterialXRenderGlsl.dll",
            "materialx/bin/MaterialXRenderHw.dll", "materialx/bin/MaterialXRenderOsl.dll",
        ],
        &[
            "materialx/bin/MaterialXCore_d.dll", "materialx/bin/MaterialXFormat_d.dll",
            "materialx/bin/MaterialXGenGlsl_d.dll", "materialx/bin/MaterialXGenMdl_d.dll",
            "materialx/bin/MaterialXGenOsl_d.dll", "materialx/bin/MaterialXGenShader_d.dll",
            "materialx/bin/MaterialXRender_d.dll", "materialx/bin/MaterialXRenderGlsl_d.dll",
            "materialx/bin/MaterialXRenderHw_d.dll", "materialx/bin/MaterialXRenderOsl_d.dll",
        ],
    ),
    dll(Some("materialx/bin/MaterialXGenMsl.dll"),
        &["materialx/bin/MaterialXGenMsl.dll"], &["materialx/bin/MaterialXGenMsl_d.dll"]),
    dll(None, &["ktx/bin/ktx.dll"], &[]),
    dll(None, &["meshoptimizer/bin/meshoptimizer.dll"], &["meshoptimizer/bin/meshoptimizer_d.dll"]),
    dll(None, &["openal/lib/OpenAL32.dll"], &[]),
    dll(None, &["openvdb/bin/openvdb.dll"], &["openvdb/bin/openvdb_d.dll"]),
    dll(None, &["sdl/bin/SDL3.dll"], &[]),
    dll(None, &["shaderc/bin/shaderc_shared.dll"], &[]),
    dll(
        Some("ffmpeg/lib/avfilter-10.dll"),
        &[
            "ffmpeg/lib/avfilter-10.dll", "ffmpeg/lib/avdevice-61.dll",
            "ffmpeg/lib/avformat-61.dll", "ffmpeg/lib/avutil-59.dll",
            "ffmpeg/lib/swresample-5.dll", "ffmpeg/lib/swscale-8.dll",
        ],
        &[],
    ),
    dll(Some("ffmpeg/lib/avcodec-62.dll"), &["ffmpeg/lib/avcodec-62.dll"], &[]),
    dll(Some("ffmpeg/lib/avcodec-61.dll"), &["ffmpeg/lib/avcodec-61.dll"], &[]),
    dll(
        Some("tbb/bin/tbb12.dll"),
        &["tbb/bin/tbb12.dll", "tbb/bin/tbbmalloc.dll"],
        &["tbb/bin/tbb12_debug.dll", "tbb/bin/tbbmalloc_debug.dll"],
    ),
    dll(None, &["sndfile/lib/sndfile.dll"], &[]),
    dll(None, &["audaspace/lib/audaspace.dll", "audaspace/lib/audaspace-c.dll", "audaspace/lib/audaspace-py.dll"], &[]),
];

/// Windows DLL install rules after `EXISTS` probing. The TBB group
/// falls back to the pre-4.4 `tbb.dll` names when `tbb12.dll` is
/// absent, and the malloc-proxy DLLs are added when that option is on.
pub fn windows_dll_install_rules(cfg: &CreatorCmakeConfig) -> Vec<InstallRule> {
    if !cfg.is_windows() {
        return Vec::new();
    }
    let mut rules = Vec::new();
    for group in WINDOWS_DLL_GROUPS {
        if let Some(probe) = group.probe {
            if !cfg.lib_file_exists(probe) {
                // TBB fallback naming for older library bundles.
                if probe == "tbb/bin/tbb12.dll" {
                    rules.push(windows_dll_rule("tbb/bin/tbb.dll", InstallConfig::Release));
                    rules.push(windows_dll_rule("tbb/bin/tbbmalloc.dll", InstallConfig::Release));
                    rules.push(windows_dll_rule("tbb/bin/tbb_debug.dll", InstallConfig::Debug));
                    rules.push(windows_dll_rule("tbb/bin/tbbmalloc_debug.dll", InstallConfig::Debug));
                }
                continue;
            }
        }
        let (release_config, debug_config) = if group.all_configs {
            (InstallConfig::All, InstallConfig::All)
        } else {
            (InstallConfig::Release, InstallConfig::Debug)
        };
        for file in group.release {
            rules.push(windows_dll_rule(file, release_config));
        }
        for file in group.debug {
            rules.push(windows_dll_rule(file, debug_config));
        }
    }
    if cfg.with_tbb_malloc_proxy {
        rules.push(windows_dll_rule("tbb/bin/tbbmalloc_proxy.dll", InstallConfig::Release));
        rules.push(windows_dll_rule("tbb/bin/tbbmalloc_proxy_debug.dll", InstallConfig::Debug));
    }
    rules
}

/// Platform-specific install rules: executable/module placement,
/// desktop integration, bundled Python, thumbnailer, system-info
/// script, and (Windows) PDB files.
pub fn platform_install_rules(cfg: &CreatorCmakeConfig) -> Vec<InstallRule> {
    let dirs = target_dirs(cfg);
    let mut rules = Vec::new();
    match cfg.platform {
        Platform::Linux => {
            if cfg.platform_bundled_libraries {
                if let Some(lib) = &dirs.lib {
                    rules.push(InstallRule::new(
                        InstallKind::Files,
                        "${PLATFORM_BUNDLED_LIBRARIES}",
                        lib.clone(),
                    ));
                }
            }
            if cfg.with_python_module {
                if let Some(bpy) = &dirs.bpy {
                    rules.push(InstallRule::new(InstallKind::Targets, "blender", bpy.clone()));
                }
            } else if cfg.with_install_portable {
                rules.push(InstallRule::new(InstallKind::Targets, "blender", "."));
                if cfg.with_cpu_check {
                    rules.push(InstallRule::new(InstallKind::Targets, "blender_cpu_check", "./lib"));
                }
                for file in [
                    "release/freedesktop/blender.desktop",
                    "release/freedesktop/icons/scalable/apps/blender.svg",
                    "release/freedesktop/icons/symbolic/apps/blender-symbolic.svg",
                ] {
                    rules.push(InstallRule::new(
                        InstallKind::Files,
                        format!("${{CMAKE_SOURCE_DIR}}/{file}"),
                        ".",
                    ));
                }
                if cfg.with_blender_thumbnailer {
                    rules.push(InstallRule::new(InstallKind::Targets, "blender-thumbnailer", "."));
                }
                if cfg.libdir.is_some() {
                    rules.push(InstallRule::new(
                        InstallKind::Programs,
                        "${CMAKE_SOURCE_DIR}/release/bin/blender-launcher",
                        ".",
                    ));
                }
            } else {
                rules.push(InstallRule::new(InstallKind::Targets, "blender", "./bin"));
                rules.push(InstallRule::new(
                    InstallKind::Files,
                    "${CMAKE_SOURCE_DIR}/release/freedesktop/blender.desktop",
                    "./share/applications",
                ));
                rules.push(InstallRule::new(
                    InstallKind::Files,
                    "${CMAKE_SOURCE_DIR}/release/freedesktop/org.blender.Blender.metainfo.xml",
                    "./share/metainfo",
                ));
                rules.push(InstallRule::new(
                    InstallKind::Files,
                    "${CMAKE_SOURCE_DIR}/release/freedesktop/icons/scalable/apps/blender.svg",
                    "./share/icons/hicolor/scalable/apps",
                ));
                rules.push(InstallRule::new(
                    InstallKind::Files,
                    "${CMAKE_SOURCE_DIR}/release/freedesktop/icons/symbolic/apps/blender-symbolic.svg",
                    "./share/icons/hicolor/symbolic/apps",
                ));
                if cfg.with_blender_thumbnailer {
                    rules.push(InstallRule::new(
                        InstallKind::Targets,
                        "blender-thumbnailer",
                        "./bin",
                    ));
                }
            }
            rules.extend(python_install_rules(cfg, &dirs));
            if cfg.with_python && cfg.with_python_install && cfg.with_install_portable {
                rules.push(InstallRule::new(
                    InstallKind::Programs,
                    "${CMAKE_BINARY_DIR}/release/freedesktop/scripts/blender-system-info.sh",
                    ".",
                ));
            }
        }
        Platform::Windows => {
            if cfg.with_windows_external_manifest {
                rules.push(InstallRule::new(
                    InstallKind::Files,
                    "${CMAKE_BINARY_DIR}/blender.exe.manifest",
                    ".",
                ));
            }
            // OSL Python module, per configuration.
            if cfg.lib_file_exists(&format!(
                "osl/lib/python{}/site-packages/oslquery",
                cfg.python_version
            )) {
                rules.push(
                    InstallRule::new(
                        InstallKind::Directory,
                        format!("${{LIBDIR}}/osl/lib/python{}/site-packages/oslquery", cfg.python_version),
                        dirs.site_packages.clone(),
                    )
                    .config(InstallConfig::ReleaseLike),
                );
                rules.push(
                    InstallRule::new(
                        InstallKind::Directory,
                        format!(
                            "${{LIBDIR}}/osl/lib/python{}_debug/site-packages/oslquery",
                            cfg.python_version
                        ),
                        dirs.site_packages.clone(),
                    )
                    .config(InstallConfig::Debug),
                );
            }
            rules.push(
                InstallRule::new(
                    InstallKind::Directory,
                    "${LIBDIR}/opencolorio/lib/site-packages/PyOpenColorIO",
                    dirs.site_packages.clone(),
                )
                .config(InstallConfig::ReleaseLike),
            );
            rules.push(
                InstallRule::new(
                    InstallKind::Directory,
                    "${LIBDIR}/opencolorio/lib/site-packages-debug/PyOpenColorIO",
                    dirs.site_packages.clone(),
                )
                .config(InstallConfig::Debug),
            );
            rules.extend(windows_dll_install_rules(cfg));
            if cfg.with_windows_release_pdb {
                let pdb = if cfg.with_windows_release_stripped_pdb {
                    "blender_public.pdb (stripped via pdbcopy)"
                } else {
                    "blender_private.pdb"
                };
                rules.push(InstallRule::new(InstallKind::Files, pdb, "."));
            }
            rules.extend(python_install_rules(cfg, &dirs));
            if cfg.with_system_audaspace {
                rules.push(InstallRule::new(
                    InstallKind::Files,
                    "${AUDASPACE_LIBRARIES}",
                    "blender.shared",
                ));
            }
            if !cfg.with_python_module {
                rules.push(InstallRule::new(
                    InstallKind::Programs,
                    "${CMAKE_BINARY_DIR}/release/windows/scripts/blender-system-info.cmd",
                    ".",
                ));
                if cfg.with_cycles {
                    rules.push(InstallRule::new(
                        InstallKind::Directory,
                        "${CMAKE_SOURCE_DIR}/intern/cycles",
                        format!("{}/scripts/addons_core/cycles", dirs.ver),
                    ));
                }
            }
            if cfg.with_blender_thumbnailer {
                rules.push(InstallRule::new(InstallKind::Targets, "blender-thumbnailer", "."));
            }
            if cfg.with_python_module {
                if let Some(bpy) = &dirs.bpy {
                    rules.push(InstallRule::new(InstallKind::Targets, "blender", bpy.clone()));
                }
            }
            if !cfg.with_python_module {
                rules.push(InstallRule::new(
                    InstallKind::Targets,
                    "blender blender-launcher (COMPONENT Blender)",
                    ".",
                ));
                if cfg.with_cpu_check {
                    rules.push(InstallRule::new(
                        InstallKind::Targets,
                        "blender_cpu_check (COMPONENT Blender)",
                        ".",
                    ));
                }
            }
        }
        Platform::MacOs => {
            rules.push(InstallRule::new(InstallKind::Targets, "blender", "."));
            rules.push(InstallRule::new(
                InstallKind::Files,
                "${CMAKE_SOURCE_DIR}/release/darwin/Blender.app/Contents/PkgInfo",
                "Blender.app/Contents",
            ));
            let mut resources = InstallRule::new(
                InstallKind::Directory,
                "${CMAKE_SOURCE_DIR}/release/darwin/Blender.app/Contents/Resources",
                "Blender.app/Contents",
            );
            resources.excludes =
                INSTALL_DIR_EXCLUDES.iter().map(|s| s.to_string()).collect();
            rules.push(resources);
            if cfg.with_blender_thumbnailer {
                rules.push(InstallRule::new(
                    InstallKind::Targets,
                    "blender-thumbnailer",
                    "./Blender.app/Contents/PlugIns",
                ));
            }
            if cfg.platform_bundled_libraries {
                if let Some(lib) = &dirs.lib {
                    rules.push(InstallRule::new(
                        InstallKind::Files,
                        "${PLATFORM_BUNDLED_LIBRARIES}",
                        lib.clone(),
                    ));
                }
            }
            if cfg.with_vulkan_backend {
                if let Some(lib) = &dirs.lib {
                    rules.push(InstallRule::new(
                        InstallKind::Files,
                        "${VULKAN_LIBRARY}",
                        lib.clone(),
                    ));
                }
            }
            rules.extend(python_install_rules(cfg, &dirs));
            if cfg.with_python_module {
                if let Some(bpy) = &dirs.bpy {
                    rules.push(InstallRule::new(InstallKind::Targets, "blender", bpy.clone()));
                }
            }
            if !cfg.with_python_module && cfg.with_python && cfg.with_python_install {
                rules.push(InstallRule::new(
                    InstallKind::Programs,
                    "${CMAKE_BINARY_DIR}/release/darwin/scripts/blender-system-info.sh",
                    "Blender.app/Contents/Resources",
                ));
            }
        }
    }
    rules
}

/// Bundled-Python install rules per platform.
fn python_install_rules(cfg: &CreatorCmakeConfig, dirs: &TargetDirs) -> Vec<InstallRule> {
    let mut rules = Vec::new();
    if !cfg.with_python {
        return rules;
    }
    match cfg.platform {
        Platform::Linux => {
            if !cfg.with_python_install {
                return rules;
            }
            rules.push(InstallRule::new(
                InstallKind::Programs,
                "${PYTHON_EXECUTABLE}",
                format!("{}/python/bin", dirs.ver),
            ));
            if cfg.libdir.is_none() {
                return rules;
            }
            let mut stdlib = InstallRule::new(
                InstallKind::Directory,
                format!("${{PYTHON_LIBPATH}}/python{}", cfg.python_version),
                format!("{}/python/lib", dirs.ver),
            );
            stdlib.excludes = INSTALL_DIR_EXCLUDES
                .iter()
                .map(|s| s.to_string())
                .chain(["site-packages/*".to_string()])
                .collect();
            rules.push(stdlib);
            rules.push(InstallRule::new(
                InstallKind::Files,
                "${PYTHON_INCLUDE_DIR}/pyconfig.h",
                format!("{}/python/include", dirs.ver),
            ));
            if cfg.with_python_install_numpy {
                for package in ["numpy", "Cython"] {
                    rules.push(InstallRule::new(
                        InstallKind::Directory,
                        format!("${{PYTHON_NUMPY_PATH}}/{package}"),
                        dirs.site_packages.clone(),
                    ));
                }
                rules.push(InstallRule::new(
                    InstallKind::Files,
                    "${PYTHON_NUMPY_PATH}/cython.py",
                    dirs.site_packages.clone(),
                ));
            }
            if cfg.with_usd {
                rules.push(InstallRule::new(
                    InstallKind::Directory,
                    "${USD_LIBRARY_DIR}/python/",
                    dirs.site_packages.clone(),
                ));
            }
            if cfg.with_python_install_zstandard {
                rules.push(InstallRule::new(
                    InstallKind::Directory,
                    "${PYTHON_ZSTANDARD_PATH}/zstandard",
                    dirs.site_packages.clone(),
                ));
            }
            if cfg.with_python_install_requests {
                for package in
                    ["requests", "certifi", "chardet", "charset_normalizer", "idna", "urllib3"]
                {
                    rules.push(InstallRule::new(
                        InstallKind::Directory,
                        format!("${{PYTHON_REQUESTS_PATH}}/{package}"),
                        dirs.site_packages.clone(),
                    ));
                }
            }
        }
        Platform::Windows => {
            if !cfg.with_python_install && !cfg.with_python_module {
                return rules;
            }
            rules.push(InstallRule::new(
                InstallKind::Directory,
                "${LIBDIR}/python",
                format!("{}/python", dirs.ver),
            ));
            let no_dots = cfg.python_version_no_dots();
            for dll in [
                format!("python/{no_dots}/bin/python{no_dots}.dll"),
                "python/bin/python3.dll".to_string(),
            ] {
                rules.push(windows_dll_rule(&dll, InstallConfig::Release));
            }
            // VFX Python modules when present in the library bundle.
            for probe in [
                format!(
                    "openimageio/lib/python{}/site-packages",
                    cfg.python_version
                ),
                "materialx/python/Release/MaterialX".to_string(),
                "openexr/python/Release/OpenEXR".to_string(),
            ] {
                if cfg.lib_file_exists(&probe) {
                    rules.push(InstallRule::new(
                        InstallKind::Directory,
                        format!("${{LIBDIR}}/{probe}"),
                        dirs.site_packages.clone(),
                    ));
                }
            }
            if cfg.lib_file_exists("openvdb/python/pyopenvdb.pyd") {
                rules.push(InstallRule::new(
                    InstallKind::Files,
                    "${LIBDIR}/openvdb/python/pyopenvdb.pyd",
                    dirs.site_packages.clone(),
                ));
            }
        }
        Platform::MacOs => {
            if cfg.with_python_module || cfg.with_python_framework {
                return rules;
            }
            let mut stdlib = InstallRule::new(
                InstallKind::Directory,
                format!("${{PYTHON_LIBPATH}}/python{}", cfg.python_version),
                format!("{}/python/lib", dirs.ver),
            );
            stdlib.excludes =
                INSTALL_DIR_EXCLUDES.iter().map(|s| s.to_string()).collect();
            rules.push(stdlib);
            rules.push(InstallRule::new(
                InstallKind::Programs,
                "${PYTHON_EXECUTABLE}",
                format!("{}/python/bin", dirs.ver),
            ));
            rules.push(InstallRule::new(
                InstallKind::Files,
                "${PYTHON_INCLUDE_DIR}/pyconfig.h",
                format!("{}/python/include", dirs.ver),
            ));
        }
    }
    rules
}

/// Python-module VFX site-packages installs for Unix builds using a
/// precompiled library bundle (Windows installs these already).
pub fn python_module_vfx_rules(
    cfg: &CreatorCmakeConfig,
    python_inside_libdir: bool,
) -> Vec<InstallRule> {
    let dirs = target_dirs(cfg);
    if !cfg.with_python_module || cfg.libdir.is_none() || cfg.is_windows() || !python_inside_libdir {
        return Vec::new();
    }
    let base = format!(
        "${{LIBDIR}}/python/lib/python{}/site-packages",
        cfg.python_version
    );
    let mut rules: Vec<InstallRule> = ["MaterialX", "OpenImageIO", "PyOpenColorIO", "pxr"]
        .iter()
        .map(|pkg| {
            InstallRule::new(
                InstallKind::Directory,
                format!("{base}/{pkg}"),
                dirs.site_packages.clone(),
            )
        })
        .collect();
    let mut osl = InstallRule::new(
        InstallKind::Directory,
        format!("{base}/oslquery"),
        dirs.site_packages.clone(),
    );
    osl.optional = true;
    rules.push(osl);
    let openvdb = if cfg.is_macos() {
        format!("openvdb.cpython-{}-darwin.so", cfg.python_version_no_dots())
    } else {
        format!(
            "openvdb.cpython-{}-${{CMAKE_SYSTEM_PROCESSOR}}-linux-gnu.so",
            cfg.python_version_no_dots()
        )
    };
    rules.push(InstallRule::new(
        InstallKind::Files,
        format!("{base}/{openvdb}"),
        dirs.site_packages,
    ));
    rules
}

/// Final steps: man-page generation (Linux executable builds with
/// docs enabled; only when the binary is newer than the page) and the
/// optional post-install script.
pub fn final_install_steps(cfg: &CreatorCmakeConfig) -> Vec<InstallRule> {
    let mut rules = Vec::new();
    if cfg.is_unix_not_apple() && !cfg.with_python_module && cfg.with_doc_manpage {
        rules.push(InstallRule::new(
            InstallKind::Code,
            "generate blender.1 via doc/manpage/blender.1.py when blender binary is newer",
            "${CMAKE_CURRENT_BINARY_DIR}/blender.1",
        ));
        let destination = if cfg.with_install_portable { "." } else { "./share/man/man1" };
        rules.push(InstallRule::new(
            InstallKind::Files,
            "${CMAKE_CURRENT_BINARY_DIR}/blender.1",
            destination,
        ));
    }
    if let Some(script) = &cfg.postinstall_script {
        rules.push(InstallRule::new(InstallKind::Script, script.clone(), ""));
    }
    rules
}

/// The complete ordered install plan.
pub fn install_plan(cfg: &CreatorCmakeConfig) -> Vec<InstallRule> {
    let mut rules = generic_install_rules(cfg);
    rules.extend(platform_install_rules(cfg));
    rules.extend(usd_materialx_install_rules(cfg));
    rules.extend(final_install_steps(cfg));
    rules
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linux_portable() -> CreatorCmakeConfig {
        CreatorCmakeConfig { with_install_portable: true, ..Default::default() }
    }

    #[test]
    fn definitions_reflect_feature_renames() {
        let cfg = CreatorCmakeConfig {
            with_codec_ffmpeg: true,
            with_tbb_malloc_proxy: true,
            with_python_security: false,
            ..Default::default()
        };
        let defs = compile_definitions(&cfg);
        assert!(defs.contains(&"WITH_FFMPEG".to_string()));
        assert!(defs.contains(&"WITH_TBB_MALLOC".to_string()));
        assert!(!defs.contains(&"WITH_PYTHON_SECURITY".to_string()));
        assert!(defs.contains(&"WITH_BUILDINFO_HEADER".to_string()));
    }

    #[test]
    fn tbb_and_cpu_check_link_first() {
        let cfg = CreatorCmakeConfig {
            with_tbb: true,
            with_cpu_check: true,
            ..Default::default()
        };
        let libs = link_libraries(&cfg);
        assert_eq!(libs[0], "blender_cpu_check");
        assert_eq!(libs[1], "bf_blenkernel");
        assert_eq!(libs[2], "${TBB_LIBRARIES}");
        // Python-module builds do not link the CPU check first.
        let module = CreatorCmakeConfig { with_python_module: true, ..cfg };
        assert_eq!(link_libraries(&module)[0], "bf_blenkernel");
    }

    #[test]
    fn target_dirs_per_platform() {
        let dirs = target_dirs(&linux_portable());
        assert_eq!(dirs.ver, "5.0");
        assert_eq!(dirs.lib.as_deref(), Some("lib"));
        let system = target_dirs(&CreatorCmakeConfig::default());
        assert_eq!(system.ver, "share/blender/5.0");
        assert_eq!(system.ver_libs, "lib/blender/5.0");
        let windows = target_dirs(&CreatorCmakeConfig {
            platform: Platform::Windows,
            ..Default::default()
        });
        assert_eq!(windows.lib.as_deref(), Some("blender.shared"));
        let mac = target_dirs(&CreatorCmakeConfig {
            platform: Platform::MacOs,
            ..Default::default()
        });
        assert_eq!(mac.ver, "Blender.app/Contents/Resources/5.0");
        let module = target_dirs(&CreatorCmakeConfig {
            with_python_module: true,
            with_install_portable: true,
            ..Default::default()
        });
        assert_eq!(module.ver, "bpy/5.0");
    }

    #[test]
    fn python_module_target_properties() {
        let cfg = CreatorCmakeConfig {
            platform: Platform::Windows,
            with_python_module: true,
            ..Default::default()
        };
        let target = blender_target(&cfg, false);
        assert_eq!(target.kind, TargetKind::PythonModule);
        assert_eq!(target.output_name, "__init__");
        assert_eq!(target.suffix.as_deref(), Some(".pyd"));
        assert!(launcher_target(&cfg).is_none());
        let exe = CreatorCmakeConfig { platform: Platform::Windows, ..Default::default() };
        let launcher = launcher_target(&exe).unwrap();
        assert_eq!(launcher.link_libraries, vec!["Pathcch.lib".to_string()]);
    }

    #[test]
    fn buildinfo_fake_header_is_fatal() {
        let cfg = CreatorCmakeConfig { buildinfo_fake_header_exists: true, ..Default::default() };
        assert_eq!(buildinfo_plan(&cfg), BuildInfoPlan::FatalFakeHeaderExists);
        let off = CreatorCmakeConfig { with_buildinfo: false, ..Default::default() };
        assert_eq!(buildinfo_plan(&off), BuildInfoPlan::Disabled);
        assert!(!target_sources(&off).contains(&"buildinfo.c".to_string()));
    }

    #[test]
    fn windows_dll_probing_and_tbb_fallback() {
        let mut cfg = CreatorCmakeConfig {
            platform: Platform::Windows,
            libdir: Some("lib".into()),
            ..Default::default()
        };
        // No tbb12.dll: fallback names are installed.
        let rules = windows_dll_install_rules(&cfg);
        assert!(rules.iter().any(|r| r.source.ends_with("tbb/bin/tbb.dll")));
        // Probed groups are skipped when files are absent.
        assert!(!rules.iter().any(|r| r.source.contains("jolt")));
        cfg.existing_lib_files = vec!["jolt/bin/jolt.dll".into(), "tbb/bin/tbb12.dll".into()];
        let rules = windows_dll_install_rules(&cfg);
        assert!(rules.iter().any(|r| r.source.ends_with("jolt/bin/jolt.dll")
            && r.config == InstallConfig::Release));
        assert!(rules.iter().any(|r| r.source.ends_with("jolt/bin/jolt_d.dll")
            && r.config == InstallConfig::Debug));
        assert!(rules.iter().any(|r| r.source.ends_with("tbb/bin/tbb12.dll")));
        assert!(!rules.iter().any(|r| r.source.ends_with("tbb/bin/tbb.dll")));
    }

    #[test]
    fn generic_rules_respect_freestyle_and_copyright() {
        let cfg = CreatorCmakeConfig { with_freestyle: true, ..linux_portable() };
        let rules = generic_install_rules(&cfg);
        let scripts = rules.iter().find(|r| r.source.ends_with("/scripts")).unwrap();
        assert!(scripts.excludes.contains(&"_freestyle/*".to_string()));
        assert!(!rules.iter().any(|r| r.source.contains("copyright")));
        let cfg = CreatorCmakeConfig { with_install_copyright: true, ..cfg };
        assert!(generic_install_rules(&cfg)
            .iter()
            .any(|r| r.source.contains("copyright.txt")));
    }

    #[test]
    fn manpage_and_postinstall_steps() {
        let cfg = CreatorCmakeConfig {
            with_doc_manpage: true,
            postinstall_script: Some("post.cmake".into()),
            ..Default::default()
        };
        let steps = final_install_steps(&cfg);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[1].destination, "./share/man/man1");
        assert_eq!(steps[2].kind, InstallKind::Script);
        assert_eq!(blender_bin(&cfg), Some("bin/blender"));
        assert!(post_build_install_hint(&cfg).unwrap().contains("ninja install"));
    }

    #[test]
    fn install_plan_is_nonempty_and_ordered() {
        let plan = install_plan(&linux_portable());
        assert!(plan.len() > 10);
        assert!(plan.iter().any(|r| r.kind == InstallKind::Targets && r.source == "blender"));
    }
}
