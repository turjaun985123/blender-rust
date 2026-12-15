//! Blender-CLI extension tests: packaging commands run through a real
//! Blender binary, covering wheels, platform/version compatibility,
//! module violations, blocklists, unknown types and asset libraries.
//! Fixture builders, command/env construction and every scenario's
//! inputs/expectations are logic/data here.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/tests/test_cli_blender.py";
pub const ORIGINAL_LINES: u32 = 1924;
pub const STATUS: &str = "written-partial: Blender subprocess execution, bpy preferences/asset-library state and wheel generation are caller responsibilities";

pub const PKG_EXT: &str = ".zip";
pub const PKG_MANIFEST_FILENAME_TOML: &str = "blender_manifest.toml";
pub const BLENDER_ENABLE_EXTENSION_ARGS: &[&str] = &["--online-mode", "--python-exit-code", "1"];
pub const USER_DIRS: &[&str] = &["config", "datafiles", "extensions", "scripts"];
pub const REPO_ID: &str = "test_repo_module_name";
pub const REPO_NAME: &str = "MyTestRepo";

/// ASAN options: leaks unchecked, existing value preserved.
pub fn asan_options(existing: &str) -> String {
    format!("exitcode=0:leak_check_at_exit=0:{existing}")
}
/// Parse `Blender X.Y.Z ...` version output (second whitespace token).
pub fn parse_blender_version(output: &[u8]) -> Result<(u32, u32, u32), String> {
    let text = String::from_utf8_lossy(output);
    let version = text.split_whitespace().nth(1).ok_or("no version token")?;
    let parts: Vec<u32> = version.split('.')
        .map(|p| p.parse::<u32>().map_err(|_| format!("bad version {version}")))
        .collect::<Result<_, _>>()?;
    if parts.len() != 3 { return Err(format!("bad version {version}")); }
    Ok((parts[0], parts[1], parts[2]))
}
/// Version string offset from the running Blender (for compat ranges).
pub fn blender_version_relative(current: (u32, u32, u32), offset: (i32, i32, i32)) -> String {
    let v = (current.0 as i32 + offset.0, current.1 as i32 + offset.1, current.2 as i32 + offset.2);
    assert!(v.0 >= 0 && v.1 >= 0 && v.2 >= 0);
    format!("{}.{}.{}", v.0, v.1, v.2)
}
/// Add-on `__init__.py` body announcing register/unregister, with an
/// optional distinguishing text suffix.
pub fn python_script_generate_for_addon(text: &str) -> String {
    let sep = if text.is_empty() { "" } else { " " };
    format!("def register():\n    print(\"Register success{sep}{text}:\", __name__)\n\ndef unregister():\n    print(\"Unregister success{sep}{text}:\", __name__)\n")
}
pub fn pkg_display_name(pkg_idname: &str) -> String {
    pkg_idname.split('_').map(|w| {
        let mut chars = w.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => String::new(),
        }
    }).collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WheelModuleParams {
    pub module_name: String, pub module_version: String, pub filename: Option<String>,
}
impl WheelModuleParams {
    pub fn new(module_name: &str, module_version: &str) -> Self {
        Self { module_name: module_name.into(), module_version: module_version.into(), filename: None }
    }
    pub fn with_filename(mut self, filename: &str) -> Self {
        self.filename = Some(filename.into());
        self
    }
    pub fn source(&self) -> String {
        format!("__version__ = {:?}\nprint(\"The wheel has been found\")\n", self.module_version)
    }
}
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
/// Write a {relative path: bytes} tree (forward-slash keys).
pub fn contents_to_filesystem(contents: &BTreeMap<String, Vec<u8>>, directory: &Path)
    -> std::io::Result<()> {
    for (key, value) in contents {
        let path_full = directory.join(key);
        if let Some(parent) = path_full.parent() { std::fs::create_dir_all(parent)?; }
        std::fs::write(path_full, value)?;
    }
    Ok(())
}

