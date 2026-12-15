//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemCocoa.mm`.
//!
//! macOS system backend: app delegate, menu/init, displays, window
//! and offscreen-context creation, cursor warp/sampling, event loop
//! routing, window/dragging/tablet/mouse/key handlers, clipboard
//! text/image, and message box. AppKit/CoreGraphics calls are
//! recorded actions over stand-in events/windows; translation logic,
//! constants and upstream quirks (noted inline) are converted.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemCocoa.mm";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2240;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: AppKit/Carbon/CoreGraphics calls and NSImage/ImBuf conversion are recorded stand-ins; key/mouse/tablet/scroll/clipboard translation logic converted";

/// Mirrors `GHOST_TSuccess`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success {
    #[default]
    Failure = 0,
    Success = 1,
}
impl Success {
    pub fn is_success(self) -> bool {
        self == Success::Success
    }
}

/// `GHOST_TButton` masks (None = -1, then left/middle/right/4..7).
pub mod button_mask {
    pub const LEFT: i32 = 0;
    pub const MIDDLE: i32 = 1;
    pub const RIGHT: i32 = 2;
    pub const BUTTON4: i32 = 3;
    pub const BUTTON5: i32 = 4;
    pub const BUTTON6: i32 = 5;
    pub const BUTTON7: i32 = 6;
}

/// `convertButton`: Cocoa button number to GHOST mask; note right and
/// middle swap, unknown numbers fall back to left.
pub fn convert_button(button: i32) -> i32 {
    match button {
        0 => button_mask::LEFT,
        1 => button_mask::RIGHT,
        2 => button_mask::MIDDLE,
        3 => button_mask::BUTTON4,
        4 => button_mask::BUTTON5,
        5 => button_mask::BUTTON6,
        6 => button_mask::BUTTON7,
        _ => button_mask::LEFT,
    }
}

/// Raw key identity (`kVK_*` classes that upstream maps physically;
/// letters/punctuation go through the received character instead so
/// international layouts work).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawKey {
    Digit(u8),
    KeypadDigit(u8),
    KeypadDecimal,
    KeypadEnter,
    KeypadPlus,
    KeypadMinus,
    KeypadMultiply,
    KeypadDivide,
    KeypadClear,
    Function(u8),
    UpArrow,
    DownArrow,
    LeftArrow,
    RightArrow,
    Return,
    Delete,
    ForwardDelete,
    Escape,
    Tab,
    Space,
    Home,
    End,
    PageUp,
    PageDown,
    VolumeUp,
    VolumeDown,
    Mute,
    Other,
}

/// `GHOST_TKey` values used here.
pub mod key {
    pub const UNKNOWN: i32 = -1;
    pub const TAB: i32 = 1;
    pub const ENTER: i32 = 0x0D;
    pub const ESC: i32 = 0x1B;
    pub const SPACE: i32 = ' ' as i32;
    pub const QUOTE: i32 = 0x27;
    pub const COMMA: i32 = ',' as i32;
    pub const MINUS: i32 = '-' as i32;
    pub const PLUS: i32 = '+' as i32;
    pub const PERIOD: i32 = '.' as i32;
    pub const SLASH: i32 = '/' as i32;
    pub const KEY_0: i32 = '0' as i32;
    pub const KEY_1: i32 = '1' as i32;
    pub const SEMICOLON: i32 = ';' as i32;
    pub const EQUAL: i32 = '=' as i32;
    pub const KEY_A: i32 = 'A' as i32;
    pub const KEY_Q: i32 = 'Q' as i32;
    pub const LEFT_BRACKET: i32 = '[' as i32;
    pub const RIGHT_BRACKET: i32 = ']' as i32;
    pub const BACKSLASH: i32 = 0x5C;
    pub const ACCENT_GRAVE: i32 = '`' as i32;
    pub const LEFT_SHIFT: i32 = 0x100;
    pub const LEFT_CONTROL: i32 = 0x102;
    pub const LEFT_ALT: i32 = 0x104;
    pub const LEFT_OS: i32 = 0x106;
    pub const LEFT_ARROW: i32 = 0x10F;
    pub const RIGHT_ARROW: i32 = 0x110;
    pub const UP_ARROW: i32 = 0x111;
    pub const DOWN_ARROW: i32 = 0x112;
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
    pub const F20: i32 = 0x13E;
    pub const BACKSPACE: i32 = 0;
}

