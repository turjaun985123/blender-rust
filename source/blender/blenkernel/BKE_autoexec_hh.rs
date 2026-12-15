//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_autoexec.hh` (commit 7d892b4e).
//! Trusted-path matching for automatic script execution in blend-files.
use std::path::{Path, PathBuf};
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_autoexec.hh";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written-partial: trusted/excluded path lists and the command-line override are explicit parameters instead of global preferences (G)";

/// Parameters for the default-trust query.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AutoExecParams {
    /// Only check excluded paths, skipping command-line override and preference.
    pub skip_overrides: bool,
    /// Resolve the path first, unless the caller knows it is resolved.
    pub canonicalize: bool,
    /// Strip the file name from the path; otherwise it is a directory already.
    pub strip_filename: bool,
}

/// Global autoexec state upstream reads from preferences/CLI.
#[derive(Clone, Debug, Default)]
pub struct AutoExecState {
    pub enabled: bool,
    /// Command-line override: `Some(true)` forces trust, `Some(false)` forces distrust.
    pub cli_override: Option<bool>,
    pub trusted_paths: Vec<PathBuf>,
    pub excluded_paths: Vec<PathBuf>,
}

fn prepare(path: &str, canonicalize: bool, strip_filename: bool) -> PathBuf {
    let mut p = PathBuf::from(path);
    if strip_filename { p.pop(); }
    if canonicalize {
        if let Ok(c) = std::fs::canonicalize(&p) { p = c; }
    }
    p
}
fn under_any(path: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| path.starts_with(root))
}

/// Check `path` against the trusted paths. Only meaningful when
/// auto-execution is enabled; see the unchecked variant otherwise.
pub fn bke_autoexec_match(state: &AutoExecState, path: &str, canonicalize: bool, strip_filename: bool) -> bool {
    if !state.enabled { return false; }
    bke_autoexec_match_unchecked(state, path, canonicalize, strip_filename)
}

/// Version which may be called when auto-execution is not enabled.
pub fn bke_autoexec_match_unchecked(state: &AutoExecState, path: &str, canonicalize: bool, strip_filename: bool) -> bool {
    let p = prepare(path, canonicalize, strip_filename);
    !under_any(&p, &state.excluded_paths) && under_any(&p, &state.trusted_paths)
}

/// True when blend-files in `path` are trusted to run scripts automatically.
pub fn bke_autoexec_default_trust_source(state: &AutoExecState, path: &str, params: &AutoExecParams) -> bool {
    let p = prepare(path, params.canonicalize, params.strip_filename);
    if under_any(&p, &state.excluded_paths) { return false; }
    if params.skip_overrides {
        return under_any(&p, &state.trusted_paths);
    }
    if let Some(force) = state.cli_override { return force; }
    state.enabled && under_any(&p, &state.trusted_paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trust_rules() {
        let state = AutoExecState {
            enabled: true, cli_override: None,
            trusted_paths: vec![PathBuf::from("/home/user/projects")],
            excluded_paths: vec![PathBuf::from("/home/user/projects/untrusted")],
        };
        assert!(bke_autoexec_match(&state, "/home/user/projects/a.blend", false, true));
        assert!(!bke_autoexec_match(&state, "/home/user/projects/untrusted/a.blend", false, true));
        assert!(!bke_autoexec_match(&state, "/tmp/a.blend", false, true));
        let params = AutoExecParams { strip_filename: true, ..Default::default() };
        assert!(bke_autoexec_default_trust_source(&state, "/home/user/projects/a.blend", &params));
    }
}
