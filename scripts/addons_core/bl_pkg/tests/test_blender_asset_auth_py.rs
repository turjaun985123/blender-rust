//! Asset-library authentication test: one long stateful sequence proving
//! repository/asset-library tokens gate HTTP access and that only
//! auth-declaring libraries resolve the repository token under
//! FROM_REPOSITORY. Fixtures, command builders, expected outputs and the
//! step sequence are logic/data here; token values are supplied by the
//! harness (named, not embedded).
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::path::{Path, PathBuf};
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/tests/test_blender_asset_auth.py";
pub const ORIGINAL_LINES: u32 = 918;
pub const STATUS: &str = "written-partial: bpy execution inside Blender (asset creation, preferences, listing/asset downloaders), subprocess and HTTP server execution are caller responsibilities; token literal values are harness-supplied";

pub const TIMEOUT_SEC: f64 = 10.0;
pub const BLENDER_ENABLE_EXTENSION_ARGS: &[&str] = &["--online-mode", "--python-exit-code", "1"];
pub const PKG_EXT: &str = ".zip";
pub const BLEND_EXT: &str = ".blend";
pub const PKG_MANIFEST_FILENAME_TOML: &str = "blender_manifest.toml";
pub const REPO_ID: &str = "my_test_repo";
pub const REPO_NAME: &str = "My Test Repo";
pub const HTTP_PORT: u16 = 8003;
pub const HTTP_PORT_ASSET_FILES: u16 = 8004;
pub const REMOTE_DIRNAME_ASSET_LIBRARY_A: &str = "asset_library_a";
pub const REMOTE_DIRNAME_ASSET_LIBRARY_B: &str = "asset_library_b";
pub const REMOTE_DIRNAME_REPO: &str = "repo";
pub const USER_DIRS: &[&str] = &["config", "datafiles", "extensions", "scripts"];
/// Names of the harness-supplied tokens (values intentionally not copied).
pub const REPO_TOKEN_NAME: &str = "REPO_TOKEN";
pub const ASSET_LIBRARY_TOKEN_NAME: &str = "ASSET_LIBRARY_TOKEN";