/// `convertKey`: physical codes for digits/keypad/function/navigation;
/// letters from the received character; punctuation from the keyboard
/// layout translation (`layout_char`, the UCKeyTranslate result, which
/// falls back to the received character when no layout data).
pub fn convert_key(raw: RawKey, recv_char: char, layout_char: Option<char>) -> i32 {
    use key::*;
    match raw {
        RawKey::Digit(0) => KEY_0,
        RawKey::Digit(d @ 1..=9) => KEY_1 + (d - 1) as i32,
        RawKey::KeypadDigit(d @ 0..=9) => NUMPAD_0 + d as i32,
        RawKey::KeypadDecimal => NUMPAD_PERIOD,
        RawKey::KeypadEnter => NUMPAD_ENTER,
        RawKey::KeypadPlus => NUMPAD_PLUS,
        RawKey::KeypadMinus => NUMPAD_MINUS,
        RawKey::KeypadMultiply => NUMPAD_ASTERISK,
        RawKey::KeypadDivide => NUMPAD_SLASH,
        RawKey::KeypadClear => UNKNOWN,
        RawKey::Function(f @ 1..=20) => F1 + (f - 1) as i32,
        RawKey::UpArrow => UP_ARROW,
        RawKey::DownArrow => DOWN_ARROW,
        RawKey::LeftArrow => LEFT_ARROW,
        RawKey::RightArrow => RIGHT_ARROW,
        RawKey::Return => ENTER,
        RawKey::Delete => BACKSPACE,
        RawKey::ForwardDelete => DELETE,
        RawKey::Escape => ESC,
        RawKey::Tab => TAB,
        RawKey::Space => SPACE,
        RawKey::Home => HOME,
        RawKey::End => END,
        RawKey::PageUp => UP_PAGE,
        RawKey::PageDown => DOWN_PAGE,
        RawKey::VolumeUp | RawKey::VolumeDown | RawKey::Mute => UNKNOWN,
        _ => {
            if recv_char.is_ascii_alphabetic() {
                return KEY_A + (recv_char.to_ascii_uppercase() as i32 - 'A' as i32);
            }
            match layout_char.unwrap_or(recv_char) {
                '-' => MINUS,
                '+' => PLUS,
                '=' => EQUAL,
                ',' => COMMA,
                '.' => PERIOD,
                '/' => SLASH,
                ';' => SEMICOLON,
                '\'' => QUOTE,
                '\\' => BACKSLASH,
                '[' => LEFT_BRACKET,
                ']' => RIGHT_BRACKET,
                // '<' is the grave position on French layouts.
                '`' | '<' => ACCENT_GRAVE,
                _ => UNKNOWN,
            }
        }
    }
}

/// First-file hack buffer (`GHOST_HACK_getFirstFile`).
pub const FIRST_FILE_BUF_LEN: usize = 512;
#[derive(Clone, Debug, Default)]
pub struct FirstFile {
    pub has_first_file: bool,
    pub buffer: [u8; FIRST_FILE_BUF_LEN],
}
impl FirstFile {
    pub fn set(&mut self, path: &str) {
        self.buffer = [0; FIRST_FILE_BUF_LEN];
        let bytes = path.as_bytes();
        let count = bytes.len().min(FIRST_FILE_BUF_LEN - 1);
        self.buffer[..count].copy_from_slice(&bytes[..count]);
        self.has_first_file = true;
    }
    /// Returns 1 and fills `out` when a first file was recorded.
    pub fn get(&self, out: &mut [u8; FIRST_FILE_BUF_LEN]) -> i32 {
        if self.has_first_file {
            out.copy_from_slice(&self.buffer);
            out[FIRST_FILE_BUF_LEN - 1] = 0;
            1
        } else {
            0
        }
    }
}

/// Modifier flag bits.
pub mod modifier_flag {
    pub const SHIFT: u32 = 1 << 17;
    pub const CONTROL: u32 = 1 << 18;
    pub const OPTION: u32 = 1 << 19;
    pub const COMMAND: u32 = 1 << 20;
}

/// Tablet state (`GHOST_TabletData`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TabletData {
    /// 0 none, 1 stylus, 2 eraser.
    pub active: i32,
    pub pressure: f32,
    pub x_tilt: f32,
    pub y_tilt: f32,
}
pub const TABLET_MODE_NONE: i32 = 0;
pub const TABLET_MODE_STYLUS: i32 = 1;
pub const TABLET_MODE_ERASER: i32 = 2;

/// Stand-in Cocoa window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CocoaWindow {
    pub id: u64,
    pub is_dialog: bool,
    pub valid: bool,
    pub cursor_grab_warp: bool,
    pub tablet: TabletData,
}

