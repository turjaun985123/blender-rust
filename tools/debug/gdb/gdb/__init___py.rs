//! Stub `gdb` package for type checking: re-exports the gdb module plus printing/types submodules.
//!
//! Converted from upstream Blender `tools/debug/gdb/gdb/__init__.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/debug/gdb/gdb/__init__.py";
pub const ORIGINAL_LINES: u32 = 7;
pub const STATUS: &str = "written";


/// Submodules re-exported by the package init.
pub const SUBMODULES: &[&str] = &["gdb", "printing", "types"];

/// Symbols star-imported from `.gdb`.
pub const STAR_EXPORTS: &[&str] = &[
    "TypeCode",
    "Objfile",
    "Type",
    "Field",
    "Value",
    "lookup_type",
    "lookup_global_symbol",
    "execute",
    "parse_and_eval",
    "set_convenience_variable",
    "convenience_variable",
    "MemoryError",
    "Command",
    "CommandCode",
    "CompleteCode",
];

pub fn is_exported(name: &str) -> bool {
    STAR_EXPORTS.contains(&name) || SUBMODULES.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exports() {
        assert!(is_exported("Value"));
        assert!(is_exported("printing"));
        assert!(!is_exported("nope"));
    }
}
