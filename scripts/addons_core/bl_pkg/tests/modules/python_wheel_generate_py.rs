//! Test wheel generation: materializes package contents plus a generated
//! setuptools project in a temp directory, builds a wheel with the host
//! Python, and returns its filename and bytes.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/tests/modules/python_wheel_generate.py";
pub const ORIGINAL_LINES: u32 = 152;
pub const STATUS: &str = "written";

pub const ALL: &[&str] = &["generate_from_file_data", "generate_from_source"];

/// Write a {relative path: bytes} tree under `directory`, creating
/// parent directories. Keys always use forward slashes.
pub fn contents_to_filesystem(contents: &BTreeMap<String, Vec<u8>>, directory: &Path)
    -> std::io::Result<()> {
    for (key, value) in contents {
        let path_full = directory.join(key);
        if let Some(parent) = path_full.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path_full, value)?;
    }
    Ok(())
}

/// Recursive search: `fn` is tested on every entry (directories too,
/// after recursing into them, matching the original order).
pub fn search(directory: &Path, pred: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut result = Vec::new();
    search_impl(directory, pred, &mut result);
    result
}
fn search_impl(directory: &Path, pred: &dyn Fn(&Path) -> bool, result: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() { search_impl(&path, pred, result); }
        if pred(&path) { result.push(path); }
    }
}

pub fn setup_py_contents() -> Vec<u8> {
    b"\nfrom setuptools import setup\n\nsetup()\n".to_vec()
}
pub fn pyproject_toml_contents(module_name: &str, version: &str) -> Vec<u8> {
    format!(r#"
[build-system]
requires = ["setuptools >= 61.0"]
build-backend = "setuptools.build_meta"

[project]
name = "{module_name}"
version = "{version}"
dependencies = []

requires-python = ">=3.11"
authors = [
  {{name = "Developer Name", email = "name@example.com"}},
]
maintainers = [
  {{name = "Developer Name", email = "name@example.com"}}
]
description = "Dummy description."
keywords = ["egg", "bacon", "sausage", "tomatoes", "Lobster Thermidor"]
classifiers = [
  "Development Status :: 4 - Beta",
  "Programming Language :: Python"
]
"#).into_bytes()
}
pub fn setup_contents(module_name: &str, version: &str) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([
        ("setup.py".to_string(), setup_py_contents()),
        ("pyproject.toml".to_string(), pyproject_toml_contents(module_name, version)),
    ])
}

/// Unique temp directory guard (removed on drop), standing in for
/// `tempfile.TemporaryDirectory`.
pub struct TempDir(pub PathBuf);
impl TempDir {
    pub fn new(tag: &str) -> std::io::Result<Self> {
        let base = std::env::temp_dir();
        for n in 0..1000 {
            let path = base.join(format!("bl_pkg_wheel_{tag}_{}_{n}", std::process::id()));
            if std::fs::create_dir(&path).is_ok() { return Ok(Self(path)); }
        }
        Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "no free temp dir"))
    }
}
impl Drop for TempDir {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

/// Build a wheel from explicit package contents; returns
/// (filename, data). `python` is `sys.executable`'s stand-in.
pub fn generate_from_file_data(module_name: &str, version: &str,
                               package_contents: &BTreeMap<String, Vec<u8>>,
                               python: &str) -> Result<(String, Vec<u8>), String> {
    let temp = TempDir::new(module_name).map_err(|e| e.to_string())?;
    contents_to_filesystem(package_contents, &temp.0).map_err(|e| e.to_string())?;
    contents_to_filesystem(&setup_contents(module_name, version), &temp.0)
        .map_err(|e| e.to_string())?;
    let output = Command::new(python)
        .args(["setup.py", "bdist_wheel"])
        .current_dir(&temp.0)
        .output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("failed to create wheel!: {}",
                           String::from_utf8_lossy(&output.stderr)));
    }
    let result = search(&temp.0, &|p: &Path| {
        p.file_name().map(|n| n.to_string_lossy().ends_with(".whl")).unwrap_or(false)
    });
    if result.len() != 1 {
        return Err("failed to create wheel!".to_string());
    }
    let data = std::fs::read(&result[0]).map_err(|e| e.to_string())?;
    let filename = result[0].file_name().unwrap().to_string_lossy().into_owned();
    Ok((filename, data))
}

/// Build a wheel whose package is a single `__init__.py` with `source`.
pub fn generate_from_source(module_name: &str, version: &str, source: &str,
                            python: &str) -> Result<(String, Vec<u8>), String> {
    let contents = BTreeMap::from([
        (format!("{module_name}/__init__.py"), source.as_bytes().to_vec()),
    ]);
    generate_from_file_data(module_name, version, &contents, python)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_project_files() {
        let contents = setup_contents("my_module", "1.2.3");
        let toml = String::from_utf8(contents["pyproject.toml"].clone()).unwrap();
        assert!(toml.contains("name = \"my_module\""));
        assert!(toml.contains("version = \"1.2.3\""));
        assert!(toml.contains("setuptools >= 61.0"));
        assert!(String::from_utf8(contents["setup.py"].clone()).unwrap().contains("setup()"));
    }
    #[test]
    fn contents_and_search() {
        let temp = TempDir::new("test").unwrap();
        let mut contents = BTreeMap::new();
        contents.insert("pkg/__init__.py".to_string(), b"x".to_vec());
        contents.insert("dist/pkg-1.0-py3-none-any.whl".to_string(), b"y".to_vec());
        contents_to_filesystem(&contents, &temp.0).unwrap();
        let wheels = search(&temp.0, &|p: &Path| p.to_string_lossy().ends_with(".whl"));
        assert_eq!(wheels.len(), 1);
    }
}
