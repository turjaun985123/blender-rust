//! Search-enum operator: invoke_search_popup over FOO/BAR/BAZ items.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Operator.7.py";
pub const ORIGINAL_LINES: u32 = 45;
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

pub const BL_IDNAME: &str = "object.search_enum_operator"; pub const BL_LABEL: &str = "Search Enum Operator";
pub const BL_PROPERTY: &str = "my_search";
pub const ENUM_ITEMS: &[(&str, &str, &str)] = &[("FOO", "Foo", ""), ("BAR", "Bar", ""), ("BAZ", "Baz", "")];
pub const MENU: (&str, &str) = ("VIEW3D_MT_object", "Search Enum Operator");
#[derive(Clone, Debug)] pub struct SearchEnumOperator { pub my_search: &'static str }
impl Default for SearchEnumOperator { fn default() -> Self { Self { my_search: "FOO" } } }
impl SearchEnumOperator {
    pub fn set_search(&mut self, value: &'static str) -> bool {
        if ENUM_ITEMS.iter().any(|(id, _, _)| *id == value) { self.my_search = value; true } else { false } }
    pub fn execute(&self, _context: &Context) -> (OperatorResult, String) {
        (OperatorResult::Finished, format!("Selected:{}", self.my_search)) }
    pub fn invoke(&self, _context: &Context) -> (OperatorResult, &'static str) {
        (OperatorResult::RunningModal, "window_manager.invoke_search_popup(self)") }
    pub fn menu_func() -> LayoutItem { menu_item(BL_IDNAME, MENU.1) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn enum_selection() { let mut op = SearchEnumOperator::default();
        assert!(op.set_search("BAR")); assert!(!op.set_search("NOPE"));
        assert_eq!(op.execute(&Context::default()).1, "Selected:BAR"); } }
