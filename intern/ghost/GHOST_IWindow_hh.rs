//! Conversion of upstream Blender file `intern/ghost/GHOST_IWindow.hh`.
//!
//! Window interface: drawing context, title/path, decoration styles,
//! bounds/size, coordinate conversion, state/order, buffer swap, cursor
//! shape/grab/visibility, DPI/native pixel size, HDR, IME hooks.
//! Ghost convention: window logic over a stand-in; OS calls recorded as
//! actions, never executed. Enum values verified in `GHOST_Types.hh`.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_IWindow.hh";
pub const ORIGINAL_LINES: u32 = 407;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Success { Failure = 0, Success = 1 }
impl Success {
    pub fn is_success(self) -> bool { self == Success::Success }
    pub fn from_bool(ok: bool) -> Self {
        if ok { Success::Success } else { Success::Failure }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DrawingContextType { None = 0, OpenGl = 1, D3d = 2, Metal = 3, Vulkan = 4 }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum WindowState { Normal = 0, Maximized = 1, Minimized = 2, FullScreen = 3 }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum WindowOrder { Top = 0, Bottom = 1 }

/// `GHOST_TGrabCursorMode`; software cursor needed only for `Wrap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GrabCursorMode { Disable = 0, Normal = 1, Wrap = 2, Hide = 3 }
impl GrabCursorMode {
    pub fn needs_software_cursor_for_warp(self) -> bool {
        self == GrabCursorMode::Wrap
    }
}

/// `GHOST_TAxisFlag`.
pub mod axis_flag {
    pub const NONE: i32 = 0;
    pub const X: i32 = 1 << 0;
    pub const Y: i32 = 1 << 1;
}
/// `GHOST_TWindowDecorationStyleFlags`.
pub mod decoration_style {
    pub const NONE: i32 = 0;
    pub const COLORED_TITLE_BAR: i32 = 1 << 0;
}
/// `GHOST_TWindowTiledFlag`.
pub mod tiled_flag {
    pub const NONE: i32 = 0;
    pub const LEFT: i32 = 1 << 0;
    pub const RIGHT: i32 = 1 << 1;
    pub const TOP: i32 = 1 << 2;
    pub const BOTTOM: i32 = 1 << 3;
}

/// `GHOST_TStandardCursor`, verified order; `NUM_CURSORS` = Custom + 1 = 46.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum StandardCursor {
    Default = 0, RightArrow = 1, LeftArrow = 2, Info = 3, Destroy = 4,
    Help = 5, Wait = 6, Text = 7, Crosshair = 8, CrosshairA = 9,
    CrosshairB = 10, CrosshairC = 11, Pencil = 12, UpArrow = 13,
    DownArrow = 14, VerticalSplit = 15, HorizontalSplit = 16, Eraser = 17,
    Knife = 18, Eyedropper = 19, ZoomIn = 20, ZoomOut = 21, Move = 22,
    NsewScroll = 23, NsScroll = 24, EwScroll = 25, Stop = 26, UpDown = 27,
    LeftRight = 28, TopSide = 29, BottomSide = 30, LeftSide = 31,
    RightSide = 32, TopLeftCorner = 33, TopRightCorner = 34,
    BottomRightCorner = 35, BottomLeftCorner = 36, Copy = 37,
    LeftHandle = 38, RightHandle = 39, BothHandles = 40, HandOpen = 41,
    HandClosed = 42, HandPoint = 43, Blade = 44, Slip = 45, Custom = 46,
}
pub const NUM_STANDARD_CURSORS: i32 = StandardCursor::Custom as i32 + 1;

/// Rectangle stand-in (see `GHOST_Rect.hh`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub l: i32, pub t: i32, pub r: i32, pub b: i32 }
impl Rect {
    pub const fn new(l: i32, t: i32, r: i32, b: i32) -> Self { Self { l, t, r, b } }
    pub const fn width(&self) -> i32 { self.r - self.l }
    pub const fn height(&self) -> i32 { self.b - self.t }
}

/// `GHOST_WindowDecorationStyleSettings`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DecorationStyleSettings {
    pub colored_title_bar_bg_color: [f32; 3],
}
/// `GHOST_WindowHDRInfo`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindowHdrInfo {
    pub hdr_enabled: bool,
    pub wide_gamut_enabled: bool,
    pub sdr_white_level: f32,
}
/// Stand-in `GHOST_CursorBitmapRef` / custom-cursor payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CursorBitmap {
    pub data: Vec<u8>,
    pub data_size: [i32; 2],
    pub hot_spot: [i32; 2],
}
pub type ContextId = u64;
pub type UserDataId = u64;
/// `GHOST_CursorGenerator` stand-in: generator fn id + user data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CursorGenerator {
    pub generate_fn_id: u64,
    pub user_data: UserDataId,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WindowAction {
    SetTitle(String),
    SetPath(String),
    ApplyDecorationStyle,
    SetClientSize(u32, u32),
    SetState(WindowState),
    SetModifiedState(bool),
    SetOrder(WindowOrder),
    SwapBufferAcquire,
    SwapBufferRelease,
    SetSwapInterval(i32),
    ActivateDrawingContext,
    Invalidate,
    SetProgressBar(f32),
    EndProgressBar,
    SetCursorShape(StandardCursor),
    SetCustomCursorShape,
    SetCursorVisibility(bool),
    SetCursorGrab(GrabCursorMode),
    BeginIme { x: i32, y: i32, w: i32, h: i32, completed: bool },
    EndIme,
}

