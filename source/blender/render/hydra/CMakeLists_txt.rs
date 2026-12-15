//! Conversion of `source/blender/render/hydra/CMakeLists.txt`: the
//! bf_render_hydra library — USD/Hydra platform workarounds, includes,
//! sources and link libraries, with the per-platform definition logic.

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_render_hydra";

pub const INCLUDES: &[&str] = &[
    "../../../../intern/guardedalloc", "../../blenlib", "../../makesdna",
    "../../makesrna", "../../io/usd", "../../gpu/intern",
    "../../python/intern",
    // Generated RNA_prototypes.hh lives in the build tree.
    "${CMAKE_BINARY_DIR}/source/blender/makesrna", "..",
];
pub const SYSTEM_INCLUDES: &[&str] = &[];

pub const SOURCES: &[&str] = &[
    "camera.cc", "engine.cc", "final_engine.cc", "light_tasks_delegate.cc",
    "preview_engine.cc", "python.cc", "render_task_delegate.cc",
    "viewport_engine.cc",
];
pub const HEADERS: &[&str] = &[
    "camera.hh", "engine.hh", "final_engine.hh", "light_tasks_delegate.hh",
    "preview_engine.hh", "render_task_delegate.hh", "settings.hh",
    "viewport_engine.hh",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkVisibility { Private, Plain }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkLib { pub name: &'static str, pub visibility: LinkVisibility }
const fn lib(name: &'static str, v: LinkVisibility) -> LinkLib {
    LinkLib { name, visibility: v }
}
use LinkVisibility::{Plain, Private};

pub const LIBRARIES: &[LinkLib] = &[
    lib("bf::blenkernel", Private), lib("bf::blenlib", Private),
    lib("bf::depsgraph", Private), lib("bf::gpu", Private),
    lib("bf::imbuf", Private), lib("bf::intern::clog", Private),
    lib("bf_io_usd", Plain), lib("bf::nodes", Private),
    lib("bf::dependencies::optional::python", Private),
    lib("bf::dependencies::optional::usd", Private),
    lib("bf::dependencies::optional::tbb", Private),
    lib("bf::dependencies::epoxy", Private),
    lib("bf::dependencies::gflags", Private),
    lib("bf::dependencies::eigen", Private),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform { Linux, MacOs, Windows, OtherUnix }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compiler { Gcc, Clang, Msvc, Other }

#[derive(Clone, Copy, Debug)]
pub struct BuildEnv {
    pub platform: Platform,
    pub compiler: Compiler,
    pub libdir_defined: bool,
    pub arm64: bool,
    pub with_opengl_backend: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HydraConfig {
    pub definitions: Vec<&'static str>,
    /// Compiler flags to strip (MSVC warning silencing).
    pub removed_flags: Vec<&'static str>,
    /// Extra build dependencies (generated RNA prototypes).
    pub dependencies: Vec<&'static str>,
}

/// Platform workarounds for USD headers, mirroring the CMake logic:
/// deprecated-hash suppression on Linux, vendored-boost and shared-ptr
/// defines on Windows, GNU STL extensions for Clang against GCC-built
/// precompiled libs, TBB deprecation silence everywhere.
pub fn configure(env: BuildEnv) -> HydraConfig {
    let mut cfg = HydraConfig { dependencies: vec!["bf_rna"], ..Default::default() };
    let unix_not_apple = matches!(env.platform, Platform::Linux | Platform::OtherUnix);
    if unix_not_apple {
        cfg.definitions.push("_GLIBCXX_PERMIT_BACKWARD_HASH");
        if env.compiler == Compiler::Clang && env.libdir_defined {
            cfg.definitions.push("_ARCH_HAS_GNU_STL_EXTENSIONS");
        }
    }
    if env.platform == Platform::Windows {
        cfg.definitions.push("BOOST_DEBUG_PYTHON");
        cfg.definitions.push("_SILENCE_CXX20_OLD_SHARED_PTR_ATOMIC_SUPPORT_DEPRECATION_WARNING");
        cfg.removed_flags.push("/w34100");
        if env.arm64 {
            cfg.removed_flags.push("/Zc:preprocessor");
            cfg.definitions.push("DISABLE_SSE2NEON");
        }
    }
    cfg.definitions.push("TBB_SUPPRESS_DEPRECATED_MESSAGES=1");
    if env.with_opengl_backend {
        cfg.definitions.push("WITH_OPENGL_BACKEND");
    }
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;
    fn env(platform: Platform, compiler: Compiler) -> BuildEnv {
        BuildEnv { platform, compiler, libdir_defined: true,
                   arm64: false, with_opengl_backend: false }
    }
    #[test]
    fn linux_clang_gets_stl_extensions() {
        let cfg = configure(env(Platform::Linux, Compiler::Clang));
        assert!(cfg.definitions.contains(&"_GLIBCXX_PERMIT_BACKWARD_HASH"));
        assert!(cfg.definitions.contains(&"_ARCH_HAS_GNU_STL_EXTENSIONS"));
        let gcc = configure(env(Platform::Linux, Compiler::Gcc));
        assert!(!gcc.definitions.contains(&"_ARCH_HAS_GNU_STL_EXTENSIONS"));
    }
    #[test]
    fn windows_arm64_silences_and_disables_sse2neon() {
        let mut e = env(Platform::Windows, Compiler::Msvc);
        e.arm64 = true;
        e.with_opengl_backend = true;
        let cfg = configure(e);
        assert!(cfg.definitions.contains(&"BOOST_DEBUG_PYTHON"));
        assert!(cfg.definitions.contains(&"DISABLE_SSE2NEON"));
        assert!(cfg.definitions.contains(&"WITH_OPENGL_BACKEND"));
        assert_eq!(cfg.removed_flags, ["/w34100", "/Zc:preprocessor"]);
        assert_eq!(cfg.dependencies, ["bf_rna"]);
    }
    #[test]
    fn macos_gets_only_tbb_silence() {
        let cfg = configure(env(Platform::MacOs, Compiler::Clang));
        assert_eq!(cfg.definitions, ["TBB_SUPPRESS_DEPRECATED_MESSAGES=1"]);
    }
}
