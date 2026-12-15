//! Rust stand-in conversion of upstream Blender test `tests/python/bl_blend_autoexec_cli.py`.
//! "Trusted Source" auto-execution state when opening blend-files from the
//! command line, modelled as path-trust resolution.

pub const ORIGINAL_PATH: &str = "tests/python/bl_blend_autoexec_cli.py";
pub const ORIGINAL_LINES: u32 = 566;
pub const STATUS: &str = "written-partial: spawning Blender subprocesses and preference files replaced by trust-resolution stand-ins";

pub const BASE_TRUSTED: &str = "trusted_dir";
pub const BASE_UNTRUSTED: &str = "untrusted_dir";
pub const BASE_UNTRUSTED_SUB: &str = "sub_dir";
pub const BLEND_TRUSTED: &str = "trusted_file.blend";
pub const BLEND_TRUSTED_OTHER: &str = "trusted_other_file.blend";
pub const BLEND_UNTRUSTED: &str = "untrusted_file.blend";
pub const BLEND_UNTRUSTED_SUB: &str = "untrusted_sub_file.blend";
pub const TEXT_SCRIPT: &str = "script_maybe_executes.py";
pub const SCENE_SCRIPT_RAN: &str = "Scene [modified by script]";
pub const STATE_PREFIX: &str = "AUTOEXEC_STATE:";
pub const CONFIG_AUTOEXEC_ON: &str = "autoexec_on";
pub const CONFIG_AUTOEXEC_OFF: &str = "autoexec_off";
pub const CONFIG_AUTOEXEC_ON_GLOB: &str = "autoexec_on_glob";