/// `GHOST_IWindow` interface. Defaults match upstream inline defaults:
/// `set_cursor_grab` succeeds, `has_alpha` false, tiled edges none.
pub trait IWindow {
    fn valid(&self) -> bool;
    fn drawing_context_type(&self) -> DrawingContextType;
    fn set_drawing_context_type(&mut self, ty: DrawingContextType) -> Success;
    fn drawing_context(&self) -> Option<ContextId>;
    fn set_title(&mut self, title: &str);
    fn title(&self) -> &str;
    fn set_path(&mut self, filepath: &str);
    fn decoration_style_flags(&self) -> i32;
    fn set_decoration_style_flags(&mut self, flags: i32);
    fn set_decoration_style_settings(&mut self, settings: DecorationStyleSettings);
    fn apply_decoration_style(&mut self) -> Success;
    fn window_bounds(&self) -> Rect;
    fn client_bounds(&self) -> Rect;
    fn set_client_width(&mut self, width: u32) -> Success;
    fn set_client_height(&mut self, height: u32) -> Success;
    fn set_client_size(&mut self, width: u32, height: u32) -> Success;
    fn screen_to_client(&self, x: i32, y: i32) -> (i32, i32);
    fn client_to_screen(&self, x: i32, y: i32) -> (i32, i32);
    fn set_accept_drag_operation(&mut self, can_accept: bool);
    fn state(&self) -> WindowState;
    fn set_state(&mut self, state: WindowState) -> Success;
    fn set_modified_state(&mut self, unsaved_changes: bool) -> Success;
    fn set_order(&mut self, order: WindowOrder) -> Success;
    fn swap_buffer_acquire(&mut self) -> Success;
    fn swap_buffer_release(&mut self) -> Success;
    fn set_swap_interval(&mut self, interval: i32) -> Success;
    fn swap_interval(&self) -> Option<i32>;
    fn activate_drawing_context(&mut self) -> Success;
    fn default_framebuffer(&self) -> u32;
    /// Vulkan swap-chain format/size (upstream `WITH_VULKAN_BACKEND`).
    fn vulkan_swap_chain_format(&self) -> Option<(i32, u32, u32)> { None }
    fn invalidate(&mut self) -> Success;
    fn user_data(&self) -> UserDataId;
    fn set_user_data(&mut self, user_data: UserDataId);
    fn is_dialog(&self) -> bool;
    fn set_progress_bar(&mut self, progress: f32) -> Success;
    fn end_progress_bar(&mut self) -> Success;
    fn cursor_shape(&self) -> StandardCursor;
    fn set_cursor_shape(&mut self, shape: StandardCursor) -> Success;
    /// (mode, axis flag, bounds, use software cursor)
    fn cursor_grab_state(&self) -> (GrabCursorMode, i32, Rect, bool);
    fn has_cursor_shape(&self, shape: StandardCursor) -> Success;
    fn set_custom_cursor_shape(
        &mut self, bitmap: &[u8], mask: &[u8], size: [i32; 2],
        hot_spot: [i32; 2], can_invert_color: bool,
    ) -> Success;
    fn set_custom_cursor_generator(&mut self, gen: Option<CursorGenerator>) -> Success;
    fn cursor_bitmap(&self) -> Option<CursorBitmap>;
    fn cursor_visibility(&self) -> bool;
    fn set_cursor_visibility(&mut self, visible: bool) -> Success;
    fn set_cursor_grab(
        &mut self, _mode: GrabCursorMode, _wrap_axis: i32,
        _bounds: Option<Rect>, _mouse_ungrab_xy: [i32; 2],
    ) -> Success {
        Success::Success
    }
    fn native_pixel_size(&self) -> f32;
    fn dpi_hint(&self) -> u16;
    fn has_alpha(&self) -> bool { false }
    fn tiled_edges(&self) -> i32 { tiled_flag::NONE }
    fn hdr_info(&self) -> WindowHdrInfo;
    /// IME hooks (upstream `WITH_INPUT_IME`).
    fn begin_ime(&mut self, _x: i32, _y: i32, _w: i32, _h: i32, _completed: bool) {}
    fn end_ime(&mut self) {}
}

