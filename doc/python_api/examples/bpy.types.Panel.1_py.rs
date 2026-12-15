//! Select panel: poll on object, header, box with select operators.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Panel.1.py";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial: bpy Panel registration and layout rendering (poll/draw layout trees over stand-ins)";
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem { Label(&'static str), Operator { idname: &'static str, action: Option<&'static str> },
    Box(Vec<LayoutItem>), Row(Vec<LayoutItem>), TemplateList { list_type: &'static str, list_id: &'static str,
    data_prop: &'static str, active_prop: &'static str, kind: Option<&'static str> }, Prop(&'static str) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context { pub has_object: bool }

pub const BL_IDNAME: &str = "OBJECT_PT_select"; pub const BL_LABEL: &str = "Select";
pub const BL_SPACE_TYPE: &str = "PROPERTIES"; pub const BL_REGION_TYPE: &str = "WINDOW";
pub const BL_CONTEXT: &str = "object"; pub const BL_OPTIONS: &[&str] = &["DEFAULT_CLOSED"];
pub fn poll(context: &Context) -> bool { context.has_object }
pub fn draw_header() -> Vec<LayoutItem> { vec![LayoutItem::Label("My Select Panel")] }
pub fn draw(_context: &Context) -> Vec<LayoutItem> { vec![LayoutItem::Box(vec![
    LayoutItem::Label("Selection Tools"),
    LayoutItem::Operator { idname: "object.select_all", action: Some("TOGGLE") },
    LayoutItem::Row(vec![
        LayoutItem::Operator { idname: "object.select_all", action: Some("INVERT") },
        LayoutItem::Operator { idname: "object.select_random", action: None }])])] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn poll_and_draw() { assert!(poll(&Context { has_object: true }));
        assert!(!poll(&Context::default())); assert_eq!(draw_header().len(), 1); } }
