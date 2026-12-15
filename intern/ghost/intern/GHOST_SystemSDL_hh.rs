//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemSDL.hh`.
//!
//! SDL3 system declaration: event processing, dirty-window expose
//! generation, clipboard/cursor/display queries over SDL stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemSDL.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 85;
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

/// SDL capabilities: ALL minus image clipboard, desktop sampling, IME,
/// decoration styles, multi-monitor placement, hyper key, RGBA and
/// generated cursors, and window path (see `.cc` twin).
pub fn sdl_capabilities() -> u32 {
    use capability::*;
    ALL & !(CLIPBOARD_IMAGE
        | DESKTOP_SAMPLE
        | INPUT_IME
        | WINDOW_DECORATION_STYLES
        | MULTI_MONITOR_PLACEMENT
        | KEYBOARD_HYPER_KEY
        | CURSOR_RGBA
        | CURSOR_GENERATOR
        | WINDOW_PATH)
}

/// Stand-in SDL window identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SdlWindow(pub u64);

/// `GHOST_SystemSDL` declaration state: the dirty-window list awaiting
/// expose events. Window creation is private upstream (system-only).
#[derive(Clone, Debug, Default)]
pub struct SystemSdl {
    pub windows: Vec<SdlWindow>,
    dirty_windows: Vec<SdlWindow>,
    pub active_window: Option<SdlWindow>,
}
impl SystemSdl {
    pub fn new() -> Self {
        Self::default()
    }
    /// Console window state is unsupported.
    pub fn set_console_window_state(&self, _action: i32) -> bool {
        false
    }
    pub fn capabilities(&self) -> u32 {
        sdl_capabilities()
    }
    /// `addDirtyWindow`: asserts non-null upstream.
    pub fn add_dirty_window(&mut self, window: SdlWindow) {
        debug_assert!(window.0 != 0);
        self.dirty_windows.push(window);
    }
    pub fn dirty_windows(&self) -> &[SdlWindow] {
        &self.dirty_windows
    }
    pub fn clear_dirty_windows(&mut self) -> Vec<SdlWindow> {
        std::mem::take(&mut self.dirty_windows)
    }
    /// `findGhostWindow`: linear scan of the window manager list;
    /// null SDL window finds nothing.
    pub fn find_ghost_window(&self, sdl_window: Option<SdlWindow>) -> Option<SdlWindow> {
        let target = sdl_window?;
        self.windows.iter().copied().find(|w| *w == target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sdl_declaration() {
        let mut sys = SystemSdl::new();
        assert!(!sys.set_console_window_state(0));
        assert_eq!(sys.capabilities() & capability::INPUT_IME, 0);
        assert_ne!(sys.capabilities() & capability::CURSOR_WARP, 0);
        sys.windows = vec![SdlWindow(1), SdlWindow(2)];
        assert_eq!(sys.find_ghost_window(Some(SdlWindow(2))), Some(SdlWindow(2)));
        assert_eq!(sys.find_ghost_window(None), None);
        sys.add_dirty_window(SdlWindow(1));
        assert_eq!(sys.clear_dirty_windows().len(), 1);
        assert!(sys.dirty_windows().is_empty());
    }
}
