//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemWayland.hh`.
//! Wayland system declaration: outputs, scale params, DBus settings, interface.
//! Protocol objects are stand-in handles; compositor calls recorded as actions.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemWayland.hh";
pub const ORIGINAL_LINES: u32 = 445;
pub const STATUS: &str = "written-partial: wl_*/xdg_*/wp_* protocol objects are stand-in handles; compositor/DBus calls recorded as actions";
pub const FRACTIONAL_DENOMINATOR: i32 = 120;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { #[default] Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WindowState { #[default] Normal = 0, Maximized = 1, Minimized = 2, FullScreen = 3 }

/// `wl_fixed_t`: signed 24.8 fixed point.
pub type WlFixed = i32;
pub fn wl_fixed_from_int(i: i32) -> WlFixed { i << 8 }
pub fn wl_fixed_to_int(f: WlFixed) -> i32 { f >> 8 }
pub fn wl_fixed_from_double(d: f64) -> WlFixed { (d * 256.0) as i32 }
pub fn wl_fixed_to_double(f: WlFixed) -> f64 { f64::from(f) / 256.0 }

macro_rules! handle {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $name(pub u64);
        impl $name { pub fn is_null(self) -> bool { self.0 == 0 } }
    };
}
handle!(WlDisplay); handle!(WlCompositor); handle!(WlSubcompositor);
handle!(WlShm); handle!(WlSeat); handle!(WlOutput); handle!(WlSurface);
handle!(WlBuffer); handle!(WlEventQueue); handle!(XdgWmBase);
handle!(ZxdgDecorationManagerV1); handle!(ZxdgOutputV1);
handle!(ZwpPrimarySelectionDeviceManagerV1); handle!(XdgActivationV1);
handle!(ZwpPointerGesturesV1); handle!(WpFractionalScaleManagerV1);
handle!(WpViewporter); handle!(WpColorManagerV1); handle!(XdgToplevel);

