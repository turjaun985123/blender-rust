//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_look.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_look.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial: OCIO look handle replaced by plain data";

#[derive(Clone, Debug, Default)]
pub struct LibOcioLook {
    pub index: i32, pub noop: bool,
    pub name: Option<String>, pub description: String,
    pub view: String, pub ui_name: String, pub process_space: String,
}
impl LibOcioLook {
    pub fn name(&self) -> &str { self.name.as_deref().unwrap_or("None") }
    pub fn ui_name(&self) -> &str {
        if self.ui_name.is_empty() { self.name() } else { &self.ui_name } }
    pub fn description(&self) -> &str {
        if self.name.is_some() { &self.description } else { "" } }
    pub fn process_space(&self) -> &str {
        if self.name.is_some() { &self.process_space } else { "" } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn none_look() {
        let look = LibOcioLook::default();
        assert_eq!(look.name(), "None");
        assert_eq!(look.description(), "");
    }
}
