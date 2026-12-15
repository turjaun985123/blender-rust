//! Rust conversion of upstream Blender tool
//! `release/datafiles/blender_icons_geom_update.py`.
//!
//! Updates toolbar icon geometry (`.dat` files) from the BLEND file by
//! running Blender headless with `blender_icons_geom.py`, then rewrites
//! the icon name list in the datafiles `CMakeLists.txt` between its
//! markers. Subprocess, filesystem and environment effects are
//! recorded as [`Action`] values; path/command/text logic is pure.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "release/datafiles/blender_icons_geom_update.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 115;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: Blender subprocess, directory scans, file read/write and environment access recorded as actions, not executed";

/// Effects the original performs, recorded for a caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Print(String),
    /// `subprocess.check_call(cmd, env=env)`.
    RunCommand { cmd: Vec<String>, env: Vec<(String, String)> },
    WriteFile { path: String, contents: String },
}

/// Join path segments with `/` (the original uses `os.path.join`).
pub fn join_path(base: &str, parts: &[&str]) -> String {
    let mut out = base.trim_end_matches('/').to_string();
    for part in parts {
        out.push('/');
        out.push_str(part.trim_matches('/'));
    }
    out
}

/// Repository root: `normpath(join(BASEDIR, "..", ".."))` where BASEDIR
/// is this script's directory (`release/datafiles`).
pub fn root_dir(base_dir: &str) -> String {
    let mut parts: Vec<&str> = base_dir.trim_end_matches('/').split('/').collect();
    for _ in 0..2 {
        if parts.len() > 1 {
            parts.pop();
        }
    }
    parts.join("/")
}

/// `run()`: echo the command, then check-call it.
pub fn run(cmd: &[String], env: Vec<(String, String)>) -> Vec<Action> {
    vec![
        Action::Print(format!("    {}", cmd.join(" "))),
        Action::RunCommand { cmd: cmd.to_vec(), env },
    ]
}

/// Pure core of `edit_text_file`: replace the text between
/// `marker_begin` (plus one following character, the newline) and
/// `marker_end` (backed up over its indentation) with `content`.
/// Returns the updated text, or an error message mirroring the
/// original's printed `Error: ... not found` (which leaves the file
/// untouched).
pub fn edit_text(data: &str, marker_begin: &str, marker_end: &str, content: &str)
    -> Result<String, String>
{
    let Some(begin_found) = data.find(marker_begin) else {
        return Err(format!("Error: {marker_begin:?} not found"));
    };
    let Some(end_found) = data[begin_found..].find(marker_end).map(|i| i + begin_found) else {
        return Err(format!("Error: {marker_end:?} not found"));
    };
    // Include indentation of marker.
    let bytes = data.as_bytes();
    let mut marker_end_index = end_found;
    while marker_end_index > 0 && matches!(bytes[marker_end_index - 1], b'\t' | b' ') {
        marker_end_index -= 1;
    }
    let marker_begin_index = begin_found + marker_begin.len() + 1;
    Ok(format!(
        "{}{}{}",
        &data[..marker_begin_index],
        content,
        &data[marker_end_index..]
    ))
}

/// `edit_text_file` as actions: write only when the text changed.
pub fn edit_text_file(path: &str, data: &str, marker_begin: &str, marker_end: &str, content: &str)
    -> Vec<Action>
{
    match edit_text(data, marker_begin, marker_end, content) {
        Ok(updated) if updated != data => {
            vec![Action::WriteFile { path: path.to_string(), contents: updated }]
        }
        Ok(_) => Vec::new(),
        Err(message) => vec![Action::Print(message)],
    }
}

/// `(name, mtime)` pairs for `.dat` entries of a directory listing,
/// mirroring `names_and_time_from_path`.
pub fn names_and_time_from_entries(entries: &[(String, f64)]) -> Vec<(String, f64)> {
    entries
        .iter()
        .filter(|(name, _)| name.ends_with(".dat"))
        .cloned()
        .collect()
}

/// Icon names newly created (or re-timestamped) between two scans:
/// sorted set difference, `.dat` suffix stripped.
pub fn new_icon_names(old: &[(String, f64)], new: &[(String, f64)]) -> Vec<String> {
    let mut diff: Vec<&(String, f64)> =
        new.iter().filter(|entry| !old.contains(entry)).collect();
    diff.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    diff.iter().map(|(name, _)| name[..name.len() - 4].to_string()).collect()
}

/// Resolve the Blender binary: `$BLENDER_BIN` (default `blender`),
/// falling back to `<root>/blender.bin`, then on macOS to the app
/// bundle. `exists` stands in for `os.path.exists`; `platform` for
/// `sys.platform`.
pub fn resolve_blender_bin(
    env_bin: Option<&str>,
    root: &str,
    platform: &str,
    exists: impl Fn(&str) -> bool,
) -> String {
    let mut blender_bin = env_bin.unwrap_or("blender").to_string();
    if !exists(&blender_bin) {
        blender_bin = join_path(root, &["blender.bin"]);
    }
    if !exists(&blender_bin) && platform == "darwin" {
        let app_path = "/Applications/Blender.app/Contents/MacOS/Blender";
        if exists(app_path) {
            blender_bin = app_path.to_string();
        }
    }
    blender_bin
}