#[derive(Clone, Debug)]
pub struct Config {
    pub autoexec_enabled: bool,
    /// Excluded path patterns (may contain `*` globs).
    pub excluded_paths: Vec<String>,
}
pub fn config(name: &str) -> Config {
    match name {
        CONFIG_AUTOEXEC_ON => Config { autoexec_enabled: true,
            excluded_paths: vec![format!("/tmp/{BASE_UNTRUSTED}") ] },
        CONFIG_AUTOEXEC_ON_GLOB => Config { autoexec_enabled: true,
            excluded_paths: vec![format!("/tmp/{BASE_UNTRUSTED}/*")] },
        _ => Config { autoexec_enabled: false, excluded_paths: Vec::new() },
    }
}
pub fn blend_filepath(filename: &str) -> String {
    let dir = if filename == BLEND_UNTRUSTED_SUB {
        format!("/tmp/{BASE_UNTRUSTED}/{BASE_UNTRUSTED_SUB}")
    } else if filename == BLEND_UNTRUSTED {
        format!("/tmp/{BASE_UNTRUSTED}")
    } else {
        format!("/tmp/{BASE_TRUSTED}")
    };
    format!("{dir}/{filename}")
}
/// Normalize a path: make absolute against cwd, resolve `.`/`..` lexically
/// so an excluded path cannot be spelled around.
pub fn normalize_path(path: &str, cwd: &str) -> String {
    let absolute = if path.starts_with('/') { path.to_string() }
                   else { format!("{cwd}/{path}") };
    let mut parts: Vec<&str> = Vec::new();
    for part in absolute.split('/') {
        match part {
            "" | "." => {}
            ".." => { parts.pop(); }
            other => parts.push(other),
        }
    }
    format!("/{}", parts.join("/"))
}
fn glob_match(pattern: &str, path: &str) -> bool {
    // `*` matches any run of characters including separators (excluded-path
    // globs upstream match everything under the directory).
    if let Some((before, after)) = pattern.split_once('*') {
        path.starts_with(before) && path.ends_with(after)
            && path.len() >= before.len() + after.len()
    } else {
        path == pattern || path.starts_with(&format!("{pattern}/"))
    }
}
pub fn is_excluded(config: &Config, filepath: &str, cwd: &str) -> bool {
    let normalized = normalize_path(filepath, cwd);
    config.excluded_paths.iter().any(|p| glob_match(p, &normalized))
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AutoexecOverride { None, Enable, Disable }
#[derive(Clone, Debug, PartialEq)]
pub struct BlendFileState {
    pub filepath: String,
    pub autoexec: bool,
    pub scene_name: String,
    pub autoexec_fail: bool,
    pub autoexec_fail_message: String,
    pub trust_source: bool,
    pub autoexec_override: bool,
}
/// Resolve trust for one file: CLI override wins; otherwise the preference
/// and excluded paths decide. `already_disabled` models opening an excluded
/// file disabling auto-execution for later files in the same invocation.
pub fn open_blend_file(config: &Config, filepath: &str, cwd: &str,
                       cli_override: AutoexecOverride, already_disabled: bool)
                       -> BlendFileState {
    let normalized = normalize_path(filepath, cwd);
    let excluded = is_excluded(config, filepath, cwd);
    let trust_source = !excluded;
    let autoexec = match cli_override {
        AutoexecOverride::Enable => true,
        AutoexecOverride::Disable => false,
        AutoexecOverride::None => {
            config.autoexec_enabled && trust_source && !already_disabled
        }
    };
    BlendFileState {
        filepath: normalized,
        autoexec,
        scene_name: if autoexec { SCENE_SCRIPT_RAN.into() } else { "Scene".into() },
        autoexec_fail: !autoexec,
        autoexec_fail_message: if autoexec { String::new() }
            else { format!("'{TEXT_SCRIPT}' not executed") },
        trust_source,
        autoexec_override: cli_override != AutoexecOverride::None,
    }
}
/// Parse a command line: `--enable-autoexec`/`--disable-autoexec` apply
/// wherever they appear; remaining args are files, opened in order.
pub fn run_cli(config_name: &str, args: &[&str], cwd: &str) -> Vec<BlendFileState> {
    let cfg = config(config_name);
    let mut cli_override = AutoexecOverride::None;
    for arg in args {
        match *arg {
            "--enable-autoexec" => cli_override = AutoexecOverride::Enable,
            "--disable-autoexec" => cli_override = AutoexecOverride::Disable,
            _ => {}
        }
    }
    let mut states = Vec::new();
    let mut already_disabled = false;
    for arg in args {
        if arg.starts_with("--") { continue; }
        let state = open_blend_file(&cfg, arg, cwd, cli_override, already_disabled);
        if !state.trust_source && cli_override == AutoexecOverride::None {
            already_disabled = true;
        }
        states.push(state);
    }
    states
}
pub fn output_as_text(output: &[u8]) -> String { String::from_utf8_lossy(output).into_owned() }
pub fn cmd_as_text(cmd: &[&str]) -> String { cmd.join(" ") }

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_blend_file_state(state: &BlendFileState, filename: &str, is_trusted: bool) {
        assert_eq!(filename, state.filepath.rsplit('/').next().unwrap());
        assert_eq!(is_trusted, state.autoexec);
        assert_eq!(state.scene_name == SCENE_SCRIPT_RAN, is_trusted);
        assert_eq!(!is_trusted, state.autoexec_fail);
        if is_trusted {
            assert_eq!("", state.autoexec_fail_message);
        } else {
            assert!(state.autoexec_fail_message.contains(&format!("'{TEXT_SCRIPT}'")));
        }
    }
    fn assert_blend_file_open(args: &[&str], filename: &str, config_name: &str,
                              is_trusted: bool, cwd: &str) {
        let states = run_cli(config_name, args, cwd);
        assert_eq!(1, states.len());
        assert_blend_file_state(&states[0], filename, is_trusted);
    }
    #[test] fn test_pref_enabled_trusted() {
        assert_blend_file_open(&[&blend_filepath(BLEND_TRUSTED)], BLEND_TRUSTED,
                               CONFIG_AUTOEXEC_ON, true, "/tmp");
    }
    #[test] fn test_pref_enabled_untrusted() {
        assert_blend_file_open(&[&blend_filepath(BLEND_UNTRUSTED)], BLEND_UNTRUSTED,
                               CONFIG_AUTOEXEC_ON, false, "/tmp");
    }
    #[test] fn test_pref_enabled_untrusted_sub_dir() {
        assert_blend_file_open(&[&blend_filepath(BLEND_UNTRUSTED_SUB)], BLEND_UNTRUSTED_SUB,
                               CONFIG_AUTOEXEC_ON, false, "/tmp");
    }
    #[test] fn test_pref_enabled_untrusted_relative() {
        let cwd = format!("/tmp/{BASE_UNTRUSTED}");
        assert_blend_file_open(&[BLEND_UNTRUSTED], BLEND_UNTRUSTED,
                               CONFIG_AUTOEXEC_ON, false, &cwd);
    }
    #[test] fn test_pref_enabled_untrusted_path_escape() {
        let filepath = format!("/tmp/{BASE_TRUSTED}/../{BASE_UNTRUSTED}/{BLEND_UNTRUSTED}");
        assert_blend_file_open(&[&filepath], BLEND_UNTRUSTED,
                               CONFIG_AUTOEXEC_ON, false, "/tmp");
    }
    #[test] fn test_pref_enabled_untrusted_glob() {
        assert_blend_file_open(&[&blend_filepath(BLEND_UNTRUSTED)], BLEND_UNTRUSTED,
                               CONFIG_AUTOEXEC_ON_GLOB, false, "/tmp");
    }
    #[test] fn test_pref_enabled_trusted_glob() {
        assert_blend_file_open(&[&blend_filepath(BLEND_TRUSTED)], BLEND_TRUSTED,
                               CONFIG_AUTOEXEC_ON_GLOB, true, "/tmp");
    }
    #[test] fn test_pref_enabled_untrusted_enable_autoexec() {
        assert_blend_file_open(&["--enable-autoexec", &blend_filepath(BLEND_UNTRUSTED)],
                               BLEND_UNTRUSTED, CONFIG_AUTOEXEC_ON, true, "/tmp");
    }
    #[test] fn test_pref_enabled_untrusted_enable_autoexec_after_filepath() {
        assert_blend_file_open(&[&blend_filepath(BLEND_UNTRUSTED), "--enable-autoexec"],
                               BLEND_UNTRUSTED, CONFIG_AUTOEXEC_ON, true, "/tmp");
    }
    #[test] fn test_pref_enabled_trusted_disable_autoexec() {
        assert_blend_file_open(&["--disable-autoexec", &blend_filepath(BLEND_TRUSTED)],
                               BLEND_TRUSTED, CONFIG_AUTOEXEC_ON, false, "/tmp");
    }
    #[test] fn test_pref_disabled_trusted() {
        assert_blend_file_open(&[&blend_filepath(BLEND_TRUSTED)], BLEND_TRUSTED,
                               CONFIG_AUTOEXEC_OFF, false, "/tmp");
    }
    #[test] fn test_pref_disabled_trusted_enable_autoexec() {
        assert_blend_file_open(&["--enable-autoexec", &blend_filepath(BLEND_TRUSTED)],
                               BLEND_TRUSTED, CONFIG_AUTOEXEC_OFF, true, "/tmp");
    }
    #[test] fn test_pref_disabled_untrusted_enable_autoexec() {
        assert_blend_file_open(&["--enable-autoexec", &blend_filepath(BLEND_UNTRUSTED)],
                               BLEND_UNTRUSTED, CONFIG_AUTOEXEC_OFF, true, "/tmp");
    }
    #[test] fn test_multiple_files_alternating_trust() {
        // Opening an excluded file disables auto-execution for every file
        // opened after it, even trusted ones.
        let args = [blend_filepath(BLEND_TRUSTED), blend_filepath(BLEND_UNTRUSTED),
                    blend_filepath(BLEND_TRUSTED_OTHER), blend_filepath(BLEND_UNTRUSTED)];
        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let states = run_cli(CONFIG_AUTOEXEC_ON, &arg_refs, "/tmp");
        assert_eq!(4, states.len());
        assert_blend_file_state(&states[0], BLEND_TRUSTED, true);
        assert_blend_file_state(&states[1], BLEND_UNTRUSTED, false);
        assert_blend_file_state(&states[2], BLEND_TRUSTED_OTHER, false);
        assert_blend_file_state(&states[3], BLEND_UNTRUSTED, false);
    }
}
