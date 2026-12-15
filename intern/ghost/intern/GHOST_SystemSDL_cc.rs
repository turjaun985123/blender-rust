//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemSDL.cc`.
//!
//! SDL3 system backend: init with GL attributes, window creation,
//! display queries, offscreen contexts (GL 4.6..4.3 / Vulkan),
//! modifier/button state, scancode and ASCII conversion, event
//! translation, dirty-window expose events, timer-aware event wait,
//! clipboard and capabilities. SDL calls are recorded actions over
//! stand-in windows/events; conversion logic is converted.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemSDL.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 879;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: SDL3 library calls are recorded stand-ins; key/ASCII conversion and event translation converted";

/// Mirrors `GHOST_TSuccess`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success {
    #[default]
    Failure = 0,
    Success = 1,
}

/// `GHOST_TKey` values used here (ASCII range, modifiers from 0x100,
/// then navigation/numpad/function/media blocks in declaration order).
pub mod key {
    pub const UNKNOWN: i32 = -1;
    pub const BACKSPACE: i32 = 0;
    pub const TAB: i32 = 1;
    pub const ENTER: i32 = 0x0D;
    pub const ESC: i32 = 0x1B;
    pub const SPACE: i32 = ' ' as i32;
    pub const QUOTE: i32 = 0x27;
    pub const COMMA: i32 = ',' as i32;
    pub const MINUS: i32 = '-' as i32;
    pub const PERIOD: i32 = '.' as i32;
    pub const SLASH: i32 = '/' as i32;
    pub const KEY_0: i32 = '0' as i32;
    pub const KEY_1: i32 = '1' as i32;
    pub const SEMICOLON: i32 = ';' as i32;
    pub const EQUAL: i32 = '=' as i32;
    pub const KEY_A: i32 = 'A' as i32;
    pub const LEFT_BRACKET: i32 = '[' as i32;
    pub const RIGHT_BRACKET: i32 = ']' as i32;
    pub const BACKSLASH: i32 = 0x5C;
    pub const ACCENT_GRAVE: i32 = '`' as i32;
    pub const LEFT_SHIFT: i32 = 0x100;
    pub const RIGHT_SHIFT: i32 = 0x101;
    pub const LEFT_CONTROL: i32 = 0x102;
    pub const RIGHT_CONTROL: i32 = 0x103;
    pub const LEFT_ALT: i32 = 0x104;
    pub const RIGHT_ALT: i32 = 0x105;
    pub const LEFT_OS: i32 = 0x106;
    pub const RIGHT_OS: i32 = 0x107;
    pub const GR_LESS: i32 = 0x10A;
    pub const APP: i32 = 0x10B;
    pub const CAPS_LOCK: i32 = 0x10C;
    pub const NUM_LOCK: i32 = 0x10D;
    pub const SCROLL_LOCK: i32 = 0x10E;
    pub const LEFT_ARROW: i32 = 0x10F;
    pub const RIGHT_ARROW: i32 = 0x110;
    pub const UP_ARROW: i32 = 0x111;
    pub const DOWN_ARROW: i32 = 0x112;
    pub const PRINT_SCREEN: i32 = 0x113;
    pub const PAUSE: i32 = 0x114;
    pub const INSERT: i32 = 0x115;
    pub const DELETE: i32 = 0x116;
    pub const HOME: i32 = 0x117;
    pub const END: i32 = 0x118;
    pub const UP_PAGE: i32 = 0x119;
    pub const DOWN_PAGE: i32 = 0x11A;
    pub const NUMPAD_0: i32 = 0x11B;
    pub const NUMPAD_PERIOD: i32 = 0x125;
    pub const NUMPAD_ENTER: i32 = 0x126;
    pub const NUMPAD_PLUS: i32 = 0x127;
    pub const NUMPAD_MINUS: i32 = 0x128;
    pub const NUMPAD_ASTERISK: i32 = 0x129;
    pub const NUMPAD_SLASH: i32 = 0x12A;
    pub const F1: i32 = 0x12B;
    pub const F13: i32 = 0x137;
    pub const MEDIA_PLAY: i32 = 0x143;
    pub const MEDIA_STOP: i32 = 0x144;
    pub const MEDIA_FIRST: i32 = 0x145;
    pub const MEDIA_LAST: i32 = 0x146;
}

