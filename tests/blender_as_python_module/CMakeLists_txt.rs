//! Rust model of upstream `tests/blender_as_python_module/CMakeLists.txt`:
//! registers the `import_bpy` and `cleanup_bpy` CTests, each running a
//! script with the install prefix as its sole argument.

pub const ORIGINAL_PATH: &str = "tests/blender_as_python_module/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// One registered test: name, full command, environment properties.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PythonModuleTest {
    pub name: String,
    pub command: Vec<String>,
    pub environment: Vec<(String, String)>,
}

/// `add_blender_as_python_module_test(testname testscript [args...])`.
/// Fails configuration when no Python is configured. On macOS with ASan,
/// the ASan library must be loaded early via `DYLD_INSERT_LIBRARIES`.
pub fn add_blender_as_python_module_test(
    test_python_exe: Option<&str>,
    extra_args: &[&str],
    current_list_dir: &str,
    testname: &str,
    testscript: &str,
    args: &[&str],
    apple: bool,
    with_compiler_asan: bool,
    compiler_asan_library: &str,
) -> Result<PythonModuleTest, String> {
    let python = test_python_exe.ok_or_else(|| {
        "No Python configured for running tests, set TEST_PYTHON_EXE.".to_string()
    })?;
    let mut command = vec![python.to_string()];
    command.extend(extra_args.iter().map(|s| s.to_string()));
    command.push(format!("{current_list_dir}/{testscript}"));
    command.extend(args.iter().map(|s| s.to_string()));
    let mut environment = Vec::new();
    if apple && with_compiler_asan {
        environment.push((
            "DYLD_INSERT_LIBRARIES".to_string(),
            compiler_asan_library.to_string(),
        ));
    }
    Ok(PythonModuleTest {
        name: testname.to_string(),
        command,
        environment,
    })
}

/// The two tests this file registers, both given the install prefix
/// (`CMAKE_INSTALL_PREFIX_WITH_CONFIG`) so the script can find `bpy`.
pub fn registered_tests(
    test_python_exe: Option<&str>,
    extra_args: &[&str],
    current_list_dir: &str,
    install_prefix_with_config: &str,
    apple: bool,
    with_compiler_asan: bool,
    compiler_asan_library: &str,
) -> Result<Vec<PythonModuleTest>, String> {
    let mut tests = Vec::new();
    for (name, script) in [
        ("import_bpy", "import_bpy.py"),
        ("cleanup_bpy", "cleanup_bpy.py"),
    ] {
        tests.push(add_blender_as_python_module_test(
            test_python_exe,
            extra_args,
            current_list_dir,
            name,
            script,
            &[install_prefix_with_config],
            apple,
            with_compiler_asan,
            compiler_asan_library,
        )?);
    }
    Ok(tests)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_import_and_cleanup() {
        let tests = registered_tests(
            Some("/py/python3"),
            &["-B"],
            "/src/tests/blender_as_python_module",
            "/install",
            false,
            false,
            "",
        )
        .unwrap();
        assert_eq!(tests.len(), 2);
        assert_eq!(tests[0].name, "import_bpy");
        assert_eq!(
            tests[0].command,
            vec![
                "/py/python3",
                "-B",
                "/src/tests/blender_as_python_module/import_bpy.py",
                "/install"
            ]
        );
        assert_eq!(tests[1].name, "cleanup_bpy");
        assert!(tests.iter().all(|t| t.environment.is_empty()));
    }

    #[test]
    fn missing_python_is_fatal() {
        let err = registered_tests(None, &[], "/src", "/install", false, false, "")
            .unwrap_err();
        assert!(err.contains("TEST_PYTHON_EXE"));
    }

    #[test]
    fn macos_asan_preloads_library() {
        let tests =
            registered_tests(Some("python3"), &[], "/src", "/install", true, true, "/asan.dylib")
                .unwrap();
        assert_eq!(
            tests[0].environment,
            vec![("DYLD_INSERT_LIBRARIES".into(), "/asan.dylib".into())]
        );
        // ASan env only when both Apple and ASan.
        let tests =
            registered_tests(Some("python3"), &[], "/src", "/install", false, true, "/asan.dylib")
                .unwrap();
        assert!(tests[0].environment.is_empty());
    }
}
