//! Hello World panel in Properties > Object.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Panel.0.py";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written-partial: bpy Panel registration and layout rendering (poll/draw layout trees over stand-ins)";
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem { Label(&'static str), Operator { idname: &'static str, action: Option<&'static str> },
    Box(Vec<LayoutItem>), Row(Vec<LayoutItem>), TemplateList { list_type: &'static str, list_id: &'static str,
    data_prop: &'static str, active_prop: &'static str, kind: Option<&'static str> }, Prop(&'static str) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context { pub has_object: bool }

pub const BL_IDNAME: &str = "OBJECT_PT_hello_world"; pub const BL_LABEL: &str = "Hello World";
pub const BL_SPACE_TYPE: &str = "PROPERTIES"; pub const BL_REGION_TYPE: &str = "WINDOW";
pub const BL_CONTEXT: &str = "object";
pub fn draw(_context: &Context) -> Vec<LayoutItem> { vec![LayoutItem::Label("Hello World")] }
pub fn registration_steps() -> Vec<&'static str> { vec!["register_class(HelloWorldPanel)"] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn draws_label() { assert_eq!(draw(&Context::default()), vec![LayoutItem::Label("Hello World")]); } }