/// SDL scancode stand-in (USB HID usage order for the ranged keys).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scancode {
    Letter(u8),
    Digit(u8),
    Function(u8),
    Backspace,
    Tab,
    Return,
    Escape,
    Space,
    Semicolon,
    Period,
    Comma,
    Apostrophe,
    Grave,
    Minus,
    Equals,
    Slash,
    Backslash,
    KpEquals,
    LeftBracket,
    RightBracket,
    Pause,
    LeftShift,
    RightShift,
    LeftCtrl,
    RightCtrl,
    LeftAlt,
    RightAlt,
    LeftGui,
    RightGui,
    Application,
    Insert,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,
    Left,
    Right,
    Up,
    Down,
    CapsLock,
    ScrollLock,
    NumLockClear,
    PrintScreen,
    KpDigit(u8),
    KpPeriod,
    KpEnter,
    KpPlus,
    KpMinus,
    KpMultiply,
    KpDivide,
    MediaPlay,
    MediaStop,
    MediaPreviousTrack,
    MediaNextTrack,
    NonUsBackslash,
    Unknown,
}

/// `convertSDLKey`: ranged letters/digits/F-keys, then the table.
/// Unknown scancodes print "Unknown" upstream and map to Unknown.
pub fn convert_sdl_key(scancode: Scancode) -> i32 {
    use key::*;
    match scancode {
        Scancode::Letter(c) if c.is_ascii_uppercase() => KEY_A + (c - b'A') as i32,
        Scancode::Digit(0) => KEY_0,
        Scancode::Digit(d @ 1..=9) => KEY_1 + (d - 1) as i32,
        Scancode::Function(f @ 1..=24) => F1 + (f - 1) as i32,
        Scancode::Backspace => BACKSPACE,
        Scancode::Tab => TAB,
        Scancode::Return => ENTER,
        Scancode::Escape => ESC,
        Scancode::Space => SPACE,
        Scancode::Semicolon => SEMICOLON,
        Scancode::Period => PERIOD,
        Scancode::Comma => COMMA,
        Scancode::Apostrophe => QUOTE,
        Scancode::Grave => ACCENT_GRAVE,
        Scancode::Minus => MINUS,
        Scancode::Equals | Scancode::KpEquals => EQUAL,
        Scancode::Slash => SLASH,
        Scancode::Backslash => BACKSLASH,
        Scancode::LeftBracket => LEFT_BRACKET,
        Scancode::RightBracket => RIGHT_BRACKET,
        Scancode::Pause => PAUSE,
        Scancode::LeftShift => LEFT_SHIFT,
        Scancode::RightShift => RIGHT_SHIFT,
        Scancode::LeftCtrl => LEFT_CONTROL,
        Scancode::RightCtrl => RIGHT_CONTROL,
        Scancode::LeftAlt => LEFT_ALT,
        Scancode::RightAlt => RIGHT_ALT,
        Scancode::LeftGui => LEFT_OS,
        Scancode::RightGui => RIGHT_OS,
        Scancode::Application => APP,
        Scancode::Insert => INSERT,
        Scancode::Delete => DELETE,
        Scancode::Home => HOME,
        Scancode::End => END,
        Scancode::PageUp => UP_PAGE,
        Scancode::PageDown => DOWN_PAGE,
        Scancode::Left => LEFT_ARROW,
        Scancode::Right => RIGHT_ARROW,
        Scancode::Up => UP_ARROW,
        Scancode::Down => DOWN_ARROW,
        Scancode::CapsLock => CAPS_LOCK,
        Scancode::ScrollLock => SCROLL_LOCK,
        Scancode::NumLockClear => NUM_LOCK,
        Scancode::PrintScreen => PRINT_SCREEN,
        Scancode::KpDigit(d @ 0..=9) => NUMPAD_0 + d as i32,
        Scancode::KpPeriod => NUMPAD_PERIOD,
        Scancode::KpEnter => NUMPAD_ENTER,
        Scancode::KpPlus => NUMPAD_PLUS,
        Scancode::KpMinus => NUMPAD_MINUS,
        Scancode::KpMultiply => NUMPAD_ASTERISK,
        Scancode::KpDivide => NUMPAD_SLASH,
        Scancode::MediaPlay => MEDIA_PLAY,
        Scancode::MediaStop => MEDIA_STOP,
        Scancode::MediaPreviousTrack => MEDIA_FIRST,
        Scancode::MediaNextTrack => MEDIA_LAST,
        // Multiple purposes; GHOST only uses it as GrLess.
        Scancode::NonUsBackslash => GR_LESS,
        _ => UNKNOWN,
    }
}

