//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemHeadless.hh`.
//!
//! Headless system: no windowing, null windows, offscreen contexts
//! only (Vulkan anywhere; EGL OpenGL on Linux, trying 4.6 down to
//! 4.3). Capabilities are ALL minus the windowing-related flags.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemHeadless.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 235;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: offscreen EGL/Vulkan context creation is a recorded stand-in; capability mask and null-system behaviour converted";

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
    pub const ALL: u32 = CURSOR_WARP
        | WINDOW_POSITION
        | CLIPBOARD_PRIMARY
        | GPU_READ_FRONT_BUFFER
        | CLIPBOARD_IMAGE
        | DESKTOP_SAMPLE
        | INPUT_IME
        | TRACKPAD_PHYSICAL_DIRECTION
        | WINDOW_DECORATION_STYLES
        | KEYBOARD_HYPER_KEY
        | CURSOR_RGBA
        | CURSOR_GENERATOR
        | MULTI_MONITOR_PLACEMENT
        | WINDOW_PATH
        | WINDOW_DECORATION_SERVER_SIDE;
}

/// Drawing context kinds (build-dependent upstream; all named here).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawingContextType {
    #[default]
    None,
    OpenGl,
    D3d,
    Metal,
    Vulkan,
}

/// Build configuration for offscreen context support.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildConfig {
    pub vulkan_backend: bool,
    pub opengl_backend: bool,
    pub linux: bool,
    pub sdl: bool,
    pub win32: bool,
    pub apple: bool,
}

/// Recorded context/window actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadlessAction {
    CreateVulkanContext { width: u32, height: u32 },
    CreateEglContext { major: i32, minor: i32 },
    DeleteContext(u64),
    CreateNullWindow { title: String, width: u32, height: u32 },
}

/// Stand-in offscreen context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OffscreenContext {
    pub id: u64,
    pub kind: DrawingContextType,
}

/// Stand-in null window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NullWindow {
    pub title: String,
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub state: i32,
    pub context_type: DrawingContextType,
}

/// `GHOST_SystemHeadless` model.
#[derive(Clone, Debug, Default)]
pub struct SystemHeadless {
    pub build: BuildConfig,
    /// Which EGL minor versions initialise successfully (stand-in).
    pub egl_minor_works: Vec<i32>,
    pub vulkan_works: bool,
    next_context_id: u64,
    pub actions: Vec<HeadlessAction>,
}
impl SystemHeadless {
    pub fn new(build: BuildConfig) -> Self {
        Self { build, ..Self::default() }
    }

    pub fn process_events(&self, _wait_for_event: bool) -> bool {
        false
    }
    pub fn set_console_window_state(&self, _action: i32) -> bool {
        false
    }
    /// Modifier/button queries succeed with untouched (cleared) state.
    pub fn get_modifier_keys(&self) -> Success {
        Success::Success
    }
    pub fn get_buttons(&self) -> Success {
        Success::Success
    }

    /// ALL minus windowing functionality, in declaration order.
    pub fn capabilities(&self) -> u32 {
        use capability::*;
        ALL & !(WINDOW_POSITION
            | CURSOR_WARP
            | CLIPBOARD_PRIMARY
            | CLIPBOARD_IMAGE
            | DESKTOP_SAMPLE
            | INPUT_IME
            | WINDOW_DECORATION_STYLES
            | KEYBOARD_HYPER_KEY
            | CURSOR_RGBA
            | CURSOR_GENERATOR
            | MULTI_MONITOR_PLACEMENT
            | WINDOW_PATH)
    }

    pub fn clipboard(&self, _selection: bool) -> Option<String> {
        None
    }
    pub fn put_clipboard(&self, _buffer: &str, _selection: bool) {}
    /// Headless time is always zero upstream.
    pub fn milli_seconds(&self) -> u64 {
        0
    }
    pub fn num_displays(&self) -> u8 {
        1
    }
    pub fn cursor_position(&self) -> Result<(i32, i32), Success> {
        Err(Success::Failure)
    }
    pub fn set_cursor_position(&self, _x: i32, _y: i32) -> Success {
        Success::Failure
    }
    /// Display dimensions are left untouched upstream.
    pub fn main_display_dimensions(&self, _width: &mut u32, _height: &mut u32) {}
    pub fn all_display_dimensions(&self, _width: &mut u32, _height: &mut u32) {}

    /// `createOffscreenContext`: Vulkan 1x1, or EGL 4.6..4.3 on
    /// Linux OpenGL builds; anything else unsupported.
    pub fn create_offscreen_context(
        &mut self,
        context_type: DrawingContextType,
    ) -> Option<OffscreenContext> {
        match context_type {
            DrawingContextType::Vulkan if self.build.vulkan_backend => {
                self.actions.push(HeadlessAction::CreateVulkanContext { width: 1, height: 1 });
                if self.vulkan_works {
                    self.next_context_id += 1;
                    Some(OffscreenContext { id: self.next_context_id, kind: context_type })
                } else {
                    None
                }
            }
            DrawingContextType::OpenGl if self.build.opengl_backend && self.build.linux => {
                for minor in (3..=6).rev() {
                    self.actions
                        .push(HeadlessAction::CreateEglContext { major: 4, minor });
                    if self.egl_minor_works.contains(&minor) {
                        self.next_context_id += 1;
                        return Some(OffscreenContext {
                            id: self.next_context_id,
                            kind: context_type,
                        });
                    }
                }
                None
            }
            _ => None,
        }
    }

    pub fn dispose_context(&mut self, context: OffscreenContext) -> Success {
        self.actions.push(HeadlessAction::DeleteContext(context.id));
        Success::Success
    }

    /// `init`: forwards to base system init.
    pub fn init(&self, base_init: Success) -> Success {
        base_init
    }

    /// `createWindow`: always a null window.
    pub fn create_window(
        &mut self,
        title: &str,
        left: i32,
        top: i32,
        width: u32,
        height: u32,
        state: i32,
        context_type: DrawingContextType,
    ) -> NullWindow {
        self.actions.push(HeadlessAction::CreateNullWindow {
            title: title.to_string(),
            width,
            height,
        });
        NullWindow {
            title: title.to_string(),
            left,
            top,
            width,
            height,
            state,
            context_type,
        }
    }

    pub fn window_under_cursor(&self, _x: i32, _y: i32) -> Option<u64> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn headless_behaviour() {
        let build = BuildConfig {
            vulkan_backend: true,
            opengl_backend: true,
            linux: true,
            ..Default::default()
        };
        let mut sys = SystemHeadless::new(build);
        assert!(!sys.process_events(true));
        assert_eq!(sys.milli_seconds(), 0);
        assert_eq!(sys.num_displays(), 1);
        let caps = sys.capabilities();
        assert_eq!(caps & capability::CURSOR_WARP, 0);
        assert_ne!(caps & capability::GPU_READ_FRONT_BUFFER, 0);
        assert_ne!(caps & capability::TRACKPAD_PHYSICAL_DIRECTION, 0);
        assert_ne!(caps & capability::WINDOW_DECORATION_SERVER_SIDE, 0);
        sys.egl_minor_works = vec![4];
        let ctx = sys.create_offscreen_context(DrawingContextType::OpenGl);
        assert!(ctx.is_some());
        // Tried 4.6, 4.5, then 4.4 succeeded.
        assert_eq!(sys.actions.len(), 3);
        assert!(sys.create_offscreen_context(DrawingContextType::Metal).is_none());
        let window = sys.create_window("t", 0, 0, 800, 600, 0, DrawingContextType::Vulkan);
        assert_eq!(window.width, 800);
    }
}
