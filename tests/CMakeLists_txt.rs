//! Rust model of upstream `tests/CMakeLists.txt` (154 lines): test-runner
//! configuration — install-path executables, standard Blender test
//! arguments, subdirectory gating and coverage targets.
//!
//! CMake itself is not reproduced; the decisions it encodes are, as pure
//! functions over an explicit configuration, with the original branch
//! conditions preserved as tests.

pub const ORIGINAL_PATH: &str = "tests/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 154;
pub const STATUS: &str = "written";

/// Platform flavour relevant to executable naming.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Msvc,
    Apple,
    Other,
}

/// Inputs the CMake file reads from the surrounding build.
#[derive(Clone, Debug)]
pub struct TestConfig {
    /// `CMAKE_INSTALL_PREFIX_WITH_CONFIG`.
    pub install_dir: String,
    pub platform: Platform,
    pub with_install_portable: bool,
    /// Explicit `-DTEST_PYTHON_EXE=...`, if given.
    pub test_python_exe: Option<String>,
    pub test_python_exe_exists: bool,
    /// `PYTHON_EXECUTABLE` fallback.
    pub python_executable: String,
    pub first_run: bool,
    /// `LIBDIR` when defined, and whether the Python exe lives under it.
    pub libdir: Option<String>,
    pub python_under_libdir: bool,
    pub with_blender: bool,
    pub with_python: bool,
    pub with_python_module: bool,
    pub with_compiler_code_coverage: bool,
    pub c_compiler_id: String,
    pub cxx_compiler_version: (u32, u32),
    pub coverage_data_dir: String,
    pub binary_dir: String,
    pub current_source_dir: String,
}

impl TestConfig {
    /// `TEST_INSTALL_DIR`: tests always run from the install path.
    pub fn test_install_dir(&self) -> &str {
        &self.install_dir
    }

    /// `TEST_BLENDER_EXE` per platform.
    pub fn test_blender_exe(&self) -> String {
        match self.platform {
            Platform::Msvc => format!("{}/blender.exe", self.install_dir),
            Platform::Apple => {
                format!("{}/Blender.app/Contents/MacOS/Blender", self.install_dir)
            }
            Platform::Other if self.with_install_portable => {
                format!("{}/blender", self.install_dir)
            }
            Platform::Other => format!("{}/bin/blender", self.install_dir),
        }
    }

    /// Resolve `TEST_PYTHON_EXE`; an explicitly given but missing path is a
    /// fatal configure error. Returns (exe, announce-on-first-run).
    pub fn test_python_exe(&self) -> Result<(String, bool), String> {
        match &self.test_python_exe {
            None => Ok((self.python_executable.clone(), self.first_run)),
            Some(exe) if self.test_python_exe_exists => Ok((exe.clone(), false)),
            Some(exe) => Err(format!(
                "Tests: TEST_PYTHON_EXE {exe} does not exist"
            )),
        }
    }

    /// `TEST_PYTHON_EXE_EXTRA_ARGS`: `-B` (no `.pyc`) when the Python is the
    /// Blender-managed one inside `LIBDIR`, keeping that tree pristine.
    pub fn test_python_extra_args(&self) -> Vec<&'static str> {
        if self.libdir.is_some() && self.python_under_libdir {
            vec!["-B"]
        } else {
            Vec::new()
        }
    }
}

/// Standard Blender arguments for running tests. `--python-exit-code 1`
/// makes a Python script error fail the test.
pub const TEST_BLENDER_EXE_PARAMS: &[&str] = &[
    "--background",
    "--console-crash-handler",
    "--factory-startup",
    "--debug-memory",
    "--debug-exit-on-error",
    "--python-exit-code",
    "1",
];

