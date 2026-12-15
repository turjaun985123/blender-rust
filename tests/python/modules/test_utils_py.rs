//! Shared helpers: tempdir decorator and abstract Blender runner test case.
pub const ORIGINAL_PATH: &str = "tests/python/modules/test_utils.py";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written-partial: subprocess Blender run modelled as command construction + injected runner";
use std::path::{Path, PathBuf};

/// Result of `with_tempdir`: on success the directory is removed, on
/// failure it is kept for manual inspection (path returned in the error).
pub fn with_tempdir<T, E, F>(mut make_dir: impl FnMut() -> PathBuf, wrapped: F)
    -> Result<T, (E, PathBuf)>
where F: FnOnce(&Path) -> Result<T, E> {
    let dirname = make_dir();
    match wrapped(&dirname) {
        Ok(retval) => {
            let _ = std::fs::remove_dir_all(&dirname);
            Ok(retval)
        }
        Err(e) => Err((e, dirname)), // kept, like the Python except-branch
    }
}
pub fn tempdir_prefix() -> &'static str { "blender-alembic-test" }

#[derive(Clone, Debug, Default)]
pub struct AbstractBlenderRunnerTest {
    pub blender: Option<PathBuf>, // set in subclass setUpClass
    pub testdir: Option<PathBuf>,
}
impl AbstractBlenderRunnerTest {
    pub const DEFAULT_TIMEOUT_SECS: u64 = 300;
    pub const PYTHON_EXIT_CODE: &str = "47";

    pub fn command(&self, filepath: &str, python_script: &str)
        -> Result<Vec<String>, String> {
        let blender = self.blender.as_ref()
            .ok_or("Path to Blender binary is to be set in setUpClass()")?;
        let testdir = self.testdir.as_ref()
            .ok_or("Path to tests binary is to be set in setUpClass()")?;
        let mut command = vec![
            blender.to_string_lossy().into_owned(),
            "--background".into(), "--factory-startup".into(),
            "--enable-autoexec".into(), "--debug-memory".into(),
            "--console-crash-handler".into(), "--debug-exit-on-error".into(),
        ];
        if !filepath.is_empty() {
            command.push(testdir.join(filepath).to_string_lossy().into_owned());
        }
        command.push("--python-exit-code".into());
        command.push(Self::PYTHON_EXIT_CODE.into());
        command.push("--python-expr".into());
        command.push(python_script.to_string());
        Ok(command)
    }
    /// Runs Blender (via injected runner) opening `filepath` relative to
    /// testdir; combined stdout+stderr returned, non-zero exit fails.
    pub fn run_blender<F>(&self, filepath: &str, python_script: &str,
                          timeout_secs: u64, runner: F) -> Result<String, String>
    where F: FnOnce(&[String], u64) -> (i32, Vec<u8>) {
        let command = self.command(filepath, python_script)?;
        let (returncode, out) = runner(&command, timeout_secs);
        let output = String::from_utf8_lossy(&out).into_owned();
        if returncode != 0 {
            return Err(format!("Error {returncode} running Blender:\n{output}"));
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tempdir_removed_on_success_kept_on_failure() {
        let base = std::env::temp_dir().join("tst3-test-utils-ok");
        let _ = std::fs::remove_dir_all(&base);
        let ok: Result<i32, (String, PathBuf)> = with_tempdir(
            || { std::fs::create_dir_all(&base).unwrap(); base.clone() },
            |p| { assert!(p.exists()); Ok(7) });
        assert_eq!(ok.unwrap(), 7);
        assert!(!base.exists());
        let bad_base = std::env::temp_dir().join("tst3-test-utils-bad");
        let _ = std::fs::remove_dir_all(&bad_base);
        let bad: Result<i32, (String, PathBuf)> = with_tempdir(
            || { std::fs::create_dir_all(&bad_base).unwrap(); bad_base.clone() },
            |_| Err("boom".to_string()));
        let (err, kept) = bad.unwrap_err();
        assert_eq!(err, "boom");
        assert!(kept.exists());
        let _ = std::fs::remove_dir_all(&kept);
    }
    #[test] fn runner_requires_paths_and_builds_command() {
        let empty = AbstractBlenderRunnerTest::default();
        assert!(empty.command("a.blend", "pass").unwrap_err().contains("Blender binary"));
        let runner = AbstractBlenderRunnerTest {
            blender: Some(PathBuf::from("/bin/blender")),
            testdir: Some(PathBuf::from("/tests")) };
        let cmd = runner.command("sub/a.blend", "print(1)").unwrap();
        assert_eq!(cmd[0], "/bin/blender");
        assert!(cmd.contains(&"/tests/sub/a.blend".to_string()));
        assert_eq!(cmd[cmd.len() - 3], "47");
        // Empty filepath omits the blend file argument.
        let cmd = runner.command("", "pass").unwrap();
        assert!(!cmd.iter().any(|a| a.ends_with(".blend")));
    }
    #[test] fn run_blender_fails_on_nonzero() {
        let runner = AbstractBlenderRunnerTest {
            blender: Some(PathBuf::from("blender")), testdir: Some(PathBuf::from("t")) };
        let ok = runner.run_blender("a.blend", "pass", 300, |_, t| {
            assert_eq!(t, AbstractBlenderRunnerTest::DEFAULT_TIMEOUT_SECS);
            (0, b"hello".to_vec()) }).unwrap();
        assert_eq!(ok, "hello");
        let err = runner.run_blender("a.blend", "pass", 300,
            |_, _| (47, b"trace".to_vec())).unwrap_err();
        assert!(err.contains("Error 47") && err.contains("trace"));
    }
}