/// Translated GHOST event.
#[derive(Clone, Debug, PartialEq)]
pub enum GhostEvent {
    WindowClose { ms: u64, window: u64 },
    WindowActivate { ms: u64, window: u64 },
    WindowDeactivate { ms: u64, window: u64 },
    WindowUpdate { ms: u64, window: u64 },
    WindowMove { ms: u64, window: u64 },
    WindowSize { ms: u64, window: u64 },
    NativeResolutionChange { ms: u64, window: u64 },
    QuitRequest { ms: u64, window: Option<u64> },
    OpenMainFile { ms: u64, window: u64, filepath: String },
    CursorMove { ms: u64, window: u64, x: i32, y: i32 },
    Button { ms: u64, window: u64, mask: i32, down: bool },
    Wheel { ms: u64, window: u64, horizontal: bool, delta: i32 },
    Trackpad { ms: u64, window: u64, kind: &'static str, x: i32, y: i32, dx: i32, dy: i32, inverted: bool },
    Key { ms: u64, window: u64, key: i32, down: bool, repeat: bool, utf8: String },
    DragnDrop { ms: u64, window: u64, kind: i32, x: i32, y: i32, data: DragData },
}

/// Drag-and-drop payload.
#[derive(Clone, Debug, PartialEq)]
pub enum DragData {
    None,
    Filenames(Vec<String>),
    Text(String),
    Bitmap { width: u32, height: u32, rgba: Vec<u8> },
}

/// Recorded AppKit/CoreGraphics actions.
#[derive(Clone, Debug, PartialEq)]
pub enum CocoaAction {
    ActivateApp,
    SetMouseCoalescing(bool),
    CreateMenus,
    SetDelegate,
    ReleaseDelegate,
    DisableWindowTabbing,
    SetActivationPolicyProhibited,
    FinishLaunching,
    CreateNdofManager,
    MakeKeyAndOrderFront(u64),
    LoadCursor(u64),
    UpdateDrawingSize(u64),
    UpdateDrawingContext(u64),
    SetNativePixelSize(u64),
    AssociateMouse(bool),
    MoveCursorToPoint { display: u32, x: f32, y: f32 },
    ShowColorSampler,
    CreateVulkanContext,
    CreateMetalContext,
    DeleteContext,
    PutClipboard(String),
    ClearPasteboard,
    WritePasteboardImage { width: i32, height: i32 },
    ShowAlert { style: &'static str, title: String, message: String },
    OpenUrl(String),
}

/// Menu structure built in `init` when no main menu exists:
/// (menu, [(title, key equivalent, modifier mask)]).
pub fn default_menus() -> Vec<(&'static str, Vec<(&'static str, &'static str, u32)>)> {
    use modifier_flag::*;
    vec![
        (
            "Blender",
            vec![
                ("About Blender", "", 0),
                ("Hide Blender", "h", COMMAND),
                ("Hide Others", "h", OPTION | COMMAND),
                ("Show All", "", 0),
                ("Quit Blender", "q", COMMAND),
            ],
        ),
        (
            "Window",
            vec![
                ("Minimize", "m", COMMAND),
                ("Zoom", "", 0),
                ("Enter Full Screen", "f", CONTROL | COMMAND),
                ("Close", "w", COMMAND),
            ],
        ),
    ]
}

/// Preferred logical cursor size: 21pt base times the Accessibility
/// scale (1.0..4.0), rounded; invalid scale falls back to 1.0.
/// Software cursors only (hardware cursors are pre-scaled).
pub fn cursor_preferred_logical_size(scale: Option<f64>) -> u32 {
    let scale = match scale {
        Some(s) if s > 0.0 => s,
        _ => 1.0,
    };
    (21.0 * scale).round() as u32
}

/// Flip RGBA rows vertically (NSImage/ImBuf/clipboard conversion).
pub fn flip_rgba_rows(rgba: &[u8], width: usize, height: usize) -> Vec<u8> {
    let row = width * 4;
    let mut out = vec![0u8; row * height];
    for y in 0..height {
        let src = y * row;
        let dst = (height - y - 1) * row;
        if src + row <= rgba.len() {
            out[dst..dst + row].copy_from_slice(&rgba[src..src + row]);
        }
    }
    out
}

/// `GHOST_SystemCocoa` model.
#[derive(Clone, Debug)]
pub struct SystemCocoa {
    pub background_mode: bool,
    pub windows: Vec<CocoaWindow>,
    pub active_window: Option<u64>,
    pub outside_loop_event_processed: bool,
    pub need_delayed_become_active: bool,
    pub modifier_mask: u32,
    pub ignore_window_sized_messages: bool,
    pub ignore_momentum_scroll: bool,
    pub multi_touch_scroll: bool,
    pub last_warp_timestamp: f64,
    pub native_pixel: bool,
    pub multitouch_gestures: bool,
    pub window_focus: bool,
    pub milli_seconds: u64,
    pub clipboard: Option<String>,
    pub events: Vec<GhostEvent>,
    pub actions: Vec<CocoaAction>,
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
            milli_seconds: 0,
            clipboard: None,
            events: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// Destructor: release the app delegate so it cannot point back
    /// into the freed system.
    pub fn shutdown(&mut self, delegate_present: bool) {
        if delegate_present {
            self.actions.push(CocoaAction::ReleaseDelegate);
        }
    }

    /// `init`: NDOF manager, menus (when absent), delegate (when
    /// absent), no automatic window tabbing, background activation
    /// policy, finish launching.
    pub fn init(
        &mut self,
        base_init: Success,
        has_main_menu: bool,
        has_delegate: bool,
        ndof_enabled: bool,
    ) -> Success {
        if !base_init.is_success() {
            return base_init;
        }
        if ndof_enabled {
            self.actions.push(CocoaAction::CreateNdofManager);
        }
        if !has_main_menu {
            self.actions.push(CocoaAction::CreateMenus);
        }
        if !has_delegate {
            self.actions.push(CocoaAction::SetDelegate);
        }
        self.actions.push(CocoaAction::DisableWindowTabbing);
        if self.background_mode {
            self.actions.push(CocoaAction::SetActivationPolicyProhibited);
        }
        self.actions.push(CocoaAction::FinishLaunching);
        Success::Success
    }

    /// App delegate: finished launching.
    pub fn application_did_finish_launching(&mut self) {
        if self.window_focus {
            self.actions.push(CocoaAction::ActivateApp);
        }
        self.actions.push(CocoaAction::SetMouseCoalescing(false));
    }

    /// App delegate: should terminate — quit request pushed, Cocoa
    /// termination cancelled (Cmd-Q is handled by the key handler).
    pub fn application_should_terminate(&mut self) -> &'static str {
        self.handle_quit_request();
        "NSTerminateCancel"
    }

