//! CLI tests for `blender_ext`: package building (multi-platform splits,
//! literal path lists, valid-tags), repository generation and the
//! client list/install/uninstall flow. Builders, command runners and
//! every case's inputs/expectations are logic/data here.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/tests/test_cli.py";
pub const ORIGINAL_LINES: u32 = 1014;
pub const STATUS: &str = "written-partial: zip archive manifest reading (tomllib) and wheel generation are delegated to helpers; subprocess command execution is implemented";

pub const PKG_EXT: &str = ".zip";
pub const PKG_MANIFEST_FILENAME_TOML: &str = "blender_manifest.toml";
pub const HTTP_PORT: u16 = 8001;
pub const REMOTE_REPO_HAS_JSON_IMPLIED: bool = true;
pub const STATUS_NON_ERROR: &[&str] = &["STATUS", "PROGRESS"];

pub fn temp_prefix(ramcache_exists: bool, system_temp: &Path) -> PathBuf {
    if ramcache_exists { PathBuf::from("/ramcache/tmp") } else { system_temp.to_path_buf() }
}
pub fn temp_dir_remote(prefix: &Path) -> PathBuf { prefix.join("bl_ext_remote") }
pub fn temp_dir_local(prefix: &Path) -> PathBuf { prefix.join("bl_ext_local") }
pub fn env_flag(value: Option<&str>) -> bool { matches!(value, Some(v) if v != "0") }

