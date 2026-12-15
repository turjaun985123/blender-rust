//! Conversion of upstream Blender build file `build_files/build_environment/utils/set_rpath.py`.
//!
//! macOS utility logic as decisions plus recorded actions: version
//! stripping from library names, parsing `otool` output stand-ins, and
//! planning the `install_name_tool` invocations. Subprocess and
//! filesystem execution are recorded as actions, not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/utils/set_rpath.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 79;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: subprocess (otool/install_name_tool) and filesystem execution recorded as actions; name/parse/plan logic implemented";

/// One recorded external action the original would perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Run a command with these arguments.
    Run(Vec<String>),
    /// Remove a symbolic link and exit successfully.
    RemoveSymlinkAndExit(String),
    /// Rename a file.
    Rename { from: String, to: String },
    /// Rewrite a CMake config file replacing one file name with another.
    UpdateCmakeConfig { old_name: String, new_name: String },
}

/// Strip version numbers from a library name: `libfoo.1.2.dylib`
/// becomes `libfoo.dylib`, likewise for `.so` and `.cpython` names,
/// because macOS notarization fails with version symlinks.
pub fn strip_lib_version(name: &str) -> String {
    for ext in [".dylib", ".so", ".cpython"] {
        if let Some(idx) = name.find(ext) {
            let (stem, rest) = name.split_at(idx);
            // Remove a trailing run of `.digits` groups from the stem.
            let mut cut = stem.len();
            loop {
                let head = &stem[..cut];
                match head.rfind('.') {
                    Some(dot) if dot + 1 < cut
                        && head[dot + 1..cut].chars().all(|c| c.is_ascii_digit()) =>
                    {
                        cut = dot;
                    }
                    _ => break,
                }
            }
            if cut < stem.len() {
                return format!("{}{}", &stem[..cut], rest);
            }
            // No version group before this extension; try the next one
            // (e.g. `mod.1.cpython-311.so` strips via `.cpython`).
        }
    }
    name.to_string()
}

/// File name component of a path (the original uses `pathlib`).
pub fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Existing rpaths parsed from `otool -l` output text: the token four
/// positions after each `LC_RPATH` marker.
pub fn parse_rpaths(otool_output: &str) -> Vec<String> {
    let tokens: Vec<&str> = otool_output.split_whitespace().collect();
    let mut out = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if *token == "LC_RPATH" {
            if let Some(path) = tokens.get(i + 4) {
                out.push((*path).to_string());
            }
        }
    }
    out
}

/// Dependency renames parsed from `otool -L` output text: each
/// `@rpath/...` token whose version-stripped form differs.
pub fn dependency_renames(otool_output: &str) -> Vec<(String, String)> {
    otool_output.split_whitespace()
        .filter(|t| t.starts_with("@rpath"))
        .filter_map(|t| {
            let stripped = strip_lib_version(t);
            if stripped != t { Some((t.to_string(), stripped)) } else { None }
        })
        .collect()
}

/// Plan the whole run as recorded actions, given stand-ins for the
/// symlink check and the two `otool` outputs. Mirrors `main()`:
/// update CMake configs, drop symlinks, delete old rpaths, add the
/// new one, rename versioned dependencies, then rename the library
/// itself and reset its install id.
pub fn plan(rpath: &str, file: &str, is_symlink: bool, otool_l: &str, otool_big_l: &str) -> Vec<Action> {
    let new_file = strip_lib_version(file);
    let mut actions = vec![Action::UpdateCmakeConfig {
        old_name: file_name(file).to_string(),
        new_name: file_name(&new_file).to_string(),
    }];
    if is_symlink {
        actions.push(Action::RemoveSymlinkAndExit(file.to_string()));
        return actions;
    }
    for old in parse_rpaths(otool_l) {
        actions.push(Action::Run(vec![
            "install_name_tool".into(), "-delete_rpath".into(), old, file.into(),
        ]));
    }
    actions.push(Action::Run(vec![
        "install_name_tool".into(), "-add_rpath".into(), rpath.into(), file.into(),
    ]));
    for (old, new) in dependency_renames(otool_big_l) {
        actions.push(Action::Run(vec![
            "install_name_tool".into(), "-change".into(), old, new, file.into(),
        ]));
    }
    actions.push(Action::Rename { from: file.to_string(), to: new_file.clone() });
    actions.push(Action::Run(vec![
        "install_name_tool".into(), "-id".into(),
        format!("@rpath/{}", file_name(&new_file)), new_file,
    ]));
    actions
}

/// Replace the old library name with the new one in CMake config text.
pub fn update_cmake_config_text(text: &str, old_name: &str, new_name: &str) -> String {
    text.replace(old_name, new_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_versions() {
        assert_eq!(strip_lib_version("libfoo.1.2.dylib"), "libfoo.dylib");
        assert_eq!(strip_lib_version("libfoo.so.3"), "libfoo.so.3");
        assert_eq!(strip_lib_version("mod.cpython-311-darwin.so"), "mod.cpython-311-darwin.so");
        assert_eq!(strip_lib_version("libfoo.dylib"), "libfoo.dylib");
    }

    #[test]
    fn plan_symlink_exits_early() {
        let actions = plan("@loader_path/../lib", "libfoo.1.dylib", true, "", "");
        assert_eq!(actions.len(), 2);
        assert!(matches!(actions[1], Action::RemoveSymlinkAndExit(_)));
    }

    #[test]
    fn plan_full_run() {
        let otool_l = "Load command 0 cmd LC_RPATH cmdsize 32 path /old/lib (offset 12)";
        let actions = plan("@loader_path/lib", "libfoo.2.dylib", false, otool_l, "@rpath/libbar.3.dylib");
        assert!(actions.iter().any(|a| matches!(a, Action::Rename { .. })));
        assert!(actions.len() >= 5);
    }
}
