//! Registration entry points for the legacy Grease Pencil / annotation
//! operators: one keymap is ensured and the seven annotation operator
//! types are appended, in upstream order. Window-manager execution is
//! recorded as actions over stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/gpencil_legacy/gpencil_ops.cc";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

/// `SPACE_EMPTY` / `RGN_TYPE_WINDOW` stand-ins for the keymap ensure call.
pub const SPACE_EMPTY: i32 = 0;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const KEYMAP_NAME: &str = "Grease Pencil";

/// Operator-type registration functions appended by
/// `ED_operatortypes_gpencil_legacy`, grouped as upstream groups them.
pub const ANNOTATION_OPERATORS: &[&str] = &[
    "GPENCIL_OT_annotate",
    "GPENCIL_OT_annotation_add",
    "GPENCIL_OT_data_unlink",
    "GPENCIL_OT_layer_annotation_add",
    "GPENCIL_OT_layer_annotation_remove",
    "GPENCIL_OT_layer_annotation_move",
    "GPENCIL_OT_annotation_active_frame_delete",
];

/// The trailing "Editing (Time)" group registers nothing upstream.
pub const EDITING_TIME_OPERATORS: &[&str] = &[];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    EnsureKeymap {
        name: &'static str,
        space_type: i32,
        region_type: i32,
    },
    AppendOperatorType(&'static str),
}

/// `ED_keymap_gpencil_legacy`.
pub fn ed_keymap_gpencil_legacy() -> Vec<Action> {
    vec![Action::EnsureKeymap {
        name: KEYMAP_NAME,
        space_type: SPACE_EMPTY,
        region_type: RGN_TYPE_WINDOW,
    }]
}

/// `ED_operatortypes_gpencil_legacy`.
pub fn ed_operatortypes_gpencil_legacy() -> Vec<Action> {
    ANNOTATION_OPERATORS
        .iter()
        .chain(EDITING_TIME_OPERATORS.iter())
        .map(|name| Action::AppendOperatorType(name))
        .collect()
}

pub fn operator_count() -> usize {
    ANNOTATION_OPERATORS.len() + EDITING_TIME_OPERATORS.len()
}

pub fn is_registered(idname: &str) -> bool {
    ANNOTATION_OPERATORS.contains(&idname)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keymap_and_operators() {
        assert_eq!(
            ed_keymap_gpencil_legacy(),
            vec![Action::EnsureKeymap {
                name: "Grease Pencil",
                space_type: SPACE_EMPTY,
                region_type: RGN_TYPE_WINDOW,
            }]
        );
        let ops = ed_operatortypes_gpencil_legacy();
        assert_eq!(ops.len(), 7);
        assert_eq!(operator_count(), 7);
        assert!(is_registered("GPENCIL_OT_annotate"));
        assert!(!is_registered("GPENCIL_OT_layer_annotation_addx"));
        assert_eq!(
            ops[6],
            Action::AppendOperatorType("GPENCIL_OT_annotation_active_frame_delete")
        );
    }
}
