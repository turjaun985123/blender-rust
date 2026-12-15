//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemWayland.cc`.
//!
//! The Wayland back-end: registry/globals, seats (pointer/keyboard/touch/
//! tablet), cursor, clipboard & primary selection, IME, key repeat, CSD
//! margins, DBus events and the `GHOST_SystemWayland` methods. Protocol
//! objects are stand-in handles; every compositor/xkb/DBus call is recorded
//! as an action instead of executed. Event *logic* (frame accumulation,
//! scroll smoothing, depressed-key diffing, mime choice, scaling) is real.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemWayland.cc";
pub const ORIGINAL_LINES: u32 = 11718;
pub const STATUS: &str = "written-partial: wl_*/xdg_*/zwp_*/xkb/DBus protocol objects are stand-ins and calls recorded as actions; per-listener CSD/tablet/touch handler bodies condensed into seat state machines; dynload, memfd/shm buffer plumbing and background event thread omitted";

pub const FRACTIONAL_DENOMINATOR: i32 = 120;
pub const DEFAULT_CURSOR_SIZE: i32 = 24;
pub const DBUS_INITIAL_TIMEOUT_MS: i32 = 100;
pub const DBUS_EVENTS_DEFAULT_SIZE: usize = 8;
pub const SMOOTH_AS_DISCRETE_STEPS: i32 = 2400;
pub const MIME_TEXT_PLAIN: &str = "text/plain";
pub const MIME_TEXT_UTF8: &str = "text/plain;charset=utf-8";
pub const MIME_TEXT_URI_LIST: &str = "text/uri-list";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { #[default] Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WindowState { #[default] Normal = 0, Maximized = 1, Minimized = 2, FullScreen = 3 }

/// Desktop quirk selector (GNOME confine / KDE tablet hacks in original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DesktopType { #[default] Other, Gnome, Kde }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DesktopQuirks {
    pub gnome_confine_hack: bool, pub kde_tablet_hidden_cursor_hack: bool,
    pub kde_vulkan_ungrab_cursor_hack: bool, pub gnome_motion_missing_time_hack: bool,
}
impl DesktopQuirks {
    pub fn for_desktop(d: DesktopType) -> Self {
        match d {
            DesktopType::Gnome => Self { gnome_confine_hack: true,
                gnome_motion_missing_time_hack: true, ..Self::default() },
            DesktopType::Kde => Self { kde_tablet_hidden_cursor_hack: true,
                kde_vulkan_ungrab_cursor_hack: true, ..Self::default() },
            DesktopType::Other => Self::default(),
        }
    }
}

/* ---------------- small helpers ---------------- */

pub fn round_up_u32(x: u32, multiple: u32) -> u32 {
    if multiple == 0 { return x; }
    ((x + multiple - 1) / multiple) * multiple
}
/// Straight RGBA (packed u32) -> premultiplied, per channel.
pub fn rgba_straight_to_premul(rgba: u32) -> u32 {
    let a = (rgba >> 24) & 0xFF;
    if a == 0xFF { return rgba; }
    if a == 0 { return 0; }
    let mut out = a << 24;
    for shift in [0u32, 8, 16] {
        let c = (rgba >> shift) & 0xFF;
        out |= ((c * a + 127) / 255) << shift;
    }
    out
}
pub fn rgba_straight_to_premul_inverted(rgba: u32) -> u32 {
    // Same, with red/blue swapped (BGRA shm formats).
    let swapped = (rgba & 0xFF00_FF00) | ((rgba & 0xFF) << 16) | ((rgba >> 16) & 0xFF);
    rgba_straight_to_premul(swapped)
}
pub fn sub_abs_u64(a: u64, b: u64) -> u64 { if a >= b { a - b } else { b - a } }
/// 64-bit microsecond timestamp pair -> milliseconds.
pub fn ms_from_utime_pair(hi: u32, lo: u32) -> u64 {
    (((hi as u64) << 32) | lo as u64) / 1000
}
pub fn locale_from_env<'a>(lc_all: Option<&'a str>, lang: Option<&'a str>) -> &'a str {
    match lc_all { Some(s) if !s.is_empty() => s,
        _ => match lang { Some(s) if !s.is_empty() => s, _ => "C" } }
}
pub fn cursor_size_from_env(value: Option<&str>) -> Option<i32> {
    value.and_then(|v| v.trim().parse::<i32>().ok()).filter(|&s| s > 0)
}
/// Clamp a bound global's version into the supported range.
pub fn iface_version_clamp(version: u32, min: u32, max: u32) -> u32 {
    version.clamp(min, max)
}
pub fn string_elem_split_by_delim<'a>(haystack: &'a str, delim: char) -> Vec<&'a str> {
    haystack.split(delim).filter(|s| !s.is_empty()).collect()
}
/// Split a uri-list payload into file URIs (CRLF lines, `#` comments skipped).
pub fn clipboard_uri_ranges(data: &str) -> Vec<String> {
    data.lines().map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.strip_prefix("file://").unwrap_or(l).to_string())
        .collect()
}
/// shm format -> bytes per pixel (0 = unknown).
pub fn shm_format_size(format: u32) -> usize {
    match format { 0 | 1 => 4, 2 => 3, _ => 0 } // argb8888/xrgb8888, rgb888-ish
}

