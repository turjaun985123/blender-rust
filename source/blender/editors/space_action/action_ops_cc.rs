//! Operator-type and keymap registration for the Action editor.
//! Original: `source/blender/editors/space_action/action_ops.cc` (112 lines).
//! STATUS: written — registration order, duplicate-move macro and keymaps
//! modelled as data; omitted: live WM registry mutation.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/action_ops.cc";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written";
// Verified: DNA_space_enums.h SPACE_ACTION = 12.
pub const SPACE_ACTION: i32 = 12;
pub const RGN_TYPE_WINDOW: i32 = 0; // region type enum anchor (window = first)
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpGroup { Selection, Editing, DataBlock, View, Markers }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration { pub idname: &'static str, pub group: OpGroup }

/// Registration order exactly as appended upstream.
pub const OPERATOR_REGISTRATIONS: &[Registration] = &[
    Registration{idname:"ACTION_OT_clickselect",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_all",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_box",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_lasso",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_circle",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_column",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_linked",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_more",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_less",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_leftright",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_select_by_type",group:OpGroup::Selection},
    Registration{idname:"ACTION_OT_snap",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_mirror",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_frame_jump",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_handle_type",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_interpolation_type",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_extrapolation_type",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_easing_type",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_keyframe_type",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_bake_keys",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_clean",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_delete",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_duplicate",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_keyframe_insert",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_copy",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_paste",group:OpGroup::Editing},
    Registration{idname:"ACTION_OT_new",group:OpGroup::DataBlock},
    Registration{idname:"ACTION_OT_unlink",group:OpGroup::DataBlock},
    Registration{idname:"ACTION_OT_push_down",group:OpGroup::DataBlock},
    Registration{idname:"ACTION_OT_stash",group:OpGroup::DataBlock},
    Registration{idname:"ACTION_OT_stash_and_create",group:OpGroup::DataBlock},
    Registration{idname:"ACTION_OT_previewrange_set",group:OpGroup::View},
    Registration{idname:"ACTION_OT_view_all",group:OpGroup::View},
    Registration{idname:"ACTION_OT_view_selected",group:OpGroup::View},
    Registration{idname:"ACTION_OT_view_frame",group:OpGroup::View},
    Registration{idname:"ACTION_OT_markers_make_local",group:OpGroup::Markers},
];

/// One step of an operator macro, with preset RNA properties.
#[derive(Clone, Debug, PartialEq)]
pub struct MacroStep {
    pub idname: &'static str,
    pub enum_props: Vec<(&'static str, &'static str)>,
    pub bool_props: Vec<(&'static str, bool)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct OperatorMacro {
    pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub flag: u32, pub steps: Vec<MacroStep>,
}

/// ED_operatormacros_action: duplicate, then time-translate the copies.
pub fn duplicate_move_macro() -> OperatorMacro {
    OperatorMacro {
        idname: "ACTION_OT_duplicate_move", name: "Duplicate",
        description: "Make a copy of all selected keyframes and move them",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        steps: vec![
            MacroStep { idname: "ACTION_OT_duplicate", enum_props: vec![], bool_props: vec![] },
            MacroStep { idname: "TRANSFORM_OT_transform",
                        enum_props: vec![("mode", "TFM_TIME_TRANSLATE")],
                        bool_props: vec![("use_duplicated_keyframes", true),
                                         ("use_proportional_edit", false)] },
        ],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeymapSpec { pub name: &'static str, pub space: i32, pub region: i32 }
/// Channels keymap is inherited from the Animation module, not defined here.
pub const KEYMAPS: &[KeymapSpec] = &[
    KeymapSpec { name: "Dopesheet Generic", space: SPACE_ACTION, region: RGN_TYPE_WINDOW },
    KeymapSpec { name: "Dopesheet", space: SPACE_ACTION, region: RGN_TYPE_WINDOW },
];

#[derive(Default, Debug)]
pub struct Registry { pub operators: Vec<&'static str>, pub macros: Vec<OperatorMacro>, pub keymaps: Vec<KeymapSpec> }
impl Registry {
    /// action_operatortypes + ED_operatormacros_action + action_keymap.
    pub fn register_action_editor(&mut self) {
        for r in OPERATOR_REGISTRATIONS {
            if !self.operators.contains(&r.idname) { self.operators.push(r.idname); }
        }
        if !self.macros.iter().any(|m| m.idname == "ACTION_OT_duplicate_move") {
            self.macros.push(duplicate_move_macro());
        }
        for k in KEYMAPS { if !self.keymaps.contains(k) { self.keymaps.push(*k); } }
    }
    pub fn in_group(&self, g: OpGroup) -> Vec<&'static str> {
        OPERATOR_REGISTRATIONS.iter().filter(|r| r.group == g).map(|r| r.idname).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registration_complete_and_unique() {
        assert_eq!(OPERATOR_REGISTRATIONS.len(), 36);
        let mut r = Registry::default(); r.register_action_editor(); r.register_action_editor();
        assert_eq!(r.operators.len(), 36);
        assert_eq!(r.keymaps.len(), 2);
        assert_eq!(r.in_group(OpGroup::Selection).len(), 11);
    }
    #[test] fn macro_shape() {
        let m = duplicate_move_macro();
        assert_eq!(m.steps.len(), 2);
        assert_eq!(m.steps[1].bool_props[0], ("use_duplicated_keyframes", true));
        assert!(m.flag & OPTYPE_UNDO != 0);
    }
}
