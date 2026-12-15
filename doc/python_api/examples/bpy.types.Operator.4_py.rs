//! Dialog operator: invoke_props_dialog collects float/bool/string properties.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Operator.4.py";
pub const ORIGINAL_LINES: u32 = 40;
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

pub const BL_IDNAME: &str = "object.dialog_operator"; pub const BL_LABEL: &str = "Simple Dialog Operator";
pub const PROPERTIES: &[(&str, &str, &str)] = &[("my_float", "FloatProperty", "Some Floating Point"),
    ("my_bool", "BoolProperty", "Toggle Option"), ("my_string", "StringProperty", "String Value")];
pub const MENU: (&str, &str) = ("VIEW3D_MT_object", "Dialog Operator");
#[derive(Clone, Debug, Default)] pub struct DialogOperator {
    pub my_float: f64, pub my_bool: bool, pub my_string: String }
impl DialogOperator {
    pub fn execute(&self, _context: &Context) -> (OperatorResult, String) {
        (OperatorResult::Finished, format!("Popup Values: {:.6}, {}, '{}'",
            self.my_float, self.my_bool as i64, self.my_string)) }
    pub fn invoke(&self, _context: &Context) -> &'static str { "window_manager.invoke_props_dialog(self)" }
    pub fn menu_func() -> LayoutItem { menu_item(BL_IDNAME, MENU.1) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn reports_values() { let op = DialogOperator { my_float: 1.5, my_bool: true, my_string: "hi".into() };
        assert_eq!(op.execute(&Context::default()).1, "Popup Values: 1.500000, 1, 'hi'"); } }
