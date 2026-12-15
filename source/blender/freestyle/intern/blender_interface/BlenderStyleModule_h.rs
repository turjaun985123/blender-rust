//! BlenderStyleModule.h: buffered / Text-backed style modules over stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/blender_interface/BlenderStyleModule.h";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written";
pub const MEM_TAGS: &[&str] = &["Freestyle:BufferedStyleModule", "Freestyle:BlenderStyleModule"];
/// Which source `interpret()` dispatches to upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpretKind { String, Text }
/// StyleModule stand-in shared by both subclasses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleModule { pub file_name: String, pub has_interpreter: bool, pub is_python: bool }
impl StyleModule {
    pub fn new(file_name: &str) -> Self { Self { file_name: file_name.into(), has_interpreter: true, is_python: true } }
    /// Upstream asserts the interpreter is a PythonInterpreter before dispatch.
    pub fn check_interpreter(&self) -> Result<(), String> {
        if self.has_interpreter && self.is_python { Ok(()) } else { Err("interpreter is not Python".into()) } }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BufferedStyleModule { pub base: StyleModule, pub buffer: String }
impl BufferedStyleModule {
    pub fn new(buffer: &str, file_name: &str) -> Self {
        Self { base: StyleModule::new(file_name), buffer: buffer.into() } }
    pub fn interpret(&self) -> Result<(InterpretKind, &str, &str), String> {
        self.base.check_interpreter()?;
        Ok((InterpretKind::String, &self.buffer, &self.base.file_name)) }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlenderStyleModule { pub base: StyleModule, pub text_id: u64 }
impl BlenderStyleModule {
    pub fn new(text_id: u64, name: &str) -> Self { Self { base: StyleModule::new(name), text_id } }
    pub fn interpret(&self) -> Result<(InterpretKind, u64, &str), String> {
        self.base.check_interpreter()?;
        Ok((InterpretKind::Text, self.text_id, &self.base.file_name)) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() {
        let b = BufferedStyleModule::new("print(1)", "mod.py");
        assert_eq!(b.interpret().unwrap(), (InterpretKind::String, "print(1)", "mod.py"));
        let t = BlenderStyleModule::new(42, "style");
        assert_eq!(t.interpret().unwrap().0, InterpretKind::Text);
        let mut bad = BufferedStyleModule::new("", "x"); bad.base.is_python = false;
        assert!(bad.interpret().is_err()); } }
