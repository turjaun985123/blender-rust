//! File-selector operator: poll, invoke opens selector, execute writes the file.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Operator.3.py";
pub const ORIGINAL_LINES: u32 = 52;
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

pub const BL_IDNAME: &str = "export.some_data"; pub const BL_LABEL: &str = "Export Some Data";
pub const PROPERTIES: &[(&str, &str, &str)] = &[("filepath", "StringProperty", "FILE_PATH")];
pub const MENU: (&str, &str, &str) = ("TOPBAR_MT_file_export", "Text Export Operator", "INVOKE_DEFAULT");
#[derive(Clone, Debug, Default)] pub struct ExportSomeData { pub filepath: String }
impl ExportSomeData {
    pub fn poll(context: &Context) -> bool { context.object.is_some() }
    /// Content written to `filepath` on confirmation.
    pub fn file_content(&self, context: &Context) -> Option<String> {
        context.object.as_ref().map(|o| format!("Hello World {}", o.name)) }
    pub fn execute(&self, context: &Context) -> (OperatorResult, Option<(String, String)>) {
        (OperatorResult::Finished, self.file_content(context).map(|c| (self.filepath.clone(), c))) }
    /// `fileselect_add(self)` keeps the operator modal until confirmed.
    pub fn invoke(&self, _context: &Context) -> (OperatorResult, &'static str) {
        (OperatorResult::RunningModal, "window_manager.fileselect_add(self)") }
    pub fn menu_func() -> LayoutItem { menu_item(BL_IDNAME, MENU.1) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn poll_and_write() { let ctx = Context { object: Some(ObjectState {
            name: "Cube".into(), location: [0.0; 3] }) };
        assert!(ExportSomeData::poll(&ctx)); assert!(!ExportSomeData::poll(&Context::default()));
        let op = ExportSomeData { filepath: "/tmp/x.txt".into() };
        assert_eq!(op.execute(&ctx).1.unwrap().1, "Hello World Cube");
        assert_eq!(op.invoke(&ctx).0, OperatorResult::RunningModal); } }