/// SDL keycode stand-in for ASCII conversion: ASCII value, or a
/// keypad keycode above 127.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keycode {
    Ascii(u8),
    KpDivide,
    KpMultiply,
    KpMinus,
    KpPlus,
    KpDigit(u8),
    KpPeriod,
    Other,
}

/// `convert_keyboard_event_to_ascii`: keypad symbols, plus weak US
/// shift mapping. Note the upstream range check `sym <= 'a' + 32`
/// also catches `{ | } ~` and DEL, shifting them into control range;
/// preserved.
pub fn convert_keyboard_event_to_ascii(keycode: Keycode, shift: bool) -> u8 {
    let mut sym: i32 = match keycode {
        Keycode::Ascii(c) => c as i32,
        Keycode::KpDivide => '/' as i32,
        Keycode::KpMultiply => '*' as i32,
        Keycode::KpMinus => '-' as i32,
        Keycode::KpPlus => '+' as i32,
        Keycode::KpDigit(d) => '0' as i32 + d as i32,
        Keycode::KpPeriod => '.' as i32,
        Keycode::Other => 0,
    };
    if matches!(keycode, Keycode::Ascii(_)) && shift {
        if (b'a' as i32..=b'a' as i32 + 32).contains(&sym) {
            sym -= 32;
        } else {
            sym = match sym as u8 {
                b'`' => '~' as i32,
                b'1' => '!' as i32,
                b'2' => '@' as i32,
                b'3' => '#' as i32,
                b'4' => '$' as i32,
                b'5' => '%' as i32,
                b'6' => '^' as i32,
                b'7' => '&' as i32,
                b'8' => '*' as i32,
                b'9' => '(' as i32,
                b'0' => ')' as i32,
                b'-' => '_' as i32,
                b'=' => '+' as i32,
                b'[' => '{' as i32,
                b']' => '}' as i32,
                b'\\' => '|' as i32,
                b';' => ':' as i32,
                b'\'' => '"' as i32,
                b',' => '<' as i32,
                b'.' => '>' as i32,
                b'/' => '?' as i32,
                other => other as i32,
            };
        }
    }
    sym as u8
}

/// SDL modifier state stand-in (`SDL_KMOD_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keymod {
    pub lshift: bool,
    pub rshift: bool,
    pub lctrl: bool,
    pub rctrl: bool,
    pub lalt: bool,
    pub ralt: bool,
    pub lgui: bool,
    pub rgui: bool,
}

/// Modifier-key state in `GHOST_TModifierKey` order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierKeys {
    pub bits: [bool; 10],
}
impl ModifierKeys {
    pub fn set(&mut self, mask: usize, down: bool) {
        self.bits[mask] = down;
    }
}

/// Stand-in SDL window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SdlWindow {
    pub id: u64,
    pub x: i32,
    pub y: i32,
    pub valid: bool,
    pub fullscreen: bool,
}

/// SDL event stand-in (timestamps in nanoseconds, as SDL3 reports).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SdlEvent {
    WindowExposed { window_id: u64, timestamp_ns: u64 },
    WindowResized { window_id: u64, timestamp_ns: u64 },
    WindowMoved { window_id: u64, timestamp_ns: u64 },
    WindowFocusGained { window_id: u64, timestamp_ns: u64 },
    WindowFocusLost { window_id: u64, timestamp_ns: u64 },
    WindowCloseRequested { window_id: u64, timestamp_ns: u64 },
    Quit { timestamp_ns: u64 },
    MouseMotion { window_id: u64, timestamp_ns: u64, x: f32, y: f32 },
    MouseButton { window_id: u64, timestamp_ns: u64, button: u8, down: bool },
    MouseWheel { window_id: u64, timestamp_ns: u64, x: f32, y: f32 },
    Key {
        window_id: u64,
        timestamp_ns: u64,
        scancode: Scancode,
        keycode: Keycode,
        down: bool,
        repeat: bool,
        shift: bool,
    },
    Other,
}

