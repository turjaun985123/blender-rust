//! Maximize-area and stacked temporary-fullscreen screen stack.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_fullscreen.py";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str = "written-partial: window manager replaced by screen-stack model";
#[derive(Clone, Debug, PartialEq)]
pub struct Screen { pub areas: Vec<String> }
#[derive(Clone, Debug)]
pub struct Window { pub stack: Vec<Screen>, pub filebrowser_display_type: &'static str,
    pub render_display_type: &'static str }
impl Window {
    pub fn new() -> Self { Self{stack:vec![Screen{areas:vec!["VIEW_3D".into(),"PROPERTIES".into(),
        "OUTLINER".into()]}],filebrowser_display_type:"SCREEN",render_display_type:"SCREEN"} }
    pub fn areas(&self) -> &[String] { &self.stack.last().unwrap().areas }
    pub fn toggle_maximize(&mut self) {
        if self.stack.len() > 1 && self.areas().len()==1 { self.stack.pop(); }
        else { let first = self.areas()[0].clone(); self.stack.push(Screen{areas:vec![first]}); }
    }
    pub fn open_temporary(&mut self, area_type: &str) {
        self.stack.push(Screen{areas:vec![area_type.into()]});
    }
    /// Escape leaves a temporary screen; on a maximized normal area it is a no-op.
    pub fn escape(&mut self, temporary: bool) { if temporary && self.stack.len()>1 { self.stack.pop(); } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wm_toggle_fullscreen() {
        let mut w = Window::new();
        assert_ne!(w.areas().len(), 1, "Expected a window with more than one area");
        w.toggle_maximize(); assert_eq!(w.areas().len(), 1);
        w.toggle_maximize(); assert_ne!(w.areas().len(), 1);
    }
    #[test] fn wm_toggle_stacked_fullscreen_file_browser() {
        let mut w = Window::new();
        assert_ne!(w.areas().len(), 1);
        w.open_temporary("FILE_BROWSER"); // CTRL+O
        assert_eq!(w.areas(), ["FILE_BROWSER"]);
        w.escape(true);
        assert_ne!(w.areas().len(), 1); assert_ne!(w.areas()[0], "FILE_BROWSER");
        w.toggle_maximize();
        assert_eq!(w.areas().len(), 1); assert_ne!(w.areas()[0], "FILE_BROWSER");
        w.open_temporary("FILE_BROWSER");
        assert_eq!(w.areas(), ["FILE_BROWSER"]);
        w.escape(true); // back to previous fullscreen
        assert_eq!(w.areas().len(), 1); assert_ne!(w.areas()[0], "FILE_BROWSER");
        let restored = w.areas()[0].clone();
        w.escape(false); // second Escape: no change
        assert_eq!(w.areas().len(), 1); assert_eq!(w.areas()[0], restored);
        w.toggle_maximize(); assert_ne!(w.areas().len(), 1);
    }
    #[test] fn wm_toggle_stacked_fullscreens() {
        let mut w = Window::new();
        let initial = w.areas()[0].clone();
        w.open_temporary("IMAGE_EDITOR"); // F11, ALT+N, RET, RET
        assert_eq!(w.areas(), ["IMAGE_EDITOR"]);
        w.open_temporary("FILE_BROWSER"); // ALT+S
        assert_eq!(w.areas(), ["FILE_BROWSER"]);
        w.escape(true); assert_eq!(w.areas(), ["IMAGE_EDITOR"]);
        w.escape(true); assert_ne!(w.areas().len(), 1); assert_eq!(w.areas()[0], initial);
        assert_ne!(w.areas()[0], "IMAGE_EDITOR");
        w.open_temporary("FILE_BROWSER"); // CTRL+O
        w.open_temporary("IMAGE_EDITOR"); // F11
        assert_eq!(w.areas(), ["IMAGE_EDITOR"]);
        w.escape(true); assert_eq!(w.areas(), ["FILE_BROWSER"]);
        w.escape(true); assert_ne!(w.areas().len(), 1); assert_eq!(w.areas()[0], initial);
    }
    #[test] fn wm_toggle_temporary_fullscreen_stacked_on_same_type() {
        let mut w = Window::new();
        w.stack[0].areas[0] = "FILE_BROWSER".into();
        assert_ne!(w.areas().len(), 1);
        w.open_temporary("FILE_BROWSER");
        assert_eq!(w.areas(), ["FILE_BROWSER"]);
        w.escape(true);
        assert_ne!(w.areas().len(), 1); assert_eq!(w.areas()[0], "FILE_BROWSER");
    }
}
