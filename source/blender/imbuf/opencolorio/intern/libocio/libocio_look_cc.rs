//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_look.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_look.cc";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

pub fn split_view_specific_look(look_name: &str) -> (bool, &str, &str) {
    match look_name.find(" - ") {
        Some(pos) => (true, &look_name[..pos], &look_name[pos + 3..]),
        None => (false, "", look_name),
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LibOcioLook {
    pub index: i32, pub noop: bool, pub name: Option<String>,
    pub view: String, pub ui_name: String,
}
impl LibOcioLook {
    pub fn new(index: i32, ocio_look_name: Option<&str>) -> Self {
        let mut view = String::new();
        let mut ui_name = String::new();
        if let Some(name) = ocio_look_name {
            let (matched, v, ui) = split_view_specific_look(name);
            if matched {
                view = v.to_string();
                ui_name = ui.to_string();
            }
        }
        Self { index, noop: ocio_look_name.is_none(),
               name: ocio_look_name.map(|n| n.to_string()), view, ui_name }
    }
    pub fn name(&self) -> &str { self.name.as_deref().unwrap_or("None") }
    pub fn ui_name(&self) -> &str {
        if self.ui_name.is_empty() { self.name() } else { &self.ui_name } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn view_specific() {
        let look = LibOcioLook::new(1, Some("AgX - Punchy"));
        assert!(!look.noop);
        assert_eq!(look.view, "AgX");
        assert_eq!(look.ui_name(), "Punchy");
        let none = LibOcioLook::new(0, None);
        assert!(none.noop);
        assert_eq!(none.name(), "None");
    }
}