/// Translated GHOST event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GhostEvent {
    WindowUpdate { ms: u64, window: Option<u64> },
    WindowSize { ms: u64, window: Option<u64> },
    WindowMove { ms: u64, window: Option<u64> },
    WindowActivate { ms: u64, window: Option<u64> },
    WindowDeactivate { ms: u64, window: Option<u64> },
    WindowClose { ms: u64, window: Option<u64> },
    QuitRequest { ms: u64, window: Option<u64> },
    CursorMove { ms: u64, window: u64, x: i32, y: i32 },
    Button { ms: u64, window: u64, mask: i32, down: bool },
    Wheel { ms: u64, window: u64, horizontal: bool, delta: i32 },
    Key { ms: u64, window: u64, key: i32, down: bool, repeat: bool, ascii: u8 },
}

/// Recorded SDL actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SdlAction {
    InitVideo,
    GlSetAttribute(&'static str, i32),
    Quit,
    SetFullscreenMode(u64),
    ShowWindow(u64),
    SetFullscreen(u64, bool),
    CreateContext { major: i32, minor: i32 },
    CreateVulkanContext,
    DeleteContext,
    WarpMouse { window: u64, x: i32, y: i32 },
    WaitEventTimeout(i64),
    SetClipboard(String),
    SetPrimarySelection(String),
    ValidateWindow(u64),
}

/// `GHOST_kFireTimeNever`.
pub const FIRE_TIME_NEVER: u64 = 0xFFFF_FFFF;
/// SDL button numbers.
pub const SDL_BUTTON_LEFT: u8 = 1;
pub const SDL_BUTTON_MIDDLE: u8 = 2;
pub const SDL_BUTTON_RIGHT: u8 = 3;
pub const SDL_BUTTON_X1: u8 = 4;
pub const SDL_BUTTON_X2: u8 = 5;

/// `GHOST_SystemSDL` model.
#[derive(Clone, Debug, Default)]
pub struct SystemSdl {
    pub windows: Vec<SdlWindow>,
    pub active_window: Option<u64>,
    dirty_windows: Vec<u64>,
    pub events: Vec<GhostEvent>,
    pub actions: Vec<SdlAction>,
    pub clipboard: Option<String>,
    pub primary_selection: Option<String>,
    pub ticks_ms: u64,
}
impl SystemSdl {
    /// Constructor: `SDL_Init(SDL_INIT_VIDEO)` (throws on failure
    /// upstream) plus 8-bit RGBA double-buffered GL attributes.
    pub fn new(init_succeeds: bool) -> Result<Self, String> {
        if !init_succeeds {
            return Err("SDL_Init failed".to_string());
        }
        let mut sys = Self::default();
        sys.actions.push(SdlAction::InitVideo);
        for attr in [
            "SDL_GL_DOUBLEBUFFER",
            "SDL_GL_RED_SIZE",
            "SDL_GL_GREEN_SIZE",
            "SDL_GL_BLUE_SIZE",
            "SDL_GL_ALPHA_SIZE",
        ] {
            let value = if attr == "SDL_GL_DOUBLEBUFFER" { 1 } else { 8 };
            sys.actions.push(SdlAction::GlSetAttribute(attr, value));
        }
        Ok(sys)
    }

    pub fn shutdown(&mut self) {
        self.actions.push(SdlAction::Quit);
    }

    /// `createWindow`: fullscreen setup before validity check, then
    /// register + activate + size event; invalid windows deleted.
    pub fn create_window(&mut self, window: SdlWindow) -> Option<u64> {
        if window.fullscreen {
            self.actions.push(SdlAction::SetFullscreenMode(window.id));
            self.actions.push(SdlAction::ShowWindow(window.id));
            self.actions.push(SdlAction::SetFullscreen(window.id, true));
        }
        if window.valid {
            self.windows.push(window);
            self.active_window = Some(window.id);
            self.events.push(GhostEvent::WindowSize {
                ms: self.ticks_ms,
                window: Some(window.id),
            });
            Some(window.id)
        } else {
            None
        }
    }

    pub fn init(&self, base_init: Success) -> Success {
        base_init
    }

    /// All-display dims use the desktop mode, main-display the
    /// current mode; missing mode leaves outputs untouched.
    pub fn all_display_dimensions(
        &self,
        desktop_mode: Option<(u32, u32)>,
        width: &mut u32,
        height: &mut u32,
    ) {
        if let Some((w, h)) = desktop_mode {
            *width = w;
            *height = h;
        }
    }
    pub fn main_display_dimensions(
        &self,
        current_mode: Option<(u32, u32)>,
        width: &mut u32,
        height: &mut u32,
    ) {
        if let Some((w, h)) = current_mode {
            *width = w;
            *height = h;
        }
    }
    pub fn num_displays(&self, display_count: i32) -> u8 {
        display_count as u8
    }

