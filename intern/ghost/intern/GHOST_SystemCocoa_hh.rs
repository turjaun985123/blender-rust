//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemCocoa.hh`.
//!
//! macOS system declaration: displays, windows, offscreen contexts,
//! cursor, modifiers/buttons, clipboard (text + image), and the
//! Cocoa event handlers (window/dragging/tablet/mouse/key) plus
//! quit/open-document/message-box entry points. Apple-only upstream.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemCocoa.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 367;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Mirrors `GHOST_TSuccess`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success {
    #[default]
    Failure = 0,
    Success = 1,
}

/// Capability bits (`GHOST_TCapabilityFlag`), declaration order.
pub mod capability {
    pub const CURSOR_WARP: u32 = 1 << 0;
    pub const WINDOW_POSITION: u32 = 1 << 1;
    pub const CLIPBOARD_PRIMARY: u32 = 1 << 2;
    pub const GPU_READ_FRONT_BUFFER: u32 = 1 << 3;
    pub const CLIPBOARD_IMAGE: u32 = 1 << 4;
    pub const DESKTOP_SAMPLE: u32 = 1 << 5;
    pub const INPUT_IME: u32 = 1 << 6;
    pub const TRACKPAD_PHYSICAL_DIRECTION: u32 = 1 << 7;
    pub const WINDOW_DECORATION_STYLES: u32 = 1 << 8;
    pub const KEYBOARD_HYPER_KEY: u32 = 1 << 9;
    pub const CURSOR_RGBA: u32 = 1 << 10;
    pub const CURSOR_GENERATOR: u32 = 1 << 11;
    pub const MULTI_MONITOR_PLACEMENT: u32 = 1 << 12;
    pub const WINDOW_PATH: u32 = 1 << 13;
    pub const WINDOW_DECORATION_SERVER_SIDE: u32 = 1 << 14;
    pub const ALL: u32 = (1 << 15) - 1;
}

/// Cocoa capabilities: ALL minus primary clipboard, hyper key, and
/// dynamic cursor generation.
pub fn cocoa_capabilities() -> u32 {
    capability::ALL
        & !(capability::CLIPBOARD_PRIMARY
            | capability::KEYBOARD_HYPER_KEY
            | capability::CURSOR_GENERATOR)
}

/// `NSEventModifierFlags` bits used by the handlers.
pub mod modifier_flag {
    pub const SHIFT: u32 = 1 << 17;
    pub const CONTROL: u32 = 1 << 18;
    pub const OPTION: u32 = 1 << 19;
    pub const COMMAND: u32 = 1 << 20;
}

/// Drawing context kinds relevant on macOS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawingContextType {
    #[default]
    None,
    Metal,
    Vulkan,
    OpenGl,
}

/// Message-box dialog options (`GHOST_DialogOptions`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DialogOptions(pub u32);
impl DialogOptions {
    pub const ERROR: u32 = 1;
    pub const WARNING: u32 = 2;
    pub fn is_error(self) -> bool {
        self.0 & Self::ERROR != 0
    }
    pub fn is_warning(self) -> bool {
        self.0 & Self::WARNING != 0
    }
}

/// Stand-in Cocoa window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CocoaWindow {
    pub id: u64,
    pub is_dialog: bool,
    pub valid: bool,
}

/// `GHOST_SystemCocoa` declaration state. The default constructor is
/// background mode upstream.
#[derive(Clone, Debug)]
pub struct SystemCocoa {
    pub background_mode: bool,
    pub windows: Vec<CocoaWindow>,
    pub active_window: Option<u64>,
    /// Event processed directly by Cocoa/NDOF outside the loop.
    pub outside_loop_event_processed: bool,
    /// Raised window not yet known; delay become-active handling.
    pub need_delayed_become_active: bool,
    pub modifier_mask: u32,
    pub ignore_window_sized_messages: bool,
    pub ignore_momentum_scroll: bool,
    pub multi_touch_scroll: bool,
    /// Time of last cursor warp, against stale mouse events.
    pub last_warp_timestamp: f64,
    pub native_pixel: bool,
    pub multitouch_gestures: bool,
    pub window_focus: bool,
}
impl Default for SystemCocoa {
    fn default() -> Self {
        Self::new(true)
    }
}
impl SystemCocoa {
    pub fn new(background: bool) -> Self {
        Self {
            background_mode: background,
            windows: Vec::new(),
            active_window: None,
            outside_loop_event_processed: false,
            need_delayed_become_active: false,
            modifier_mask: 0,
            ignore_window_sized_messages: false,
            ignore_momentum_scroll: false,
            multi_touch_scroll: false,
            last_warp_timestamp: 0.0,
            native_pixel: false,
            multitouch_gestures: false,
            window_focus: true,
        }
    }
    pub fn capabilities(&self) -> u32 {
        cocoa_capabilities()
    }
    /// Console window state unsupported on Cocoa.
    pub fn set_console_window_state(&self, _action: i32) -> bool {
        false
    }
    pub fn has_dialog_window(&self) -> bool {
        self.windows.iter().any(|w| w.is_dialog)
    }
    pub fn notify_external_event_processed(&mut self) {
        self.outside_loop_event_processed = true;
    }
    pub fn valid_window(&self, window_id: u64) -> bool {
        self.windows.iter().any(|w| w.id == window_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cocoa_declaration() {
        let mut sys = SystemCocoa::default();
        assert!(sys.background_mode);
        assert_eq!(sys.capabilities() & capability::CLIPBOARD_PRIMARY, 0);
        assert_ne!(sys.capabilities() & capability::CLIPBOARD_IMAGE, 0);
        assert!(!sys.set_console_window_state(0));
        sys.windows.push(CocoaWindow { id: 1, is_dialog: true, valid: true });
        assert!(sys.has_dialog_window());
        assert!(sys.valid_window(1));
        sys.notify_external_event_processed();
        assert!(sys.outside_loop_event_processed);
    }
}
