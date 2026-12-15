//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_ui_common.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_ui_common.cc";
pub const ORIGINAL_LINES: u32 = 269;
pub const STATUS: &str = "written-partial: RNA pointers, ui::Layout drawing, operator invocation and PanelType allocation/registration recorded as actions; panel logic implemented";

pub const ERROR_LIBDATA_MESSAGE: &str = "External library data";
pub const PANEL_TYPE_HEADER_EXPAND: u32 = 1 << 2;
pub const PANEL_TYPE_INSTANCED: u32 = 1 << 4;
pub const PANEL_TYPE_DEFAULT_CLOSED: u32 = 1 << 0;
pub const UI_UNIT_X: f32 = 20.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    OperatorCall { idname: &'static str, props: Vec<(&'static str, PropValue)> },
    Label { text: String, icon: &'static str },
    Prop { name: &'static str, label: Option<&'static str> },
    Row { align: bool }, Column { align: bool }, Separator,
    SetActive(bool), SetEnabled(bool), SetRedAlert(bool), SetEmbossNone,
    MenuFn { icon: &'static str, draw: &'static str },
    OpButton { idname: &'static str, label: &'static str, icon: &'static str,
               index_prop: Option<i32> },
    BlockLock { locked: bool, message: &'static str },
    SetContextPointer { name: &'static str },
    SetUiUnitsX(f32),
}
#[derive(Debug, Clone, PartialEq)]
pub enum PropValue { Str(String), Int(i32) }

/// shaderfx_reorder: move-to-index operator with fx name + new index.
pub fn shaderfx_reorder(fx_name: &str, new_index: i32) -> Action {
    Action::OperatorCall { idname: "OBJECT_OT_shaderfx_move_to_index",
        props: vec![("shaderfx", PropValue::Str(fx_name.into())),
                    ("index", PropValue::Int(new_index))] }
}
pub fn get_expand_flag(ui_expand_flag: i16) -> i16 { ui_expand_flag }
pub fn set_expand_flag(slot: &mut i16, expand_flag: i16) { *slot = expand_flag; }

/// shaderfx_panel_end: error row only when fx->error is set.
pub fn shaderfx_panel_end(error: Option<&str>) -> Vec<Action> {
    match error {
        Some(e) => vec![Action::Row { align: false },
                        Action::Label { text: e.into(), icon: "ICON_STATUS_ERROR" }],
        None => vec![],
    }
}

/// shaderfx_panel_get_property_pointers: sets "shaderfx" context pointer;
/// object pointer created only when requested.
pub fn get_property_pointers(want_object_ptr: bool) -> (Vec<Action>, bool) {
    (vec![Action::SetContextPointer { name: "shaderfx" }], want_object_ptr)
}

/// gpencil_shaderfx_ops_extra_draw (Duplicate / Move to First / Move to Last).
pub fn ops_extra_draw(has_prev: bool, has_next: bool, fx_count: i32) -> Vec<Action> {
    vec![
        Action::SetContextPointer { name: "shaderfx" },
        Action::SetUiUnitsX(4.0),
        Action::OpButton { idname: "OBJECT_OT_shaderfx_copy", label: "Duplicate",
                           icon: "ICON_DUPLICATE", index_prop: None },
        Action::Separator,
        Action::Column { align: false },
        Action::OpButton { idname: "OBJECT_OT_shaderfx_move_to_index", label: "Move to First",
                           icon: "ICON_TRIA_UP", index_prop: Some(0) },
        Action::SetEnabled(has_prev),
        Action::Column { align: false },
        Action::OpButton { idname: "OBJECT_OT_shaderfx_move_to_index", label: "Move to Last",
                           icon: "ICON_TRIA_DOWN", index_prop: Some(fx_count - 1) },
        Action::SetEnabled(has_next),
    ]
}

#[derive(Debug, Clone, Copy)]
pub struct HeaderState {
    pub panel_sizex: i32, pub object_editable: bool, pub is_disabled: bool,
    pub supports_editmode: bool, pub type_icon: &'static str,
}
/// shaderfx_panel_header.
pub fn panel_header(s: HeaderState) -> Vec<Action> {
    let narrow = s.panel_sizex < (UI_UNIT_X * 7.0) as i32 && s.panel_sizex != 0;
    let mut a = vec![
        Action::BlockLock { locked: !s.object_editable, message: ERROR_LIBDATA_MESSAGE },
        Action::Row { align: false },
    ];
    if s.is_disabled { a.push(Action::SetRedAlert(true)); }
    a.push(Action::Label { text: String::new(), icon: s.type_icon });
    a.push(Action::Row { align: true });
    if !narrow { a.push(Action::Prop { name: "name", label: Some("") }); }
    if s.supports_editmode {
        a.extend([Action::Row { align: true }, Action::SetActive(false),
                  Action::Prop { name: "show_in_editmode", label: Some("") }]);
    }
    a.extend([
        Action::Prop { name: "show_viewport", label: Some("") },
        Action::Prop { name: "show_render", label: Some("") },
        Action::MenuFn { icon: "ICON_DOWNARROW_HLT", draw: "gpencil_shaderfx_ops_extra_draw" },
        Action::Row { align: false }, Action::SetEmbossNone,
        Action::OpButton { idname: "OBJECT_OT_shaderfx_remove", label: "",
                           icon: "ICON_X", index_prop: None },
        Action::Separator, // padding before drag icon
    ]);
    a
}

/// shaderfx_ui_poll: active object exists and is a grease pencil.
pub fn shaderfx_ui_poll(has_active_object: bool, is_grease_pencil: bool) -> bool {
    has_active_object && is_grease_pencil
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelTypeSpec {
    pub idname: String, pub label: String, pub context: &'static str,
    pub translation_context: &'static str,
    pub draw_header: Option<&'static str>, pub draw: &'static str,
    pub poll: &'static str, pub flag: u32,
    pub reorder: Option<&'static str>,
    pub parent_id: Option<String>,
    pub add_to_region_paneltypes: bool,
    pub add_to_parent_children: bool,
}

/// shaderfx_panel_register. `idname` comes from BKE_shaderfxType_panel_id (host).
pub fn panel_register(idname: String, draw: &'static str) -> PanelTypeSpec {
    PanelTypeSpec { idname, label: String::new(), context: "shaderfx",
        translation_context: "BLT_I18NCONTEXT_DEFAULT_BPYRNA",
        draw_header: Some("shaderfx_panel_header"), draw, poll: "shaderfx_ui_poll",
        flag: PANEL_TYPE_HEADER_EXPAND | PANEL_TYPE_INSTANCED,
        reorder: Some("shaderfx_reorder"), parent_id: None,
        add_to_region_paneltypes: true, add_to_parent_children: false }
}

/// shaderfx_subpanel_register.
pub fn subpanel_register(parent_idname: &str, name: &str, label: &str,
                         draw_header: Option<&'static str>, draw: &'static str) -> PanelTypeSpec {
    PanelTypeSpec { idname: format!("{parent_idname}_{name}"), label: label.into(),
        context: "shaderfx", translation_context: "BLT_I18NCONTEXT_DEFAULT_BPYRNA",
        draw_header, draw, poll: "shaderfx_ui_poll", flag: PANEL_TYPE_DEFAULT_CLOSED,
        reorder: None, parent_id: Some(parent_idname.into()),
        add_to_region_paneltypes: true, add_to_parent_children: true }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reorder_and_end() {
        assert!(matches!(shaderfx_reorder("Blur", 2), Action::OperatorCall { .. }));
        assert!(shaderfx_panel_end(None).is_empty());
        assert_eq!(shaderfx_panel_end(Some("bad")).len(), 2);
        let mut f = 0i16; set_expand_flag(&mut f, 3); assert_eq!(get_expand_flag(f), 3);
    }
    #[test] fn header_narrow_hides_name() {
        let wide = panel_header(HeaderState { panel_sizex: 400, object_editable: true,
            is_disabled: false, supports_editmode: false, type_icon: "ICON_X" });
        let narrow = panel_header(HeaderState { panel_sizex: 100, object_editable: false,
            is_disabled: true, supports_editmode: true, type_icon: "ICON_X" });
        assert!(wide.contains(&Action::Prop { name: "name", label: Some("") }));
        assert!(!narrow.contains(&Action::Prop { name: "name", label: Some("") }));
        assert!(narrow.contains(&Action::SetRedAlert(true)));
    }
    #[test] fn register_specs() {
        let p = panel_register("GPENCIL_PT_shaderfx_blur".into(), "panel_draw");
        assert_eq!(p.flag, PANEL_TYPE_HEADER_EXPAND | PANEL_TYPE_INSTANCED);
        let s = subpanel_register(&p.idname, "blur", "Blur", None, "blur_panel_draw");
        assert_eq!(s.idname, "GPENCIL_PT_shaderfx_blur_blur");
        assert!(s.add_to_parent_children);
        assert!(shaderfx_ui_poll(true, true) && !shaderfx_ui_poll(true, false));
    }
}
