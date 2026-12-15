//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_GestureHandlerCocoa.hh`.
//!
//! Cocoa gesture-handler interface: init binds system, window and view stand-ins.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_GestureHandlerCocoa.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GestureHandlerCocoa { pub system: u64, pub window: u64, pub view: u64, pub is_gesture_recognizer_delegate: bool }
impl GestureHandlerCocoa {
    pub fn init_with_system_cocoa(system: u64, window: u64, view: u64) -> Self {
        Self { system, window, view, is_gesture_recognizer_delegate: true }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binds() {
        let g = GestureHandlerCocoa::init_with_system_cocoa(1, 2, 3);
        assert_eq!((g.system, g.window, g.view), (1, 2, 3));
        assert!(g.is_gesture_recognizer_delegate);
    }
}
