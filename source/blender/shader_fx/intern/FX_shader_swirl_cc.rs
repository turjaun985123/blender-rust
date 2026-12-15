//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_shader_swirl.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_shader_swirl.cc";
pub const ORIGINAL_LINES: u32 = 107;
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DepsAction {
    AddObjectRelation { target_is_fx_object: bool, component: &'static str, label: &'static str },
    WalkIdLink { field: &'static str, callback: &'static str },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwirlShaderFxData { pub radius: i32, pub angle: f32, pub has_object: bool }
pub fn init_data() -> SwirlShaderFxData {
    SwirlShaderFxData { radius: 100, angle: std::f32::consts::FRAC_PI_2, has_object: false }
}
pub fn copy_data(src: &SwirlShaderFxData) -> SwirlShaderFxData { *src }
pub fn update_depsgraph(d: &SwirlShaderFxData) -> Vec<DepsAction> {
    let mut a = Vec::new();
    if d.has_object {
        a.push(DepsAction::AddObjectRelation { target_is_fx_object: true,
            component: "DEG_OB_COMP_TRANSFORM", label: "Swirl ShaderFx" });
    }
    a.push(DepsAction::AddObjectRelation { target_is_fx_object: false,
        component: "DEG_OB_COMP_TRANSFORM", label: "Swirl ShaderFx" });
    a
}
pub fn is_disabled(d: &SwirlShaderFxData) -> bool { !d.has_object }
pub fn foreach_id_link() -> DepsAction {
    DepsAction::WalkIdLink { field: "object", callback: "IDWALK_CB_NOP" }
}
pub fn panel_draw() -> Vec<UiAction> {
    vec![UiAction::UsePropertySplit(true), prop("object"), prop("radius"), prop("angle"),
         UiAction::PanelEnd]
}
pub fn panel_register() -> UiAction {
    UiAction::RegisterPanel { fx_type: "eShaderFxType_Swirl", draw: "panel_draw" }
}
pub const TYPE_INFO: TypeInfo = TypeInfo { name: "Swirl", struct_name: "SwirlShaderFxData",
    is_gpencil_type: true, flags: 0, has_is_disabled: true, has_update_depsgraph: true,
    has_foreach_id_link: true, has_foreach_working_space_color: false };

#[cfg(test)]
mod tests { use super::*;
    #[test] fn swirl() {
        let d = init_data();
        assert!(is_disabled(&d));
        assert_eq!(update_depsgraph(&d).len(), 1);
        assert_eq!(update_depsgraph(&SwirlShaderFxData { has_object: true, ..d }).len(), 2);
    } }