    /// App delegate: window will close. Only when the closing key
    /// window is not a Blender window (e.g. About) is another window
    /// forced key, preferring the active space.
    pub fn window_will_close(
        &mut self,
        closing_is_key: bool,
        closing_in_ordered: bool,
        candidates: &[(u64, bool, bool)],
        fallback_candidates: &[(u64, bool)],
    ) {
        if !closing_is_key || closing_in_ordered {
            return;
        }
        for (id, on_active_space, can_become_key) in candidates {
            if *on_active_space && *can_become_key {
                self.actions.push(CocoaAction::MakeKeyAndOrderFront(*id));
                return;
            }
        }
        for (id, can_become_key) in fallback_candidates {
            if *can_become_key {
                self.actions.push(CocoaAction::MakeKeyAndOrderFront(*id));
                return;
            }
        }
    }

    pub fn num_displays(&self, screen_count: usize) -> u8 {
        screen_count as u8
    }

    /// Main display: visible frame minus titled-window chrome.
    /// All-displays is a TODO upstream and returns the same.
    pub fn main_display_dimensions(
        &self,
        visible_frame: (f64, f64),
        chrome: (f64, f64),
    ) -> (u32, u32) {
        (
            (visible_frame.0 - chrome.0) as u32,
            (visible_frame.1 - chrome.1) as u32,
        )
    }
    pub fn all_display_dimensions(
        &self,
        visible_frame: (f64, f64),
        chrome: (f64, f64),
    ) -> (u32, u32) {
        self.main_display_dimensions(visible_frame, chrome)
    }

    /// `createWindow`: Cocoa bottom-left origin conversion
    /// (`bottom = content_height - top - height`); valid windows are
    /// registered, activated, and sent activate + size events.
    pub fn create_window(
        &mut self,
        window: CocoaWindow,
        top: i32,
        height: u32,
        content_height: f64,
    ) -> Option<(u64, i32)> {
        let bottom = content_height as i32 - top - height as i32;
        if window.valid {
            self.windows.push(window);
            self.active_window = Some(window.id);
            self.events.push(GhostEvent::WindowActivate {
                ms: self.milli_seconds,
                window: window.id,
            });
            self.events.push(GhostEvent::WindowSize {
                ms: self.milli_seconds,
                window: window.id,
            });
            Some((window.id, bottom))
        } else {
            None
        }
    }

    /// Offscreen context: Vulkan or Metal, deleted on init failure.
    pub fn create_offscreen_context(&mut self, kind: &str, init_works: bool) -> bool {
        match kind {
            "Vulkan" => self.actions.push(CocoaAction::CreateVulkanContext),
            "Metal" => self.actions.push(CocoaAction::CreateMetalContext),
            _ => return false,
        }
        if !init_works {
            self.actions.push(CocoaAction::DeleteContext);
        }
        init_works
    }
    pub fn dispose_context(&mut self) -> Success {
        self.actions.push(CocoaAction::DeleteContext);
        Success::Success
    }

    pub fn window_under_cursor(&self, os_window: Option<u64>) -> Option<u64> {
        os_window.filter(|id| self.windows.iter().any(|w| w.id == *id))
    }

    pub fn cursor_position(&self, mouse_location: (f64, f64)) -> (i32, i32) {
        (mouse_location.0 as i32, mouse_location.1 as i32)
    }

    /// `setCursorPosition`: dissociate, warp, reassociate, then force
    /// a cursor-move event Cocoa would not push.
    pub fn set_cursor_position(&mut self, x: i32, y: i32, screen: (f64, f64, f64, f64, u32)) -> Success {
        let Some(window) = self.active_window else {
            return Success::Failure;
        };
        self.actions.push(CocoaAction::AssociateMouse(false));
        self.set_mouse_cursor_position(x, y, screen);
        self.actions.push(CocoaAction::AssociateMouse(true));
        self.events.push(GhostEvent::CursorMove {
            ms: self.milli_seconds,
            window,
            x,
            y,
        });
        self.outside_loop_event_processed = true;
        Success::Success
    }

    /// `setMouseCursorPosition`: screen-relative, Y flipped for
    /// Quartz top-left origin; reassociation removes the 500 ms
    /// synthetic-event suppression delay.
    pub fn set_mouse_cursor_position(
        &mut self,
        x: i32,
        y: i32,
        screen: (f64, f64, f64, f64, u32),
    ) -> Success {
        if self.active_window.is_none() {
            return Success::Failure;
        }
        let (origin_x, origin_y, _width, height, display) = screen;
        let xf = x as f32 - origin_x as f32;
        let yf = height as f32 - (y as f32 - origin_y as f32);
        self.actions.push(CocoaAction::MoveCursorToPoint { display, x: xf, y: yf });
        self.actions.push(CocoaAction::AssociateMouse(true));
        Success::Success
    }

    /// `getPixelAtCursor`: colour sampler; result after a 0.1 s
    /// dispatch delay upstream.
    pub fn pixel_at_cursor(&mut self, sampled: Option<[f32; 3]>) -> Result<[f32; 3], Success> {
        self.actions.push(CocoaAction::ShowColorSampler);
        sampled.ok_or(Success::Failure)
    }

    /// Modifier state from the tracked mask (left side only).
    pub fn modifier_keys(&self) -> [bool; 10] {
        use modifier_flag::*;
        let mut keys = [false; 10];
        keys[6] = self.modifier_mask & COMMAND != 0;
        keys[2] = self.modifier_mask & OPTION != 0;
        keys[0] = self.modifier_mask & SHIFT != 0;
        keys[4] = self.modifier_mask & CONTROL != 0;
        keys
    }

