//! Probe run inside Blender: basic NumPy array construction/indexing (regression test for issue 50703).
//!
//! Converted from upstream Blender `tools/check_blender_release/scripts/numpy_basic_operation.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_blender_release/scripts/numpy_basic_operation.py";
pub const ORIGINAL_LINES: u32 = 10;
pub const STATUS: &str = "written";


/// The exact int32 matrix the probe builds: `[[3, 2, 0], [3, 1, 0]]`.
pub const MATRIX: [[i32; 3]; 2] = [[3, 2, 0], [3, 1, 0]];

/// Indexing the first row is the operation under test; a caller running
/// real NumPy compares its row against this expectation.
pub fn expected_first_row() -> [i32; 3] {
    MATRIX[0]
}

pub fn evaluate(first_row: &[i32]) -> Result<(), String> {
    if first_row == expected_first_row() {
        Ok(())
    } else {
        Err(format!("first row {first_row:?} != {:?}", expected_first_row()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matrix_shape() {
        assert_eq!(expected_first_row(), [3, 2, 0]);
        assert!(evaluate(&[3, 2, 0]).is_ok());
        assert!(evaluate(&[3, 1, 0]).is_err());
    }
}
