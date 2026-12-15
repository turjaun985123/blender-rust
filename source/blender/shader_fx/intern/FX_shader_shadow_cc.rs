//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_shader_shadow.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_shader_shadow.cc";
pub const ORIGINAL_LINES: u32 = 172;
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

pub const FX_SHADOW_USE_OBJECT: i32 = 1;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowShaderFxData {
    pub rotation: f32, pub offset: [i32; 2], pub scale: [f32; 2],
    pub shadow_rgba: [f32; 4], pub amplitude: f32, pub period: f32, pub phase: f32,
    pub orientation: i32, pub blur: [i32; 2], pub samples: i32,
    pub has_object: bool, pub flag: i32 }
pub fn init_data() -> ShadowShaderFxData {
    ShadowShaderFxData { rotation: 0.0, offset: [15, 20], scale: [1.0, 1.0],
        shadow_rgba: [0.0, 0.0, 0.0, 0.8], amplitude: 10.0, period: 20.0, phase: 0.0,
        orientation: 1, blur: [5, 5], samples: 2, has_object: false, flag: 0 }
}
pub fn copy_data(src: &ShadowShaderFxData) -> ShadowShaderFxData { *src }
pub fn update_depsgraph(d: &ShadowShaderFxData) -> Vec<DepsAction> {
    let mut a = Vec::new();
    if d.has_object {
        a.push(DepsAction::AddObjectRelation { target_is_fx_object: true,
            component: "DEG_OB_COMP_TRANSFORM", label: "Shadow ShaderFx" });
    }
    a.push(DepsAction::AddObjectRelation { target_is_fx_object: false,
        component: "DEG_OB_COMP_TRANSFORM", label: "Shadow ShaderFx" });
    a
}
pub fn is_disabled(d: &ShadowShaderFxData) -> bool {
    !d.has_object && (d.flag & FX_SHADOW_USE_OBJECT) != 0
}
pub fn foreach_id_link() -> DepsAction {
    DepsAction::WalkIdLink { field: "object", callback: "IDWALK_CB_NOP" }
}
pub fn panel_draw() -> Vec<UiAction> {
    vec![UiAction::UsePropertySplit(true), prop("shadow_color"), prop("offset"),
         prop("scale"), prop("rotation"),
         UiAction::Row { align: true, label: Some("Object Pivot") },
         UiAction::Prop { name: "use_object", label: Some(""), flags: "UI_ITEM_NONE" },
         UiAction::Prop { name: "object", label: Some(""), flags: "UI_ITEM_NONE" },
         UiAction::PanelEnd]
}
pub fn blur_panel_draw() -> Vec<UiAction> {
    vec![UiAction::UsePropertySplit(true), prop("blur"), prop("samples")]
}
pub fn wave_header_draw() -> Vec<UiAction> {
    vec![UiAction::Prop { name: "use_wave", label: Some("Wave Effect"), flags: "UI_ITEM_NONE" }]
}
pub fn wave_panel_draw(use_wave: bool) -> Vec<UiAction> {
    vec![UiAction::UsePropertySplit(true), UiAction::SetActive(use_wave),
         UiAction::Prop { name: "orientation", label: None, flags: "ITEM_R_EXPAND" },
         prop("amplitude"), prop("period"), prop("phase")]
}
pub fn panel_register() -> Vec<UiAction> {
    vec![UiAction::RegisterPanel { fx_type: "eShaderFxType_Shadow", draw: "panel_draw" },
         UiAction::RegisterSubpanel { name: "blur", label: "Blur",
             draw_header: None, draw: "blur_panel_draw" },
         UiAction::RegisterSubpanel { name: "wave", label: "",
             draw_header: Some("wave_header_draw"), draw: "wave_panel_draw" }]
}
pub fn working_space_color_names() -> [&'static str; 1] { ["shadow_rgba"] }
pub const TYPE_INFO: TypeInfo = TypeInfo { name: "Shadow", struct_name: "ShadowShaderFxData",
    is_gpencil_type: true, flags: 0, has_is_disabled: true, has_update_depsgraph: true,
    has_foreach_id_link: true, has_foreach_working_space_color: true };

#[cfg(test)]
mod tests { use super::*;
    #[test] fn shadow() {
        let d = init_data();
        assert!(!is_disabled(&d));
        assert!(is_disabled(&ShadowShaderFxData { flag: FX_SHADOW_USE_OBJECT, ..d }));
        assert_eq!(panel_register().len(), 3);
    } }