    /// Buttons from Carbon event-button state bits 0..4
    /// (left, right, middle, button4, button5).
    pub fn buttons(&self, button_state: u32) -> [bool; 5] {
        [
            button_state & (1 << 0) != 0,
            button_state & (1 << 1) != 0,
            button_state & (1 << 2) != 0,
            button_state & (1 << 3) != 0,
            button_state & (1 << 4) != 0,
        ]
    }

    pub fn capabilities(&self) -> u32 {
        ((1u32 << 15) - 1) & !((1 << 2) | (1 << 9) | (1 << 11))
    }

    /// Event-loop routing decision for one NSEvent.
    pub fn route_event(
        &self,
        is_key_down: bool,
        is_key_up: bool,
        is_tab: bool,
        modifiers: u32,
    ) -> &'static str {
        use modifier_flag::*;
        if is_key_down && is_tab && modifiers & CONTROL != 0 {
            // Control+(Shift)+Tab never reaches the view.
            "handleKeyEvent"
        } else if is_key_up && modifiers & (COMMAND | OPTION) != 0 {
            // NSApp swallows these key-ups; handle, then still send.
            "handleKeyEvent+sendEvent"
        } else {
            "sendEvent"
        }
    }

    /// `processEvents` tail: delayed become-active, outside-loop
    /// flag, sized-message ignore reset.
    pub fn process_events_finish(&mut self, any_processed: bool, current_modifiers: u32) -> bool {
        if self.need_delayed_become_active {
            self.handle_application_become_active(current_modifiers);
        }
        if self.outside_loop_event_processed {
            self.outside_loop_event_processed = false;
            return true;
        }
        self.ignore_window_sized_messages = false;
        any_processed
    }

    /// Become-active: raise dialogs, synthesise modifier key events
    /// for changes made while inactive. Without an active window the
    /// handling is delayed to the next event loop.
    pub fn handle_application_become_active(&mut self, modifiers: u32) -> Success {
        use modifier_flag::*;
        for window in &self.windows {
            if window.is_dialog {
                self.actions.push(CocoaAction::MakeKeyAndOrderFront(window.id));
            }
        }
        let Some(window) = self.active_window else {
            self.need_delayed_become_active = true;
            return Success::Failure;
        };
        self.need_delayed_become_active = false;
        for (flag, key_code) in [
            (SHIFT, key::LEFT_SHIFT),
            (CONTROL, key::LEFT_CONTROL),
            (OPTION, key::LEFT_ALT),
            (COMMAND, key::LEFT_OS),
        ] {
            if modifiers & flag != self.modifier_mask & flag {
                self.events.push(GhostEvent::Key {
                    ms: self.milli_seconds,
                    window,
                    key: key_code,
                    down: modifiers & flag != 0,
                    repeat: false,
                    utf8: String::new(),
                });
            }
        }
        self.modifier_mask = modifiers;
        self.outside_loop_event_processed = true;
        Success::Success
    }

    pub fn has_dialog_window(&self) -> bool {
        self.windows.iter().any(|w| w.is_dialog)
    }
    pub fn notify_external_event_processed(&mut self) {
        self.outside_loop_event_processed = true;
    }

    /// `handleWindowEvent`. Quirk preserved: the
    /// NativeResolutionChange case falls through to default and
    /// returns failure after pushing its events.
    pub fn handle_window_event(&mut self, event_type: &str, window_id: u64) -> Success {
        if !self.windows.iter().any(|w| w.id == window_id) {
            return Success::Failure;
        }
        let ms = self.milli_seconds;
        match event_type {
            "WindowClose" => self.events.push(GhostEvent::WindowClose { ms, window: window_id }),
            "WindowActivate" => {
                self.active_window = Some(window_id);
                self.actions.push(CocoaAction::LoadCursor(window_id));
                self.events.push(GhostEvent::WindowActivate { ms, window: window_id });
            }
            "WindowDeactivate" => {
                if self.active_window == Some(window_id) {
                    self.active_window = None;
                }
                self.events.push(GhostEvent::WindowDeactivate { ms, window: window_id });
            }
            "WindowUpdate" => {
                if self.native_pixel {
                    self.actions.push(CocoaAction::SetNativePixelSize(window_id));
                    self.events.push(GhostEvent::NativeResolutionChange { ms, window: window_id });
                }
                self.events.push(GhostEvent::WindowUpdate { ms, window: window_id });
            }
            "WindowMove" => self.events.push(GhostEvent::WindowMove { ms, window: window_id }),
            "WindowSize" => {
                if !self.ignore_window_sized_messages {
                    self.actions.push(CocoaAction::UpdateDrawingSize(window_id));
                    self.actions.push(CocoaAction::UpdateDrawingContext(window_id));
                    self.events.push(GhostEvent::WindowSize { ms, window: window_id });
                    // Mouse-up is trapped by the resize loop; send it.
                    self.events.push(GhostEvent::Button {
                        ms,
                        window: window_id,
                        mask: button_mask::LEFT,
                        down: false,
                    });
                }
            }
            "NativeResolutionChange" => {
                self.actions.push(CocoaAction::UpdateDrawingSize(window_id));
                if self.native_pixel {
                    self.actions.push(CocoaAction::SetNativePixelSize(window_id));
                    self.events.push(GhostEvent::NativeResolutionChange { ms, window: window_id });
                }
                return Success::Failure;
            }
            _ => return Success::Failure,
        }
        self.outside_loop_event_processed = true;
        Success::Success
    }

