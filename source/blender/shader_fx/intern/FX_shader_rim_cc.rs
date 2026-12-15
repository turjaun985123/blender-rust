//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_shader_rim.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_shader_rim.cc";
pub const ORIGINAL_LINES: u32 = 108;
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

pub const MODE_NORMAL: i32 = 0;
pub const MODE_OVERLAY: i32 = 1; // eShaderFxRimMode_Overlay
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RimShaderFxData {
    pub offset: [i32; 2], pub rim_rgb: [f32; 3], pub mask_rgb: [f32; 3],
    pub mode: i32, pub blur: [i32; 2], pub samples: i32 }
pub fn init_data() -> RimShaderFxData {
    RimShaderFxData { offset: [50, -100], rim_rgb: [1.0, 1.0, 0.5], mask_rgb: [0.0; 3],
        mode: MODE_OVERLAY, blur: [0, 0], samples: 2 }
}
pub fn copy_data(src: &RimShaderFxData) -> RimShaderFxData { *src }
pub fn panel_draw() -> Vec<UiAction> {
    vec![UiAction::UsePropertySplit(true), prop("rim_color"), prop("mask_color"),
         UiAction::Prop { name: "mode", label: Some("Blend Mode"), flags: "UI_ITEM_NONE" },
         prop("offset"), UiAction::PanelEnd]
}
pub fn blur_panel_draw() -> Vec<UiAction> {
    vec![UiAction::UsePropertySplit(true), prop("blur"), prop("samples")]
}
pub fn panel_register() -> Vec<UiAction> {
    vec![UiAction::RegisterPanel { fx_type: "eShaderFxType_Rim", draw: "panel_draw" },
         UiAction::RegisterSubpanel { name: "blur", label: "Blur",
             draw_header: None, draw: "blur_panel_draw" }]
}
pub fn working_space_color_names() -> [&'static str; 2] { ["rim_rgb", "mask_rgb"] }
pub const TYPE_INFO: TypeInfo = TypeInfo { name: "Rim", struct_name: "RimShaderFxData",
    is_gpencil_type: true, flags: 0, has_is_disabled: false, has_update_depsgraph: false,
    has_foreach_id_link: false, has_foreach_working_space_color: true };

#[cfg(test)]
mod tests { use super::*;
    #[test] fn rim() {
        assert_eq!(init_data().offset, [50, -100]);
        assert_eq!(panel_register().len(), 2);
    } }