    /// Offscreen context: GL tries 4.6 down to 4.3, Vulkan 1x1.
    pub fn create_offscreen_context(
        &mut self,
        context_type: &str,
        gl_minor_works: &[i32],
        vulkan_works: bool,
    ) -> bool {
        match context_type {
            "OpenGL" => {
                for minor in (3..=6).rev() {
                    self.actions.push(SdlAction::CreateContext { major: 4, minor });
                    if gl_minor_works.contains(&minor) {
                        return true;
                    }
                    self.actions.push(SdlAction::DeleteContext);
                }
                false
            }
            "Vulkan" => {
                self.actions.push(SdlAction::CreateVulkanContext);
                if !vulkan_works {
                    self.actions.push(SdlAction::DeleteContext);
                }
                vulkan_works
            }
            _ => false,
        }
    }
    pub fn dispose_context(&mut self) -> Success {
        self.actions.push(SdlAction::DeleteContext);
        Success::Success
    }

    /// `getModifierKeys` from SDL mod state (hyper never set).
    pub fn modifier_keys(&self, mods: Keymod) -> ModifierKeys {
        let mut keys = ModifierKeys::default();
        keys.set(0, mods.lshift);
        keys.set(1, mods.rshift);
        keys.set(2, mods.lalt);
        keys.set(3, mods.ralt);
        keys.set(4, mods.lctrl);
        keys.set(5, mods.rctrl);
        keys.set(6, mods.lgui);
        keys.set(7, mods.rgui);
        keys
    }

    fn find_window(&self, window_id: u64) -> Option<SdlWindow> {
        self.windows.iter().copied().find(|w| w.id == window_id)
    }

    /// Window lookup with GL-current-window fallback: GHOST always
    /// needs a window.
    fn window_from_id_fallback(&self, window_id: u64) -> Option<SdlWindow> {
        self.find_window(window_id)
            .or_else(|| self.active_window.and_then(|id| self.find_window(id)))
    }