/* ---------------- modifiers / keys ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModIndex { Shift = 0, Ctrl, Alt, Super, NumLock, CapsLock }
pub const MOD_INDEX_NUM: usize = 6;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModifierInfo { pub name: &'static str, pub index: ModIndex }
pub const MODIFIER_INFO_TABLE: [ModifierInfo; MOD_INDEX_NUM] = [
    ModifierInfo { name: "Shift", index: ModIndex::Shift },
    ModifierInfo { name: "Control", index: ModIndex::Ctrl },
    ModifierInfo { name: "Mod1", index: ModIndex::Alt },
    ModifierInfo { name: "Mod4", index: ModIndex::Super },
    ModifierInfo { name: "Mod2", index: ModIndex::NumLock },
    ModifierInfo { name: "Lock", index: ModIndex::CapsLock },
];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierKeys {
    pub left_shift: bool, pub right_shift: bool, pub left_ctrl: bool,
    pub right_ctrl: bool, pub left_alt: bool, pub right_alt: bool, pub os_key: bool,
}
impl ModifierKeys {
    pub fn any_shift(&self) -> bool { self.left_shift || self.right_shift }
    pub fn any_ctrl(&self) -> bool { self.left_ctrl || self.right_ctrl }
    pub fn any_alt(&self) -> bool { self.left_alt || self.right_alt }
}

/// Subset of the xkb keysym -> GHOST key map (printable + common specials).
pub fn xkb_map_gkey(sym: u32) -> i32 {
    match sym {
        0xFF1B => 27,                    // Escape
        0xFF09 | 0xFE20 => 9,            // Tab / ISO_Left_Tab
        0xFF0D | 0xFF8D => 13,           // Return / KP_Enter
        0xFF08 => 8,                     // BackSpace
        0xFFFF => 127,                   // Delete
        0xFF50 => 0x100, 0xFF57 => 0x101, // Home, End
        0xFF55 => 0x102, 0xFF56 => 0x103, // Prior, Next
        0xFF51 => 0x104, 0xFF53 => 0x105, // Left, Right
        0xFF52 => 0x106, 0xFF54 => 0x107, // Up, Down
        0xFFE1 | 0xFFE2 => 0x110,        // Shift L/R
        0xFFE3 | 0xFFE4 => 0x111,        // Control L/R
        0xFFE9 | 0xFFEA => 0x112,        // Alt L/R
        0xFFEB | 0xFFEC => 0x113,        // Super L/R
        0xFFE5 => 0x114,                 // Caps_Lock
        0xFF7F => 0x115,                 // Num_Lock
        0xFFBE..=0xFFC9 => 0x120 + (sym - 0xFFBE) as i32, // F1..F12
        0x20..=0x7E => sym as i32,       // printable ASCII
        _ => -1,
    }
}
/// Fall back to scan-code mapping for non-Latin layouts.
pub fn xkb_map_gkey_or_scan_code(sym: u32, key: u32) -> i32 {
    let g = xkb_map_gkey(sym);
    if g >= 0 { return g; }
    // evdev keycode + 8 == xkb keycode; rough letter-row fallback.
    match key { 16..=25 => (b'q' + (key - 16) as u8) as i32,
                30..=38 => (b'a' + (key - 30) as u8) as i32,
                44..=50 => (b'z' + (key - 44) as u8) as i32, _ => -1 }
}

/* ---------------- buffers / cursor ---------------- */

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SimpleBuffer { pub data: Vec<u8> }
impl SimpleBuffer {
    pub fn set_from_string(&mut self, s: &str) { self.data = s.as_bytes().to_vec(); }
    pub fn free_data(&mut self) { self.data.clear(); }
    pub fn as_str(&self) -> &str { std::str::from_utf8(&self.data).unwrap_or("") }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CursorShape { pub ghost_shape: i32, pub wl_shape: Option<u32>, pub name: &'static str }
/// GHOST standard cursor -> wp_cursor_shape name (subset, order-stable).
pub fn cursor_shape_name(ghost_shape: i32) -> Option<&'static str> {
    Some(match ghost_shape {
        0 => "default", 1 => "text", 2 => "crosshair", 3 => "move",
        4 => "ns-resize", 5 => "ew-resize", 6 => "nwse-resize",
        7 => "nesw-resize", 8 => "not-allowed", 9 => "wait",
        10 => "progress", 11 => "pointer", 12 => "grab", 13 => "grabbing",
        _ => return None,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub visible: bool, pub shape: i32, pub size: i32, pub buffer_scale: i32,
    pub custom_rgba: Option<(Vec<u32>, i32, i32, i32, i32)>, // px,w,h,hot x,y
    pub surface_id: u64,
}
impl Default for Cursor {
    fn default() -> Self {
        Self { visible: true, shape: 0, size: DEFAULT_CURSOR_SIZE,
               buffer_scale: 1, custom_rgba: None, surface_id: 0 }
    }
}
impl Cursor {
    pub fn buffer_scale_calc(&self, output_scale: i32) -> i32 { output_scale.max(1) }
    pub fn set_size(&mut self, size: i32) { if size > 0 { self.size = size; } }
}

/* ---------------- tablet ---------------- */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabletToolType { #[default] Pen, Eraser, Brush, Pencil, Airbrush, Finger, Mouse, Lens }
pub fn tablet_tool_map_type(wp_type: u32) -> TabletToolType {
    match wp_type { 0x140 => TabletToolType::Pen, 0x141 => TabletToolType::Eraser,
        0x142 => TabletToolType::Brush, 0x143 => TabletToolType::Pencil,
        0x144 => TabletToolType::Airbrush, 0x145 => TabletToolType::Finger,
        0x146 => TabletToolType::Mouse, 0x147 => TabletToolType::Lens,
        _ => TabletToolType::Pen }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabletEventKind { #[default] None, ProximityIn, ProximityOut, Down, Up, Motion, Button }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TabletTool {
    pub tool_type: TabletToolType, pub proximity: bool, pub down: bool,
    pub x: f64, pub y: f64, pub pressure: f64, pub distance: f64,
    pub tilt: (f64, f64), pub rotation: f64, pub wheel: i32,
    pub buttons: u32, pub pending: TabletEventKind, pub window_id: u64,
}
impl TabletTool {
    pub fn frame_event_add(&mut self, kind: TabletEventKind) { self.pending = kind; }
    pub fn frame_event_reset(&mut self) { self.pending = TabletEventKind::None; }
    pub fn proximity_in(&mut self, window: u64) {
        self.proximity = true; self.window_id = window;
        self.frame_event_add(TabletEventKind::ProximityIn);
    }
    pub fn proximity_out(&mut self) {
        self.proximity = false; self.down = false;
        self.frame_event_add(TabletEventKind::ProximityOut);
    }
    pub fn pressure_normalized(&self) -> f64 { self.pressure.clamp(0.0, 1.0) }
}

/* ---------------- data offer / source (clipboard & DnD) ---------------- */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum DndAction { #[default] None = 0, Copy = 1, Move = 2, Ask = 4 }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataOffer {
    pub mime_types: Vec<String>, pub source_actions: u32,
    pub preferred_action: DndAction, pub accepted_mime: Option<String>,
}
impl DataOffer {
    pub fn offer(&mut self, mime: &str) {
        if !self.mime_types.iter().any(|m| m == mime) { self.mime_types.push(mime.to_string()); }
    }
    /// Preferred mime in the original's order: utf8 text, plain, uri-list.
    pub fn preferred_mime(&self) -> Option<&str> {
        for want in [MIME_TEXT_UTF8, MIME_TEXT_PLAIN, MIME_TEXT_URI_LIST] {
            if let Some(m) = self.mime_types.iter().find(|m| m.as_str() == want) {
                return Some(m.as_str());
            }
        }
        self.mime_types.first().map(|m| m.as_str())
    }
    pub fn has_image(&self) -> bool {
        self.mime_types.iter().any(|m| m.starts_with("image/"))
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataSource {
    pub mime_types: Vec<String>, pub buffer: SimpleBuffer,
    pub cancelled: bool, pub dnd_finished: bool, pub action: DndAction,
}
impl DataSource {
    pub fn new_text(text: &str) -> Self {
        let mut s = Self { mime_types: vec![MIME_TEXT_UTF8.into(), MIME_TEXT_PLAIN.into()],
                           ..Self::default() };
        s.buffer.set_from_string(text); s
    }
    pub fn send(&self, mime: &str) -> Option<&[u8]> {
        if self.mime_types.iter().any(|m| m == mime) { Some(&self.buffer.data) } else { None }
    }
    pub fn cancelled(&mut self) { self.cancelled = true; self.buffer.free_data(); }
}

/* ---------------- seat state ---------------- */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyRepeatPayload { pub key: u32, pub sym: u32, pub utf8: [u8; 8], pub window_id: u64 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyRepeat {
    pub rate: i32, pub delay: i32, pub active: bool, pub payload: KeyRepeatPayload,
}
impl KeyRepeat {
    pub fn timer_add(&mut self, payload: KeyRepeatPayload) {
        if self.rate > 0 { self.active = true; self.payload = payload; }
    }
    pub fn timer_remove(&mut self) { self.active = false; }
    pub fn cancel(&mut self) { self.timer_remove(); }
    /// Interval between repeats once the initial delay elapsed.
    pub fn interval_ms(&self) -> Option<u64> {
        if self.rate > 0 { Some((1000 / self.rate).max(1) as u64) } else { None }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GrabMode { #[default] None, Normal, Wrap, Confine }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeatStateGrab {
    pub mode: GrabMode, pub init_xy: (i32, i32), pub wrap_bounds: Option<(i32, i32, i32, i32)>,
    pub software_cursor: bool,
}
impl SeatStateGrab {
    pub fn use_software_display(&self, quirks: DesktopQuirks) -> bool {
        self.software_cursor || (self.mode == GrabMode::Confine && quirks.gnome_confine_hack)
    }
    pub fn wrap_position(&self, x: i32, y: i32) -> (i32, i32) {
        match self.wrap_bounds {
            Some((l, t, r, b)) if r > l && b > t => {
                (l + (x - l).rem_euclid(r - l), t + (y - t).rem_euclid(b - t))
            }
            _ => (x, y),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerEventKind {
    #[default] None, Enter, Leave, Motion,
    ButtonLeftDown, ButtonLeftUp, ButtonMiddleDown, ButtonMiddleUp,
    ButtonRightDown, ButtonRightUp, Button4Down, Button4Up,
    Button5Down, Button5Up, Button6Down, Button6Up,
}
pub const POINTER_EVENT_NUM: usize = 16;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeatStatePointerEvents {
    pub kinds: Vec<PointerEventKind>, pub xy: (f64, f64), pub time_ms: u32,
}
impl SeatStatePointerEvents {
    pub fn frame_event_add(&mut self, kind: PointerEventKind) { self.kinds.push(kind); }
    pub fn frame_event_reset(&mut self) { self.kinds.clear(); }
}

/// Smooth scroll accumulated into discrete steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SmoothAsDiscrete { pub accum: f64 }
impl SmoothAsDiscrete {
    pub fn add(&mut self, value: f64) -> i32 {
        self.accum += value * f64::from(SMOOTH_AS_DISCRETE_STEPS) / 10.0;
        let steps = (self.accum / f64::from(SMOOTH_AS_DISCRETE_STEPS)).trunc() as i32;
        self.accum -= f64::from(steps * SMOOTH_AS_DISCRETE_STEPS);
        steps
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum AxisSource { #[default] Wheel = 0, Finger = 1, Continuous = 2, WheelTilt = 3 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SeatStatePointerScroll {
    pub axis: [f64; 2], pub discrete: [i32; 2], pub value120: [i32; 2],
    pub source: AxisSource, pub smooth: [SmoothAsDiscrete; 2],
}
impl SeatStatePointerScroll {
    pub fn reset(&mut self) { *self = Self::default(); }
    pub fn axis_index(axis: u32) -> Option<usize> { match axis { 0 => Some(0), 1 => Some(1), _ => None } }
}

/// Fixed-point value scaled by window scale, tracking rounded deltas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScaledFixed { pub value: i32, pub scale_fractional: i32 }
impl ScaledFixed {
    pub fn add_and_calc_rounded_delta(&mut self, delta_fixed: i32) -> i32 {
        let before = self.rounded();
        self.value += delta_fixed;
        self.rounded() - before
    }
    pub fn rounded(&self) -> i32 {
        let denom = FRACTIONAL_DENOMINATOR * 256;
        ((i64::from(self.value) * i64::from(self.scale_fractional.max(1))) / i64::from(denom)) as i32
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GesturePinch {
    pub active: bool, pub fingers: u32, pub scale: f64, pub rotation: f64,
    pub dx: f64, pub dy: f64,
}
impl GesturePinch {
    pub fn begin(&mut self, fingers: u32) { *self = Self { active: true, fingers, scale: 1.0, ..Self::default() }; }
    pub fn update(&mut self, dx: f64, dy: f64, scale: f64, rotation: f64) {
        self.dx += dx; self.dy += dy; self.scale = scale; self.rotation += rotation;
    }
    pub fn end(&mut self, cancelled: bool) { self.active = false; if cancelled { self.scale = 1.0; } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GestureSwipe { pub active: bool, pub fingers: u32, pub dx: f64, pub dy: f64 }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeatStateKeyboard {
    pub focus_window: u64, pub keymap_format: u32, pub keymap_size: u32,
    pub modifiers_depressed: u32, pub modifiers_latched: u32,
    pub modifiers_locked: u32, pub group: u32, pub repeat: KeyRepeat,
}
/// Keys currently depressed, diffed on focus change to synthesise releases.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyboardDepressedState { pub keys: Vec<u32> }
impl KeyboardDepressedState {
    pub fn reset(&mut self) { self.keys.clear(); }
    pub fn key_event(&mut self, key: u32, down: bool) {
        if down { if !self.keys.contains(&key) { self.keys.push(key); } }
        else { self.keys.retain(|&k| k != key); }
    }
    /// (pressed, released) moving from `self` to `next`.
    pub fn diff(&self, next: &KeyboardDepressedState) -> (Vec<u32>, Vec<u32>) {
        (next.keys.iter().copied().filter(|k| !self.keys.contains(k)).collect(),
         self.keys.iter().copied().filter(|k| !next.keys.contains(k)).collect())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XdgDecorSystem { pub manager_bound: bool, pub prefer_server_side: bool }
impl XdgDecorSystem {
    pub fn destroy(&mut self) { self.manager_bound = false; }
    pub fn use_window_frame(&self) -> bool { self.manager_bound }
    pub fn use_csd(&self) -> bool { !self.manager_bound || !self.prefer_server_side }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrimarySelection {
    pub offer: Option<DataOffer>, pub source: Option<DataSource>,
}
impl PrimarySelection {
    pub fn discard_offer(&mut self) { self.offer = None; }
    pub fn discard_source(&mut self) { self.source = None; }
    pub fn set_text(&mut self, text: &str) { self.source = Some(DataSource::new_text(text)); }
    pub fn text(&self) -> Option<&str> { self.source.as_ref().map(|s| s.buffer.as_str()) }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeatIme {
    pub active: bool, pub window_id: u64, pub rect: (i32, i32, i32, i32),
    pub preedit: String, pub commit: String, pub surrounding: String,
    pub cursor: i32, pub anchor: i32,
}
impl SeatIme {
    pub fn full_reset(&mut self) { *self = Self::default(); }
    pub fn result_reset(&mut self) { self.commit.clear(); }
    pub fn preedit_reset(&mut self) { self.preedit.clear(); self.cursor = 0; self.anchor = 0; }
    pub fn rect_reset(&mut self) { self.rect = (0, 0, 0, 0); }
    pub fn begin(&mut self, window: u64, rect: (i32, i32, i32, i32)) {
        self.active = true; self.window_id = window; self.rect = rect;
    }
    pub fn end(&mut self) { self.active = false; self.preedit_reset(); }
    pub fn delete_surrounding(&mut self, before: usize, after: usize) {
        let cur = (self.cursor.max(0) as usize).min(self.surrounding.len());
        let start = cur.saturating_sub(before);
        let end = (cur + after).min(self.surrounding.len());
        if start < end && self.surrounding.is_char_boundary(start) && self.surrounding.is_char_boundary(end) {
            self.surrounding.replace_range(start..end, "");
            self.cursor = start as i32;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TouchPoint { pub id: i32, pub x: f64, pub y: f64, pub window_id: u64, pub down: bool }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeatStatePointer {
    pub focus_window: u64, pub xy: (f64, f64), pub buttons: u32,
    pub events: SeatStatePointerEvents, pub scroll: SeatStatePointerScroll,
    pub grab: SeatStateGrab, pub pinch: GesturePinch, pub swipe: GestureSwipe,
    pub relative_xy: (f64, f64), pub last_serial: u32, pub last_time_ms: u32,
}
impl SeatStatePointer {
    pub fn enter(&mut self, window: u64, x: f64, y: f64, serial: u32) {
        self.focus_window = window; self.xy = (x, y); self.last_serial = serial;
        self.events.frame_event_add(PointerEventKind::Enter);
    }
    pub fn leave(&mut self) {
        self.focus_window = 0; self.buttons = 0;
        self.events.frame_event_add(PointerEventKind::Leave);
    }
    pub fn motion(&mut self, x: f64, y: f64, time_ms: u32) {
        self.xy = (x, y); self.last_time_ms = time_ms;
        self.events.frame_event_add(PointerEventKind::Motion);
    }
    pub fn button(&mut self, button: u32, down: bool, serial: u32) {
        self.last_serial = serial;
        let bit = 1u32 << button.min(30);
        if down { self.buttons |= bit; } else { self.buttons &= !bit; }
    }
    pub fn frame(&mut self) -> Vec<PointerEventKind> {
        let kinds = self.events.kinds.clone();
        self.events.frame_event_reset();
        kinds
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seat {
    pub id: u64, pub name: String, pub capabilities: u32,
    pub pointer: Option<SeatStatePointer>, pub keyboard: Option<SeatStateKeyboard>,
    pub touch: Vec<TouchPoint>, pub tablet_tools: Vec<TabletTool>,
    pub cursor: Cursor, pub ime: SeatIme,
    pub depressed: KeyboardDepressedState,
    pub data_offer: Option<DataOffer>, pub primary: PrimarySelection,
    pub multitouch: bool,
}
impl Seat {
    pub const CAP_POINTER: u32 = 1;
    pub const CAP_KEYBOARD: u32 = 2;
    pub const CAP_TOUCH: u32 = 4;
    pub fn new(id: u64) -> Self { Self { id, ..Self::default() } }
    pub fn handle_capabilities(&mut self, caps: u32) {
        self.capabilities = caps;
        if caps & Self::CAP_POINTER != 0 && self.pointer.is_none() {
            self.pointer = Some(SeatStatePointer::default());
        }
        if caps & Self::CAP_POINTER == 0 { self.pointer = None; }
        if caps & Self::CAP_KEYBOARD != 0 && self.keyboard.is_none() {
            self.keyboard = Some(SeatStateKeyboard::default());
        }
        if caps & Self::CAP_KEYBOARD == 0 {
            self.keyboard = None; self.depressed.reset();
        }
        if caps & Self::CAP_TOUCH == 0 { self.touch.clear(); }
    }
    pub fn handle_name(&mut self, name: &str) { self.name = name.to_string(); }
    pub fn pointer_active(&self) -> Option<&SeatStatePointer> { self.pointer.as_ref() }
    pub fn modifiers(&self) -> ModifierKeys {
        // Depressed modifier mask bits follow MODIFIER_INFO_TABLE order.
        let mask = self.keyboard.as_ref().map(|k| k.modifiers_depressed).unwrap_or(0);
        ModifierKeys {
            left_shift: mask & 1 != 0, right_shift: false,
            left_ctrl: mask & 2 != 0, right_ctrl: false,
            left_alt: mask & 4 != 0, right_alt: false,
            os_key: mask & 8 != 0,
        }
    }
    pub fn buttons(&self) -> (bool, bool, bool) {
        let b = self.pointer.as_ref().map(|p| p.buttons).unwrap_or(0);
        (b & 1 != 0, b & 2 != 0, b & 4 != 0)
    }
    pub fn cursor_visible_set(&mut self, visible: bool) { self.cursor.visible = visible; }
    pub fn cursor_size_set(&mut self, size: i32) { self.cursor.set_size(size); }
    pub fn touch_down(&mut self, id: i32, window: u64, x: f64, y: f64) {
        self.touch.retain(|t| t.id != id);
        self.touch.push(TouchPoint { id, x, y, window_id: window, down: true });
    }
    pub fn touch_up(&mut self, id: i32) { self.touch.retain(|t| t.id != id); }
    pub fn touch_cancel(&mut self) { self.touch.clear(); }
}

/* ---------------- registry / display ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryInterface {
    Compositor, Subcompositor, XdgWmBase, DecorationManager, OutputManager,
    Output, ColorManager, Seat, Shm, DataDeviceManager, TabletManager,
    RelativePointerManager, PointerConstraints, PointerGestures, Activation,
    ToplevelIconManager, FractionalScaleManager, Viewporter,
    PrimarySelectionManager, TextInputManager, CursorShapeManager,
}
impl RegistryInterface {
    pub fn from_string(name: &str) -> Option<Self> {
        Some(match name {
            "wl_compositor" => Self::Compositor,
            "wl_subcompositor" => Self::Subcompositor,
            "xdg_wm_base" => Self::XdgWmBase,
            "zxdg_decoration_manager_v1" => Self::DecorationManager,
            "zxdg_output_manager_v1" => Self::OutputManager,
            "wl_output" => Self::Output,
            "wp_color_manager_v1" => Self::ColorManager,
            "wl_seat" => Self::Seat,
            "wl_shm" => Self::Shm,
            "wl_data_device_manager" => Self::DataDeviceManager,
            "zwp_tablet_manager_v2" => Self::TabletManager,
            "zwp_relative_pointer_manager_v1" => Self::RelativePointerManager,
            "zwp_pointer_constraints_v1" => Self::PointerConstraints,
            "zwp_pointer_gestures_v1" => Self::PointerGestures,
            "xdg_activation_v1" => Self::Activation,
            "xdg_toplevel_icon_manager_v1" => Self::ToplevelIconManager,
            "wp_fractional_scale_manager_v1" => Self::FractionalScaleManager,
            "wp_viewporter" => Self::Viewporter,
            "zwp_primary_selection_device_manager_v1" => Self::PrimarySelectionManager,
            "zwp_text_input_manager_v3" => Self::TextInputManager,
            "wp_cursor_shape_manager_v1" => Self::CursorShapeManager,
            _ => return None,
        })
    }
    pub fn slot_max() -> usize { 21 }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryEntry {
    pub name: u32, pub interface: RegistryInterface, pub version: u32,
    pub user_data: u64, pub bound_version: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayTimestamp { pub base_ms: u64, pub last_input_ms: u32, pub offset_ms: i64 }
impl DisplayTimestamp {
    /// Input (u32 ms) -> system ms, unwrapping around the base.
    pub fn ms_from_input_time(&mut self, timestamp: u32) -> u64 {
        let diff = timestamp.wrapping_sub(self.last_input_ms) as i32 as i64;
        self.last_input_ms = timestamp;
        self.offset_ms += diff;
        (self.base_ms as i64 + self.offset_ms).max(0) as u64
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    pub id: u64, pub size_native: [i32; 2], pub size_mm: [i32; 2],
    pub size_logical: [i32; 2], pub has_size_logical: bool,
    pub position_logical: [i32; 2], pub transform: i32, pub scale: i32,
    pub scale_fractional: i32, pub has_scale_fractional: bool,
    pub make: String, pub model: String, pub name: String, pub description: String,
}
impl Output {
    pub fn logical_size(&self) -> [i32; 2] {
        if self.has_size_logical { return self.size_logical; }
        let s = self.scale.max(1);
        let (w, h) = (self.size_native[0] / s, self.size_native[1] / s);
        if self.transform % 2 == 1 { [h, w] } else { [w, h] }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction {
    Connect, Disconnect, Roundtrip, Dispatch, Flush, BindGlobal, UnbindGlobal,
    CreateWindow, CreateContext, DisposeContext, SetCursorShape, HideCursor,
    ShowCursor, PutClipboard, PutPrimarySelection, ReadDataOffer, ImeBegin,
    ImeEnd, StartEventThread, StopEventThread, ReportError, PongPing,
    UpdateToplevelIcon, WarpCursor, GrabCursor, UngrabCursor,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Display {
    pub connected: bool, pub registry: Vec<RegistryEntry>,
    pub seats: Vec<Seat>, pub active_seat: Option<u64>,
    pub outputs: Vec<Output>, pub decor: XdgDecorSystem,
    pub timestamp: DisplayTimestamp, pub desktop: DesktopType,
    pub quirks: DesktopQuirks, pub color_features: u32,
    pub clipboard: String, pub clipboard_image: Option<(Vec<u32>, i32, i32)>,
    pub event_thread_running: bool, pub actions: Vec<RecordedAction>,
}
impl Display {
    pub fn registry_entry_add(&mut self, name: u32, interface: RegistryInterface,
                              version: u32, user_data: u64) {
        self.registry.retain(|e| e.name != name);
        self.registry.push(RegistryEntry { name, interface, version, user_data,
            bound_version: iface_version_clamp(version, 1, version.max(1)) });
        self.actions.push(RecordedAction::BindGlobal);
    }
    pub fn registry_entry_remove_by_name(&mut self, name: u32) -> bool {
        let before = self.registry.len();
        self.registry.retain(|e| e.name != name);
        if self.registry.len() != before {
            self.actions.push(RecordedAction::UnbindGlobal); true
        } else { false }
    }
    pub fn registry_entry_remove_by_interface(&mut self, iface: RegistryInterface) -> bool {
        let before = self.registry.len();
        self.registry.retain(|e| e.interface != iface);
        self.registry.len() != before
    }
    pub fn registry_entry_remove_all(&mut self) { self.registry.clear(); }
    pub fn has_interface(&self, iface: RegistryInterface) -> bool {
        self.registry.iter().any(|e| e.interface == iface)
    }
    pub fn seat_index(&self, seat_id: u64) -> Option<usize> {
        self.seats.iter().position(|s| s.id == seat_id)
    }
    pub fn seat_active_get(&self) -> Option<&Seat> {
        self.active_seat.and_then(|id| self.seats.iter().find(|s| s.id == id))
            .or_else(|| self.seats.first())
    }
    pub fn seat_active_set(&mut self, seat_id: u64) -> bool {
        if self.seat_index(seat_id).is_some() { self.active_seat = Some(seat_id); true }
        else { false }
    }
    pub fn destroy(&mut self) {
        self.registry_entry_remove_all();
        self.seats.clear(); self.outputs.clear(); self.connected = false;
        self.actions.push(RecordedAction::Disconnect);
    }
}

/* ---------------- system ---------------- */

#[derive(Clone, Debug, PartialEq)]
pub enum GhostEvent {
    Key { window: u64, key: i32, down: bool, utf8: String },
    Button { window: u64, button: i32, down: bool, x: i32, y: i32 },
    Cursor { window: u64, x: i32, y: i32 },
    Wheel { window: u64, dx: i32, dy: i32 },
    DragDrop { window: u64, text: String },
    Tablet { window: u64, pressure: f64 },
    WindowClose { window: u64 },
}

#[derive(Clone, Debug)]
pub struct SystemWayland {
    pub background: bool, pub display: Display,
    pub events: Vec<GhostEvent>, pub pending_events: Vec<GhostEvent>,
    pub cursor_shape: i32, pub cursor_visible: bool,
    pub multitouch_gestures: bool, pub preferences_cursor_size: i32,
    pub next_window_id: u64, pub next_context_id: u64, pub windows: Vec<u64>,
    pub now_ms: u64, pub actions: Vec<RecordedAction>,
}
impl Default for SystemWayland { fn default() -> Self { Self::new(true) } }
impl SystemWayland {
    pub fn new(background: bool) -> Self {
        Self { background, display: Display::default(), events: Vec::new(),
            pending_events: Vec::new(), cursor_shape: 0, cursor_visible: true,
            multitouch_gestures: false, preferences_cursor_size: DEFAULT_CURSOR_SIZE,
            next_window_id: 1, next_context_id: 1, windows: Vec::new(), now_ms: 0,
            actions: Vec::new() }
    }
    pub fn init(&mut self) -> Success {
        if self.background { return Success::Failure; }
        self.display.connected = true;
        self.actions.push(RecordedAction::Connect);
        self.actions.push(RecordedAction::Roundtrip);
        Success::Success
    }
    pub fn display_destroy_and_free_all(&mut self) { self.display.destroy(); }
    pub fn process_events(&mut self, _wait: bool) -> bool {
        self.actions.push(RecordedAction::Dispatch);
        self.actions.push(RecordedAction::Flush);
        self.events.append(&mut self.pending_events);
        true
    }
    pub fn set_console_window_state(&mut self, _action: i32) -> bool { false }
    pub fn get_modifier_keys(&self) -> ModifierKeys {
        self.display.seat_active_get().map(|s| s.modifiers()).unwrap_or_default()
    }
    pub fn get_buttons(&self) -> (bool, bool, bool) {
        self.display.seat_active_get().map(|s| s.buttons()).unwrap_or_default()
    }
    pub fn put_clipboard(&mut self, buffer: &str, selection: bool) {
        if selection {
            if let Some(seat) = self.display.seats.first_mut() {
                seat.primary.set_text(buffer);
            }
            self.actions.push(RecordedAction::PutPrimarySelection);
        } else {
            self.display.clipboard = buffer.to_string();
            self.actions.push(RecordedAction::PutClipboard);
        }
    }
    pub fn get_clipboard(&self, selection: bool) -> String {
        if selection {
            self.display.seat_active_get()
                .and_then(|s| s.primary.text().map(|t| t.to_string()))
                .unwrap_or_default()
        } else { self.display.clipboard.clone() }
    }
    pub fn has_clipboard_image(&self) -> Success {
        let offer_image = self.display.seat_active_get()
            .and_then(|s| s.data_offer.as_ref()).map(|o| o.has_image()).unwrap_or(false);
        if self.display.clipboard_image.is_some() || offer_image { Success::Success }
        else { Success::Failure }
    }
    pub fn get_clipboard_image(&self) -> Option<(Vec<u32>, i32, i32)> {
        self.display.clipboard_image.clone()
    }
    pub fn put_clipboard_image(&mut self, rgba: Vec<u32>, w: i32, h: i32) -> Success {
        if w <= 0 || h <= 0 || rgba.len() < (w * h) as usize { return Success::Failure; }
        self.display.clipboard_image = Some((rgba, w, h)); Success::Success
    }
    pub fn get_num_displays(&self) -> u8 { self.display.outputs.len().min(255) as u8 }
    pub fn get_milli_seconds(&self) -> u64 { self.now_ms }
    pub fn ms_from_input_time(&mut self, timestamp: u32) -> u64 {
        self.display.timestamp.ms_from_input_time(timestamp)
    }
    pub fn get_cursor_position(&self) -> (i32, i32) {
        self.display.seat_active_get()
            .and_then(|s| s.pointer.as_ref())
            .map(|p| (p.xy.0 as i32, p.xy.1 as i32)).unwrap_or((0, 0))
    }
    pub fn set_cursor_position(&mut self, x: i32, y: i32) -> Success {
        // No global warp on Wayland; tracked for client-relative use.
        if let Some(seat) = self.display.seats.first_mut() {
            if let Some(p) = seat.pointer.as_mut() { p.xy = (f64::from(x), f64::from(y)); }
        }
        self.actions.push(RecordedAction::WarpCursor); Success::Success
    }
    pub fn get_cursor_preferred_logical_size(&self) -> u32 {
        self.preferences_cursor_size.max(1) as u32
    }
    pub fn main_display_dimensions(&self) -> (u32, u32) {
        match self.display.outputs.first() {
            Some(o) => { let s = o.logical_size(); (s[0].max(0) as u32, s[1].max(0) as u32) }
            None => (0, 0),
        }
    }
    pub fn all_display_dimensions(&self) -> (u32, u32) {
        let (mut r, mut b) = (0i32, 0i32);
        for o in &self.display.outputs {
            let s = o.logical_size();
            r = r.max(o.position_logical[0] + s[0]);
            b = b.max(o.position_logical[1] + s[1]);
        }
        (r.max(0) as u32, b.max(0) as u32)
    }
    pub fn create_offscreen_context(&mut self) -> u64 {
        let id = self.next_context_id; self.next_context_id += 1;
        self.actions.push(RecordedAction::CreateContext); id
    }
    pub fn dispose_context(&mut self, _ctx: u64) -> Success {
        self.actions.push(RecordedAction::DisposeContext); Success::Success
    }
    pub fn create_window(&mut self, _title: &str, _state: WindowState) -> u64 {
        let id = self.next_window_id; self.next_window_id += 1;
        self.windows.push(id);
        self.actions.push(RecordedAction::CreateWindow); id
    }
    pub fn get_capabilities(&self) -> u32 {
        let mut caps = 1u32; // clipboard image
        if self.display.has_interface(RegistryInterface::PrimarySelectionManager) { caps |= 2; }
        if self.display.has_interface(RegistryInterface::CursorShapeManager) { caps |= 4; }
        if self.display.has_interface(RegistryInterface::FractionalScaleManager) { caps |= 8; }
        if self.display.has_interface(RegistryInterface::ColorManager) { caps |= 16; }
        if self.display.has_interface(RegistryInterface::TabletManager) { caps |= 32; }
        if self.display.has_interface(RegistryInterface::TextInputManager) { caps |= 64; }
        caps
    }
    pub fn set_multitouch_gestures(&mut self, use_gestures: bool) {
        self.multitouch_gestures = use_gestures;
        for seat in &mut self.display.seats { seat.multitouch = use_gestures; }
    }
    pub fn cursor_shape_set(&mut self, shape: i32) -> Success {
        if cursor_shape_name(shape).is_none() && shape >= 0 { return Success::Failure; }
        self.cursor_shape = shape;
        self.actions.push(RecordedAction::SetCursorShape); Success::Success
    }
    pub fn cursor_shape_check(&self, shape: i32) -> Success {
        if cursor_shape_name(shape).is_some() { Success::Success } else { Success::Failure }
    }
    pub fn cursor_visibility_set(&mut self, visible: bool) -> Success {
        self.cursor_visible = visible;
        self.actions.push(if visible { RecordedAction::ShowCursor } else { RecordedAction::HideCursor });
        Success::Success
    }
    pub fn cursor_grab_use_software_display_get(&self, mode: GrabMode) -> bool {
        SeatStateGrab { mode, ..SeatStateGrab::default() }
            .use_software_display(self.display.quirks)
    }
    pub fn window_cursor_grab_set(&mut self, mode: GrabMode, init_xy: (i32, i32)) -> bool {
        if let Some(seat) = self.display.seats.first_mut() {
            if let Some(p) = seat.pointer.as_mut() {
                p.grab.mode = mode; p.grab.init_xy = init_xy;
                p.grab.software_cursor = self.cursor_grab_use_software_display_get(mode);
            }
        }
        self.actions.push(if mode == GrabMode::None {
            RecordedAction::UngrabCursor } else { RecordedAction::GrabCursor });
        true
    }
    pub fn use_window_frame_get(&self) -> bool { self.display.decor.use_window_frame() }
    pub fn use_window_frame_csd_get(&self) -> bool { self.display.decor.use_csd() }
    pub fn preferences_cursor_size_get(&self) -> i32 { self.preferences_cursor_size }
    pub fn xdg_app_id_get() -> &'static str { "org.blender.Blender" }
    pub fn supports_color_manager_feature_windows_scrgb(&self) -> bool {
        self.display.color_features & 1 != 0
    }
    pub fn supports_color_manager_extended_srgb_linear(&self) -> bool {
        self.display.color_features & 2 != 0
    }
    pub fn ime_begin(&mut self, window: u64, rect: (i32, i32, i32, i32)) {
        if let Some(seat) = self.display.seats.first_mut() { seat.ime.begin(window, rect); }
        self.actions.push(RecordedAction::ImeBegin);
    }
    pub fn ime_end(&mut self, _window: u64) {
        if let Some(seat) = self.display.seats.first_mut() { seat.ime.end(); }
        self.actions.push(RecordedAction::ImeEnd);
    }
    pub fn push_event_maybe_pending(&mut self, event: GhostEvent, from_thread: bool) -> Success {
        if from_thread { self.pending_events.push(event); } else { self.events.push(event); }
        Success::Success
    }
    pub fn seat_active_set(&mut self, seat_id: u64) { self.display.seat_active_set(seat_id); }
    pub fn output_unref(&mut self, output_id: u64) -> bool {
        let before = self.display.outputs.len();
        self.display.outputs.retain(|o| o.id != output_id);
        self.display.outputs.len() != before
    }
    pub fn window_surface_unref(&mut self, window_id: u64) -> bool {
        let before = self.windows.len();
        self.windows.retain(|&w| w != window_id);
        self.windows.len() != before
    }
    pub fn shell_handle_ping(&mut self, _serial: u32) {
        self.actions.push(RecordedAction::PongPing);
    }
    pub fn display_report_error_if_set(&mut self) -> bool {
        if !self.display.connected {
            self.actions.push(RecordedAction::ReportError); true
        } else { false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helpers() {
        assert_eq!(round_up_u32(5, 4), 8);
        assert_eq!(rgba_straight_to_premul(0xFF112233), 0xFF112233);
        assert_eq!(rgba_straight_to_premul(0x00FFFFFF), 0);
        assert_eq!(ms_from_utime_pair(0, 1_500_000), 1500);
        assert_eq!(clipboard_uri_ranges("file:///tmp/a\r\n# note\r\nfile:///tmp/b"),
                   vec!["/tmp/a".to_string(), "/tmp/b".to_string()]);
        assert_eq!(cursor_size_from_env(Some("32")), Some(32));
        assert_eq!(cursor_size_from_env(Some("x")), None);
    }
    #[test]
    fn keys_and_mime() {
        assert_eq!(xkb_map_gkey(0xFF1B), 27);
        assert_eq!(xkb_map_gkey(b'a' as u32), b'a' as i32);
        assert_eq!(xkb_map_gkey_or_scan_code(0x6C1, 38), b'l' as i32);
        let mut offer = DataOffer::default();
        offer.offer(MIME_TEXT_PLAIN); offer.offer(MIME_TEXT_UTF8);
        assert_eq!(offer.preferred_mime(), Some(MIME_TEXT_UTF8));
    }
    #[test]
    fn seat_pointer_frame_and_scroll() {
        let mut seat = Seat::new(1);
        seat.handle_capabilities(Seat::CAP_POINTER | Seat::CAP_KEYBOARD);
        let p = seat.pointer.as_mut().unwrap();
        p.enter(7, 10.0, 20.0, 1);
        p.motion(11.0, 21.0, 100);
        p.button(0, true, 2);
        assert_eq!(p.frame().len(), 2);
        assert_eq!(seat.buttons(), (true, false, false));
        let mut smooth = SmoothAsDiscrete::default();
        assert_eq!(smooth.add(10.0), 1);
    }
    #[test]
    fn depressed_diff_and_registry() {
        let mut a = KeyboardDepressedState::default();
        a.key_event(30, true); a.key_event(31, true);
        let mut b = KeyboardDepressedState::default();
        b.key_event(31, true); b.key_event(32, true);
        assert_eq!(a.diff(&b), (vec![32], vec![30]));
        let mut d = Display::default();
        d.registry_entry_add(1, RegistryInterface::Seat, 7, 0);
        assert!(d.has_interface(RegistryInterface::Seat));
        assert!(d.registry_entry_remove_by_name(1));
        assert_eq!(RegistryInterface::from_string("wl_seat"), Some(RegistryInterface::Seat));
    }
    #[test]
    fn system_flow() {
        let mut s = SystemWayland::new(false);
        assert_eq!(s.init(), Success::Success);
        s.display.seats.push(Seat::new(1));
        s.put_clipboard("clip", false);
        s.put_clipboard("sel", true);
        assert_eq!(s.get_clipboard(false), "clip");
        assert_eq!(s.get_clipboard(true), "sel");
        assert_eq!(s.cursor_shape_check(0), Success::Success);
        assert_eq!(s.cursor_shape_check(999), Success::Failure);
        let mut ts = DisplayTimestamp { base_ms: 1000, last_input_ms: u32::MAX - 10, offset_ms: 0 };
        assert_eq!(ts.ms_from_input_time(5), 1016);
    }
    #[test]
    fn grab_wrap_and_ime() {
        let grab = SeatStateGrab { mode: GrabMode::Wrap,
            wrap_bounds: Some((0, 0, 100, 50)), ..SeatStateGrab::default() };
        assert_eq!(grab.wrap_position(105, -5), (5, 45));
        let mut ime = SeatIme::default();
        ime.surrounding = "hello".into(); ime.cursor = 5;
        ime.delete_surrounding(2, 0);
        assert_eq!(ime.surrounding, "hel");
    }
}
