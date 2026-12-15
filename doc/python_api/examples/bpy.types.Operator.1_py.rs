//! Operator modifying Blender data with REGISTER+UNDO options.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Operator.1.py";
pub const ORIGINAL_LINES: u32 = 63;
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

pub const BL_IDNAME: &str = "object.data_edit"; pub const BL_LABEL: &str = "Data Editing Operator";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const MENU: (&str, &str) = ("VIEW3D_MT_view", "Blender Data Editing Operator");
#[derive(Clone, Copy, Debug, Default)] pub struct DataEditOperator;
impl DataEditOperator {
    /// Moves the active object +1 on X. Undo step is created by Blender on
    /// FINISHED because of the UNDO option; CANCELLED would create none.
    pub fn execute(&self, context: &mut Context) -> OperatorResult {
        if let Some(object) = &mut context.object { object.location[0] += 1.0; }
        OperatorResult::Finished }
    pub fn menu_func() -> LayoutItem { menu_item(BL_IDNAME, MENU.1) }
}
pub fn registration_steps() -> Vec<&'static str> { vec!["register_class(DataEditOperator)",
    "VIEW3D_MT_view.append(menu_func)", "ops.object.data_edit()"] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn moves_object() { let mut ctx = Context { object: Some(ObjectState::default()) };
        assert_eq!(DataEditOperator.execute(&mut ctx), OperatorResult::Finished);
        assert_eq!(ctx.object.unwrap().location[0], 1.0); assert!(BL_OPTIONS.contains(&"UNDO")); } }
