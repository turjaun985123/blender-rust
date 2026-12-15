//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_shader_colorize.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_shader_colorize.cc";
pub const ORIGINAL_LINES: u32 = 102;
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

pub const MODE_GRAYSCALE: i32 = 0;
pub const MODE_SEPIA: i32 = 1;
pub const MODE_CUSTOM: i32 = 3;
pub const MODE_TRANSPARENT: i32 = 4;
pub const MODE_DUOTONE: i32 = 2;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorizeShaderFxData {
    pub low_color: [f32; 4], pub high_color: [f32; 4], pub mode: i32, pub factor: f32 }
pub fn init_data() -> ColorizeShaderFxData {
    ColorizeShaderFxData { low_color: [0.0, 0.0, 0.0, 1.0],
        high_color: [1.0, 1.0, 1.0, 1.0], mode: MODE_GRAYSCALE, factor: 0.5 }
}
pub fn copy_data(src: &ColorizeShaderFxData) -> ColorizeShaderFxData { *src }
pub fn panel_draw(mode: i32) -> Vec<UiAction> {
    let mut a = vec![UiAction::UsePropertySplit(true), prop("mode")];
    if mode == MODE_CUSTOM || mode == MODE_DUOTONE {
        a.push(UiAction::Prop { name: "low_color",
            label: Some(if mode == MODE_DUOTONE { "Low Color" } else { "Color" }),
            flags: "UI_ITEM_NONE" });
    }
    if mode == MODE_DUOTONE { a.push(prop("high_color")); }
    a.push(prop("factor")); a.push(UiAction::PanelEnd); a
}
pub fn panel_register() -> UiAction {
    UiAction::RegisterPanel { fx_type: "eShaderFxType_Colorize", draw: "panel_draw" }
}
/// foreach_working_space_color visits low then high color.
pub fn working_space_colors(d: &mut ColorizeShaderFxData) -> Vec<&mut [f32; 4]> {
    vec![&mut d.low_color, &mut d.high_color]
}
pub const TYPE_INFO: TypeInfo = TypeInfo { name: "Colorize", struct_name: "ColorizeShaderFxData",
    is_gpencil_type: true, flags: 0, has_is_disabled: false, has_update_depsgraph: false,
    has_foreach_id_link: false, has_foreach_working_space_color: true };

#[cfg(test)]
mod tests { use super::*;
    #[test] fn modes() {
        assert_eq!(init_data().factor, 0.5);
        assert_eq!(panel_draw(MODE_GRAYSCALE).len(), 4);
        assert!(panel_draw(MODE_DUOTONE).contains(&prop("high_color")));
        let mut d = init_data(); assert_eq!(working_space_colors(&mut d).len(), 2);
    } }
