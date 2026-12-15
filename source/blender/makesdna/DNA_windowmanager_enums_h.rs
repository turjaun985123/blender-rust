//! Rust port of upstream Blender file `source/blender/makesdna/DNA_windowmanager_enums.h` (DNA type definitions).
//!
//! Field order and types mirror the original so the .blend DNA layout
//! stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
//! for runtime links (never serialized as-is), enums as their underlying
//! integer type plus named constants holding the serialized values.
//! `char` arrays are byte arrays (`[u8; N]`), as in the file format.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_windowmanager_enums.h";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

/// Build a fixed-size byte array from a string literal (NUL padded),
/// mirroring a C `char name[N] = "..."` initializer.
pub const fn dna_str<const N: usize>(s: &str) -> [u8; N] {
    let mut out = [0u8; N];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < N { out[i] = bytes[i]; i += 1; }
    out
}

pub const OPERATOR_FLAGS_ALL: i32 = ((OPERATOR_RUNNING_MODAL | OPERATOR_CANCELLED | OPERATOR_FINISHED | OPERATOR_PASS_THROUGH |  OPERATOR_HANDLED | OPERATOR_INTERFACE | 0)) as i32;
/// Debug sanity check for operator return flags (original macro, as a predicate).
pub fn operator_retval_check(ret: wmOperatorStatus) -> bool {
    ret != 0 && (ret & OPERATOR_FLAGS_ALL) == ret
}


/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type wmOperatorStatus = i32;
pub const OPERATOR_RUNNING_MODAL: wmOperatorStatus = ((1 << 0)) as wmOperatorStatus;
pub const OPERATOR_CANCELLED: wmOperatorStatus = ((1 << 1)) as wmOperatorStatus;
pub const OPERATOR_FINISHED: wmOperatorStatus = ((1 << 2)) as wmOperatorStatus;
pub const OPERATOR_PASS_THROUGH: wmOperatorStatus = ((1 << 3)) as wmOperatorStatus;
pub const OPERATOR_HANDLED: wmOperatorStatus = ((1 << 4)) as wmOperatorStatus;
pub const OPERATOR_INTERFACE: wmOperatorStatus = ((1 << 5)) as wmOperatorStatus;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eOperator_Flag = i16;
pub const OP_IS_INVOKE: eOperator_Flag = ((1 << 0)) as eOperator_Flag;
pub const OP_IS_REPEAT: eOperator_Flag = ((1 << 1)) as eOperator_Flag;
pub const OP_IS_REPEAT_LAST: eOperator_Flag = ((1 << 2)) as eOperator_Flag;
pub const OP_IS_MODAL_GRAB_CURSOR: eOperator_Flag = ((1 << 3)) as eOperator_Flag;
pub const OP_IS_MODAL_CURSOR_REGION: eOperator_Flag = ((1 << 4)) as eOperator_Flag;


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = OPERATOR_FLAGS_ALL;
        assert_eq!(OPERATOR_RUNNING_MODAL, ((1 << 0)) as wmOperatorStatus);
        assert_eq!(OPERATOR_CANCELLED, ((1 << 1)) as wmOperatorStatus);
        assert_eq!(OPERATOR_FINISHED, ((1 << 2)) as wmOperatorStatus);
        assert_eq!(OPERATOR_PASS_THROUGH, ((1 << 3)) as wmOperatorStatus);
        assert_eq!(OPERATOR_HANDLED, ((1 << 4)) as wmOperatorStatus);
        assert_eq!(OPERATOR_INTERFACE, ((1 << 5)) as wmOperatorStatus);
        let _: wmOperatorStatus = Default::default();
        assert_eq!(OP_IS_INVOKE, ((1 << 0)) as eOperator_Flag);
        assert_eq!(OP_IS_REPEAT, ((1 << 1)) as eOperator_Flag);
        assert_eq!(OP_IS_REPEAT_LAST, ((1 << 2)) as eOperator_Flag);
        assert_eq!(OP_IS_MODAL_GRAB_CURSOR, ((1 << 3)) as eOperator_Flag);
        assert_eq!(OP_IS_MODAL_CURSOR_REGION, ((1 << 4)) as eOperator_Flag);
        let _: eOperator_Flag = Default::default();
    }
}
