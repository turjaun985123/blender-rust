//! Warns when the ccache maximum size is below the recommended floor.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/compiler_ccache_max_size_check.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 58;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ccache --get-config execution recorded as an action, not run";


/// A recorded build-system action (execution is the caller's job).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    FindPackage { name: &'static str, required: bool },
    Include { path: &'static str },
    SetVariable { name: String, value: String },
    Message { level: &'static str, text: String },
    RunCommand { argv: Vec<String> },
    CreateTarget { name: String, kind: &'static str },
}
/// One function/macro declared by the original file.
#[derive(Clone, Copy, Debug)]
pub struct DeclaredCallable {
    pub kind: &'static str, // "function" or "macro"
    pub name: &'static str,
    pub args: &'static str,
}
pub const CALLABLES: &[DeclaredCallable] = &[
    DeclaredCallable { kind: "function", name: "compiler_ccache_max_size_check", args: "" },
];
pub const FIND_PACKAGES: &[&str] = &[

];
pub const INCLUDES: &[&str] = &[

];
pub const SET_VARIABLES: &[&str] = &[
    "ccache_size_gb_min",
    "ccache_size_gb_recommended",
    "ccache_max_size_int",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

pub const CCACHE_SIZE_GB_MIN: u64 = 16;
pub const CCACHE_SIZE_GB_RECOMMENDED: u64 = 32;
/// Verdict of the size check for one `--get-config max_size` reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Command failed / old ccache: skip silently.
    Skip,
    /// Unlimited (0), terabyte-scale, or at/above the floor.
    Ok,
    /// Below the floor: warn with this message.
    Warn(String),
}
/// Recorded probe command.
pub fn probe_action(ccache_program: &str) -> Action {
    Action::RunCommand { argv: vec![ccache_program.into(), "--get-config".into(), "max_size".into()] }
}
/// Decide from the probe result. `result` is the process exit code.
pub fn check(result: i32, max_size: &str) -> Verdict {
    if result != 0 { return Verdict::Skip; }
    let s = max_size.trim();
    if s == "0" { return Verdict::Ok; } // unlimited
    // Shape: `<int>[.<frac>] *[kKMGT]?i?B?`
    let digits: usize = s.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 { return Verdict::Skip; }
    let mut rest = &s[digits..];
    if let Some(r) = rest.strip_prefix('.') {
        let frac: usize = r.chars().take_while(|c| c.is_ascii_digit()).count();
        if frac == 0 { return Verdict::Skip; }
        rest = &r[frac..];
    }
    let unit = rest.trim();
    let unit_ok = matches!(unit, "" | "B" | "kB" | "KB" | "MB" | "GB" | "TB"
        | "KiB" | "MiB" | "GiB" | "TiB" | "k" | "K" | "M" | "G" | "T"
        | "kiB" | "KB " );
    if !unit_ok { return Verdict::Skip; }
    if unit.contains('T') { return Verdict::Ok; }
    let int_part: u64 = s[..digits].parse().unwrap_or(0);
    if unit.contains('G') && int_part >= CCACHE_SIZE_GB_MIN { return Verdict::Ok; }
    Verdict::Warn(format!(
        "CCACHE maximum size is {}, below {} GB, builds may not benefit from \
         caching and may be slow. Consider increasing the size using:\n  \
         ccache --max-size={}G\n", s, CCACHE_SIZE_GB_MIN, CCACHE_SIZE_GB_RECOMMENDED))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for c in CALLABLES { assert!(declares(c.name)); }
        assert_eq!(top_level_actions().len(), INCLUDES.len() + FIND_PACKAGES.len());
    }
}
