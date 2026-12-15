//! Rust model of upstream `tests/gtests/runner/CMakeLists.txt`: builds the
//! `blender_test` runner (`bin/tests/blender_test`) from the intentionally
//! blank `blender_test.cc` plus every registered test library, linked
//! whole-archive because nothing references them directly.

pub const ORIGINAL_PATH: &str = "tests/gtests/runner/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written";

/// Platform flavour relevant to whole-archive linking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Apple,
    Unix,
    Other,
}

/// Inputs this CMake file reads.
#[derive(Clone, Debug)]
pub struct RunnerConfig {
    pub with_buildinfo: bool,
    pub platform: Platform,
    pub cxx_compiler_id: String,
    /// Global `BLENDER_TEST_LIBS` property.
    pub test_libs: Vec<String>,
    /// `PLATFORM_ENV_INSTALL` (Windows VS debugger environment).
    pub platform_env_install: String,
}

/// The resulting `blender_src_gtest_ex(NAME blender ...)` description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerTarget {
    pub name: &'static str,
    /// `blender_test` executable name derived from `NAME blender`.
    pub executable: &'static str,
    pub sources: Vec<String>,
    pub extra_libs: Vec<String>,
    /// Per-library link libraries/options set after target creation
    /// (Windows `/wholearchive:`, Apple `-force_load`).
    pub per_lib_link: Vec<(String, Option<String>)>,
    pub vs_debugger_environment: Option<String>,
    /// `setup_platform_linker_libs(blender_test)` is always called.
    pub setup_platform_linker_libs: bool,
}

pub fn runner_target(cfg: &RunnerConfig) -> Result<RunnerTarget, String> {
    let mut sources = vec!["blender_test.cc".to_string()];
    if cfg.with_buildinfo {
        sources.push("$<TARGET_OBJECTS:buildinfoobj>".to_string());
    }
    // Test libraries need to be linked "whole archive", because they're
    // not directly referenced from other code.
    let mut extra_libs = Vec::new();
    let mut per_lib_link = Vec::new();
    let mut vs_debugger_environment = None;
    match cfg.platform {
        Platform::Windows => {
            for lib in &cfg.test_libs {
                // Both target_link_libraries and target_link_options are
                // required; the latter alone would not add dependencies.
                per_lib_link.push((
                    lib.clone(),
                    Some(format!("/wholearchive:$<TARGET_FILE:{lib}>")),
                ));
            }
            vs_debugger_environment = Some(format!(
                "{};$<TARGET_FILE_DIR:blender>",
                cfg.platform_env_install
            ));
        }
        Platform::Apple => {
            for lib in &cfg.test_libs {
                // One -force_load per library, as a link option so CMake
                // does not deduplicate it.
                per_lib_link.push((lib.clone(), Some(format!("-Wl,-force_load {lib}"))));
            }
        }
        Platform::Unix => {
            extra_libs.push("-Wl,--whole-archive".to_string());
            extra_libs.extend(cfg.test_libs.iter().cloned());
            extra_libs.push("-Wl,--no-whole-archive".to_string());
        }
        Platform::Other => {
            return Err(format!(
                "Don't know how to link whole-archive with compiler {}",
                cfg.cxx_compiler_id
            ));
        }
    }
    Ok(RunnerTarget {
        name: "blender",
        executable: "blender_test",
        sources,
        extra_libs,
        per_lib_link,
        vs_debugger_environment,
        setup_platform_linker_libs: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(platform: Platform) -> RunnerConfig {
        RunnerConfig {
            with_buildinfo: false,
            platform,
            cxx_compiler_id: "GNU".into(),
            test_libs: vec!["bf_test_a".into(), "bf_test_b".into()],
            platform_env_install: "PATH=/install".into(),
        }
    }

    #[test]
    fn unix_whole_archive_wrapping() {
        let target = runner_target(&cfg(Platform::Unix)).unwrap();
        assert_eq!(target.sources, vec!["blender_test.cc"]);
        assert_eq!(
            target.extra_libs,
            vec![
                "-Wl,--whole-archive",
                "bf_test_a",
                "bf_test_b",
                "-Wl,--no-whole-archive"
            ]
        );
        assert!(target.per_lib_link.is_empty());
    }

    #[test]
    fn buildinfo_objects_appended() {
        let mut c = cfg(Platform::Unix);
        c.with_buildinfo = true;
        let target = runner_target(&c).unwrap();
        assert_eq!(
            target.sources,
            vec!["blender_test.cc", "$<TARGET_OBJECTS:buildinfoobj>"]
        );
    }

    #[test]
    fn windows_wholearchive_per_lib_and_debugger_env() {
        let target = runner_target(&cfg(Platform::Windows)).unwrap();
        assert_eq!(target.per_lib_link.len(), 2);
        assert_eq!(
            target.per_lib_link[0].1.as_deref(),
            Some("/wholearchive:$<TARGET_FILE:bf_test_a>")
        );
        assert_eq!(
            target.vs_debugger_environment.as_deref(),
            Some("PATH=/install;$<TARGET_FILE_DIR:blender>")
        );
    }

    #[test]
    fn apple_force_load_per_lib() {
        let target = runner_target(&cfg(Platform::Apple)).unwrap();
        assert_eq!(
            target.per_lib_link[1].1.as_deref(),
            Some("-Wl,-force_load bf_test_b")
        );
    }

    #[test]
    fn unknown_platform_is_fatal() {
        let err = runner_target(&cfg(Platform::Other)).unwrap_err();
        assert!(err.contains("whole-archive"));
        assert!(err.contains("GNU"));
    }
}
