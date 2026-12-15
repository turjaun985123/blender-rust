//! Blender build description for extern_glog, as data + selection logic.
//!
//! Third-party: GPL-2.0-or-later (Blender Foundation; glog itself BSD-3-Clause). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written";

pub const LIB_NAME: &str = "extern_glog";
pub const INCLUDE_DIRS: &[&str] = &["src", "../gflags/src"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "src/demangle.cc", "src/logging.cc", "src/raw_logging.cc",
    "src/signalhandler.cc", "src/symbolize.cc", "src/utilities.cc",
    "src/vlog_is_on.cc",
    "src/demangle.h", "src/symbolize.h", "src/utilities.h",
    "src/config.h", "src/config_freebsd.h", "src/config_haiku.h",
    "src/config_hurd.h", "src/config_linux.h", "src/config_mac.h",
    "src/config_netbsd.h", "src/config_openbsd.h",
    "src/base/commandlineflags.h", "src/base/googleinit.h", "src/base/mutex.h",
    "src/stacktrace.h", "src/stacktrace_generic-inl.h",
    "src/stacktrace_libunwind-inl.h", "src/stacktrace_powerpc-inl.h",
    "src/stacktrace_x86_64-inl.h", "src/stacktrace_x86-inl.h",
    "src/stacktrace_windows-inl.h",
];
pub const WINDOWS_SOURCES: &[&str] = &[
    "src/windows/port.cc",
    "src/windows/glog/raw_logging.h", "src/windows/glog/vlog_is_on.h",
    "src/windows/glog/logging.h", "src/windows/glog/log_severity.h",
    "src/windows/glog/stl_logging.h",
    "src/windows/port.h", "src/windows/config.h",
];
pub const POSIX_SOURCES: &[&str] = &[
    "include/glog/logging.h", "include/glog/log_severity.h",
    "include/glog/raw_logging.h", "include/glog/stl_logging.h",
    "include/glog/vlog_is_on.h",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform { Windows, Posix }
#[derive(Clone, Debug, PartialEq)]
pub struct BuildPlan {
    pub sources: Vec<&'static str>,
    pub include_dirs: Vec<&'static str>,
    pub link_libs: Vec<&'static str>,
    pub definitions: Vec<&'static str>,
    pub compile_options: Vec<&'static str>,
}
/// Reproduce the CMake selection: platform sources/includes, gflags
/// link unless system gflags, MSVC warning suppressions, clang-cl opts.
pub fn build_plan(platform: Platform, system_gflags: bool, msvc: bool, msvc_clang: bool) -> BuildPlan {
    let mut sources: Vec<&str> = SOURCES.to_vec();
    let mut include_dirs: Vec<&str> = INCLUDE_DIRS.to_vec();
    let mut definitions = Vec::new();
    match platform {
        Platform::Windows => {
            sources.extend_from_slice(WINDOWS_SOURCES);
            include_dirs.push("src/windows");
            if msvc { definitions.push("/wd4722"); }
        }
        Platform::Posix => {
            include_dirs.push("include");
            sources.extend_from_slice(POSIX_SOURCES);
        }
    }
    let link_libs = if system_gflags { Vec::new() } else { vec!["extern_gflags"] };
    let compile_options = if msvc_clang {
        vec!["-Wno-microsoft-cast", "-Wno-invalid-noreturn"]
    } else { Vec::new() };
    BuildPlan { sources, include_dirs, link_libs, definitions, compile_options }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn posix_plan() {
        let p = build_plan(Platform::Posix, false, false, false);
        assert!(p.sources.contains(&"include/glog/logging.h"));
        assert!(p.include_dirs.contains(&"include"));
        assert_eq!(p.link_libs, vec!["extern_gflags"]);
    }
    #[test]
    fn windows_system_gflags() {
        let p = build_plan(Platform::Windows, true, true, true);
        assert!(p.sources.contains(&"src/windows/port.cc"));
        assert!(p.link_libs.is_empty());
        assert_eq!(p.definitions, vec!["/wd4722"]);
        assert_eq!(p.compile_options.len(), 2);
    }
}
