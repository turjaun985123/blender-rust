//! popup_menu example: greeting popup with a Hello World label.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.WindowManager.popup_menu.0.py";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written-partial: bpy window-manager popup_menu call (draw callback layout written)";
pub const TITLE: &str = "Greeting"; pub const ICON: &str = "STATUS_INFO";
pub fn draw() -> Vec<(&'static str, &'static str)> { vec![("label", "Hello World")] }
pub fn popup_call() -> (&'static str, &'static str, &'static str) {
    ("window_manager.popup_menu(draw)", TITLE, ICON) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn popup() { assert_eq!(draw(), vec![("label", "Hello World")]);
        assert_eq!(popup_call().1, "Greeting"); } }
