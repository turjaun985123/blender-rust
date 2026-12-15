//! Probes headers/symbols and defines HAVE_* feature macros.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/have_features.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: check_symbol_exists/check_include_files probes recorded as actions";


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

];
pub const FIND_PACKAGES: &[&str] = &[

];
pub const INCLUDES: &[&str] = &[
    "CheckSymbolExists",
    "CheckIncludeFiles",
];
pub const SET_VARIABLES: &[&str] = &[
    "HAVE_FEENABLEEXCEPT",
    "HAVE_EXECINFO_H",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

/// One feature probe from the original.
#[derive(Clone, Copy, Debug)]
pub struct Probe {
    pub variable: &'static str,
    pub kind: &'static str, // "symbol" or "header"
    pub subject: &'static str,
    pub header: &'static str,
    /// Guard: "", "Linux", or "not MSVC".
    pub guard: &'static str,
    /// Consumer noted in the original comments.
    pub used_for: &'static str,
}
pub const PROBES: &[Probe] = &[
    Probe { variable: "HAVE_MALLOC_STATS_H", kind: "symbol", subject: "malloc_stats",
            header: "malloc.h", guard: "",
            used_for: "intern/guardedalloc/intern/mallocn_intern.hh" },
    Probe { variable: "HAVE_FEENABLEEXCEPT", kind: "symbol", subject: "feenableexcept",
            header: "fenv.h", guard: "Linux",
            used_for: "source/creator/creator_signals.c" },
    Probe { variable: "HAVE_EXECINFO_H", kind: "header", subject: "execinfo.h",
            header: "execinfo.h", guard: "not MSVC",
            used_for: "source/blender/blenlib/intern/system.c" },
];
/// Probes applicable on a system; skipped probes default to 0 downstream.
pub fn applicable(system_name: &str, msvc: bool) -> Vec<&'static Probe> {
    PROBES.iter().filter(|p| match p.guard {
        "Linux" => system_name == "Linux",
        "not MSVC" => !msvc,
        _ => true,
    }).collect()
}
/// Resolve HAVE_* values from probe outcomes (missing probe => 0),
/// plus `-D` definitions the original adds (execinfo only).
pub fn resolve(system_name: &str, msvc: bool,
               found: &dyn Fn(&str) -> bool) -> (Vec<(&'static str, u8)>, Vec<&'static str>) {
    let mut values = Vec::new();
    let mut defines = Vec::new();
    for p in PROBES {
        let runs = applicable(system_name, msvc).iter().any(|q| q.variable == p.variable);
        let v = if runs && found(p.variable) { 1 } else { 0 };
        values.push((p.variable, v));
        if p.variable == "HAVE_EXECINFO_H" && v == 1 { defines.push("HAVE_EXECINFO_H"); }
    }
    (values, defines)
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