fn manifest_head(pkg_idname: &str, pkg_type: &str, blender_version_min: Option<&str>,
                 blender_version_max: Option<&str>, with_example: bool) -> String {
    let mut out = String::new();
    if with_example { out.push_str("# Example\n"); }
    out.push_str(&format!(
        "schema_version = \"1.0.0\"\nid = \"{pkg_idname}\"\nname = \"{}\"\ntype = \"{pkg_type}\"\n",
        pkg_display_name(pkg_idname)));
    if pkg_type == "add-on" { out.push_str("tags = [\"UV\"]\n"); }
    out.push_str(&format!(
        "maintainer = \"Maintainer Name <username@addr.com>\"\nlicense = [\"SPDX:GPL-2.0-or-later\"]\nversion = \"1.0.0\"\ntagline = \"This is a tagline\"\nblender_version_min = \"{}\"\n",
        blender_version_min.unwrap_or("0.0.0")));
    if let Some(max) = blender_version_max {
        out.push_str(&format!("blender_version_max = \"{max}\"\n"));
    }
    out
}
/// `create_package_addon` manifest + `__init__.py` contents.
pub fn create_package_addon_files(pkg_idname: &str, wheel_filenames: &[String],
                                  platforms: Option<&[&str]>,
                                  blender_version_min: Option<&str>,
                                  blender_version_max: Option<&str>,
                                  python_script: Option<&str>,
                                  wheel_module_names: &[&str])
    -> BTreeMap<String, Vec<u8>> {
    let mut manifest = manifest_head(pkg_idname, "add-on", blender_version_min, blender_version_max, true);
    manifest.push('\n');
    if !wheel_filenames.is_empty() {
        manifest.push_str("wheels = [\n");
        for f in wheel_filenames { manifest.push_str(&format!("    \"./wheels/{f}\",\n")); }
        manifest.push_str("]\n");
    }
    if let Some(platforms) = platforms {
        let quoted = platforms.iter().map(|p| format!("\"{p}\"")).collect::<Vec<_>>().join(", ");
        manifest.push_str(&format!("platforms = [{quoted}]\n"));
    }
    let mut init = String::new();
    for module in wheel_module_names { init.push_str(&format!("import {module}\n")); }
    init.push_str(python_script.unwrap_or(&python_script_generate_for_addon("")));
    BTreeMap::from([
        (PKG_MANIFEST_FILENAME_TOML.to_string(), manifest.into_bytes()),
        ("__init__.py".to_string(), init.into_bytes()),
    ])
}
pub fn create_package_theme_manifest(pkg_idname: &str, blender_version_min: Option<&str>,
                                     blender_version_max: Option<&str>) -> String {
    manifest_head(pkg_idname, "theme", blender_version_min, blender_version_max, false)
}
/// Asset-library manifest; auth values are raw TOML so malformed types
/// can be tested.
pub fn create_package_asset_library_manifest(pkg_idname: &str,
                                             blender_version_min: Option<&str>,
                                             blender_version_max: Option<&str>,
                                             remote_url: Option<&str>,
                                             asset_library_auth: Option<&[(&str, &str)]>) -> String {
    let mut out = manifest_head(pkg_idname, "asset-library", blender_version_min, blender_version_max, false);
    if let Some(url) = remote_url {
        out.push_str(&format!("\n[asset_library]\nremote_url = \"{url}\"\n"));
    }
    if let Some(auth) = asset_library_auth {
        out.push_str("\n[asset_library.auth]\n");
        for (key, value) in auth { out.push_str(&format!("{key} = {value}\n")); }
    }
    out
}
pub const THEME_XML: &[u8] = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<bpy/>\n";