/// Always appended after `TEST_BLENDER_EXE_PARAMS`, as-is (a `;` inside a
/// parameter would otherwise be split by CMake list handling): disables
/// thumbnail creation on blend-file saving.
pub const TEST_BLENDER_EXE_PARAMS_NO_THUMB: &[&str] = &[
    "--python-expr",
    "import bpy;bpy.context.preferences.filepaths.file_preview_type='NONE'",
];

/// Subdirectories added, in order, under their original conditions.
pub fn subdirectories(cfg: &TestConfig) -> Vec<&'static str> {
    let mut dirs = Vec::new();
    if cfg.with_blender && cfg.with_python && !cfg.with_python_module {
        dirs.push("python");
    }
    if cfg.with_python_module {
        dirs.push("blender_as_python_module");
    }
    dirs.push("gtests");
    dirs
}

/// One coverage custom target: name plus command words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverageTarget {
    pub name: &'static str,
    pub command: Vec<String>,
    pub byproducts: Vec<String>,
}

/// Coverage targets for GNU (gcov script) and Clang (llvm-cov) builds.
pub fn coverage_targets(cfg: &TestConfig) -> Vec<CoverageTarget> {
    if !cfg.with_compiler_code_coverage {
        return Vec::new();
    }
    let mut targets = Vec::new();
    if cfg.c_compiler_id == "GNU" {
        let script = format!("{}/coverage/coverage.py", cfg.current_source_dir);
        let report = |extra: &[&str]| {
            let mut cmd = vec![
                cfg.python_executable.clone(),
                script.clone(),
                "report".into(),
                "--build-directory".into(),
                cfg.binary_dir.clone(),
            ];
            cmd.extend(extra.iter().map(|s| s.to_string()));
            cmd
        };
        targets.push(CoverageTarget {
            name: "coverage-report",
            command: report(&["--no-browser"]),
            byproducts: Vec::new(),
        });
        targets.push(CoverageTarget {
            name: "coverage-show",
            command: report(&[]),
            byproducts: Vec::new(),
        });
        targets.push(CoverageTarget {
            name: "coverage-reset",
            command: vec![
                cfg.python_executable.clone(),
                script,
                "reset".into(),
                "--build-directory".into(),
                cfg.binary_dir.clone(),
            ],
            byproducts: Vec::new(),
        });
    } else if cfg.c_compiler_id.contains("Clang") {
        let dir = &cfg.coverage_data_dir;
        targets.push(CoverageTarget {
            name: "coverage-reset",
            command: vec!["cmake".into(), "-E".into(), "remove_directory".into(), dir.clone()],
            byproducts: Vec::new(),
        });
        targets.push(CoverageTarget {
            name: "coverage-merge",
            command: vec![
                "llvm-profdata".into(),
                "merge".into(),
                "-sparse".into(),
                format!("{dir}/raw/*.profraw"),
                "-o".into(),
                format!("{dir}/blender.profdata"),
            ],
            byproducts: vec![format!("{dir}/blender.profdata")],
        });
        // `-show-directory-coverage` needs Clang >= 18.1, or AppleClang
        // >= 17.0 (which maps to Clang 19.1.4).
        let apple = cfg.c_compiler_id.contains("AppleClang");
        let show_dir = cfg.cxx_compiler_version >= (18, 1)
            || (apple && cfg.cxx_compiler_version >= (17, 0));
        let mut cmd = vec![
            "llvm-cov".into(),
            "show".into(),
            "-format=html".into(),
            "-show-instantiations=true".into(),
            "-show-line-counts-or-regions".into(),
        ];
        if show_dir {
            cmd.push("-show-directory-coverage".into());
        }
        cmd.push(format!("-instr-profile={dir}/blender.profdata"));
        cmd.push(format!("--output-dir={dir}/report"));
        cmd.push("$<TARGET_FILE:blender>".into());
        targets.push(CoverageTarget {
            name: "coverage-report",
            command: cmd,
            byproducts: vec![format!("{dir}/report/index.html")],
        });
        if cfg.platform != Platform::Msvc {
            targets.push(CoverageTarget {
                name: "coverage-show",
                command: vec!["open".into(), format!("{dir}/report/index.html")],
                byproducts: Vec::new(),
            });
        }
    }
    targets
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> TestConfig {
        TestConfig {
            install_dir: "/opt/blender".into(),
            platform: Platform::Other,
            with_install_portable: false,
            test_python_exe: None,
            test_python_exe_exists: false,
            python_executable: "/usr/bin/python3".into(),
            first_run: true,
            libdir: None,
            python_under_libdir: false,
            with_blender: true,
            with_python: true,
            with_python_module: false,
            with_compiler_code_coverage: false,
            c_compiler_id: "GNU".into(),
            cxx_compiler_version: (13, 2),
            coverage_data_dir: "/build/coverage-data".into(),
            binary_dir: "/build".into(),
            current_source_dir: "/src/tests".into(),
        }
    }

    #[test]
    fn blender_exe_per_platform() {
        let mut c = cfg();
        assert_eq!(c.test_blender_exe(), "/opt/blender/bin/blender");
        c.with_install_portable = true;
        assert_eq!(c.test_blender_exe(), "/opt/blender/blender");
        c.platform = Platform::Msvc;
        assert_eq!(c.test_blender_exe(), "/opt/blender/blender.exe");
        c.platform = Platform::Apple;
        assert_eq!(
            c.test_blender_exe(),
            "/opt/blender/Blender.app/Contents/MacOS/Blender"
        );
    }

    #[test]
    fn python_exe_fallback_and_fatal() {
        let mut c = cfg();
        assert_eq!(
            c.test_python_exe().unwrap(),
            ("/usr/bin/python3".to_string(), true)
        );
        c.test_python_exe = Some("/nope/python".into());
        assert!(c.test_python_exe().is_err());
        c.test_python_exe_exists = true;
        assert_eq!(c.test_python_exe().unwrap().0, "/nope/python");
    }

    #[test]
    fn libdir_python_gets_dash_b() {
        let mut c = cfg();
        assert!(c.test_python_extra_args().is_empty());
        c.libdir = Some("/svn/lib".into());
        c.python_under_libdir = true;
        assert_eq!(c.test_python_extra_args(), vec!["-B"]);
    }

    #[test]
    fn subdir_gating() {
        let mut c = cfg();
        assert_eq!(subdirectories(&c), vec!["python", "gtests"]);
        c.with_python_module = true;
        assert_eq!(subdirectories(&c), vec!["blender_as_python_module", "gtests"]);
        c.with_blender = false;
        c.with_python_module = false;
        assert_eq!(subdirectories(&c), vec!["gtests"]);
    }

    #[test]
    fn gnu_coverage_targets() {
        let mut c = cfg();
        assert!(coverage_targets(&c).is_empty());
        c.with_compiler_code_coverage = true;
        let names: Vec<_> = coverage_targets(&c).iter().map(|t| t.name).collect();
        assert_eq!(names, vec!["coverage-report", "coverage-show", "coverage-reset"]);
        assert!(coverage_targets(&c)[0].command.contains(&"--no-browser".into()));
    }

    #[test]
    fn clang_coverage_directory_flag_versions() {
        let mut c = cfg();
        c.with_compiler_code_coverage = true;
        c.c_compiler_id = "Clang".into();
        c.cxx_compiler_version = (17, 0);
        let report = &coverage_targets(&c)[2];
        assert!(!report.command.contains(&"-show-directory-coverage".into()));
        c.cxx_compiler_version = (18, 1);
        let report = &coverage_targets(&c)[2];
        assert!(report.command.contains(&"-show-directory-coverage".into()));
        c.c_compiler_id = "AppleClang".into();
        c.cxx_compiler_version = (17, 0);
        let report = &coverage_targets(&c)[2];
        assert!(report.command.contains(&"-show-directory-coverage".into()));
    }
}
