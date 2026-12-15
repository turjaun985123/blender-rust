//! Probe run inside Blender: requests must import.
//!
//! Converted from upstream Blender `tools/check_blender_release/scripts/requests_import.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_blender_release/scripts/requests_import.py";
pub const ORIGINAL_LINES: u32 = 5;
pub const STATUS: &str = "written";


pub const REQUIRED_MODULE: &str = "requests";

/// The probe succeeds exactly when the import succeeded.
pub fn evaluate(imported_ok: bool) -> Result<(), String> {
    if imported_ok {
        Ok(())
    } else {
        Err(format!("failed to import {REQUIRED_MODULE}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_gate() {
        assert!(evaluate(true).is_ok());
        assert!(evaluate(false).is_err());
    }
}
