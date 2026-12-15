//! Detect duplicate header inclusion: prepend an __INCLUDE_LEVEL__ guard to every header, build, then restore.
//!
//! Converted from upstream Blender `tools/check_source/check_header_duplicate.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_header_duplicate.py";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written";


/// Directories scanned by default, relative to the source root.
pub const DIRS_INCLUDE: &[&str] = &["intern", "source"];

/// Headers excluded from guarding, source-relative.
pub const FILES_EXCLUDE: &[&str] = &[
    "extern/curve_fit_nd/intern/generic_alloc_impl.h",
    "source/blender/blenlib/intern/list_sort_impl.h",
    "source/blender/makesdna/intern/dna_rename_defs.h",
    "source/blender/makesrna/RNA_enum_items.hh",
];

pub const HEADER_END: &str = "#endif /* END! */\n";

/// The guard block for the `uuid`-th header. At include level 1 a
/// second inclusion trips the `#error`.
pub fn header_guard(uuid: u64) -> String {
    format!(
        "#if __INCLUDE_LEVEL__ == 1\n\
         #  ifdef _DOUBLEHEADERGUARD_{uuid}\n\
         #    error \"duplicate header!\"\n\
         #  endif\n\
         #endif\n\
         #if __INCLUDE_LEVEL__ == 1\n\
         #  define _DOUBLEHEADERGUARD_{uuid}\n\
         #endif /* END! */\n"
    )
}

/// Prepend the guard; returns the new file content.
pub fn guard_add(data: &str, uuid: u64) -> String {
    format!("{}{data}", header_guard(uuid))
}

/// Strip a previously added guard. `None` when no guard marker exists
/// (upstream would raise; here the caller decides).
pub fn guard_restore(data: &str) -> Option<String> {
    data.find(HEADER_END).map(|i| data[i + HEADER_END.len()..].to_string())
}

pub fn is_header_source(filename: &str) -> bool {
    let ext = match filename.rfind('.') {
        Some(i) if !filename[i..].contains('/') => &filename[i..],
        _ => "",
    };
    matches!(ext, ".hpp" | ".hxx" | ".h" | ".hh")
}

pub fn keep_dir(name: &str) -> bool {
    !name.starts_with('.')
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    AddGuard,
    Restore,
}

/// Plan the edits for a sorted file list: skip excluded files, assign
/// increasing UUIDs in scan order. Returns `(path, uuid)` pairs; for
/// restore the uuid is unused.
pub fn plan_edits(sorted_files: &[String], excluded: &[String], action: Action) -> Vec<(String, u64)> {
    let mut uuid = 0u64;
    let mut plan = Vec::new();
    for filepath in sorted_files {
        if excluded.contains(filepath) || !is_header_source(filepath) {
            continue;
        }
        plan.push((filepath.clone(), uuid));
        if action == Action::AddGuard {
            uuid += 1;
        }
    }
    plan
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    pub restore: bool,
    pub paths: Vec<String>,
}

/// `--restore` plus trailing remainder paths.
pub fn parse_args(argv: &[String]) -> Args {
    let mut args = Args::default();
    for arg in argv {
        if arg == "--restore" && args.paths.is_empty() {
            args.restore = true;
        } else {
            args.paths.push(arg.clone());
        }
    }
    args
}

/// Validate scan roots and excluded files before touching anything.
/// `exists` is the caller's filesystem probe over absolute paths.
pub fn validate(
    base_dir: &str,
    paths: &[String],
    excluded_abs: &[String],
    exists: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut errors = Vec::new();
    for p in paths {
        if !p.starts_with(&format!("{base_dir}/")) {
            errors.push(format!("Path \"{p}\" outside \"{base_dir}\", aborting!"));
        }
        if !exists(p) {
            errors.push(format!("Path \"{p}\" does not exist, aborting!"));
        }
    }
    for p in excluded_abs {
        if !exists(p) {
            errors.push(format!("Excluded path \"{p}\" does not exist, aborting!"));
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_roundtrip() {
        let original = "#pragma once\nint x;\n";
        let guarded = guard_add(original, 7);
        assert!(guarded.contains("_DOUBLEHEADERGUARD_7"));
        assert_eq!(guard_restore(&guarded).unwrap(), original);
        assert!(guard_restore(original).is_none());
    }
    #[test]
    fn planning() {
        let files = vec!["a/x.h".to_string(), "a/y.cc".to_string(), "a/z.hh".to_string()];
        let plan = plan_edits(&files, &["a/z.hh".to_string()], Action::AddGuard);
        assert_eq!(plan, vec![("a/x.h".to_string(), 0)]);
        let args = parse_args(&["--restore".into(), "source".into()]);
        assert!(args.restore && args.paths == vec!["source"]);
        assert_eq!(validate("/src", &["/etc".into()], &[], |_| true).len(), 1);
    }
}