    /// `handleDraggingEvent`: entered/updated/exited carry no data;
    /// drop-done converts filenames/string/bitmap payloads. Empty
    /// filename arrays and missing data fail.
    pub fn handle_dragging_event(
        &mut self,
        event_type: &str,
        window_id: u64,
        mouse: (i32, i32),
        data: Option<DragData>,
    ) -> Success {
        if !self.windows.iter().any(|w| w.id == window_id) {
            return Success::Failure;
        }
        let ms = self.milli_seconds;
        match event_type {
            "DraggingEntered" | "DraggingUpdated" | "DraggingExited" => {
                self.events.push(GhostEvent::DragnDrop {
                    ms,
                    window: window_id,
                    kind: 0,
                    x: mouse.0,
                    y: mouse.1,
                    data: DragData::None,
                });
            }
            "DraggingDropDone" => {
                let Some(data) = data else { return Success::Failure };
                if let DragData::Filenames(names) = &data {
                    if names.is_empty() {
                        return Success::Failure;
                    }
                }
                self.events.push(GhostEvent::DragnDrop {
                    ms,
                    window: window_id,
                    kind: 0,
                    x: mouse.0,
                    y: mouse.1,
                    data,
                });
            }
            _ => return Success::Failure,
        }
        self.outside_loop_event_processed = true;
        Success::Success
    }

    /// Quit request, discarded during cursor-grab warp.
    pub fn handle_quit_request(&mut self) {
        let window = self.active_window;
        if let Some(id) = window {
            if self.windows.iter().any(|w| w.id == id && w.cursor_grab_warp) {
                return;
            }
        }
        self.events.push(GhostEvent::QuitRequest { ms: self.milli_seconds, window });
        self.outside_loop_event_processed = true;
    }

    /// Open-document request: front window raised, event to the
    /// first window; discarded during grab warp or with no windows.
    pub fn handle_open_document_request(&mut self, filepath: &str) -> bool {
        if let Some(first) = self.windows.first() {
            self.actions.push(CocoaAction::MakeKeyAndOrderFront(first.id));
        }
        let Some(window) = self.windows.first().copied() else {
            return false;
        };
        if window.cursor_grab_warp {
            return false;
        }
        self.events.push(GhostEvent::OpenMainFile {
            ms: self.milli_seconds,
            window: window.id,
            filepath: filepath.to_string(),
        });
        true
    }

    /// Tablet point/proximity update. Y tilt is inverted to match
    /// Blender's convention; proximity resets the data first.
    pub fn handle_tablet_event(
        &mut self,
        window_id: u64,
        event_type: &str,
        pressure: f32,
        tilt: (f32, f32),
        entering_proximity: bool,
        pointing_device: &str,
    ) -> Success {
        let Some(window) = self.windows.iter_mut().find(|w| w.id == window_id) else {
            return Success::Failure;
        };
        match event_type {
            "TabletPoint" => {
                if window.tablet.active == TABLET_MODE_NONE {
                    window.tablet.active = TABLET_MODE_STYLUS;
                }
                window.tablet.pressure = pressure;
                window.tablet.x_tilt = tilt.0;
                window.tablet.y_tilt = -tilt.1;
            }
            "TabletProximity" => {
                window.tablet = TabletData::default();
                if entering_proximity {
                    window.tablet.active = match pointing_device {
                        "Pen" => TABLET_MODE_STYLUS,
                        "Eraser" => TABLET_MODE_ERASER,
                        _ => TABLET_MODE_NONE,
                    };
                }
            }
            _ => return Success::Failure,
        }
        Success::Success
    }

    /// Mouse button event (tablet state updated by caller first).
    pub fn handle_mouse_button(
        &mut self,
        window_id: Option<u64>,
        timestamp_s: f64,
        button_number: Option<i32>,
        down: bool,
    ) -> Success {
        let window = window_id
            .filter(|id| self.windows.iter().any(|w| w.id == *id))
            .or(self.active_window);
        let Some(window) = window else { return Success::Failure };
        let mask = button_number.map(convert_button).unwrap_or(button_mask::LEFT);
        self.events.push(GhostEvent::Button {
            ms: (timestamp_s * 1000.0) as u64,
            window,
            mask,
            down,
        });
        Success::Success
    }

