//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_shader_flip.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_shader_flip.cc";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: RNA property reads and ui::Layout panel drawing/registration recorded as UiAction values";


#[derive(Debug, Clone, PartialEq)]
pub enum UiAction {
    UsePropertySplit(bool),
    Prop { name: &'static str, label: Option<&'static str>, flags: &'static str },
    Row { align: bool, label: Option<&'static str> },
    Column { align: bool },
    SetActive(bool),
    Separator,
    PanelEnd, // shaderfx_panel_end(layout, ptr)
    RegisterPanel { fx_type: &'static str, draw: &'static str },
    RegisterSubpanel { name: &'static str, label: &'static str,
                       draw_header: Option<&'static str>, draw: &'static str },
}
pub fn prop(name: &'static str) -> UiAction {
    UiAction::Prop { name, label: None, flags: "UI_ITEM_NONE" }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeInfo {
    pub name: &'static str, pub struct_name: &'static str,
    pub is_gpencil_type: bool, pub flags: u32,
    pub has_is_disabled: bool, pub has_update_depsgraph: bool,
    pub has_foreach_id_link: bool, pub has_foreach_working_space_color: bool,
}

pub const FX_FLIP_HORIZONTAL: i32 = 1;
pub const FX_FLIP_VERTICAL: i32 = 2;
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlipShaderFxData { pub flag: i32 }
/// init_data ORs the horizontal flag into existing flags.
pub fn init_data(mut d: FlipShaderFxData) -> FlipShaderFxData {
    d.flag |= FX_FLIP_HORIZONTAL; d
}
pub fn copy_data(src: &FlipShaderFxData) -> FlipShaderFxData { *src }
pub fn panel_draw() -> Vec<UiAction> {
    const TOGGLES: &str = "ITEM_R_TOGGLE|ITEM_R_FORCE_BLANK_DECORATE";
    vec![UiAction::UsePropertySplit(true),
         UiAction::Row { align: true, label: Some("Axis") },
         UiAction::Prop { name: "use_flip_x", label: None, flags: TOGGLES },
         UiAction::Prop { name: "use_flip_y", label: None, flags: TOGGLES },
         UiAction::PanelEnd]
}
pub fn panel_register() -> UiAction {
    UiAction::RegisterPanel { fx_type: "eShaderFxType_Flip", draw: "panel_draw" }
}
pub const TYPE_INFO: TypeInfo = TypeInfo { name: "Flip", struct_name: "FlipShaderFxData",
    is_gpencil_type: true, flags: 0, has_is_disabled: false, has_update_depsgraph: false,
    has_foreach_id_link: false, has_foreach_working_space_color: false };

#[cfg(test)]
mod tests { use super::*;
    #[test] fn init_ors_flag() {
        assert_eq!(init_data(FlipShaderFxData { flag: FX_FLIP_VERTICAL }).flag, 3);
        assert_eq!(panel_draw().len(), 5);
    } }