    /// `processEvent`: translate one SDL event; activate/deactivate
    /// also update the window manager. Cursor-grab wrapping is
    /// disabled upstream (`#if 0`) and not modelled.
    pub fn process_event(&mut self, event: SdlEvent) {
        let ns_to_ms = |ns: u64| ns / 1_000_000;
        let ghost = match event {
            SdlEvent::WindowExposed { window_id, timestamp_ns } => Some(
                GhostEvent::WindowUpdate {
                    ms: ns_to_ms(timestamp_ns),
                    window: self.window_from_id_fallback(window_id).map(|w| w.id),
                },
            ),
            SdlEvent::WindowResized { window_id, timestamp_ns } => Some(
                GhostEvent::WindowSize {
                    ms: ns_to_ms(timestamp_ns),
                    window: self.window_from_id_fallback(window_id).map(|w| w.id),
                },
            ),
            SdlEvent::WindowMoved { window_id, timestamp_ns } => Some(
                GhostEvent::WindowMove {
                    ms: ns_to_ms(timestamp_ns),
                    window: self.window_from_id_fallback(window_id).map(|w| w.id),
                },
            ),
            SdlEvent::WindowFocusGained { window_id, timestamp_ns } => Some(
                GhostEvent::WindowActivate {
                    ms: ns_to_ms(timestamp_ns),
                    window: self.window_from_id_fallback(window_id).map(|w| w.id),
                },
            ),
            SdlEvent::WindowFocusLost { window_id, timestamp_ns } => Some(
                GhostEvent::WindowDeactivate {
                    ms: ns_to_ms(timestamp_ns),
                    window: self.window_from_id_fallback(window_id).map(|w| w.id),
                },
            ),
            SdlEvent::WindowCloseRequested { window_id, timestamp_ns } => Some(
                GhostEvent::WindowClose {
                    ms: ns_to_ms(timestamp_ns),
                    window: self.window_from_id_fallback(window_id).map(|w| w.id),
                },
            ),
            SdlEvent::Quit { timestamp_ns } => Some(GhostEvent::QuitRequest {
                ms: ns_to_ms(timestamp_ns),
                window: self.active_window,
            }),
            SdlEvent::MouseMotion { window_id, timestamp_ns, x, y } => {
                self.window_from_id_fallback(window_id).map(|window| {
                    GhostEvent::CursorMove {
                        ms: ns_to_ms(timestamp_ns),
                        window: window.id,
                        x: x as i32 + window.x,
                        y: y as i32 + window.y,
                    }
                })
            }
            SdlEvent::MouseButton { window_id, timestamp_ns, button, down } => {
                let mask = match button {
                    SDL_BUTTON_LEFT => 0,
                    SDL_BUTTON_MIDDLE => 1,
                    SDL_BUTTON_RIGHT => 2,
                    SDL_BUTTON_X1 => 3,
                    SDL_BUTTON_X2 => 4,
                    _ => return,
                };
                self.window_from_id_fallback(window_id).map(|window| GhostEvent::Button {
                    ms: ns_to_ms(timestamp_ns),
                    window: window.id,
                    mask,
                    down,
                })
            }
            SdlEvent::MouseWheel { window_id, timestamp_ns, x, y } => {
                // Horizontal wins when both are non-zero upstream.
                let (horizontal, delta) = if x != 0.0 {
                    (true, x as i32)
                } else if y != 0.0 {
                    (false, y as i32)
                } else {
                    return;
                };
                self.window_from_id_fallback(window_id).map(|window| GhostEvent::Wheel {
                    ms: ns_to_ms(timestamp_ns),
                    window: window.id,
                    horizontal,
                    delta,
                })
            }
            SdlEvent::Key {
                window_id,
                timestamp_ns,
                scancode,
                keycode,
                down,
                repeat,
                shift,
            } => self.window_from_id_fallback(window_id).map(|window| GhostEvent::Key {
                ms: ns_to_ms(timestamp_ns),
                window: window.id,
                key: convert_sdl_key(scancode),
                down,
                repeat,
                ascii: if down {
                    convert_keyboard_event_to_ascii(keycode, shift)
                } else {
                    0
                },
            }),
            SdlEvent::Other => None,
        };
        if let Some(ghost) = ghost {
            match ghost {
                GhostEvent::WindowActivate { window, .. } => {
                    self.active_window = window;
                }
                GhostEvent::WindowDeactivate { window, .. } => {
                    if self.active_window == window {
                        self.active_window = None;
                    }
                }
                _ => {}
            }
            self.events.push(ghost);
        }
    }

    /// Cursor position: mouse-focus window origin plus mouse state;
    /// failure without a focus window.
    pub fn cursor_position(
        &self,
        focus_window: Option<SdlWindow>,
        mouse: (f32, f32),
    ) -> Result<(i32, i32), Success> {
        let window = focus_window.ok_or(Success::Failure)?;
        Ok((mouse.0 as i32 + window.x, mouse.1 as i32 + window.y))
    }
    pub fn set_cursor_position(
        &mut self,
        focus_window: Option<SdlWindow>,
        x: i32,
        y: i32,
    ) -> Success {
        let Some(window) = focus_window else { return Success::Failure };
        self.actions.push(SdlAction::WarpMouse {
            window: window.id,
            x: x - window.x,
            y: y - window.y,
        });
        Success::Success
    }

    pub fn add_dirty_window(&mut self, window_id: u64) {
        debug_assert!(window_id != 0);
        self.dirty_windows.push(window_id);
    }

    /// `generateWindowExposeEvents`: update event + validate per
    /// dirty window, then clear the list.
    pub fn generate_window_expose_events(&mut self) -> bool {
        let mut any = false;
        for window_id in std::mem::take(&mut self.dirty_windows) {
            self.events.push(GhostEvent::WindowUpdate {
                ms: self.ticks_ms,
                window: Some(window_id),
            });
            self.actions.push(SdlAction::ValidateWindow(window_id));
            any = true;
        }
        any
    }

    /// `processEvents`: when waiting with nothing queued, sleep until
    /// the next timer (or forever); fire timers; drain SDL events;
    /// expose dirty windows; repeat while waiting and idle.
    pub fn process_events(
        &mut self,
        wait_for_event: bool,
        queued: &[SdlEvent],
        next_timer_fire: u64,
        timers_fired: bool,
    ) -> bool {
        let mut any_processed = false;
        if wait_for_event && self.dirty_windows.is_empty() && queued.is_empty() {
            if next_timer_fire == FIRE_TIME_NEVER {
                self.actions.push(SdlAction::WaitEventTimeout(-1));
            } else {
                let max_sleep = next_timer_fire as i64 - self.ticks_ms as i64;
                if max_sleep >= 0 {
                    self.actions.push(SdlAction::WaitEventTimeout(max_sleep));
                }
            }
        }
        if timers_fired {
            any_processed = true;
        }
        for event in queued {
            self.process_event(*event);
            any_processed = true;
        }
        if self.generate_window_expose_events() {
            any_processed = true;
        }
        any_processed
    }