    /// Scroll wheel: momentum suppression after key presses,
    /// trackpad-vs-wheel discrimination, shift-horizontal counter-
    /// transformation, backing-pixel trackpad deltas.
    #[allow(clippy::too_many_arguments)]
    pub fn handle_scroll_wheel(
        &mut self,
        window_id: u64,
        timestamp_s: f64,
        phase_began: bool,
        phase_ended: bool,
        has_momentum: bool,
        delta: (f64, f64),
        scrolling_delta: (f64, f64),
        backing_scale: f64,
        inverted: bool,
        mouse: (i32, i32),
    ) -> Success {
        if has_momentum {
            if self.ignore_momentum_scroll {
                return Success::Success;
            }
        } else {
            self.ignore_momentum_scroll = false;
        }
        if phase_began && self.multitouch_gestures {
            self.multi_touch_scroll = true;
        } else if phase_ended {
            self.multi_touch_scroll = false;
        }
        let ms = (timestamp_s * 1000.0) as u64;
        if !self.multi_touch_scroll && !has_momentum {
            if delta.0 != 0.0 {
                let horizontal = self.modifier_mask & modifier_flag::SHIFT == 0;
                self.events.push(GhostEvent::Wheel {
                    ms,
                    window: window_id,
                    horizontal,
                    delta: if delta.0 > 0.0 { 1 } else { -1 },
                });
            }
            if delta.1 != 0.0 {
                self.events.push(GhostEvent::Wheel {
                    ms,
                    window: window_id,
                    horizontal: false,
                    delta: if delta.1 > 0.0 { 1 } else { -1 },
                });
            }
        } else {
            // Wacom-style events carry no phase: use raw deltas.
            let (dx, dy) = if !phase_began && !phase_ended && !has_momentum
                && scrolling_delta == (0.0, 0.0)
            {
                delta
            } else {
                scrolling_delta
            };
            self.events.push(GhostEvent::Trackpad {
                ms,
                window: window_id,
                kind: "Scroll",
                x: mouse.0,
                y: mouse.1,
                dx: (dx * backing_scale) as i32,
                dy: (dy * backing_scale) as i32,
                inverted,
            });
        }
        Success::Success
    }

    /// Magnify / smart-magnify / rotate trackpad events. Quirk
    /// preserved: rotate falls through to the default case upstream
    /// and returns failure after pushing its event.
    pub fn handle_trackpad_gesture(
        &mut self,
        kind: &str,
        window_id: u64,
        timestamp_s: f64,
        value: f64,
        mouse: (i32, i32),
    ) -> Success {
        let ms = (timestamp_s * 1000.0) as u64;
        match kind {
            "Magnify" => {
                self.events.push(GhostEvent::Trackpad {
                    ms,
                    window: window_id,
                    kind: "Magnify",
                    x: mouse.0,
                    y: mouse.1,
                    dx: (value * 125.0 + 0.1) as i32,
                    dy: 0,
                    inverted: false,
                });
                Success::Success
            }
            "SmartMagnify" => {
                self.events.push(GhostEvent::Trackpad {
                    ms,
                    window: window_id,
                    kind: "SmartMagnify",
                    x: mouse.0,
                    y: mouse.1,
                    dx: 0,
                    dy: 0,
                    inverted: false,
                });
                Success::Success
            }
            "Rotate" => {
                self.events.push(GhostEvent::Trackpad {
                    ms,
                    window: window_id,
                    kind: "Rotate",
                    x: mouse.0,
                    y: mouse.1,
                    dx: (value * -5.0) as i32,
                    dy: 0,
                    inverted: false,
                });
                Success::Failure
            }
            _ => Success::Failure,
        }
    }

    /// Cursor-grab warp decision: stale events within 3 ms after a
    /// warp are ignored to avoid double wrapping.
    pub fn warp_event_is_stale(&self, event_timestamp_s: f64) -> bool {
        event_timestamp_s < self.last_warp_timestamp + 0.003
    }

    /// Key down/up: UTF-8 cleared for arrows, F-keys and Command
    /// combos; Cmd-Q left to Cocoa; momentum scroll suppressed after.
    #[allow(clippy::too_many_arguments)]
    pub fn handle_key_event(
        &mut self,
        window_id: Option<u64>,
        timestamp_s: f64,
        down: bool,
        raw: RawKey,
        recv_char: char,
        layout_char: Option<char>,
        characters: &str,
        is_repeat: bool,
    ) -> Success {
        let Some(window) = window_id.filter(|id| self.windows.iter().any(|w| w.id == *id))
        else {
            return Success::Failure;
        };
        let key_code = convert_key(raw, recv_char, layout_char);
        let mut utf8 = if down { characters.to_string() } else { String::new() };
        if (key::LEFT_ARROW..=key::DOWN_ARROW).contains(&key_code)
            || (key::F1..=key::F20).contains(&key_code)
            || self.modifier_mask & modifier_flag::COMMAND != 0
        {
            utf8.clear();
        }
        if key_code == key::KEY_Q && self.modifier_mask & modifier_flag::COMMAND != 0 {
            self.ignore_momentum_scroll = true;
            return Success::Success;
        }
        self.events.push(GhostEvent::Key {
            ms: (timestamp_s * 1000.0) as u64,
            window,
            key: key_code,
            down,
            repeat: down && is_repeat,
            utf8,
        });
        self.ignore_momentum_scroll = true;
        Success::Success
    }

    /// Flags-changed: synthesise modifier key events on transitions.
    pub fn handle_flags_changed(
        &mut self,
        window_id: Option<u64>,
        timestamp_s: f64,
        modifiers: u32,
    ) -> Success {
        use modifier_flag::*;
        let Some(window) = window_id.filter(|id| self.windows.iter().any(|w| w.id == *id))
        else {
            return Success::Failure;
        };
        for (flag, key_code) in [
            (SHIFT, key::LEFT_SHIFT),
            (CONTROL, key::LEFT_CONTROL),
            (OPTION, key::LEFT_ALT),
            (COMMAND, key::LEFT_OS),
        ] {
            if modifiers & flag != self.modifier_mask & flag {
                self.events.push(GhostEvent::Key {
                    ms: (timestamp_s * 1000.0) as u64,
                    window,
                    key: key_code,
                    down: modifiers & flag != 0,
                    repeat: false,
                    utf8: String::new(),
                });
            }
        }
        self.modifier_mask = modifiers;
        self.ignore_momentum_scroll = true;
        Success::Success
    }