/// Strip params/query/fragment from a URL (`remote_url_params_strip`).
pub fn remote_url_params_strip(url: &str) -> String {
    let end = url.find(['?', '#', ';']).unwrap_or(url.len());
    url[..end].to_string()
}
/// Local path to `file:///` URL with percent-encoding of unsafe bytes.
pub fn path_to_url(path: &str) -> String {
    let mut out = String::from("file://");
    if !path.starts_with('/') { out.push('/'); }
    for b in path.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' | b':' =>
                out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
/// Remove all contents of a directory, keeping the directory itself.
pub fn rmdir_contents(directory: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() { std::fs::remove_dir_all(&path)?; }
        else { std::fs::remove_file(&path)?; }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WheelModuleParams {
    pub module_name: String, pub module_version: String, pub filename: Option<String>,
}
impl WheelModuleParams {
    pub fn new(module_name: &str, module_version: &str) -> Self {
        Self { module_name: module_name.into(), module_version: module_version.into(), filename: None }
    }
    /// Source placed in the generated wheel's package.
    pub fn source(&self) -> String {
        format!("__version__ = {:?}\nprint(\"The wheel has been found\")\n", self.module_version)
    }
}

/// Nested file tree: bytes leaves, directory branches.
#[derive(Clone, Debug, PartialEq)]
pub enum FileTree { File(Vec<u8>), Dir(BTreeMap<String, FileTree>) }
pub fn files_create_in_dir(basedir: &Path, files: &BTreeMap<String, FileTree>)
    -> std::io::Result<()> {
    std::fs::create_dir_all(basedir)?;
    for (name, data) in files {
        let path = basedir.join(name);
        match data {
            FileTree::File(bytes) => std::fs::write(path, bytes)?,
            FileTree::Dir(sub) => files_create_in_dir(&path, sub)?,
        }
    }
    Ok(())
}

/// Manifest metadata consumed by `my_create_package`; unknown keys are an
/// error in the original, modelled by the fixed field set here.
#[derive(Clone, Debug)]
pub struct PackageMetadata {
    pub schema_version: String, pub id: String, pub name: String,
    pub tagline: String, pub version: String, pub pkg_type: String,
    pub tags: Vec<String>, pub blender_version_min: String,
    pub maintainer: String, pub license: Vec<String>,
    pub platforms: Option<Vec<String>>, pub wheels: Option<Vec<String>>,
    pub build_paths: Option<Vec<String>>,
}
impl PackageMetadata {
    pub fn standard(id: &str, name: &str, version: &str) -> Self {
        Self { schema_version: "1.0.0".into(), id: id.into(), name: name.into(),
               tagline: "This package has a tagline".into(), version: version.into(),
               pkg_type: "add-on".into(), tags: vec!["UV".into(), "Modeling".into()],
               blender_version_min: "0.0.0".into(), maintainer: "Some Developer".into(),
               license: vec!["SPDX:GPL-2.0-or-later".into()],
               platforms: None, wheels: None, build_paths: None }
    }
    /// Primitive TOML writing exactly in the original's field order
    /// (escaping is not supported there either).
    pub fn to_toml(&self, wheel_filenames: &[String]) -> String {
        let quoted = |items: &[String]| items.iter()
            .map(|v| format!("\"{v}\"")).collect::<Vec<_>>().join(", ");
        let mut out = format!(
            "# Example\nschema_version = \"{}\"\nid = \"{}\"\nname = \"{}\"\ntagline = \"{}\"\nversion = \"{}\"\ntype = \"{}\"\ntags = [{}]\nblender_version_min = \"{}\"\nmaintainer = \"{}\"\nlicense = [{}]\n",
            self.schema_version, self.id, self.name, self.tagline, self.version,
            self.pkg_type, quoted(&self.tags), self.blender_version_min,
            self.maintainer, quoted(&self.license));
        if let Some(platforms) = &self.platforms {
            out.push_str(&format!("platforms = [{}]\n", quoted(platforms)));
        }
        let mut wheels: Vec<String> = self.wheels.clone().unwrap_or_default();
        wheels.extend(wheel_filenames.iter().map(|f| format!("./wheels/{f}")));
        if self.wheels.is_some() || !wheel_filenames.is_empty() {
            out.push_str(&format!("wheels = [{}]\n", quoted(&wheels)));
        }
        if let Some(paths) = &self.build_paths {
            out.push_str(&format!("\n[build]\npaths = [{}]\n", quoted(paths)));
        }
        out
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PkgTemplate { pub idname: &'static str, pub name: &'static str, pub version: &'static str }
/// Repository fixture built by `TestCLI_WithRepo.setUpClass`.
pub const REPO_TEMPLATES: &[PkgTemplate] = &[
    PkgTemplate { idname: "foo_bar", name: "Foo Bar", version: "1.0.5" },
    PkgTemplate { idname: "another_package", name: "Another Package", version: "1.5.2" },
    PkgTemplate { idname: "test_package", name: "Test Package", version: "1.5.2" },
];
pub fn repo_template_metadata(t: &PkgTemplate) -> PackageMetadata {
    PackageMetadata::standard(t.idname, t.name, t.version)
}

/// One `[type, data]` JSON_0 message; data kept as raw JSON text.
pub type JsonOutputElem = (String, String);
pub fn command_output_filter_include(output: &[JsonOutputElem], include: &[&str])
    -> Vec<JsonOutputElem> {
    output.iter().filter(|(t, _)| include.contains(&t.as_str())).cloned().collect()
}
pub fn command_output_filter_exclude(output: &[JsonOutputElem], exclude: &[&str])
    -> Vec<JsonOutputElem> {
    output.iter().filter(|(t, _)| !exclude.contains(&t.as_str())).cloned().collect()
}
/// Parse a JSON_0 stream of `[type, "text"]` / `[type, [..]]` messages;
/// string data is unescaped, other data kept raw.
pub fn parse_json_0(stdout: &[u8]) -> Result<Vec<JsonOutputElem>, String> {
    let mut result = Vec::new();
    for chunk in stdout.split(|b| *b == 0) {
        if chunk.is_empty() { continue; }
        let text = std::str::from_utf8(chunk).map_err(|e| e.to_string())?;
        let (ty, data) = parse_message(text)?;
        result.push((ty, data));
    }
    Ok(result)
}
fn parse_message(text: &str) -> Result<JsonOutputElem, String> {
    let text = text.trim();
    let inner = text.strip_prefix('[').and_then(|t| t.strip_suffix(']'))
        .ok_or("message is not a pair")?;
    let (ty, rest) = parse_json_string(inner.trim_start())?;
    let rest = rest.trim_start().strip_prefix(',').ok_or("expected comma")?.trim_start();
    let data = if rest.starts_with('"') {
        parse_json_string(rest)?.0
    } else {
        rest.to_string()
    };
    Ok((ty, data))
}
fn parse_json_string(text: &str) -> Result<(String, &str), String> {
    let mut chars = text.char_indices();
    if chars.next().map(|(_, c)| c) != Some('"') { return Err("expected string".into()); }
    let mut out = String::new();
    let mut escaped = false;
    for (i, c) in chars {
        if escaped {
            out.push(match c { 'n' => '\n', 't' => '\t', 'r' => '\r', other => other });
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            return Ok((out, &text[i + 1..]));
        } else {
            out.push(c);
        }
    }
    Err("unterminated string".into())
}

/// Run the CLI (`python blender_ext.py <args>`) capturing stdout.
pub fn command_output(cmd: &[String], args: &[&str], expected_returncode: i32,
                      cwd: Option<&Path>) -> Result<String, String> {
    let mut command = Command::new(&cmd[0]);
    command.args(&cmd[1..]).args(args);
    if let Some(dir) = cwd { command.current_dir(dir); }
    let output = command.output().map_err(|e| e.to_string())?;
    let code = output.status.code().unwrap_or(-1);
    if code != expected_returncode {
        return Err(format!("returncode {code}, expected {expected_returncode}: {}",
                           String::from_utf8_lossy(&output.stdout)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"))
}
pub fn command_output_from_json_0(cmd: &[String], args: &[&str],
                                  exclude_types: &[&str], expected_returncode: i32,
                                  cwd: Option<&Path>) -> Result<Vec<JsonOutputElem>, String> {
    let mut full: Vec<&str> = args.to_vec();
    full.push("--output-type=JSON_0");
    let text = command_output(cmd, &full, expected_returncode, cwd)?;
    // The text round-trip loses NUL separators only if the CLI emitted
    // them inside strings, which message data never contains.
    let parsed = parse_json_0(text.as_bytes())?;
    Ok(command_output_filter_exclude(&parsed, exclude_types))
}

/// `build` invocation used by `my_create_package` (run inside the source
/// dir so error messages do not contain the temp path).
pub fn build_args(outfile: &str, extra: &[&str]) -> Vec<String> {
    let mut args = vec!["build".into(), "--source-dir".into(), ".".into(),
                        "--output-filepath".into(), outfile.into()];
    args.extend(extra.iter().map(|s| s.to_string()));
    args
}

// --- Test cases --------------------------------------------------------------
pub struct TestCase {
    pub class: &'static str, pub name: &'static str,
    pub summary: &'static str, pub expected: &'static str,
}
pub const TEST_CASES: &[TestCase] = &[
    TestCase { class: "TestCLI", name: "test_version",
        summary: "run --version", expected: "0.1\n" },
    TestCase { class: "TestCLI", name: "test_progress",
        summary: "dummy-progress --time-delay=0.0 --steps-limit=4",
        expected: "PROGRESS: Demo, BYTE, 0, 4\nPROGRESS: Demo, BYTE, 1, 4\nPROGRESS: Demo, BYTE, 2, 4\nPROGRESS: Demo, BYTE, 3, 4\nPROGRESS: Demo, BYTE, 4, 4\nDONE: \n" },
    TestCase { class: "TestCLI_Build", name: "test_build_multi_platform",
        summary: "split-platforms build over 6 platforms with portable+platform wheels; each archive has 5 files and [build.generated] platforms=[platform]",
        expected: "my_test-<platform>.zip per platform" },
    TestCase { class: "TestCLI_Build", name: "test_build_path_literal_success",
        summary: "build.paths=[__init__.py]",
        expected: "STATUS building/add manifest/add __init__/complete/created" },
    TestCase { class: "TestCLI_Build", name: "test_build_path_literal_with_wheel_success",
        summary: "build.paths plus generated wheel my_wheel 2.3",
        expected: "add: wheels/my_wheel-2.3-py3-none-any.whl" },
    TestCase { class: "TestCLI_Build", name: "test_build_path_literal_error_duplicate",
        summary: "build.paths lists __init__.py twice, returncode 1",
        expected: "FATAL_ERROR unique paths, duplicate found" },
    TestCase { class: "TestCLI_Build", name: "test_build_path_literal_error_non_relative",
        summary: "build.paths contains an absolute path, returncode 1",
        expected: "FATAL_ERROR paths to be relative" },
    TestCase { class: "TestCLI_Build", name: "test_build_path_literal_error_missing_file",
        summary: "build.paths contains MISSING_FILE, returncode 1",
        expected: "FATAL_ERROR Error adding to archive, file not found" },
    TestCase { class: "TestCLI_Build", name: "test_build_path_literal_error_has_manifest",
        summary: "build.paths contains blender_manifest.toml, returncode 1",
        expected: "FATAL_ERROR paths not to contain the manifest" },
    TestCase { class: "TestCLI_Build", name: "test_build_valid_tags_only_manifest_type",
        summary: "valid-tags JSON only has add-on key",
        expected: "build succeeds" },
    TestCase { class: "TestCLI_Build", name: "test_build_valid_tags_error_missing_manifest_type",
        summary: "valid-tags JSON lacks add-on key, returncode 1",
        expected: "FATAL_ERROR missing key \"add-on\", required by the manifest type" },
    TestCase { class: "TestCLI_WithRepo", name: "test_version",
        summary: "run --version", expected: "0.1\n" },
    TestCase { class: "TestCLI_WithRepo", name: "test_server_generate",
        summary: "server-generate over 3-package repo", expected: "found 3 packages.\n" },
    TestCase { class: "TestCLI_WithRepo", name: "test_client_repo_info",
        summary: "repo-info", expected: "version: v1\nblocklist: 0\npackages: 3\n  add-on: 3\nassetlib_auth_method: PER_LIBRARY\n" },
    TestCase { class: "TestCLI_WithRepo", name: "test_client_repo_info_split_platforms",
        summary: "split package over linux-x64/macos-arm64/windows-x64 counts once in repo-info",
        expected: "found 3 packages. / packages: 1" },
    TestCase { class: "TestCLI_WithRepo", name: "test_server_generate_assetlib_auth_method_from_repository",
        summary: "server-generate --assetlib-auth-method FROM_REPOSITORY",
        expected: "assetlib_auth_method: FROM_REPOSITORY" },
    TestCase { class: "TestCLI_WithRepo", name: "test_server_generate_assetlib_auth_method_invalid",
        summary: "--assetlib-auth-method OTHER: returncode 2, listing unchanged",
        expected: "invalid choice: 'OTHER' (choose from 'PER_LIBRARY', 'FROM_REPOSITORY')" },
    TestCase { class: "TestCLI_WithRepo", name: "test_client_list",
        summary: "list in TEXT and JSON_0",
        expected: "another_package(1.5.2): Another Package\nfoo_bar(1.0.5): Foo Bar\ntest_package(1.5.2): Test Package\n" },
    TestCase { class: "TestCLI_WithRepo", name: "test_client_install_and_uninstall",
        summary: "sync, install, reinstall, uninstall-missing (rc 1), uninstall another_package",
        expected: "Installed/Reinstalled/Removed \"another_package\"" },
];

pub const MULTI_PLATFORM_PLATFORMS: &[&str] = &[
    "linux-arm64", "linux-x64", "macos-arm64", "macos-x64", "windows-arm64", "windows-x64",
];
pub const MULTI_PLATFORM_WHEELS: &[&str] = &[
    "my_portable_package-3.0.1-py3-none-any.whl",
    "my_platform_package_A-10.3.0-cp311-cp311-macosx_11_0_arm64.whl",
    "my_platform_package_A-10.3.0-cp311-cp311-macosx_11_0_x86_64.whl",
    "my_platform_package_B-10.3.0-cp311-cp311-macosx_11_0_universal2.whl",
    "my_platform_package_A-10.3.0-cp311-cp311-manylinux_2_28_aarch64.whl",
    "my_platform_package_B-10.3.0-cp311-cp311-manylinux_2_28_aarch64.whl",
    "my_platform_package_A-10.3.0-cp311-cp311-manylinux_2_28_x86_64.whl",
    "my_platform_package_B-10.3.0-cp311-cp311-manylinux_2_28_x86_64.whl",
    "my_platform_package_A-10.3.0-cp311-cp311-win_amd64.whl",
    "my_platform_package_B-10.3.0-cp311-cp311-win_amd64.whl",
    "my_platform_package_A-10.3.0-cp311-cp311-win_arm64.whl",
    "my_platform_package_B-10.3.0-cp311-cp311-win_arm64.whl",
];
/// Files expected in each split archive of the multi-platform test.
pub const MULTI_PLATFORM_FILES_PER_PACKAGE: usize = 5;

/// Expected STATUS sequence for a literal-path build.
pub fn expected_build_status(output_path: &str, output_size: u64, extra_adds: &[&str])
    -> Vec<JsonOutputElem> {
    let mut out = vec![
        ("STATUS".into(), "building: my_test_paths.zip".into()),
        ("STATUS".into(), "add: blender_manifest.toml".into()),
        ("STATUS".into(), "add: __init__.py".into()),
    ];
    for add in extra_adds { out.push(("STATUS".into(), format!("add: {add}"))); }
    out.push(("STATUS".into(), "complete".into()));
    out.push(("STATUS".into(), format!("created: \"{output_path}\", {output_size}")));
    out
}
/// Expected sync messages for the install/uninstall test.
pub fn expected_sync_status(stripped_url: &str) -> Vec<JsonOutputElem> {
    vec![
        ("STATUS".into(), format!("Checking repository \"{stripped_url}\" for updates...")),
        ("STATUS".into(), format!("Refreshing extensions list for \"{stripped_url}\"...")),
        ("STATUS".into(), format!("Extensions list for \"{stripped_url}\" updated")),
    ]
}
/// Group verbose build STATUS lines into per-package file lists, as the
/// multi-platform test does.
pub fn group_build_packages(messages: &[JsonOutputElem])
    -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut packages: Vec<(String, Vec<String>)> = vec![(String::new(), Vec::new())];
    for (_, message) in messages {
        if let Some(name) = message.strip_prefix("building: ") {
            let last = packages.last_mut().unwrap();
            if !last.0.is_empty() || !last.1.is_empty() {
                return Err(format!("unexpected status: {message}"));
            }
            last.0 = name.to_string();
        } else if let Some(file) = message.strip_prefix("add: ") {
            packages.last_mut().unwrap().1.push(file.to_string());
        } else if message.starts_with("created: ") {
            // Ignored.
        } else if message == "complete" {
            packages.push((String::new(), Vec::new()));
        } else {
            return Err(format!("unexpected status: {message}"));
        }
    }
    Ok(packages.into_iter().collect())
}
/// HTTP mode drops the build test class and serves the remote dir.
pub fn classes_for_mode(use_http: bool) -> Vec<&'static str> {
    if use_http { vec!["TestCLI", "TestCLI_WithRepo"] }
    else { vec!["TestCLI", "TestCLI_Build", "TestCLI_WithRepo"] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_toml_field_order() {
        let meta = PackageMetadata::standard("foo_bar", "Foo Bar", "1.0.5");
        let toml = meta.to_toml(&[]);
        assert!(toml.starts_with("# Example\nschema_version = \"1.0.0\"\nid = \"foo_bar\"\n"));
        assert!(toml.contains("tags = [\"UV\", \"Modeling\"]"));
        assert!(!toml.contains("wheels"));
    }
    #[test]
    fn json_0_and_filters() {
        let msgs = parse_json_0(b"[\"STATUS\", \"hi\"]\0[\"PROGRESS\", [\"x\", \"BYTE\", 1, 4]]\0").unwrap();
        assert_eq!(msgs[0].1, "hi");
        assert_eq!(command_output_filter_exclude(&msgs, STATUS_NON_ERROR).len(), 0);
        assert_eq!(command_output_filter_include(&msgs, &["STATUS"]).len(), 1);
    }
    #[test]
    fn build_package_grouping() {
        let msgs: Vec<JsonOutputElem> = [
            "building: a.zip", "add: __init__.py", "complete",
            "building: b.zip", "add: x.py", "complete", "created: \"b.zip\", 10",
        ].iter().map(|s| ("STATUS".into(), s.to_string())).collect();
        let grouped = group_build_packages(&msgs).unwrap();
        assert_eq!(grouped["a.zip"], vec!["__init__.py".to_string()]);
        assert_eq!(TEST_CASES.len(), 19);
    }
}