    /// Mouse buttons from SDL state: left/middle/right only.
    pub fn buttons(&self, left: bool, middle: bool, right: bool) -> [bool; 3] {
        [left, middle, right]
    }

    pub fn capabilities(&self) -> u32 {
        // ALL minus clipboard-image, desktop-sample, IME, decoration
        // styles, multi-monitor placement, hyper, cursor RGBA,
        // cursor generator, window path.
        ((1u32 << 15) - 1)
            & !((1 << 4) | (1 << 5) | (1 << 6) | (1 << 8) | (1 << 12) | (1 << 9)
                | (1 << 10) | (1 << 11) | (1 << 13))
    }

    pub fn clipboard_text(&self, selection: bool) -> Option<String> {
        if selection {
            self.primary_selection.clone()
        } else {
            self.clipboard.clone()
        }
    }
    pub fn put_clipboard(&mut self, buffer: &str, selection: bool) {
        if selection {
            self.primary_selection = Some(buffer.to_string());
            self.actions.push(SdlAction::SetPrimarySelection(buffer.to_string()));
        } else {
            self.clipboard = Some(buffer.to_string());
            self.actions.push(SdlAction::SetClipboard(buffer.to_string()));
        }
    }

    pub fn milli_seconds(&self) -> u64 {
        self.ticks_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_conversion() {
        assert_eq!(convert_sdl_key(Scancode::Letter(b'A')), key::KEY_A);
        assert_eq!(convert_sdl_key(Scancode::Letter(b'Z')), key::KEY_A + 25);
        assert_eq!(convert_sdl_key(Scancode::Digit(0)), key::KEY_0);
        assert_eq!(convert_sdl_key(Scancode::Digit(1)), key::KEY_1);
        assert_eq!(convert_sdl_key(Scancode::Function(1)), key::F1);
        assert_eq!(convert_sdl_key(Scancode::Function(13)), key::F13);
        assert_eq!(convert_sdl_key(Scancode::KpDigit(0)), key::NUMPAD_0);
        assert_eq!(convert_sdl_key(Scancode::NonUsBackslash), key::GR_LESS);
        assert_eq!(convert_sdl_key(Scancode::Unknown), key::UNKNOWN);
    }
    #[test]
    fn ascii_conversion() {
        assert_eq!(convert_keyboard_event_to_ascii(Keycode::Ascii(b'a'), true), b'A');
        assert_eq!(convert_keyboard_event_to_ascii(Keycode::Ascii(b'1'), true), b'!');
        assert_eq!(convert_keyboard_event_to_ascii(Keycode::Ascii(b'a'), false), b'a');
        assert_eq!(convert_keyboard_event_to_ascii(Keycode::KpDigit(5), false), b'5');
        assert_eq!(convert_keyboard_event_to_ascii(Keycode::Other, false), 0);
    }
    #[test]
    fn event_translation() {
        let mut sys = SystemSdl::new(true).expect("init");
        let window = SdlWindow { id: 1, x: 100, y: 50, valid: true, fullscreen: false };
        assert_eq!(sys.create_window(window), Some(1));
        sys.process_event(SdlEvent::MouseMotion {
            window_id: 1,
            timestamp_ns: 2_000_000,
            x: 10.0,
            y: 5.0,
        });
        assert!(matches!(
            sys.events.last(),
            Some(GhostEvent::CursorMove { ms: 2, x: 110, y: 55, .. })
        ));
        sys.process_event(SdlEvent::MouseWheel {
            window_id: 1,
            timestamp_ns: 3_000_000,
            x: 1.0,
            y: 1.0,
        });
        assert!(matches!(
            sys.events.last(),
            Some(GhostEvent::Wheel { horizontal: true, .. })
        ));
        sys.add_dirty_window(1);
        assert!(sys.process_events(false, &[], FIRE_TIME_NEVER, false));
        assert_eq!(sys.capabilities() & (1 << 6), 0);
    }
}
