//! Custom draw operator: dialog with a hand-built layout (column, row, props).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Operator.5.py";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: bpy Operator registration, menu append and ops call (execute/invoke/modal logic over stand-ins)";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorResult { Finished, Cancelled, RunningModal }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjectState { pub name: String, pub location: [f64; 3] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Context { pub object: Option<ObjectState> }
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem { Label(String), Operator { idname: &'static str, text: &'static str }, Prop(&'static str), Row(Vec<LayoutItem>), Column(Vec<LayoutItem>) }
pub fn menu_item(idname: &'static str, text: &'static str) -> LayoutItem { LayoutItem::Operator { idname, text } }

pub const BL_IDNAME: &str = "object.custom_draw"; pub const BL_LABEL: &str = "Simple Modal Operator";
pub const PROPERTIES: &[(&str, &str, &str)] = &[("filepath", "StringProperty", "FILE_PATH"),
    ("my_float", "FloatProperty", "Float"), ("my_bool", "BoolProperty", "Toggle Option"),
    ("my_string", "StringProperty", "String Value")];
pub const MENU: (&str, &str) = ("VIEW3D_MT_object", "Custom Draw Operator");
#[derive(Clone, Debug, Default)] pub struct CustomDrawOperator {
    pub filepath: String, pub my_float: f64, pub my_bool: bool, pub my_string: String }
impl CustomDrawOperator {
    pub fn execute(&self, _context: &Context) -> (OperatorResult, String) {
        (OperatorResult::Finished, format!("Test {:?}", self)) }
    pub fn invoke(&self, _context: &Context) -> &'static str { "window_manager.invoke_props_dialog(self)" }
    /// The `draw()` layout tree: column(label, row(my_float, my_bool), my_string).
    pub fn draw(&self) -> LayoutItem { LayoutItem::Column(vec![
        LayoutItem::Label("Custom Interface!".into()),
        LayoutItem::Row(vec![LayoutItem::Prop("my_float"), LayoutItem::Prop("my_bool")]),
        LayoutItem::Prop("my_string")]) }
    pub fn menu_func() -> LayoutItem { menu_item(BL_IDNAME, MENU.1) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn layout_shape() { match CustomDrawOperator::default().draw() {
        LayoutItem::Column(items) => assert_eq!(items.len(), 3), _ => panic!("column expected") } } }
