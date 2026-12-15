//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_shader_glow.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_shader_glow.cc";
pub const ORIGINAL_LINES: u32 = 110;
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

pub const MODE_COLOR: i32 = 1; // eShaderFxGlowMode_Color (select-color mode)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlowShaderFxData {
    pub glow_color: [f32; 4], pub select_color: [f32; 3], pub blur: [f32; 2],
    pub threshold: f32, pub samples: i32 }
pub fn init_data() -> GlowShaderFxData {
    GlowShaderFxData { glow_color: [0.75, 1.0, 1.0, 1.0], select_color: [0.0; 3],
        blur: [50.0, 50.0], threshold: 0.1, samples: 8 }
}
pub fn copy_data(src: &GlowShaderFxData) -> GlowShaderFxData { *src }
pub fn panel_draw(mode: i32) -> Vec<UiAction> {
    let mut a = vec![UiAction::UsePropertySplit(true), prop("mode"), prop("threshold")];
    if mode == MODE_COLOR { a.push(prop("select_color")); }
    a.extend([prop("glow_color"), UiAction::Separator, prop("blend_mode"), prop("opacity"),
              prop("size"), prop("rotation"), prop("samples"), prop("use_glow_under"),
              UiAction::PanelEnd]);
    a
}
pub fn panel_register() -> UiAction {
    UiAction::RegisterPanel { fx_type: "eShaderFxType_Glow", draw: "panel_draw" }
}
pub fn working_space_color_names() -> [&'static str; 2] { ["glow_color", "select_color"] }
pub const TYPE_INFO: TypeInfo = TypeInfo { name: "Glow", struct_name: "GlowShaderFxData",
    is_gpencil_type: true, flags: 0, has_is_disabled: false, has_update_depsgraph: false,
    has_foreach_id_link: false, has_foreach_working_space_color: true };

#[cfg(test)]
mod tests { use super::*;
    #[test] fn glow() {
        assert_eq!(init_data().glow_color[0], 0.75);
        assert!(panel_draw(MODE_COLOR).contains(&prop("select_color")));
        assert!(!panel_draw(0).contains(&prop("select_color")));
    } }
