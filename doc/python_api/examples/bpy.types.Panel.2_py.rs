//! Two View3D sidebar panels sharing a mixin base (space/region/category/poll).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Panel.2.py";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: bpy Panel registration and layout rendering (poll/draw layout trees over stand-ins)";
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem { Label(&'static str), Operator { idname: &'static str, action: Option<&'static str> },
    Box(Vec<LayoutItem>), Row(Vec<LayoutItem>), TemplateList { list_type: &'static str, list_id: &'static str,
    data_prop: &'static str, active_prop: &'static str, kind: Option<&'static str> }, Prop(&'static str) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context { pub has_object: bool }

pub const BL_SPACE_TYPE: &str = "VIEW_3D"; pub const BL_REGION_TYPE: &str = "UI";
pub const BL_CATEGORY: &str = "Tool";
pub fn poll(context: &Context) -> bool { context.has_object } // from the View3DPanel mixin
#[derive(Clone, Copy, Debug)] pub struct PanelSpec { pub bl_idname: &'static str, pub bl_label: &'static str,
    pub label_text: &'static str }
pub const PANELS: &[PanelSpec] = &[
    PanelSpec { bl_idname: "VIEW3D_PT_test_1", bl_label: "Panel One", label_text: "Small Class" },
    PanelSpec { bl_idname: "VIEW3D_PT_test_2", bl_label: "Panel Two", label_text: "Also Small Class" }];
pub fn draw(panel: &PanelSpec) -> Vec<LayoutItem> { vec![LayoutItem::Label(panel.label_text)] }
pub fn registration_steps() -> Vec<&'static str> {
    vec!["register_class(PanelOne)", "register_class(PanelTwo)"] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn both_panels() { assert_eq!(PANELS.len(), 2);
        assert_eq!(draw(&PANELS[1]), vec![LayoutItem::Label("Also Small Class")]); } }