/// Owner kind a tagged `wl_surface` belongs to (listener-identity tagging).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceTag { #[default] Foreign, Window, CursorPointer, CursorTablet, CsdMargin }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaggedSurface { pub surface: WlSurface, pub tag: SurfaceTag, pub window_id: u64 }
impl TaggedSurface {
    pub fn own(&self) -> bool { self.tag == SurfaceTag::Window }
    pub fn own_with_null_check(&self) -> bool { !self.surface.is_null() && self.own() }
    pub fn own_cursor_pointer(&self) -> bool { self.tag == SurfaceTag::CursorPointer }
    pub fn own_cursor_tablet(&self) -> bool { self.tag == SurfaceTag::CursorTablet }
    pub fn own_csd_margin(&self) -> bool { self.tag == SurfaceTag::CsdMargin }
    pub fn user_data(&self) -> Option<u64> { if self.own() { Some(self.window_id) } else { None } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaggedOutput { pub output: WlOutput, pub owned: bool, pub output_id: u64 }
impl TaggedOutput {
    pub fn own(&self) -> bool { self.owned && !self.output.is_null() }
    pub fn user_data(&self) -> Option<u64> { if self.own() { Some(self.output_id) } else { None } }
}

/// Logical <-> buffer conversion; scale in units of 1/FRACTIONAL_DENOMINATOR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowScaleParams { pub scale_fractional: i32, pub buffer_scale: i32 }
impl Default for WindowScaleParams {
    fn default() -> Self { Self { scale_fractional: FRACTIONAL_DENOMINATOR, buffer_scale: 1 } }
}
impl WindowScaleParams {
    pub fn new(scale_fractional: i32) -> Self {
        let s = scale_fractional.max(1);
        Self { scale_fractional: s,
               buffer_scale: ((s + FRACTIONAL_DENOMINATOR - 1) / FRACTIONAL_DENOMINATOR).max(1) }
    }
    pub fn factor(&self) -> f64 { f64::from(self.scale_fractional) / f64::from(FRACTIONAL_DENOMINATOR) }
    pub fn wl_fixed_to(&self, v: WlFixed) -> WlFixed {
        ((i64::from(v) * i64::from(self.scale_fractional)) / i64::from(FRACTIONAL_DENOMINATOR)) as i32
    }
    pub fn wl_fixed_from(&self, v: WlFixed) -> WlFixed {
        if self.scale_fractional == 0 { return v; }
        ((i64::from(v) * i64::from(FRACTIONAL_DENOMINATOR)) / i64::from(self.scale_fractional)) as i32
    }
    pub fn int_to(&self, v: i32) -> i32 {
        ((i64::from(v) * i64::from(self.scale_fractional) + 60) / i64::from(FRACTIONAL_DENOMINATOR)) as i32
    }
    pub fn int_from(&self, v: i32) -> i32 {
        if self.scale_fractional == 0 { return v; }
        ((i64::from(v) * i64::from(FRACTIONAL_DENOMINATOR)) / i64::from(self.scale_fractional)) as i32
    }
    /// (buffer size, integer buffer scale), rounded up.
    pub fn buffer_size_to(&self, logical: i32) -> (i32, i32) {
        let bs = self.buffer_scale.max(1);
        let phys = self.int_to(logical);
        ((((phys + bs - 1) / bs) * bs).max(logical), bs)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CurrentDesktopType { #[default] Other = 0, Gnome = 1, Kde = 2 }
impl CurrentDesktopType {
    pub fn from_env_value(v: &str) -> Self {
        let v = v.to_ascii_lowercase();
        if v.contains("gnome") { Self::Gnome }
        else if v.contains("kde") || v.contains("plasma") { Self::Kde }
        else { Self::Other }
    }
}

/// `GWL_Output`: one monitor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GwlOutput {
    pub wl_output: WlOutput, pub xdg_output: ZxdgOutputV1, pub system_id: u64,
    pub size_native: [i32; 2], pub size_mm: [i32; 2],
    pub size_logical: [i32; 2], pub has_size_logical: bool,
    pub position_logical: [i32; 2], pub has_position_logical: bool,
    pub transform: i32, pub scale: i32,
    pub scale_fractional: i32, pub has_scale_fractional: bool,
    pub make: String, pub model: String,
}
impl Default for GwlOutput {
    fn default() -> Self {
        Self { wl_output: WlOutput::default(), xdg_output: ZxdgOutputV1::default(), system_id: 0,
            size_native: [0, 0], size_mm: [0, 0], size_logical: [0, 0], has_size_logical: false,
            position_logical: [0, 0], has_position_logical: false, transform: 0, scale: 1,
            scale_fractional: FRACTIONAL_DENOMINATOR, has_scale_fractional: false,
            make: String::new(), model: String::new() }
    }
}
impl GwlOutput {
    pub fn logical_size(&self) -> [i32; 2] {
        if self.has_size_logical { return self.size_logical; }
        let s = self.scale.max(1);
        let (w, h) = (self.size_native[0] / s, self.size_native[1] / s);
        if self.transform % 2 == 1 { [h, w] } else { [w, h] }
    }
    pub fn dpi(&self) -> Option<f64> {
        if self.size_mm[0] <= 0 { None }
        else { Some(f64::from(self.size_native[0]) / (f64::from(self.size_mm[0]) / 25.4)) }
    }
    pub fn scale_params(&self) -> WindowScaleParams {
        if self.has_scale_fractional { WindowScaleParams::new(self.scale_fractional) }
        else { WindowScaleParams::new(self.scale.max(1) * FRACTIONAL_DENOMINATOR) }
    }
}

/// DBus settings read on demand; u32::MAX mirrors original `-1` unknown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemDbusSettings { pub color_scheme: u32 }
impl Default for SystemDbusSettings { fn default() -> Self { Self { color_scheme: u32::MAX } } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbusEvent { ColorScheme(u32), CursorSize(i32), CsdButtonLayoutChanged }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction {
    DynloadInit, DynloadExit, ConnectDisplay, DisconnectDisplay, Roundtrip,
    CreateWindow, CreateOffscreenContext, DisposeContext, SetCursorShape,
    SetCursorVisibility, WarpCursor, PutClipboard, PutClipboardImage,
    ImeBegin, ImeEnd, UpdateToplevelIcon, StartDbusWatcher,
    ReportDisplayError, CreateTransparentPixelBuffer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierKeys {
    pub left_shift: bool, pub right_shift: bool, pub left_ctrl: bool,
    pub right_ctrl: bool, pub left_alt: bool, pub right_alt: bool, pub os_key: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Buttons {
    pub left: bool, pub middle: bool, pub right: bool,
    pub button4: bool, pub button5: bool, pub button6: bool, pub button7: bool,
}

pub mod capability {
    pub const CLIPBOARD_IMAGE: u32 = 1 << 0;
    pub const PRIMARY_SELECTION: u32 = 1 << 1;
    pub const CURSOR_SHAPE: u32 = 1 << 2;
    pub const FRACTIONAL_SCALE: u32 = 1 << 3;
    pub const COLOR_MANAGER: u32 = 1 << 4;
    pub const TABLET: u32 = 1 << 5;
    pub const IME: u32 = 1 << 6;
    pub const WINDOW_DECORATION: u32 = 1 << 7;
}

/// Bound globals of `GWL_Display`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayGlobals {
    pub display: WlDisplay, pub compositor: WlCompositor,
    pub subcompositor: WlSubcompositor, pub shm: WlShm, pub xdg_wm_base: XdgWmBase,
    pub decoration_manager: ZxdgDecorationManagerV1,
    pub primary_selection_manager: ZwpPrimarySelectionDeviceManagerV1,
    pub activation: XdgActivationV1, pub pointer_gestures: ZwpPointerGesturesV1,
    pub fractional_scale_manager: WpFractionalScaleManagerV1,
    pub viewporter: WpViewporter, pub color_manager: WpColorManagerV1,
    pub color_manager_queue: WlEventQueue, pub active_seat: WlSeat,
    pub color_feature_windows_scrgb: bool,
    pub color_feature_extended_srgb_linear: bool,
}

#[derive(Clone, Debug)]
pub struct SystemWayland {
    pub background: bool, pub globals: DisplayGlobals, pub outputs: Vec<GwlOutput>,
    pub dbus: SystemDbusSettings, pub dbus_events: Vec<DbusEvent>,
    pub modifiers: ModifierKeys, pub buttons: Buttons,
    pub cursor: (i32, i32), pub cursor_visible: bool, pub cursor_shape: i32,
    pub cursor_preferred_logical_size: u32,
    pub clipboard: String, pub selection: String,
    pub clipboard_image: Option<(Vec<u32>, i32, i32)>,
    pub multitouch_gestures: bool, pub use_window_frame: bool,
    pub use_window_frame_csd: bool, pub preferences_cursor_size: i32,
    pub desktop: CurrentDesktopType, pub dynload_ready: bool,
    pub has_pending_actions_for_window: bool,
    pub next_window_id: u64, pub next_context_id: u64,
    pub actions: Vec<RecordedAction>,
}
impl Default for SystemWayland { fn default() -> Self { Self::new(true) } }
impl SystemWayland {
    pub fn new(background: bool) -> Self {
        Self { background, globals: DisplayGlobals::default(), outputs: Vec::new(),
            dbus: SystemDbusSettings::default(), dbus_events: Vec::new(),
            modifiers: ModifierKeys::default(), buttons: Buttons::default(),
            cursor: (0, 0), cursor_visible: true, cursor_shape: 0,
            cursor_preferred_logical_size: 24, clipboard: String::new(),
            selection: String::new(), clipboard_image: None, multitouch_gestures: false,
            use_window_frame: true, use_window_frame_csd: false, preferences_cursor_size: 24,
            desktop: CurrentDesktopType::Other, dynload_ready: false,
            has_pending_actions_for_window: false, next_window_id: 1, next_context_id: 1,
            actions: Vec::new() }
    }
    pub fn dynload_libraries_init(&mut self) -> bool {
        self.dynload_ready = true; self.actions.push(RecordedAction::DynloadInit); true
    }
    pub fn dynload_libraries_exit(&mut self) {
        self.dynload_ready = false; self.actions.push(RecordedAction::DynloadExit);
    }
    pub fn init(&mut self) -> Success {
        if self.background { return Success::Failure; }
        self.globals.display = WlDisplay(1);
        self.actions.push(RecordedAction::ConnectDisplay);
        self.actions.push(RecordedAction::Roundtrip);
        Success::Success
    }
    pub fn display_destroy_and_free_all(&mut self) {
        self.outputs.clear(); self.globals = DisplayGlobals::default();
        self.actions.push(RecordedAction::DisconnectDisplay);
    }
    pub fn process_events(&mut self, _wait: bool) -> bool {
        self.actions.push(RecordedAction::Roundtrip);
        self.dbus_events_handle_pending(); true
    }
    pub fn set_console_window_state(&mut self, _action: i32) -> bool { false }
    pub fn get_modifier_keys(&self) -> ModifierKeys { self.modifiers }
    pub fn get_buttons(&self) -> Buttons { self.buttons }
    pub fn get_clipboard(&self, selection: bool) -> &str {
        if selection { &self.selection } else { &self.clipboard }
    }
    pub fn put_clipboard(&mut self, buffer: &str, selection: bool) {
        if selection { self.selection = buffer.to_string(); }
        else { self.clipboard = buffer.to_string(); }
        self.actions.push(RecordedAction::PutClipboard);
    }
    pub fn has_clipboard_image(&self) -> Success {
        if self.clipboard_image.is_some() { Success::Success } else { Success::Failure }
    }
    pub fn get_clipboard_image(&self) -> Option<(Vec<u32>, i32, i32)> { self.clipboard_image.clone() }
    pub fn put_clipboard_image(&mut self, rgba: Vec<u32>, w: i32, h: i32) -> Success {
        if w <= 0 || h <= 0 || rgba.len() < (w * h) as usize { return Success::Failure; }
        self.clipboard_image = Some((rgba, w, h));
        self.actions.push(RecordedAction::PutClipboardImage); Success::Success
    }
    pub fn get_num_displays(&self) -> u8 { self.outputs.len().min(255) as u8 }
    pub fn get_cursor_position(&self) -> (i32, i32) { self.cursor }
    pub fn set_cursor_position(&mut self, x: i32, y: i32) -> Success {
        self.cursor = (x, y); self.actions.push(RecordedAction::WarpCursor); Success::Success
    }
    pub fn get_cursor_preferred_logical_size(&self) -> u32 { self.cursor_preferred_logical_size }
    pub fn main_display_dimensions(&self) -> (u32, u32) {
        match self.outputs.first() {
            Some(o) => { let s = o.logical_size(); (s[0].max(0) as u32, s[1].max(0) as u32) }
            None => (0, 0),
        }
    }
    pub fn all_display_dimensions(&self) -> (u32, u32) {
        let (mut r, mut b) = (0i32, 0i32);
        for o in &self.outputs {
            let s = o.logical_size();
            r = r.max(o.position_logical[0] + s[0]);
            b = b.max(o.position_logical[1] + s[1]);
        }
        (r.max(0) as u32, b.max(0) as u32)
    }
    pub fn create_offscreen_context(&mut self) -> u64 {
        let id = self.next_context_id; self.next_context_id += 1;
        self.actions.push(RecordedAction::CreateOffscreenContext); id
    }
    pub fn dispose_context(&mut self, _ctx: u64) -> Success {
        self.actions.push(RecordedAction::DisposeContext); Success::Success
    }
    pub fn create_window(&mut self, _title: &str, _state: WindowState) -> u64 {
        let id = self.next_window_id; self.next_window_id += 1;
        self.actions.push(RecordedAction::CreateWindow); id
    }
    pub fn get_capabilities(&self) -> u32 {
        let mut caps = capability::CLIPBOARD_IMAGE;
        if !self.globals.primary_selection_manager.is_null() { caps |= capability::PRIMARY_SELECTION; }
        if !self.globals.fractional_scale_manager.is_null() { caps |= capability::FRACTIONAL_SCALE; }
        if !self.globals.color_manager.is_null() { caps |= capability::COLOR_MANAGER; }
        if !self.globals.decoration_manager.is_null() { caps |= capability::WINDOW_DECORATION; }
        caps
    }
    pub fn set_multitouch_gestures(&mut self, u: bool) { self.multitouch_gestures = u; }
    pub fn cursor_shape_set(&mut self, shape: i32) -> Success {
        self.cursor_shape = shape; self.actions.push(RecordedAction::SetCursorShape); Success::Success
    }
    pub fn cursor_shape_check(&self, shape: i32) -> Success {
        if shape >= 0 { Success::Success } else { Success::Failure }
    }
    pub fn cursor_visibility_set(&mut self, visible: bool) -> Success {
        self.cursor_visible = visible;
        self.actions.push(RecordedAction::SetCursorVisibility); Success::Success
    }
    pub fn supports_color_manager_feature_windows_scrgb(&self) -> bool {
        self.globals.color_feature_windows_scrgb
    }
    pub fn supports_color_manager_extended_srgb_linear(&self) -> bool {
        self.globals.color_feature_extended_srgb_linear
    }
    pub fn ime_begin(&mut self, _w: u64, _x: i32, _y: i32, _ww: i32, _h: i32, _done: bool) {
        self.actions.push(RecordedAction::ImeBegin);
    }
    pub fn ime_end(&mut self, _w: u64) { self.actions.push(RecordedAction::ImeEnd); }
    pub fn use_window_frame_get(&self) -> bool { self.use_window_frame }
    pub fn use_window_frame_csd_get(&self) -> bool { self.use_window_frame_csd }
    pub fn preferences_cursor_size_get(&self) -> i32 { self.preferences_cursor_size }
    pub fn xdg_app_id_get() -> &'static str { "org.blender.Blender" }
    pub fn output_unref(&mut self, output: WlOutput) -> bool {
        let before = self.outputs.len();
        self.outputs.retain(|o| o.wl_output != output);
        self.outputs.len() != before
    }
    pub fn dbus_watcher_start(&mut self, _watch: bool) {
        self.actions.push(RecordedAction::StartDbusWatcher);
    }
    pub fn dbus_event_push(&mut self, e: DbusEvent) { self.dbus_events.push(e); }
    pub fn dbus_events_handle_pending(&mut self) {
        for e in std::mem::take(&mut self.dbus_events) { self.dbus_event_handle(e); }
    }
    pub fn dbus_event_handle(&mut self, e: DbusEvent) {
        match e {
            DbusEvent::ColorScheme(s) => self.dbus.color_scheme = s,
            DbusEvent::CursorSize(size) if size > 0 => {
                self.preferences_cursor_size = size;
                self.cursor_preferred_logical_size = size as u32;
            }
            _ => {}
        }
    }
    pub fn display_report_error_if_set(&mut self) -> bool {
        if self.globals.display.is_null() {
            self.actions.push(RecordedAction::ReportDisplayError); true
        } else { false }
    }
    pub fn buffer_create_transparent_pixel(&mut self) -> WlBuffer {
        self.actions.push(RecordedAction::CreateTransparentPixelBuffer); WlBuffer(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scale_params() {
        let p = WindowScaleParams::new(180);
        assert_eq!(p.buffer_scale, 2);
        assert_eq!(p.int_to(100), 150);
        assert_eq!(p.int_from(150), 100);
        let (buf, bs) = p.buffer_size_to(101);
        assert_eq!(bs, 2); assert!(buf >= 101 && buf % 2 == 0);
    }
    #[test]
    fn output_and_desktop() {
        let mut o = GwlOutput::default();
        o.size_native = [3200, 2400]; o.scale = 2;
        assert_eq!(o.logical_size(), [1600, 1200]);
        o.transform = 1;
        assert_eq!(o.logical_size(), [1200, 1600]);
        assert_eq!(CurrentDesktopType::from_env_value("GNOME"), CurrentDesktopType::Gnome);
        assert_eq!(CurrentDesktopType::from_env_value("KDE"), CurrentDesktopType::Kde);
    }
    #[test]
    fn clipboard_and_dbus() {
        let mut s = SystemWayland::new(false);
        assert_eq!(s.init(), Success::Success);
        s.put_clipboard("hi", false); s.put_clipboard("sel", true);
        assert_eq!(s.get_clipboard(false), "hi");
        assert_eq!(s.get_clipboard(true), "sel");
        s.dbus_event_push(DbusEvent::CursorSize(32));
        s.dbus_events_handle_pending();
        assert_eq!(s.preferences_cursor_size_get(), 32);
    }
}
