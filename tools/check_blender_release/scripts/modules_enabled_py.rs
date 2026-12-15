//! Probe run inside Blender: the listed stdlib extension modules must import.
//!
//! Converted from upstream Blender `tools/check_blender_release/scripts/modules_enabled.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_blender_release/scripts/modules_enabled.py";
pub const ORIGINAL_LINES: u32 = 9;
pub const STATUS: &str = "written";


/// Modules whose import is the whole test: hash backends, TLS and the
/// multiprocessing synchronisation primitives.
pub const REQUIRED_MODULES: &[&str] = &[
    "_sha1",
    "_sha2",
    "_md5",
    "ssl",
    "multiprocessing.synchronize",
];

/// Decide the probe result from the caller's import attempts:
/// `(module, imported_ok)` pairs. Missing entries count as failures.
pub fn evaluate(import_results: &[(&str, bool)]) -> Result<(), Vec<String>> {
    let failures: Vec<String> = REQUIRED_MODULES
        .iter()
        .filter(|m| !import_results.iter().any(|(name, ok)| name == *m && *ok))
        .map(|m| format!("failed to import {m}"))
        .collect();
    if failures.is_empty() { Ok(()) } else { Err(failures) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_required() {
        let ok: Vec<(&str, bool)> = REQUIRED_MODULES.iter().map(|m| (*m, true)).collect();
        assert!(evaluate(&ok).is_ok());
        assert_eq!(evaluate(&[]).unwrap_err().len(), REQUIRED_MODULES.len());
    }
}
