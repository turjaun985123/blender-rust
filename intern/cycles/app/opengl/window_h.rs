//! SDL/OpenGL window callbacks for the standalone GUI.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/opengl/window.h";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

pub type WindowInitFunc = fn();
pub type WindowExitFunc = fn();
pub type WindowResizeFunc = fn(i32, i32);
pub type WindowDisplayFunc = fn();
pub type WindowKeyboardFunc = fn(u8);
/// (dx, dy, button) where button 0 = left, 2 = right.
pub type WindowMotionFunc = fn(i32, i32, i32);

#[derive(Clone, Copy, Default)]
pub struct WindowCallbacks {
    pub init: Option<WindowInitFunc>,
    pub exit: Option<WindowExitFunc>,
    pub resize: Option<WindowResizeFunc>,
    pub display: Option<WindowDisplayFunc>,
    pub keyboard: Option<WindowKeyboardFunc>,
    pub motion: Option<WindowMotionFunc>,
}

/// Window operations implemented in `window_cpp` over an SDL stand-in.
pub trait Window {
    fn window_main_loop(&mut self, title: &str, width: i32, height: i32,
                        callbacks: WindowCallbacks);
    fn window_display_info(&mut self, info: &str);
    fn window_display_help(&mut self);
    fn window_redraw(&mut self);
    fn window_opengl_context_enable(&mut self) -> bool;
    fn window_opengl_context_disable(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn callbacks_default_empty() {
        let callbacks = WindowCallbacks::default();
        assert!(callbacks.init.is_none() && callbacks.motion.is_none());
    }
}