pub fn url_base() -> String { format!("http://localhost:{HTTP_PORT}") }
pub fn url_from_remote_dirname(dirname: &str) -> String {
    format!("{}/{dirname}/", url_base())
}
pub fn repo_url() -> String { url_from_remote_dirname(REMOTE_DIRNAME_REPO) }
pub fn asset_files_url() -> String { format!("http://localhost:{HTTP_PORT_ASSET_FILES}/") }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PkgInfo {
    pub idname: &'static str, pub name: &'static str, pub tagline: &'static str,
    pub asset_library_dirname: &'static str,
    /// Whether the manifest declares `[asset_library.auth]`; without it
    /// no token is used for the library, even from its repository.
    pub use_auth: bool,
}
impl PkgInfo {
    pub fn asset_library_url(&self) -> String {
        url_from_remote_dirname(self.asset_library_dirname)
    }
    pub fn manifest_toml(&self) -> String {
        let mut out = format!(
            "schema_version = \"1.0.0\"\nid = \"{}\"\nname = \"{}\"\ntype = \"asset-library\"\nmaintainer = \"Maintainer Name <username@addr.com>\"\nlicense = [\"SPDX:GPL-2.0-or-later\"]\nversion = \"1.0.0\"\ntagline = \"{}\"\nblender_version_min = \"0.0.0\"\n\n[asset_library]\nremote_url = \"{}\"\n",
            self.idname, self.name, self.tagline, self.asset_library_url());
        if self.use_auth {
            out.push_str("\n[asset_library.auth]\nrequired = true\nauth_method = \"TOKEN\"\n");
        }
        out
    }
}
/// Two extensions, so the token must be looked up by library URL; only
/// A declares authentication, which is the difference under test.
pub const PKG_INFO: &[PkgInfo] = &[
    PkgInfo { idname: "my_test_asset_library_a", name: "My Test Asset Library A",
              tagline: "An asset library served for testing",
              asset_library_dirname: REMOTE_DIRNAME_ASSET_LIBRARY_A, use_auth: true },
    PkgInfo { idname: "my_test_asset_library_b", name: "My Test Asset Library B",
              tagline: "An asset library needing no token",
              asset_library_dirname: REMOTE_DIRNAME_ASSET_LIBRARY_B, use_auth: false },
];
/// One asset per blend file, each a different ID type.
pub const ASSET_TYPE_AND_NAME: &[(&str, &str)] = &[
    ("MESH", "my_test_asset_mesh"),
    ("BRUSH", "my_test_asset_brush"),
    ("IMAGE", "my_test_asset_image"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TempDirs {
    pub remote: PathBuf, pub remote_asset_library: PathBuf, pub remote_repo: PathBuf,
    pub remote_asset_files: PathBuf, pub local: PathBuf, pub local_asset_library: PathBuf,
    pub local_blender_user: PathBuf, pub local_home: PathBuf,
    pub local_home_cache: PathBuf, pub local_tmpdir: PathBuf,
}
impl TempDirs {
    pub fn from_root(root: &Path) -> Self {
        let remote = root.join("remote");
        let local = root.join("local");
        let local_home = local.join("home");
        Self {
            remote_asset_library: remote.join(REMOTE_DIRNAME_ASSET_LIBRARY_A),
            remote_repo: remote.join(REMOTE_DIRNAME_REPO),
            remote_asset_files: remote.join("asset_files"),
            local_asset_library: local.join("asset_library"),
            local_blender_user: local.join("blender_user"),
            local_home_cache: local_home.join(".cache"),
            local_tmpdir: local.join("tmp"),
            remote, local, local_home,
        }
    }
    pub fn all(&self) -> Vec<&PathBuf> {
        vec![&self.remote, &self.remote_asset_library, &self.remote_repo,
             &self.remote_asset_files, &self.local, &self.local_asset_library,
             &self.local_blender_user, &self.local_home, &self.local_home_cache,
             &self.local_tmpdir]
    }
}

/// Environment overlay for every Blender invocation.
pub fn env_overlay(dirs: &TempDirs, existing_asan: &str) -> Vec<(&'static str, String)> {
    vec![
        ("TMPDIR", dirs.local_tmpdir.to_string_lossy().into_owned()),
        ("BLENDER_USER_RESOURCES", dirs.local_blender_user.to_string_lossy().into_owned()),
        ("HOME", dirs.local_home.to_string_lossy().into_owned()),
        ("XDG_CACHE_HOME", dirs.local_home_cache.to_string_lossy().into_owned()),
        ("ASAN_OPTIONS", format!("log_path={}:exitcode=0:leak_check_at_exit=0:{existing_asan}",
                                 dirs.local_tmpdir.join("blender_asan.txt").display())),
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
/// `python_expr_from_fn`: namespace assignments, function source, call.
pub fn python_expr_from_fn(fn_name: &str, fn_source: &str,
                           namespace: &[(&str, String)]) -> String {
    let mut out = String::new();
    for (key, value) in namespace {
        out.push_str(&format!("{key} = {value}\n"));
    }
    out.push_str(fn_source);
    out.push_str(&format!("\n{fn_name}()\n"));
    out
}

/// External functions passed into Blender (not run in the test process),
/// with what each asserts.
pub const EXTERN_FNS: &[(&str, &str)] = &[
    ("extern_fn_assets_create", "create one .blend per TYPE:NAME arg with a single asset-marked data-block (quad mesh / brush / 4x4 image)"),
    ("extern_fn_asset_library_registered", "each remote URL is registered or not per its 1/0 flag"),
    ("extern_fn_asset_library_enabled_toggle", "disable then enable keeps the entry; enabled flag flips False then True"),
    ("extern_fn_asset_auth_token_matches", "asset_auth_token_from_url resolves the expected token per URL"),
    ("extern_fn_repo_use_access_token_for_asset_libraries_matches", "repo_sync_all then repo flag mirrors the listing"),
    ("extern_fn_asset_listing_download", "RemoteAssetListingDownloader finishes successfully within TIMEOUT_SEC"),
    ("extern_fn_asset_file_download", "download_asset_file finishes within TIMEOUT_SEC"),
];
/// Asset creation arguments: directory then `TYPE:NAME` per asset.
pub fn assets_create_args(directory: &str) -> Vec<String> {
    let mut args = vec![directory.to_string()];
    args.extend(ASSET_TYPE_AND_NAME.iter().map(|(t, n)| format!("{t}:{n}")));
    args
}

/// Expected `list` output; `status_info` follows each ID once installed.
pub fn expected_extension_listed(status_info: &str) -> String {
    let mut out = format!("Repository: \"{REPO_NAME}\" (id={REPO_ID})\n");
    for pkg in PKG_INFO {
        out.push_str(&format!("  {}{status_info}: \"{}\", {}\n", pkg.idname, pkg.name, pkg.tagline));
    }
    out
}
pub fn repo_add_args(access_token: Option<&str>) -> Vec<String> {
    let mut args = vec!["repo-add".into(), "--name".into(), REPO_NAME.into(),
                        "--url".into(), format!("{}index.json", repo_url())];
    if let Some(token) = access_token {
        args.push("--access-token".into());
        args.push(token.into());
    }
    args.push("--clear-all".into());
    args.push(REPO_ID.into());
    args
}
pub fn repo_generate_args(assetlib_auth_method: Option<&str>) -> Vec<String> {
    let mut args = vec!["server-generate".into(), "--repo-dir".into(), "<remote_repo>".into()];
    if let Some(method) = assetlib_auth_method {
        args.push("--assetlib-auth-method".into());
        args.push(method.into());
    }
    args
}
pub fn expected_repo_generate_stdout() -> String {
    format!("found {} packages.\n", PKG_INFO.len())
}
pub fn expected_sync_failure_line() -> String {
    format!("FATAL_ERROR sync: HTTP error (HTTP Error 401: Unauthorized) reading '{}index.json'!",
            repo_url())
}
pub fn expected_sync_last_line() -> String {
    format!("STATUS Extensions list for \"{REPO_NAME}\" updated")
}
pub fn install_args() -> Vec<String> {
    vec!["install".into(),
         PKG_INFO.iter().map(|p| p.idname).collect::<Vec<_>>().join(","),
         "--enable".into()]
}
pub fn remove_args() -> Vec<String> {
    vec!["remove".into(),
         PKG_INFO.iter().map(|p| p.idname).collect::<Vec<_>>().join(",")]
}
pub fn expected_status_lines(verb: &str) -> Vec<String> {
    let mut lines: Vec<String> = PKG_INFO.iter()
        .map(|p| format!("STATUS {verb} \"{}\"", p.idname)).collect();
    lines.sort();
    lines
}
/// Server fixture: remote dir behind per-directory tokens, asset files
/// on their own unauthenticated port.
pub struct ServerSpec {
    pub directory: &'static str, pub port: u16,
    pub auth_token_dirs: &'static [(&'static str, &'static str)],
    pub wait_tries: u32, pub wait_delay: f64,
}
pub const SERVERS: &[ServerSpec] = &[
    ServerSpec { directory: "remote", port: HTTP_PORT,
                 auth_token_dirs: &[(REMOTE_DIRNAME_REPO, REPO_TOKEN_NAME),
                                    (REMOTE_DIRNAME_ASSET_LIBRARY_A, ASSET_LIBRARY_TOKEN_NAME)],
                 wait_tries: 10, wait_delay: 0.05 },
    ServerSpec { directory: "remote_asset_files", port: HTTP_PORT_ASSET_FILES,
                 auth_token_dirs: &[], wait_tries: 10, wait_delay: 0.05 },
];

/// The single test's step sequence, in order, with the state each step
/// depends on / establishes.
pub const TEST_STEPS: &[(&str, &str)] = &[
    ("_step_assets_create", "blend files for mesh/brush/image assets"),
    ("_step_asset_listing_generate", "asset_listing generate; exit code 0 (logs to stderr)"),
    ("_step_asset_files_relocate", "move blends to the unauthenticated asset-files server"),
    ("_step_extension_build", "build both asset-library extensions into the repo dir"),
    ("_servers_running", "start token-gated remote server + asset-files server"),
    ("_step_repo_generate", "server-generate (PER_LIBRARY default): found 2 packages."),
    ("_step_repo_add", "repo-add without token, --clear-all"),
    ("_step_repo_sync_expect_failure", "sync FATAL_ERROR 401 reading index.json"),
    ("_step_repo_add(REPO_TOKEN)", "repo-add with repository token"),
    ("_step_repo_sync(is_installed=False)", "sync succeeds; extensions listed, not installed"),
    ("_step_extension_install", "install+enable both; libraries registered; listed [installed]"),
    ("_step_repo_use_access_token_for_asset_libraries(False)", "repo does not share its token"),
    ("_step_asset_auth_tokens(A=\"\", B=\"\")", "neither library resolves a token"),
    ("_step_asset_listing_download_expect_failure", "listing download without token: 401"),
    ("_step_asset_listing_download", "listing download with asset-library token succeeds"),
    ("_step_asset_file_download", "asset file downloads from its own server, no token"),
    ("_step_repo_generate(FROM_REPOSITORY)", "regenerate listing declaring token origin"),
    ("_step_repo_sync(is_installed=True)", "sync; still listed [installed]"),
    ("_step_repo_use_access_token_for_asset_libraries(True)", "repo flag now mirrors listing"),
    ("_step_asset_auth_tokens(A=REPO_TOKEN, B=\"\")", "only auth-declaring library resolves repo token"),
    ("_step_asset_library_enabled_toggle", "disable/enable keeps the entry"),
    ("_step_extension_remove", "remove both; libraries unregistered; listed not installed"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifests_differ_only_by_auth_table() {
        let a = PKG_INFO[0].manifest_toml();
        let b = PKG_INFO[1].manifest_toml();
        assert!(a.contains("[asset_library.auth]\nrequired = true\nauth_method = \"TOKEN\""));
        assert!(!b.contains("[asset_library.auth]"));
        assert!(a.contains(&format!("remote_url = \"{}\"", PKG_INFO[0].asset_library_url())));
    }
    #[test]
    fn expected_outputs() {
        assert_eq!(expected_repo_generate_stdout(), "found 2 packages.\n");
        assert!(expected_extension_listed(" [installed]").contains("my_test_asset_library_a [installed]:"));
        assert_eq!(TEST_STEPS.len(), 22);
        assert_eq!(repo_add_args(None).len(), 7);
        assert_eq!(repo_add_args(Some("t")).len(), 9);
    }
    #[test]
    fn temp_dirs_layout() {
        let dirs = TempDirs::from_root(Path::new("/tmp/root"));
        assert_eq!(dirs.remote_repo, PathBuf::from("/tmp/root/remote/repo"));
        assert_eq!(dirs.local_home_cache, PathBuf::from("/tmp/root/local/home/.cache"));
        assert_eq!(dirs.all().len(), 10);
    }
}
