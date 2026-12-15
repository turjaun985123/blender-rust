//! Rust port of `intern/cycles/cmake/macros.cmake` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/cmake/macros.cmake";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written";

/// Recorded build-system action in place of a CMake command.
#[derive(Clone, Debug, PartialEq)]
pub enum CmakeAction {
    SetSolutionFolder { target: String, folder: String },
    AddLibrary { target: String, sources: Vec<String> },
    LinkLibrary { target: String, scope: String, library: String, config: Option<String> },
    InstallFiles { files: Vec<String>, destination: String },
}

/// cycles_set_solution_folder: group targets in IDE folders when the
/// IDE grouping option is on.
pub fn cycles_set_solution_folder(target: &str, ide_group_projects: bool) -> Vec<CmakeAction> {
    if ide_group_projects {
        vec![CmakeAction::SetSolutionFolder {
            target: target.to_string(),
            folder: "Cycles".to_string(),
        }]
    } else {
        Vec::new()
    }
}

/// Parse a library dependency list with optimized/debug config
/// markers and PUBLIC/PRIVATE/INTERFACE scopes, as cycles_add_library
/// does before linking each entry.
pub fn parse_library_deps(deps: &[&str]) -> Vec<(String, String, Option<String>)> {
    let mut out = Vec::new();
    let mut next_mode: Option<String> = None;
    let mut next_scope = "PUBLIC".to_string();
    for dep in deps {
        let lower = dep.to_ascii_lowercase();
        if lower == "optimized" || lower == "debug" {
            next_mode = Some(lower);
        } else if ["PUBLIC", "PRIVATE", "INTERFACE"].contains(dep) {
            next_scope = dep.to_string();
        } else {
            out.push((next_scope.clone(), dep.to_string(), next_mode.take()));
            next_scope = "PUBLIC".to_string();
        }
    }
    out
}

pub fn cycles_add_library(target: &str, deps: &[&str], sources: &[&str]) -> Vec<CmakeAction> {
    let mut actions = vec![CmakeAction::AddLibrary {
        target: target.to_string(),
        sources: sources.iter().map(|s| s.to_string()).collect(),
    }];
    for (scope, library, config) in parse_library_deps(deps) {
        actions.push(CmakeAction::LinkLibrary {
            target: target.to_string(),
            scope,
            library,
            config,
        });
    }
    actions
}

/// Platform/option switches for the external library list.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExternalLibSwitches {
    pub apple: bool,
    pub windows: bool,
    pub unix_not_apple: bool,
    pub with_usd: bool,
    pub with_openimagedenoise: bool,
    pub osx_arm64: bool,
    pub with_cuda_or_optix: bool,
    pub cuda_dynload: bool,
    pub with_hip: bool,
    pub hip_dynload: bool,
    pub with_oneapi_embree_sycl: bool,
    pub standalone_repository: bool,
}

/// cycles_external_libraries_append: modern dependency targets always,
/// then platform frameworks, GPU backend loaders, and compat libs.
pub fn cycles_external_libraries_append(switches: &ExternalLibSwitches) -> Vec<String> {
    let mut libs: Vec<String> = [
        "bf::dependencies::openimageio",
        "bf::dependencies::pthreads",
        "bf::dependencies::zlib",
        "bf::dependencies::optional::embree",
        "bf::dependencies::opencolorio",
        "bf::dependencies::openexr",
        "bf::dependencies::optional::openimagedenoise",
        "bf::dependencies::optional::openpgl",
        "bf::dependencies::optional::opensubdiv",
        "bf::dependencies::optional::openvdb",
        "bf::dependencies::optional::osl",
        "bf::dependencies::optional::pugixml",
        "bf::dependencies::optional::python",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if switches.apple {
        libs.push("-framework Foundation".to_string());
        if switches.with_usd {
            libs.push("-framework CoreVideo -framework Cocoa -framework OpenGL".to_string());
        }
        libs.push("-framework IOKit".to_string());
        libs.push("-framework Carbon".to_string());
        if switches.with_openimagedenoise && switches.osx_arm64 {
            libs.push("-framework Accelerate".to_string());
        }
    } else if switches.windows && switches.with_usd {
        libs.push("opengl32".to_string());
    }
    if switches.unix_not_apple {
        libs.push("-lm -lc -lutil".to_string());
    }
    if switches.with_cuda_or_optix {
        libs.push(if switches.cuda_dynload { "extern_cuew" } else { "CUDA::cuda_driver" }.to_string());
    }
    if switches.with_hip && switches.hip_dynload {
        libs.push("extern_hipew".to_string());
    }
    if switches.with_oneapi_embree_sycl {
        libs.push("SYCL_LIBRARIES".to_string());
    }
    if switches.unix_not_apple {
        if switches.standalone_repository {
            libs.push("extern_libc_compat".to_string());
            libs.push("$<TARGET_FILE:extern_libc_compat>".to_string());
        } else {
            libs.push("bf_intern_libc_compat".to_string());
        }
    }
    if !switches.standalone_repository {
        libs.push("bf_intern_guardedalloc".to_string());
    }
    libs
}

/// cycles_install_libraries: on Windows copy the TBB/OpenVDB DLLs,
/// debug-suffixed for Debug builds.
pub fn cycles_install_libraries(
    windows: bool,
    debug_build: bool,
    tbb_root: &str,
    openvdb_root: &str,
    install_prefix: &str,
) -> Vec<CmakeAction> {
    if !windows {
        return Vec::new();
    }
    let (tbb, vdb) = if debug_build { ("tbb_debug.dll", "openvdb_d.dll") } else { ("tbb.dll", "openvdb.dll") };
    vec![CmakeAction::InstallFiles {
        files: vec![format!("{tbb_root}/bin/{tbb}"), format!("{openvdb_root}/bin/{vdb}")],
        destination: install_prefix.to_string(),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dep_parsing_modes_and_scopes() {
        let parsed = parse_library_deps(&["optimized", "foo.lib", "debug", "foo_d.lib", "PRIVATE", "bar"]);
        assert_eq!(parsed[0], ("PUBLIC".into(), "foo.lib".into(), Some("optimized".into())));
        assert_eq!(parsed[1].2.as_deref(), Some("debug"));
        assert_eq!(parsed[2].0, "PRIVATE");
    }
    #[test]
    fn external_libs_platform_branches() {
        let switches = ExternalLibSwitches {
            unix_not_apple: true,
            with_cuda_or_optix: true,
            cuda_dynload: true,
            with_hip: true,
            hip_dynload: true,
            ..Default::default()
        };
        let libs = cycles_external_libraries_append(&switches);
        assert!(libs.iter().any(|l| l == "extern_cuew"));
        assert!(libs.iter().any(|l| l == "extern_hipew"));
        assert!(libs.iter().any(|l| l == "bf_intern_guardedalloc"));
        let apple = cycles_external_libraries_append(&ExternalLibSwitches {
            apple: true,
            with_openimagedenoise: true,
            osx_arm64: true,
            ..Default::default()
        });
        assert!(apple.iter().any(|l| l.contains("Accelerate")));
    }
    #[test]
    fn install_dlls_windows_only() {
        assert!(cycles_install_libraries(false, false, "t", "v", "p").is_empty());
        let actions = cycles_install_libraries(true, true, "tbb", "vdb", "prefix");
        match &actions[0] {
            CmakeAction::InstallFiles { files, .. } => {
                assert!(files[0].ends_with("tbb_debug.dll"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}