    /// Clipboard text (selection buffer is X11-only; ignored here
    /// for put, and get always reads the general pasteboard).
    pub fn get_clipboard(&self, _selection: bool) -> Option<String> {
        self.clipboard.clone()
    }
    pub fn put_clipboard(&mut self, buffer: &str, selection: bool) {
        if selection {
            return;
        }
        self.clipboard = Some(buffer.to_string());
        self.actions.push(CocoaAction::PutClipboard(buffer.to_string()));
    }

    /// Clipboard image presence: file URL (must be an image file),
    /// TIFF, or PNG.
    pub fn has_clipboard_image(
        &self,
        has_file_url: bool,
        file_is_image: bool,
        has_tiff_or_png: bool,
    ) -> Success {
        if !has_file_url && !has_tiff_or_png {
            return Success::Failure;
        }
        if has_file_url && !file_is_image {
            return Success::Failure;
        }
        Success::Success
    }

    /// Clipboard image pixels, vertically flipped from NSImage order.
    pub fn get_clipboard_image(
        &self,
        rgba: &[u8],
        width: usize,
        height: usize,
    ) -> Option<Vec<u8>> {
        if rgba.len() < width * height * 4 {
            return None;
        }
        Some(flip_rgba_rows(rgba, width, height))
    }

    pub fn put_clipboard_image(
        &mut self,
        _rgba: &[u8],
        width: i32,
        height: i32,
        write_succeeds: bool,
    ) -> Success {
        self.actions.push(CocoaAction::ClearPasteboard);
        self.actions.push(CocoaAction::WritePasteboardImage { width, height });
        if write_succeeds {
            Success::Success
        } else {
            Success::Failure
        }
    }

    /// Message box: critical/warning/informational by options; help
    /// button only with a link, second button opens it.
    pub fn show_message_box(
        &mut self,
        title: &str,
        message: &str,
        help_label: &str,
        continue_label: &str,
        link: Option<&str>,
        dialog_options: u32,
        pressed_second_button: bool,
    ) -> Success {
        let _ = (help_label, continue_label);
        let style = if dialog_options & 1 != 0 {
            "Critical"
        } else if dialog_options & 2 != 0 {
            "Warning"
        } else {
            "Informational"
        };
        self.actions.push(CocoaAction::ShowAlert {
            style,
            title: title.to_string(),
            message: message.to_string(),
        });
        if pressed_second_button {
            if let Some(link) = link.filter(|l| !l.is_empty()) {
                self.actions.push(CocoaAction::OpenUrl(link.to_string()));
            }
        }
        Success::Success
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn button_and_key_conversion() {
        assert_eq!(convert_button(1), button_mask::RIGHT);
        assert_eq!(convert_button(2), button_mask::MIDDLE);
        assert_eq!(convert_button(99), button_mask::LEFT);
        assert_eq!(convert_key(RawKey::Digit(1), '!', None), key::KEY_1);
        assert_eq!(convert_key(RawKey::Other, 'a', None), key::KEY_A);
        assert_eq!(convert_key(RawKey::Other, 'A', None), key::KEY_A);
        assert_eq!(convert_key(RawKey::Other, '<', Some('<')), key::ACCENT_GRAVE);
        assert_eq!(convert_key(RawKey::Mute, '\0', None), key::UNKNOWN);
        assert_eq!(cursor_preferred_logical_size(Some(2.0)), 42);
        assert_eq!(cursor_preferred_logical_size(Some(0.0)), 21);
    }
    #[test]
    fn window_and_key_events() {
        let mut sys = SystemCocoa::new(false);
        let window = CocoaWindow { id: 1, valid: true, ..Default::default() };
        assert_eq!(sys.create_window(window, 0, 600, 900.0), Some((1, 300)));
        assert_eq!(sys.handle_window_event("NativeResolutionChange", 1), Success::Failure);
        sys.modifier_mask = modifier_flag::COMMAND;
        let before = sys.events.len();
        assert_eq!(
            sys.handle_key_event(
                Some(1),
                1.0,
                true,
                RawKey::Other,
                'q',
                None,
                "q",
                false
            ),
            Success::Success
        );
        assert_eq!(sys.events.len(), before);
        assert_eq!(
            sys.handle_trackpad_gesture("Rotate", 1, 1.0, 2.0, (0, 0)),
            Success::Failure
        );
        assert!(matches!(
            sys.events.last(),
            Some(GhostEvent::Trackpad { kind: "Rotate", dx: -10, .. })
        ));
    }
    #[test]
    fn clipboard_and_tablet() {
        let mut sys = SystemCocoa::new(false);
        sys.windows.push(CocoaWindow { id: 1, valid: true, ..Default::default() });
        sys.put_clipboard("hello", true);
        assert_eq!(sys.get_clipboard(false), None);
        sys.put_clipboard("hello", false);
        assert_eq!(sys.get_clipboard(false).as_deref(), Some("hello"));
        assert_eq!(
            sys.handle_tablet_event(1, "TabletPoint", 0.5, (0.25, 0.5), false, "Pen"),
            Success::Success
        );
        assert_eq!(sys.windows[0].tablet.y_tilt, -0.5);
        let flipped = flip_rgba_rows(&[1, 0, 0, 255, 2, 0, 0, 255], 1, 2);
        assert_eq!(flipped[0], 2);
    }
}
