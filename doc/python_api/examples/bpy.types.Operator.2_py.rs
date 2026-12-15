//! Invoke function example: mouse position captured in invoke, reported in execute.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Operator.2.py";
pub const ORIGINAL_LINES: u32 = 68;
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

pub const BL_IDNAME: &str = "wm.mouse_position"; pub const BL_LABEL: &str = "Invoke Mouse Operator";
pub const TOOLTIP: &str = "This operator shows the mouse location";
pub const PROPERTIES: &[(&str, &str)] = &[("x", "IntProperty"), ("y", "IntProperty")];
pub const MENU: (&str, &str) = ("VIEW3D_MT_view", "Simple Mouse Operator");
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub struct SimpleMouseOperator { pub x: i64, pub y: i64 }
#[derive(Clone, Copy, Debug, Default)] pub struct Event { pub mouse_x: i64, pub mouse_y: i64 }
impl SimpleMouseOperator {
    pub fn execute(&self, _context: &Context) -> (OperatorResult, String) {
        (OperatorResult::Finished, format!("Mouse coords are {} {}", self.x, self.y)) }
    pub fn invoke(&mut self, context: &Context, event: &Event) -> (OperatorResult, String) {
        self.x = event.mouse_x; self.y = event.mouse_y; self.execute(context) }
    pub fn menu_func() -> LayoutItem { menu_item(BL_IDNAME, MENU.1) }
}
/// The two test calls: INVOKE_DEFAULT (mouse) then EXEC_DEFAULT x=20, y=66.
pub fn test_calls() -> Vec<(&'static str, Option<(i64, i64)>)> {
    vec![("INVOKE_DEFAULT", None), ("EXEC_DEFAULT", Some((20, 66)))] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn invoke_then_execute() { let mut op = SimpleMouseOperator::default();
        let (r, msg) = op.invoke(&Context::default(), &Event { mouse_x: 20, mouse_y: 66 });
        assert_eq!(r, OperatorResult::Finished); assert_eq!(msg, "Mouse coords are 20 66"); } }