/// Temporary directory set initialized by `main`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TempDirs {
    pub blender_user: PathBuf, pub remote: PathBuf, pub remote_as_url: String,
    pub local: PathBuf, pub home: PathBuf, pub home_cache: PathBuf, pub tmpdir: PathBuf,
}
/// Environment overlay for Blender invocations (keeps the test out of
/// the user's home; ASAN log redirected out of stdout/stderr).
pub fn env_overlay(dirs: &TempDirs, existing_asan: &str) -> Vec<(&'static str, String)> {
    vec![
        ("TMPDIR", dirs.tmpdir.to_string_lossy().into_owned()),
        ("BLENDER_USER_RESOURCES", dirs.blender_user.to_string_lossy().into_owned()),
        ("HOME", dirs.home.to_string_lossy().into_owned()),
        ("XDG_CACHE_HOME", dirs.home_cache.to_string_lossy().into_owned()),
        ("ASAN_OPTIONS", format!("log_path={}:{}",
            dirs.tmpdir.join("blender_asan.txt").display(), asan_options(existing_asan))),
    ]
}
pub fn blender_command(blender_bin: &str, args: &[&str]) -> Vec<String> {
    let mut cmd = vec![blender_bin.to_string()];
    cmd.extend(BLENDER_ENABLE_EXTENSION_ARGS.iter().map(|s| s.to_string()));
    cmd.extend(args.iter().map(|s| s.to_string()));
    cmd
}
pub fn blender_extensions_command(blender_bin: &str, args: &[&str]) -> Vec<String> {
    let mut full = vec!["--command", "extension"];
    full.extend(args.iter().copied());
    blender_command(blender_bin, &full)
}
/// Shell-script rendering of a command (TEMP_COMMAND_OUTPUT debugging).
pub fn command_as_shell_script(env: &[(&str, String)], cwd: &Path, cmd: &[String]) -> String {
    let mut out = String::from("#!/usr/bin/env bash\n");
    for (k, v) in env { out.push_str(&format!("export {k}={}\n", shell_quote(v))); }
    out.push_str(&format!("\ncd {}\n\n", shell_quote(&cwd.to_string_lossy())));
    for (i, arg) in cmd.iter().enumerate() {
        if i != 0 { out.push_str("  "); }
        out.push_str(&shell_quote(arg));
        if i + 1 != cmd.len() { out.push_str(" \\\n"); }
    }
    out.push('\n');
    out
}
pub fn shell_quote(s: &str) -> String {
    if s.chars().all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c)) && !s.is_empty() {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\"'\"'"))
    }
}
/// `run_blender_no_errors` verdict: zero returncode and empty stderr.
pub fn check_no_errors(returncode: i32, stdout: &str, stderr: &str) -> Result<String, String> {
    if returncode != 0 {
        return Err(format!("Expected zero returncode, got {returncode}\nSTDOUT:\n{stdout}\nSTDERR:\n{stderr}"));
    }
    if !stderr.is_empty() {
        return Err(format!("Expected empty stderr, got {stderr}"));
    }
    Ok(stdout.to_string())
}

