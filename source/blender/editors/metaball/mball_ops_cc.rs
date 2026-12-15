//! Metaball operator registration, macro and keymap.
pub const ORIGINAL_PATH: &str = "source/blender/editors/metaball/mball_ops.cc";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

/// ED_operatortypes_metaball, in registration order.
pub const OPERATOR_TYPES: &[&str] = &[
    "MBALL_OT_delete_metaelems",
    "MBALL_OT_duplicate_metaelems",
    "MBALL_OT_hide_metaelems",
    "MBALL_OT_reveal_metaelems",
    "MBALL_OT_select_all",
    "MBALL_OT_select_similar",
    "MBALL_OT_select_random_metaelems",
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MacroStep { pub idname: &'static str, pub presets: &'static [(&'static str, bool)] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorMacro {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub flags: &'static [&'static str], pub steps: &'static [MacroStep],
}
/// ED_operatormacros_metaball.
pub const OPERATOR_MACROS: &[OperatorMacro] = &[OperatorMacro {
    idname: "MBALL_OT_duplicate_move",
    name: "Duplicate",
    description: "Make copies of the selected metaball elements and move them",
    flags: &["OPTYPE_UNDO", "OPTYPE_REGISTER"],
    steps: &[
        MacroStep { idname: "MBALL_OT_duplicate_metaelems", presets: &[] },
        MacroStep { idname: "TRANSFORM_OT_translate", presets: &[("use_proportional_edit", false)] },
    ],
}];
/// ED_keymap_metaball.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeymapDef { pub name: &'static str, pub space: &'static str, pub region: &'static str, pub poll: &'static str }
pub const KEYMAP_METABALL: KeymapDef = KeymapDef {
    name: "Metaball", space: "SPACE_EMPTY", region: "RGN_TYPE_WINDOW", poll: "ED_operator_editmball",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registration() {
        assert_eq!(OPERATOR_TYPES.len(), 7);
        assert_eq!(OPERATOR_MACROS[0].steps.len(), 2);
        assert_eq!(KEYMAP_METABALL.poll, "ED_operator_editmball");
    }
}
