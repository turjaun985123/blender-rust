//! Rust conversion of upstream Blender tool `tools/utils_build/wheel_cleanup.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_build/wheel_cleanup.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 218;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: readelf subprocess, directory listing, symlink resolution and file removal/copy recorded as actions, not executed";

use std::collections::BTreeSet;

/// Libraries kept even when unreferenced (loaded at runtime).
pub fn library_matches_keep_pattern(name: &str) -> bool {
    // libOpenImageDenoise_.*
    name.starts_with("libOpenImageDenoise_")
}

pub fn print_banner(text: &str) -> String {
    format!("\n{text}\n{}\n", "=".repeat(text.len()))
}
pub fn print_stage(text: &str) -> String {
    format!("\n{text}\n{}\n", "-".repeat(text.len()))
}

/// Parse `readelf -d` output for NEEDED shared libraries.
pub fn parse_elf_dependencies(readelf_output: &str) -> BTreeSet<String> {
    let mut deps = BTreeSet::new();
    for line in readelf_output.lines() {
        if !line.contains("(NEEDED)") || !line.contains("Shared library:") { continue; }
        if let Some((_, quoted)) = line.split_once("Shared library: ") {
            deps.insert(quoted.trim().trim_start_matches('[')
                .trim_end_matches(']').to_string());
        }
    }
    deps
}

/// Strip ABI suffix: `libfoo.so.1.2-3` -> `libfoo.so`.
pub fn name_strip_abi_suffix(name: &str) -> String {
    let mut name = name.to_string();
    while name.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        let trimmed = name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
        if trimmed.ends_with('.') || trimmed.ends_with('-') {
            name = trimmed[..trimmed.len() - 1].to_string();
        } else { break; }
    }
    name
}

pub fn name_is_so(name: &str) -> bool {
    name_strip_abi_suffix(name).ends_with(".so")
}

pub fn iter_so_in_dir(names: &[String]) -> Vec<String> {
    names.iter().filter(|n| name_is_so(n)).cloned().collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Readelf { elf: String },
    /// Replace a symlink with a real copy of its resolved target.
    MakeReal { filepath: String },
    RemoveFile(String),
    Print(String),
}

/// Cleanup decision for each library in `bpy/lib`, given the union of
/// direct dependencies of `__init__.so` and every library there.
pub fn cleanup_plan(bpy_dir: &str, lib_names: &[String],
                    deps: &BTreeSet<String>) -> Vec<Action> {
    let mut actions = vec![Action::Print(print_stage("Cleaning up"))];
    let mut to_remove = Vec::new();
    for name in iter_so_in_dir(lib_names) {
        let path = format!("{bpy_dir}/lib/{name}");
        if deps.contains(&name) {
            actions.push(Action::Print(format!("Keeping dependency {path}")));
            actions.push(Action::MakeReal { filepath: path });
        } else if library_matches_keep_pattern(&name) {
            actions.push(Action::Print(format!(
                "Keeping dependency {path} as per static rules")));
        } else {
            actions.push(Action::Print(format!("Will remove unused dependency {path}")));
            to_remove.push(path);
        }
    }
    actions.push(Action::Print(print_stage("Removing unused dependencies")));
    for path in to_remove {
        actions.push(Action::Print(format!("Removing unused dependency {path}")));
        actions.push(Action::RemoveFile(path));
    }
    actions
}

pub fn main_plan(platform: &str, bpy_dir: &str) -> Vec<Action> {
    let mut actions = vec![Action::Print(print_banner("BPY module libraries cleaner"))];
    if platform == "linux" {
        actions.push(Action::Print(print_stage("Gathering dependencies")));
        actions.push(Action::Readelf { elf: format!("{bpy_dir}/__init__.so") });
    } else {
        actions.push(Action::Print(
            "The wheel cleanup script is only intended to be used on Linux".to_string()));
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn names_and_deps() {
        assert_eq!(name_strip_abi_suffix("libfoo.so.1.2-3"), "libfoo.so");
        assert!(name_is_so("libfoo.so.1") && !name_is_so("libfoo.a"));
        let deps = parse_elf_dependencies(
            " 0x1 (NEEDED) Shared library: [libgcc_s.so.1]\n 0x2 (SONAME) Library soname: [x]\n");
        assert_eq!(deps, BTreeSet::from(["libgcc_s.so.1".to_string()]));
        assert!(library_matches_keep_pattern("libOpenImageDenoise_core.so"));
    }
}
