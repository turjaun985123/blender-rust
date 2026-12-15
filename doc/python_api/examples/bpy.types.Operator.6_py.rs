//! Modal operator: mouse X drives object location, LMB confirms, RMB/ESC cancels.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Operator.6.py";
pub const ORIGINAL_LINES: u32 = 77;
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

pub const BL_IDNAME: &str = "object.modal_operator"; pub const BL_LABEL: &str = "Simple Modal Operator";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const MENU: (&str, &str) = ("VIEW3D_MT_object", "Modal Operator");
pub const LIFECYCLE_MESSAGES: (&str, &str) = ("Start", "End"); // __init__ / __del__
#[derive(Clone, Copy, Debug, Default)] pub struct ModalOperator { pub value: i64, pub init_loc_x: f64 }
#[derive(Clone, Copy, Debug)] pub struct Event { pub kind: &'static str, pub mouse_x: i64 }
impl ModalOperator {
    pub fn execute(&self, context: &mut Context) -> OperatorResult {
        if let Some(o) = &mut context.object { o.location[0] = self.value as f64 / 100.0; }
        OperatorResult::Finished }
    pub fn modal(&mut self, context: &mut Context, event: &Event) -> OperatorResult {
        match event.kind {
            "MOUSEMOVE" => { self.value = event.mouse_x; self.execute(context); OperatorResult::RunningModal }
            "LEFTMOUSE" => OperatorResult::Finished,
            "RIGHTMOUSE" | "ESC" => { if let Some(o) = &mut context.object {
                o.location[0] = self.init_loc_x; } OperatorResult::Cancelled }
            _ => OperatorResult::RunningModal } }
    pub fn invoke(&mut self, context: &mut Context, event: &Event) -> (OperatorResult, &'static str) {
        self.init_loc_x = context.object.as_ref().map(|o| o.location[0]).unwrap_or(0.0);
        self.value = event.mouse_x; self.execute(context);
        (OperatorResult::RunningModal, "window_manager.modal_handler_add(self)") }
    pub fn menu_func() -> LayoutItem { menu_item(BL_IDNAME, MENU.1) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn modal_flow() { let mut ctx = Context { object: Some(ObjectState {
            name: "Cube".into(), location: [2.0, 0.0, 0.0] }) };
        let mut op = ModalOperator::default();
        assert_eq!(op.invoke(&mut ctx, &Event { kind: "INVOKE", mouse_x: 50 }).0, OperatorResult::RunningModal);
        assert_eq!(ctx.object.as_ref().unwrap().location[0], 0.5);
        assert_eq!(op.modal(&mut ctx, &Event { kind: "ESC", mouse_x: 0 }), OperatorResult::Cancelled);
        assert_eq!(ctx.object.unwrap().location[0], 2.0); } }