/// Mixin repo setup/teardown + package build expectations.
pub fn repo_add_args(temp_dir_local: &str, temp_dir_remote_as_url: &str, use_remote: bool)
    -> Vec<String> {
    let mut args = vec!["repo-add".into(), "--name".into(), REPO_NAME.into(),
                        "--directory".into(), temp_dir_local.into()];
    if use_remote {
        args.push("--url".into());
        args.push(temp_dir_remote_as_url.into());
    }
    args.push("--clear-all".into());
    args.push(REPO_ID.into());
    args
}
pub fn build_package_args(source_dir: &str, output_filepath: &str) -> Vec<String> {
    vec!["build".into(), "--source-dir".into(), source_dir.into(),
         "--output-filepath".into(), output_filepath.into()]
}
pub fn expected_build_stdout(pkg_filename: &str, output_filepath: &str, size: u64) -> String {
    format!("building: {pkg_filename}{PKG_EXT}\ncomplete\ncreated: \"{output_filepath}\", {size}\n")
}
/// Validation of `build_package` argument combinations per type.
pub fn validate_build_package_args(pkg_type: &str, has_wheels: bool, has_platforms: bool,
                                   has_python_script: bool) -> Result<(), String> {
    match pkg_type {
        "add-on" => Ok(()),
        "theme" | "asset-library" => {
            if has_wheels { return Err(format!("wheels are not supported for {pkg_type} packages")); }
            if has_platforms { return Err(format!("platforms are not supported for {pkg_type} packages")); }
            if has_python_script { return Err(format!("python_script is not supported for {pkg_type} packages")); }
            Ok(())
        }
        other => Err(format!("No create_package_* helper for pkg_type={other:?}")),
    }
}
pub fn status_lines(stdout: &str, prefix: &str) -> Vec<String> {
    stdout.lines().filter(|l| l.starts_with(prefix)).map(|l| l.to_string()).collect()
}
pub fn last_line(stdout: &str) -> &str {
    stdout.trim_end_matches('\n').rsplit('\n').next().unwrap_or("")
}
/// Parse `BL_REMOTE_LIB:<enabled>\t<url>\t<name>` probe output.
pub fn parse_remote_asset_library_info(stdout: &str) -> Vec<(String, String, bool)> {
    let prefix = "BL_REMOTE_LIB:";
    stdout.lines().filter(|l| l.starts_with(prefix)).map(|l| {
        let mut parts = l[prefix.len()..].splitn(3, '\t');
        let enabled = parts.next().unwrap_or("0") == "1";
        let url = parts.next().unwrap_or("").trim_end_matches('/').to_string();
        let name = parts.next().unwrap_or("").to_string();
        (name, url, enabled)
    }).collect()
}
pub fn parse_remote_asset_library_urls(stdout: &str) -> Vec<String> {
    let prefix = "BL_REMOTE_LIB_URL:";
    stdout.lines().filter(|l| l.starts_with(prefix))
        .map(|l| l[prefix.len()..].trim_end_matches('/').to_string()).collect()
}
/// Embedded Python version probe: parse `X.Y` from Blender stdout.
pub fn parse_python_version(stdout: &str) -> Option<(u32, u32)> {
    let mut parts = stdout.trim().split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

// --- Scenarios ---------------------------------------------------------------
pub struct TestCase {
    pub class: &'static str, pub name: &'static str,
    pub summary: &'static str, pub expected: &'static str,
}
pub const TEST_CASES: &[TestCase] = &[
    TestCase { class: "TestSimple", name: "test_simple_package",
        summary: "build my_test_pkg with wheel my_custom_wheel 1.0.1; server-generate, sync, repo-list, list, install --enable, remove; wheel module gone (exit 64); then 3 more packages sharing the wheel at 2.0.1/4.0.1/3.0.1 install together and newest wheel wins (exit 64)",
        expected: "found 1/4 packages.; STATUS Installed/Removed \"my_test_pkg\"" },
    TestCase { class: "TestSimple", name: "test_install_files",
        summary: "local repo (no remote); install-file twice (Installed, Reinstalled); read-only dir inside package (non-Windows) relocates then reinstalls",
        expected: "STATUS Relocated directory that could not be removed ...; STATUS Reinstalled \"my_test_pkg\"" },
    TestCase { class: "TestPlatform", name: "test_platform_filter",
        summary: "same id for this/other platform and old/new Blender ranges; install picks this-platform build; conflicting overlapping build warns on server-generate",
        expected: "found 3 then 5 packages.; Register success for this platform" },
    TestCase { class: "TestPythonVersions", name: "test_server_generate_version_with_dupes",
        summary: "wheels with duplicate Python versions, blender 4.2.0-4.3.0",
        expected: "server-generate warns about duplicates, returncode 0, empty stderr" },
    TestCase { class: "TestPythonVersions", name: "test_server_generate_version_with_dupes_major_only_mix",
        summary: "major-only (py3) mixed with major.minor wheel versions",
        expected: "duplicate warning, returncode 0" },
    TestCase { class: "TestPythonVersions", name: "test_server_generate_version_without_dupes",
        summary: "distinct wheel Python versions",
        expected: "found 3 packages." },
    TestCase { class: "TestPythonVersions", name: "test_server_generate_version_with_stable_abi",
        summary: "stable-ABI (abi3) wheels; incompatible package install fails rc 1, compatible installs",
        expected: "found 2 packages." },
    TestCase { class: "TestModuleViolation", name: "test_extension",
        summary: "extension shipping modules that shadow stdlib names; install --enable and sys.path checks",
        expected: "found 1 packages.; STATUS Installed" },
    TestCase { class: "TestBlockList", name: "test_blocked",
        summary: "repo config blocklist with 3 packages; blocked install fails, unblocked installs",
        expected: "found 3 packages.; FATAL_ERROR blocked" },
    TestCase { class: "TestUnknownType", name: "test_unknown_type_skipped",
        summary: "index.json hand-edited with keymap/brush-set future types; list and repo-info skip them",
        expected: "found 2 packages.; my_future_keymap/my_future_asset_library absent" },
    TestCase { class: "TestVariousTypes", name: "test_build_theme_package",
        summary: "build theme package with my_theme.xml",
        expected: "building/complete/created" },
    TestCase { class: "TestVariousTypes", name: "test_server_listing_various_types",
        summary: "add-on + theme + asset-library (remote_url example.org) listing",
        expected: "found 3 packages." },
    TestCase { class: "TestVariousTypes", name: "test_repo_info_various_types",
        summary: "repo-info and repo-info --sync over the three types",
        expected: "packages: 3 with one of each type" },
    TestCase { class: "TestVariousTypes", name: "test_install_various_types",
        summary: "install all three types; asset library URL registered; remove unregisters it",
        expected: "STATUS Installed/Removed lines; URL present then absent" },
    TestCase { class: "TestAssetLibrary", name: "test_build_asset_library_package_rejects_missing_remote_url",
        summary: "asset-library without [asset_library].remote_url fails build",
        expected: "returncode != 0, stdout mentions [asset_library]" },
    TestCase { class: "TestAssetLibrary", name: "test_build_asset_library_package_with_remote_url",
        summary: "asset-library with https://example.org/assets builds",
        expected: "building/complete/created" },
    TestCase { class: "TestAssetLibrary", name: "test_build_asset_library_package_rejects_bad_remote_url",
        summary: "remote_url ftp://not-allowed.example fails build",
        expected: "returncode != 0, expected URL to start with" },
    TestCase { class: "TestAssetLibrary", name: "test_build_asset_library_package_with_auth",
        summary: "auth required=false, auth_method=TOKEN builds",
        expected: "building/complete/created" },
    TestCase { class: "TestAssetLibrary", name: "test_validate_asset_library_auth_invalid",
        summary: "auth required=\"yes\", auth_method=\"OAUTH2\" fails validate",
        expected: "returncode != 0 with both auth errors reported" },
    TestCase { class: "TestRemoteAssetLibrary", name: "test_install_remote_asset_library",
        summary: "install asset-library extension; registered remote library name/url/enabled match; remove unregisters",
        expected: "found 1 packages." },
    TestCase { class: "TestRemoteAssetLibrary", name: "test_install_two_remote_asset_libraries_sharing_one_url",
        summary: "ext_alpha + ext_beta share one remote_url; both register; removing one keeps the other",
        expected: "[Ext Alpha, Ext Beta] -> [Ext Beta] -> []" },
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_parsing_and_offsets() {
        assert_eq!(parse_blender_version(b"Blender 4.5.0\n"), Ok((4, 5, 0)));
        assert_eq!(blender_version_relative((4, 5, 0), (-2, 0, 0)), "2.5.0");
        assert_eq!(blender_version_relative((4, 5, 0), (0, 1, 0)), "4.6.0");
    }
    #[test]
    fn manifest_builders() {
        let files = create_package_addon_files("my_test_pkg", &["w-1.0-py3-none-any.whl".into()],
            Some(&["linux-x64"]), None, None, None, &["w"]);
        let manifest = String::from_utf8(files[PKG_MANIFEST_FILENAME_TOML].clone()).unwrap();
        assert!(manifest.contains("name = \"My Test Pkg\""));
        assert!(manifest.contains("\"./wheels/w-1.0-py3-none-any.whl\""));
        assert!(manifest.contains("platforms = [\"linux-x64\"]"));
        let auth = create_package_asset_library_manifest("lib", None, None,
            Some("https://example.org/assets"), Some(&[("required", "\"yes\""), ("auth_method", "\"OAUTH2\"")]));
        assert!(auth.contains("required = \"yes\""));
    }
    #[test]
    fn probe_parsing() {
        let info = parse_remote_asset_library_info("BL_REMOTE_LIB:1\thttps://x/\tExt Alpha\n");
        assert_eq!(info, vec![("Ext Alpha".to_string(), "https://x".to_string(), true)]);
        assert_eq!(TEST_CASES.len(), 21);
    }
}
