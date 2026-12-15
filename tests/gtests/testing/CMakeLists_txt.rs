//! Rust model of upstream `tests/gtests/testing/CMakeLists.txt`: builds
//! `bf_testing_main` (gtest main + `testing.h`) with gflags/glog defines
//! and include paths.

pub const ORIGINAL_PATH: &str = "tests/gtests/testing/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// Values substituted from the surrounding build.
#[derive(Clone, Debug)]
pub struct TestingConfig {
    pub gflags_defines: Vec<String>,
    pub glog_defines: Vec<String>,
    pub gflags_namespace: String,
    pub glog_include_dirs: Vec<String>,
    pub gflags_include_dirs: Vec<String>,
}

/// The `blender_add_lib(bf_testing_main ...)` description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestingLibrary {
    pub name: &'static str,
    pub definitions: Vec<String>,
    pub include_dirs: Vec<String>,
    pub system_include_dirs: Vec<String>,
    pub sources: Vec<&'static str>,
    pub libraries: Vec<&'static str>,
}

pub fn testing_library(cfg: &TestingConfig) -> TestingLibrary {
    let mut definitions = cfg.gflags_defines.clone();
    definitions.extend(cfg.glog_defines.iter().cloned());
    definitions.push(format!("BLENDER_GFLAGS_NAMESPACE={}", cfg.gflags_namespace));
    let mut system_include_dirs = cfg.glog_include_dirs.clone();
    system_include_dirs.extend(cfg.gflags_include_dirs.iter().cloned());
    system_include_dirs.push("../../../extern/gtest/include".to_string());
    TestingLibrary {
        name: "bf_testing_main",
        definitions,
        include_dirs: vec![".".to_string(), "..".to_string()],
        system_include_dirs,
        sources: vec!["testing_main.cc", "testing.h"],
        libraries: vec!["PRIVATE bf::intern::guardedalloc"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_description() {
        let lib = testing_library(&TestingConfig {
            gflags_defines: vec!["GFLAGS_IS_A_DLL=0".into()],
            glog_defines: vec!["GOOGLE_GLOG_DLL_DECL=".into()],
            gflags_namespace: "google".into(),
            glog_include_dirs: vec!["/deps/glog/include".into()],
            gflags_include_dirs: vec!["/deps/gflags/include".into()],
        });
        assert_eq!(lib.name, "bf_testing_main");
        assert_eq!(
            lib.definitions,
            vec![
                "GFLAGS_IS_A_DLL=0",
                "GOOGLE_GLOG_DLL_DECL=",
                "BLENDER_GFLAGS_NAMESPACE=google"
            ]
        );
        assert_eq!(lib.include_dirs, vec![".", ".."]);
        assert_eq!(
            lib.system_include_dirs.last().unwrap(),
            "../../../extern/gtest/include"
        );
        assert_eq!(lib.sources, vec!["testing_main.cc", "testing.h"]);
        assert_eq!(lib.libraries, vec!["PRIVATE bf::intern::guardedalloc"]);
    }
}
