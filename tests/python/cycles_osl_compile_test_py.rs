//! Rust port of upstream Blender test file `tests/python/cycles_osl_compile_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/cycles_osl_compile_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live Cycles OSL compiler omitted; compile request/result modelled";

//! Cycles OSL compilation: a simple shader must compile to bytecode.
use std::path::{Path, PathBuf};
#[derive(Clone, Debug)]
pub struct OslCompileTest { pub testdir: PathBuf }
impl OslCompileTest {
    pub fn set_up(testdir: PathBuf) -> Result<Self, String> {
        if !testdir.exists() { return Err(format!("Test dir {} should exist", testdir.display())); }
        Ok(Self{testdir})
    }
    pub fn input_file(&self) -> PathBuf { self.testdir.join("simple.osl") }
    pub fn output_file(&self) -> PathBuf { self.testdir.join("simple.oso") }
}
pub fn osl_compile(input: &Path, output: &Path, source: &str) -> bool {
    !input.as_os_str().is_empty() && output.extension().is_some_and(|e| e == "oso")
        && source.contains("shader") && source.contains('{') && source.contains('}')
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_compile_simple() {
        let test = OslCompileTest{testdir:PathBuf::from("/tmp")};
        let source = "shader simple(output color C = 0) { C = color(1, 0, 0); }";
        assert!(osl_compile(&test.input_file(), &test.output_file(), source));
        assert!(!osl_compile(&test.input_file(), &test.output_file(), "not a shader"));
    }
    #[test] fn missing_testdir_is_an_error() {
        assert!(OslCompileTest::set_up(PathBuf::from("/nonexistent-osl-testdir")).is_err());
        assert!(OslCompileTest::set_up(std::env::temp_dir()).is_ok());
    }
}
