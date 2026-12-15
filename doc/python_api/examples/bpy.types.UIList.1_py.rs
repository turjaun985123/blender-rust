//! UIList example 1: material slots, default and compact template lists.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.UIList.1.py";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written-partial: bpy UIList/Panel registration and layout rendering (draw_item/template_list data written)";
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem { Label(&'static str), Operator { idname: &'static str, action: Option<&'static str> },
    Box(Vec<LayoutItem>), Row(Vec<LayoutItem>), TemplateList { list_type: &'static str, list_id: &'static str,
    data_prop: &'static str, active_prop: &'static str, kind: Option<&'static str> }, Prop(&'static str) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context { pub has_object: bool }

pub const LIST_TYPE: &str = "MATERIAL_UL_matslots_example";
pub const PANEL_IDNAME: &str = "OBJECT_PT_ui_list_example_1";
pub const PANEL_LABEL: &str = "UIList Example 1 Panel";
#[derive(Clone, Debug, Default)] pub struct MaterialSlot { pub material_name: Option<String> }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawItem { MaterialName { icon: i64 }, EmptyLabel { icon: i64 } }
/// Material present: editable name prop; otherwise an empty label. Both
/// carry the slot icon, no emboss, untranslated empty text.
pub fn draw_item(slot: &MaterialSlot, icon: i64) -> DrawItem {
    if slot.material_name.is_some() { DrawItem::MaterialName { icon } }
    else { DrawItem::EmptyLabel { icon } } }
pub fn panel_draw() -> Vec<LayoutItem> { vec![
    LayoutItem::TemplateList { list_type: LIST_TYPE, list_id: "", data_prop: "material_slots",
        active_prop: "active_material_index", kind: None },
    LayoutItem::TemplateList { list_type: LIST_TYPE, list_id: "compact", data_prop: "material_slots",
        active_prop: "active_material_index", kind: Some("COMPACT") }] }
pub fn register() -> Vec<&'static str> { vec!["register_class(MATERIAL_UL_matslots_example)",
    "register_class(UIListPanelExample1)"] }
pub fn unregister() -> Vec<&'static str> { vec!["unregister_class(UIListPanelExample1)",
    "unregister_class(MATERIAL_UL_matslots_example)"] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn items() { assert_eq!(draw_item(&MaterialSlot::default(), 3), DrawItem::EmptyLabel { icon: 3 });
        assert_eq!(panel_draw().len(), 2); } }