/// Environment for the Blender subprocess: ASAN exit-code override
/// always; on Windows also `PATHEXT`/`SystemDrive`/`SystemRoot`
/// (needed for Python to initialize properly), copied from `env_get`.
pub fn subprocess_env(platform: &str, env_get: impl Fn(&str) -> String)
    -> Vec<(String, String)>
{
    // Developers may have ASAN enabled, avoid non-zero exit codes.
    let mut env = vec![(
        "ASAN_OPTIONS".to_string(),
        format!("exitcode=0:{}", env_get("ASAN_OPTIONS")),
    )];
    if platform.starts_with("win") {
        for key in ["PATHEXT", "SystemDrive", "SystemRoot"] {
            env.push((key.to_string(), env_get(key)));
        }
    }
    env
}

/// Inputs a caller gathers from the filesystem/environment.
#[derive(Debug, Clone, PartialEq)]
pub struct Inputs {
    pub base_dir: String,
    pub blender_bin: String,
    pub platform: String,
    /// `(name, mtime)` scans of the icons output dir, before/after.
    pub files_old: Vec<(String, f64)>,
    pub files_new: Vec<(String, f64)>,
    /// Current contents of the datafiles `CMakeLists.txt`.
    pub cmake_contents: String,
    pub env: Vec<(String, String)>,
}

/// Plan `main()`: run Blender over `toolbar.blend` to regenerate the
/// `.dat` geometry, then update the CMake icon list. Returns exit
/// code 0 and the recorded actions.
pub fn main(inputs: &Inputs) -> (i32, Vec<Action>) {
    let root = root_dir(&inputs.base_dir);
    let icons_blend = join_path(&root, &["release", "datafiles", "icons_blend", "toolbar.blend"]);
    let output_dir = join_path(&inputs.base_dir, &["icons"]);
    let cmd = vec![
        inputs.blender_bin.clone(),
        "--background".into(),
        "--factory-startup".into(),
        icons_blend,
        "--python".into(),
        join_path(&inputs.base_dir, &["blender_icons_geom.py"]),
        "--".into(),
        "--group".into(),
        "Export".into(),
        "--output-dir".into(),
        output_dir,
    ];
    let env_get = |key: &str| {
        inputs.env.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()).unwrap_or_default()
    };
    let mut actions = run(&cmd, subprocess_env(&inputs.platform, env_get));

    // Collect icons files and update CMake.
    let icon_files = new_icon_names(&inputs.files_old, &inputs.files_new);
    let cmake_path =
        join_path(&root, &["source", "blender", "editors", "datafiles", "CMakeLists.txt"]);
    actions.extend(edit_text_file(
        &cmake_path,
        &inputs.cmake_contents,
        "# BEGIN ICON_GEOM_NAMES",
        "# END ICON_GEOM_NAMES",
        &format!("  {}\n", icon_files.join("\n  ")),
    ));
    (0, actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_between_markers_keeps_indentation() {
        let data = "set(X\n  # BEGIN ICON_GEOM_NAMES\n  old_icon\n  # END ICON_GEOM_NAMES\n)\n";
        let out = edit_text(data, "# BEGIN ICON_GEOM_NAMES", "# END ICON_GEOM_NAMES",
                            "  new_icon\n").unwrap();
        assert_eq!(out, "set(X\n  # BEGIN ICON_GEOM_NAMES\n  new_icon\n  # END ICON_GEOM_NAMES\n)\n");
        assert!(edit_text(data, "# BEGIN NOPE", "# END", "x").is_err());
        assert!(edit_text(data, "# BEGIN ICON_GEOM_NAMES", "# END NOPE", "x").is_err());
    }

    #[test]
    fn new_icons_are_sorted_difference_without_suffix() {
        let old = vec![("a.dat".into(), 1.0), ("b.dat".into(), 1.0)];
        let new = vec![("b.dat".into(), 2.0), ("c.dat".into(), 1.0), ("a.dat".into(), 1.0)];
        // b.dat changed mtime, so it counts as new, as upstream.
        assert_eq!(new_icon_names(&old, &new), vec!["b", "c"]);
    }

    #[test]
    fn blender_bin_resolution() {
        assert_eq!(resolve_blender_bin(Some("/opt/bl"), "/repo", "linux", |_| true), "/opt/bl");
        assert_eq!(resolve_blender_bin(None, "/repo", "linux", |p| p == "/repo/blender.bin"),
                   "/repo/blender.bin");
        assert_eq!(
            resolve_blender_bin(None, "/repo", "darwin",
                                |p| p == "/Applications/Blender.app/Contents/MacOS/Blender"),
            "/Applications/Blender.app/Contents/MacOS/Blender");
    }

    #[test]
    fn env_and_main_plan() {
        let env = subprocess_env("win32", |k| format!("<{k}>"));
        assert_eq!(env[0], ("ASAN_OPTIONS".into(), "exitcode=0:<ASAN_OPTIONS>".into()));
        assert_eq!(env.len(), 4);
        assert_eq!(subprocess_env("linux", |_| String::new()).len(), 1);

        let inputs = Inputs {
            base_dir: "/repo/release/datafiles".into(),
            blender_bin: "blender".into(),
            platform: "linux".into(),
            files_old: vec![],
            files_new: vec![("icon.dat".into(), 1.0)],
            cmake_contents: "# BEGIN ICON_GEOM_NAMES\n# END ICON_GEOM_NAMES\n".into(),
            env: vec![],
        };
        let (code, actions) = main(&inputs);
        assert_eq!(code, 0);
        assert!(matches!(&actions[1], Action::RunCommand { cmd, .. }
            if cmd[3] == "/repo/release/datafiles/icons_blend/toolbar.blend"));
        assert!(matches!(actions.last(), Some(Action::WriteFile { contents, .. })
            if contents.contains("  icon\n")));
    }
}
