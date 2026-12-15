//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_shader_wave.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_shader_wave.cc";
pub const ORIGINAL_LINES: u32 = 80;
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveShaderFxData {
    pub amplitude: f32, pub period: f32, pub phase: f32, pub orientation: i32 }
pub fn init_data() -> WaveShaderFxData {
    WaveShaderFxData { amplitude: 10.0, period: 20.0, phase: 0.0, orientation: 1 }
}
pub fn copy_data(src: &WaveShaderFxData) -> WaveShaderFxData { *src }
pub fn panel_draw() -> Vec<UiAction> {
    vec![UiAction::UsePropertySplit(true),
         UiAction::Prop { name: "orientation", label: None, flags: "ITEM_R_EXPAND" },
         prop("amplitude"), prop("period"), prop("phase"), UiAction::PanelEnd]
}
pub fn panel_register() -> UiAction {
    UiAction::RegisterPanel { fx_type: "eShaderFxType_Wave", draw: "panel_draw" }
}
pub const TYPE_INFO: TypeInfo = TypeInfo { name: "WaveDistortion", struct_name: "WaveShaderFxData",
    is_gpencil_type: true, flags: 0, has_is_disabled: false, has_update_depsgraph: false,
    has_foreach_id_link: false, has_foreach_working_space_color: false };

#[cfg(test)]
mod tests { use super::*;
    #[test] fn wave() { assert_eq!(init_data().period, 20.0); assert_eq!(TYPE_INFO.name, "WaveDistortion"); } }
