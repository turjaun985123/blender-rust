//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_look.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_look.hh";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

pub trait Look {
    fn index(&self) -> i32;
    fn is_noop(&self) -> bool;
    fn name(&self) -> &str;
    fn ui_name(&self) -> &str;
    fn description(&self) -> &str;
    fn view(&self) -> &str;
    fn process_space(&self) -> &str;
}
#[derive(Clone, Debug, Default)]
pub struct LookInfo {
    pub index: i32, pub noop: bool, pub name: String, pub ui_name: String,
    pub description: String, pub view: String, pub process_space: String,
}
impl LookInfo {
    /// The synthetic no-op look named "None".
    pub fn none(index: i32) -> Self {
        Self { index, noop: true, name: "None".into(), ..Default::default() } }
    pub fn new(index: i32, name: &str) -> Self {
        Self { index, name: name.into(), ..Default::default() } }
}
impl Look for LookInfo {
    fn index(&self) -> i32 { self.index }
    fn is_noop(&self) -> bool { self.noop }
    fn name(&self) -> &str { &self.name }
    fn ui_name(&self) -> &str { if self.ui_name.is_empty() { &self.name } else { &self.ui_name } }
    fn description(&self) -> &str { &self.description }
    fn view(&self) -> &str { &self.view }
    fn process_space(&self) -> &str { &self.process_space }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn none_look() {
        let l = LookInfo::none(0);
        assert!(l.is_noop());
        assert_eq!(l.ui_name(), "None");
    }
}