/// Stand-in window: full state + recorded actions.
#[derive(Clone, Debug)]
pub struct FakeWindow {
    pub valid: bool,
    pub context_type: DrawingContextType,
    pub context: Option<ContextId>,
    pub title: String,
    pub path: String,
    pub decoration_flags: i32,
    pub decoration_settings: DecorationStyleSettings,
    /// Client bounds; window bounds add `frame_insets` (l, t, r, b).
    pub client: Rect,
    pub frame_insets: [i32; 4],
    pub accept_drag: bool,
    pub state: WindowState,
    pub modified: bool,
    pub order: WindowOrder,
    pub swap_interval: i32,
    pub framebuffer: u32,
    pub user_data: UserDataId,
    pub dialog: bool,
    pub progress: Option<f32>,
    pub cursor: StandardCursor,
    pub custom_cursor: Option<CursorBitmap>,
    pub cursor_generator: Option<CursorGenerator>,
    pub cursor_visible: bool,
    pub grab_mode: GrabCursorMode,
    pub grab_axis: i32,
    pub grab_bounds: Rect,
    pub native_pixel_size: f32,
    pub dpi_hint: u16,
    pub alpha: bool,
    pub tiled: i32,
    pub hdr: WindowHdrInfo,
    pub ime_active: bool,
    pub actions: Vec<WindowAction>,
}
impl Default for FakeWindow {
    fn default() -> Self {
        Self {
            valid: true,
            context_type: DrawingContextType::OpenGl,
            context: Some(1),
            title: String::new(),
            path: String::new(),
            decoration_flags: decoration_style::NONE,
            decoration_settings: DecorationStyleSettings::default(),
            client: Rect::new(0, 0, 1280, 720),
            frame_insets: [0; 4],
            accept_drag: false,
            state: WindowState::Normal,
            modified: false,
            order: WindowOrder::Top,
            swap_interval: 1,
            framebuffer: 0,
            user_data: 0,
            dialog: false,
            progress: None,
            cursor: StandardCursor::Default,
            custom_cursor: None,
            cursor_generator: None,
            cursor_visible: true,
            grab_mode: GrabCursorMode::Disable,
            grab_axis: axis_flag::NONE,
            grab_bounds: Rect::default(),
            native_pixel_size: 1.0,
            dpi_hint: 96,
            alpha: false,
            tiled: tiled_flag::NONE,
            hdr: WindowHdrInfo::default(),
            ime_active: false,
            actions: Vec::new(),
        }
    }
}
impl IWindow for FakeWindow {
    fn valid(&self) -> bool { self.valid }
    fn drawing_context_type(&self) -> DrawingContextType { self.context_type }
    fn set_drawing_context_type(&mut self, ty: DrawingContextType) -> Success {
        self.context_type = ty;
        Success::from_bool(ty != DrawingContextType::None || self.context.is_none())
    }
    fn drawing_context(&self) -> Option<ContextId> { self.context }
    fn set_title(&mut self, title: &str) {
        self.title = title.into();
        self.actions.push(WindowAction::SetTitle(title.into()));
    }
    fn title(&self) -> &str { &self.title }
    fn set_path(&mut self, filepath: &str) {
        self.path = filepath.into();
        self.actions.push(WindowAction::SetPath(filepath.into()));
    }
    fn decoration_style_flags(&self) -> i32 { self.decoration_flags }
    fn set_decoration_style_flags(&mut self, flags: i32) { self.decoration_flags = flags; }
    fn set_decoration_style_settings(&mut self, s: DecorationStyleSettings) {
        self.decoration_settings = s;
    }
    fn apply_decoration_style(&mut self) -> Success {
        self.actions.push(WindowAction::ApplyDecorationStyle);
        Success::Success
    }
    fn window_bounds(&self) -> Rect {
        let [l, t, r, b] = self.frame_insets;
        Rect::new(self.client.l - l, self.client.t - t,
                  self.client.r + r, self.client.b + b)
    }
    fn client_bounds(&self) -> Rect { self.client }
    fn set_client_width(&mut self, w: u32) -> Success {
        self.set_client_size(w, self.client.height().max(0) as u32)
    }
    fn set_client_height(&mut self, h: u32) -> Success {
        self.set_client_size(self.client.width().max(0) as u32, h)
    }
    fn set_client_size(&mut self, w: u32, h: u32) -> Success {
        if w == 0 || h == 0 {
            return Success::Failure;
        }
        self.client.r = self.client.l + w as i32;
        self.client.b = self.client.t + h as i32;
        self.actions.push(WindowAction::SetClientSize(w, h));
        Success::Success
    }
    fn screen_to_client(&self, x: i32, y: i32) -> (i32, i32) {
        (x - self.client.l, y - self.client.t)
    }
    fn client_to_screen(&self, x: i32, y: i32) -> (i32, i32) {
        (x + self.client.l, y + self.client.t)
    }
    fn set_accept_drag_operation(&mut self, can_accept: bool) {
        self.accept_drag = can_accept;
    }
    fn state(&self) -> WindowState { self.state }
    fn set_state(&mut self, state: WindowState) -> Success {
        self.state = state;
        self.actions.push(WindowAction::SetState(state));
        Success::Success
    }
    fn set_modified_state(&mut self, unsaved: bool) -> Success {
        self.modified = unsaved;
        self.actions.push(WindowAction::SetModifiedState(unsaved));
        Success::Success
    }
    fn set_order(&mut self, order: WindowOrder) -> Success {
        self.order = order;
        self.actions.push(WindowAction::SetOrder(order));
        Success::Success
    }
    fn swap_buffer_acquire(&mut self) -> Success {
        self.actions.push(WindowAction::SwapBufferAcquire);
        Success::from_bool(self.valid)
    }
    fn swap_buffer_release(&mut self) -> Success {
        self.actions.push(WindowAction::SwapBufferRelease);
        Success::from_bool(self.valid)
    }
    fn set_swap_interval(&mut self, interval: i32) -> Success {
        self.swap_interval = interval;
        self.actions.push(WindowAction::SetSwapInterval(interval));
        Success::Success
    }
    fn swap_interval(&self) -> Option<i32> { Some(self.swap_interval) }
    fn activate_drawing_context(&mut self) -> Success {
        self.actions.push(WindowAction::ActivateDrawingContext);
        Success::from_bool(self.context.is_some())
    }
    fn default_framebuffer(&self) -> u32 { self.framebuffer }
    fn invalidate(&mut self) -> Success {
        self.actions.push(WindowAction::Invalidate);
        Success::Success
    }
    fn user_data(&self) -> UserDataId { self.user_data }
    fn set_user_data(&mut self, user_data: UserDataId) { self.user_data = user_data; }
    fn is_dialog(&self) -> bool { self.dialog }
    fn set_progress_bar(&mut self, progress: f32) -> Success {
        self.progress = Some(progress.clamp(0.0, 1.0));
        self.actions.push(WindowAction::SetProgressBar(progress));
        Success::Success
    }
    fn end_progress_bar(&mut self) -> Success {
        self.progress = None;
        self.actions.push(WindowAction::EndProgressBar);
        Success::Success
    }
    fn cursor_shape(&self) -> StandardCursor { self.cursor }
    fn set_cursor_shape(&mut self, shape: StandardCursor) -> Success {
        self.cursor = shape;
        self.actions.push(WindowAction::SetCursorShape(shape));
        Success::Success
    }
    fn cursor_grab_state(&self) -> (GrabCursorMode, i32, Rect, bool) {
        (self.grab_mode, self.grab_axis, self.grab_bounds,
         self.grab_mode.needs_software_cursor_for_warp())
    }
    fn has_cursor_shape(&self, shape: StandardCursor) -> Success {
        Success::from_bool(shape != StandardCursor::Custom
            || self.custom_cursor.is_some() || self.cursor_generator.is_some())
    }
    fn set_custom_cursor_shape(
        &mut self, bitmap: &[u8], _mask: &[u8], size: [i32; 2],
        hot_spot: [i32; 2], _can_invert_color: bool,
    ) -> Success {
        if size[0] <= 0 || size[1] <= 0 {
            return Success::Failure;
        }
        self.custom_cursor = Some(CursorBitmap {
            data: bitmap.to_vec(), data_size: size, hot_spot,
        });
        self.cursor = StandardCursor::Custom;
        self.actions.push(WindowAction::SetCustomCursorShape);
        Success::Success
    }
    fn set_custom_cursor_generator(&mut self, gen: Option<CursorGenerator>) -> Success {
        self.cursor_generator = gen;
        Success::Success
    }
    fn cursor_bitmap(&self) -> Option<CursorBitmap> { self.custom_cursor.clone() }
    fn cursor_visibility(&self) -> bool { self.cursor_visible }
    fn set_cursor_visibility(&mut self, visible: bool) -> Success {
        self.cursor_visible = visible;
        self.actions.push(WindowAction::SetCursorVisibility(visible));
        Success::Success
    }
    fn set_cursor_grab(
        &mut self, mode: GrabCursorMode, wrap_axis: i32,
        bounds: Option<Rect>, _mouse_ungrab_xy: [i32; 2],
    ) -> Success {
        self.grab_mode = mode;
        self.grab_axis = wrap_axis;
        if let Some(b) = bounds { self.grab_bounds = b; }
        self.actions.push(WindowAction::SetCursorGrab(mode));
        Success::Success
    }
    fn native_pixel_size(&self) -> f32 { self.native_pixel_size }
    fn dpi_hint(&self) -> u16 { self.dpi_hint }
    fn has_alpha(&self) -> bool { self.alpha }
    fn tiled_edges(&self) -> i32 { self.tiled }
    fn hdr_info(&self) -> WindowHdrInfo { self.hdr }
    fn begin_ime(&mut self, x: i32, y: i32, w: i32, h: i32, completed: bool) {
        self.ime_active = true;
        self.actions.push(WindowAction::BeginIme { x, y, w, h, completed });
    }
    fn end_ime(&mut self) {
        self.ime_active = false;
        self.actions.push(WindowAction::EndIme);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_values() {
        assert_eq!(NUM_STANDARD_CURSORS, 47);
        assert_eq!(StandardCursor::Custom as i32, 46);
        assert_eq!(WindowState::FullScreen as i32, 3);
        assert!(GrabCursorMode::Wrap.needs_software_cursor_for_warp());
        assert!(!GrabCursorMode::Normal.needs_software_cursor_for_warp());
    }
    #[test]
    fn window_logic() {
        let mut w = FakeWindow::default();
        w.client = Rect::new(100, 50, 900, 650);
        w.frame_insets = [8, 30, 8, 8];
        assert_eq!(w.window_bounds(), Rect::new(92, 20, 908, 658));
        assert_eq!(w.screen_to_client(100, 50), (0, 0));
        assert_eq!(w.client_to_screen(0, 0), (100, 50));
        assert_eq!(w.set_client_size(0, 10), Success::Failure);
        assert_eq!(w.set_client_width(1024), Success::Success);
        assert_eq!(w.client.width(), 1024);
        w.set_title("Blender");
        assert_eq!(w.title(), "Blender");
        assert_eq!(w.has_cursor_shape(StandardCursor::Custom), Success::Failure);
        assert_eq!(w.set_custom_cursor_shape(&[0; 4], &[0; 4], [2, 2], [0, 0], false),
                   Success::Success);
        assert_eq!(w.cursor_shape(), StandardCursor::Custom);
        assert_eq!(w.set_cursor_grab(GrabCursorMode::Wrap, axis_flag::X, None, [0, 0]),
                   Success::Success);
        assert!(w.cursor_grab_state().3);
        assert_eq!(w.set_progress_bar(1.5), Success::Success);
        assert_eq!(w.progress, Some(1.0));
        assert_eq!(w.end_progress_bar(), Success::Success);
        assert_eq!(w.progress, None);
        assert!(!w.has_alpha() && w.tiled_edges() == tiled_flag::NONE);
    }
}
