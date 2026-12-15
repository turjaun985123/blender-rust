//! Conversion of upstream Blender file `intern/ghost/GHOST_Types.hh`.
//!
//! All GHOST core types: enums (verified values), event payloads, context/GPU params, CSD, Vulkan and XR structs over stand-in handles.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_Types.hh";
pub const ORIGINAL_LINES: u32 = 1449;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }

pub type UserDataId = u64;
pub type BacktraceFn = fn(&mut String);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CursorBitmapRef { pub data: Vec<u8>, pub data_size: [i32; 2], pub hot_spot: [i32; 2] }
pub type CursorGenerateFn = fn(cursor_size: i32, cursor_size_max: i32) -> Option<CursorBitmapRef>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CursorGenerator { pub generate_fn: Option<CursorGenerateFn>, pub user_data: UserDataId }
pub type IconGenerateFn = fn(window: u64, pixels: &mut [u8], icon_size: i32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconGenerator { pub generate_fn: Option<IconGenerateFn>, pub user_data: UserDataId }
pub mod gpu_flags { pub const STEREO_VISUAL: i32 = 1 << 0; pub const DEBUG_CONTEXT: i32 = 1 << 1; pub const VSYNC_IS_OVERRIDDEN: i32 = 1 << 2; pub const NO_HW_RAYTRACING: i32 = 1 << 3; }
pub mod dialog_options { pub const WARNING: i32 = 1 << 0; pub const ERROR: i32 = 1 << 1; }
pub mod capability {
    pub const CURSOR_WARP: i32 = 1 << 0; pub const WINDOW_POSITION: i32 = 1 << 1;
    pub const CLIPBOARD_PRIMARY: i32 = 1 << 2; pub const GPU_READ_FRONT_BUFFER: i32 = 1 << 3;
    pub const CLIPBOARD_IMAGE: i32 = 1 << 4; pub const DESKTOP_SAMPLE: i32 = 1 << 5;
    pub const INPUT_IME: i32 = 1 << 6; pub const TRACKPAD_PHYSICAL_DIRECTION: i32 = 1 << 7;
    pub const WINDOW_DECORATION_STYLES: i32 = 1 << 8; pub const KEYBOARD_HYPER_KEY: i32 = 1 << 9;
    pub const CURSOR_RGBA: i32 = 1 << 10; pub const CURSOR_GENERATOR: i32 = 1 << 11;
    pub const MULTI_MONITOR_PLACEMENT: i32 = 1 << 12; pub const WINDOW_PATH: i32 = 1 << 13;
    pub const WINDOW_DECORATION_SERVER_SIDE: i32 = 1 << 14;
    pub const ALL: i32 = CURSOR_WARP | WINDOW_POSITION | CLIPBOARD_PRIMARY | GPU_READ_FRONT_BUFFER
        | CLIPBOARD_IMAGE | DESKTOP_SAMPLE | INPUT_IME | TRACKPAD_PHYSICAL_DIRECTION
        | WINDOW_DECORATION_STYLES | KEYBOARD_HYPER_KEY | CURSOR_RGBA | CURSOR_GENERATOR
        | MULTI_MONITOR_PLACEMENT | WINDOW_PATH | WINDOW_DECORATION_SERVER_SIDE;
}
/// GHOST_TTabletMode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TabletMode {
    None = 0,
    Stylus,
    Eraser,
}
/// GHOST_TTabletAPI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TabletApi {
    Automatic = 0,
    WinPointer,
    Wintab,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabletData { pub active: TabletMode, pub pressure: f32, pub x_tilt: f32, pub y_tilt: f32 }
pub const TABLET_DATA_NONE: TabletData = TabletData { active: TabletMode::None, pressure: 1.0, x_tilt: 0.0, y_tilt: 0.0 };
/// GHOST_TVisibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Visibility {
    NotVisible = 0,
    PartiallyVisible,
    FullyVisible,
}
pub const FIRE_TIME_NEVER: u32 = 0xFFFF_FFFF;
/// GHOST_TModifierKey; NUM sentinel = 10.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ModifierKey {
    LeftShift = 0,
    RightShift = 1,
    LeftAlt = 2,
    RightAlt = 3,
    LeftControl = 4,
    RightControl = 5,
    LeftOs = 6,
    RightOs = 7,
    LeftHyper = 8,
    RightHyper = 9,
}
pub const MODIFIER_KEY_NUM: i32 = 10;
pub mod window_tiled { pub const NONE: i32 = 0; pub const LEFT: i32 = 1 << 0; pub const RIGHT: i32 = 1 << 1; pub const TOP: i32 = 1 << 2; pub const BOTTOM: i32 = 1 << 3; }
/// GHOST_TWindowState.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum WindowState {
    Normal = 0,
    Maximized = 1,
    Minimized = 2,
    FullScreen = 3,
}
/// GHOST_TConsoleWindowState.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ConsoleWindowState {
    Hide = 0,
    Show,
    Toggle,
    HideForNonConsoleLaunch,
}
/// GHOST_TWindowOrder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum WindowOrder {
    Top = 0,
    Bottom,
}
/// GHOST_TDrawingContextType (all backends listed; upstream values are build-conditional after None).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DrawingContextType {
    None = 0,
    OpenGl,
    D3d,
    Metal,
    Vulkan,
}
/// GHOST_TButton.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Button {
    None = -1,
    Left,
    Middle,
    Right,
    Button4,
    Button5,
    Button6,
    Button7,
}
pub const BUTTON_NUM: i32 = 7;
/// GHOST_TEventType (NDOF entries included; upstream shifts later values when NDOF is off).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum EventType {
    Unknown = 0,
    CursorMove = 1,
    ButtonDown = 2,
    ButtonUp = 3,
    Wheel = 4,
    Trackpad = 5,
    NdofMotion = 6,
    NdofButton = 7,
    KeyDown = 8,
    KeyUp = 9,
    QuitRequest = 10,
    WindowClose = 11,
    WindowActivate = 12,
    WindowDeactivate = 13,
    WindowUpdate = 14,
    WindowUpdateDecor = 15,
    WindowSize = 16,
    WindowMove = 17,
    WindowDpiHintChanged = 18,
    DraggingEntered = 19,
    DraggingUpdated = 20,
    DraggingExited = 21,
    DraggingDropDone = 22,
    OpenMainFile = 23,
    NativeResolutionChange = 24,
    ImeCompositionStart = 25,
    ImeComposition = 26,
    ImeCompositionEnd = 27,
}
pub const NUM_EVENT_TYPES: i32 = 28;
/// GHOST_TStandardCursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum StandardCursor {
    Default = 0,
    RightArrow = 1,
    LeftArrow = 2,
    Info = 3,
    Destroy = 4,
    Help = 5,
    Wait = 6,
    Text = 7,
    Crosshair = 8,
    CrosshairA = 9,
    CrosshairB = 10,
    CrosshairC = 11,
    Pencil = 12,
    UpArrow = 13,
    DownArrow = 14,
    VerticalSplit = 15,
    HorizontalSplit = 16,
    Eraser = 17,
    Knife = 18,
    Eyedropper = 19,
    ZoomIn = 20,
    ZoomOut = 21,
    Move = 22,
    NsewScroll = 23,
    NsScroll = 24,
    EwScroll = 25,
    Stop = 26,
    UpDown = 27,
    LeftRight = 28,
    TopSide = 29,
    BottomSide = 30,
    LeftSide = 31,
    RightSide = 32,
    TopLeftCorner = 33,
    TopRightCorner = 34,
    BottomRightCorner = 35,
    BottomLeftCorner = 36,
    Copy = 37,
    LeftHandle = 38,
    RightHandle = 39,
    BothHandles = 40,
    HandOpen = 41,
    HandClosed = 42,
    HandPoint = 43,
    Blade = 44,
    Slip = 45,
    Custom = 46,
}
pub const STANDARD_CURSOR_FIRST: i32 = 0;
pub const STANDARD_CURSOR_NUM: i32 = 47;
/// GHOST_TKey.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Key {
    Unknown = -1,
    BackSpace = 0,
    Tab = 1,
    Linefeed = 2,
    Clear = 3,
    Enter = 13,
    Esc = 27,
    Space = 32,
    Quote = 39,
    Comma = 44,
    Minus = 45,
    Plus = 43,
    Period = 46,
    Slash = 47,
    Key0 = 48,
    Key1 = 49,
    Key2 = 50,
    Key3 = 51,
    Key4 = 52,
    Key5 = 53,
    Key6 = 54,
    Key7 = 55,
    Key8 = 56,
    Key9 = 57,
    Semicolon = 59,
    Equal = 61,
    A = 65,
    B = 66,
    C = 67,
    D = 68,
    E = 69,
    F = 70,
    G = 71,
    H = 72,
    I = 73,
    J = 74,
    K = 75,
    L = 76,
    M = 77,
    N = 78,
    O = 79,
    P = 80,
    Q = 81,
    R = 82,
    S = 83,
    T = 84,
    U = 85,
    V = 86,
    W = 87,
    X = 88,
    Y = 89,
    Z = 90,
    LeftBracket = 91,
    RightBracket = 93,
    Backslash = 92,
    AccentGrave = 96,
    LeftShift = 256,
    RightShift = 257,
    LeftControl = 258,
    RightControl = 259,
    LeftAlt = 260,
    RightAlt = 261,
    LeftOs = 262,
    RightOs = 263,
    LeftHyper = 264,
    RightHyper = 265,
    GrLess = 266,
    App = 267,
    CapsLock = 268,
    NumLock = 269,
    ScrollLock = 270,
    LeftArrow = 271,
    RightArrow = 272,
    UpArrow = 273,
    DownArrow = 274,
    PrintScreen = 275,
    Pause = 276,
    Insert = 277,
    Delete = 278,
    Home = 279,
    End = 280,
    UpPage = 281,
    DownPage = 282,
    Numpad0 = 283,
    Numpad1 = 284,
    Numpad2 = 285,
    Numpad3 = 286,
    Numpad4 = 287,
    Numpad5 = 288,
    Numpad6 = 289,
    Numpad7 = 290,
    Numpad8 = 291,
    Numpad9 = 292,
    NumpadPeriod = 293,
    NumpadEnter = 294,
    NumpadPlus = 295,
    NumpadMinus = 296,
    NumpadAsterisk = 297,
    NumpadSlash = 298,
    F1 = 299,
    F2 = 300,
    F3 = 301,
    F4 = 302,
    F5 = 303,
    F6 = 304,
    F7 = 305,
    F8 = 306,
    F9 = 307,
    F10 = 308,
    F11 = 309,
    F12 = 310,
    F13 = 311,
    F14 = 312,
    F15 = 313,
    F16 = 314,
    F17 = 315,
    F18 = 316,
    F19 = 317,
    F20 = 318,
    F21 = 319,
    F22 = 320,
    F23 = 321,
    F24 = 322,
    MediaPlay = 323,
    MediaStop = 324,
    MediaFirst = 325,
    MediaLast = 326,
}

pub const KEY_MODIFIER_MIN: i32 = 0x100;
pub const KEY_MODIFIER_MAX: i32 = 0x109;
pub const KEY_MODIFIER_NUM: i32 = KEY_MODIFIER_MAX - KEY_MODIFIER_MIN + 1;
pub fn key_modifier_to_index(key: i32) -> u32 { (key - KEY_MODIFIER_MIN) as u32 }
pub fn key_modifier_from_index(index: u32) -> i32 { index as i32 + KEY_MODIFIER_MIN }
pub fn key_modifier_check(key: i32) -> bool { key_modifier_to_index(key) < KEY_MODIFIER_NUM as u32 }
/// GHOST_TGrabCursorMode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GrabCursorMode {
    Disable = 0,
    Normal,
    Wrap,
    Hide,
}
pub fn grab_needs_software_cursor_for_warp(grab: GrabCursorMode) -> bool { grab == GrabCursorMode::Wrap }
pub mod axis_flag { pub const NONE: i32 = 0; pub const X: i32 = 1 << 0; pub const Y: i32 = 1 << 1; }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventCursorData { pub x: i32, pub y: i32, pub tablet: TabletData }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventButtonData { pub button: Button, pub tablet: TabletData }
/// GHOST_TEventWheelAxis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum EventWheelAxis {
    Vertical = 0,
    Horizontal = 1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventWheelData { pub axis: EventWheelAxis, pub value: i32 }
/// GHOST_TTrackpadEventSubTypes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TrackpadEventSubtype {
    Unknown = 0,
    Scroll,
    Rotate,
    Swipe,
    Magnify,
    SmartMagnify,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventTrackpadData { pub subtype: TrackpadEventSubtype, pub x: i32, pub y: i32, pub delta_x: i32, pub delta_y: i32, pub is_direction_inverted: bool }
/// GHOST_TDragnDropTypes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DragnDropType {
    Unknown = 0,
    Filenames,
    String,
    Bitmap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DragnDropData { None, Filenames(Vec<String>), Text(String), Bitmap(u64) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventDragnDropData { pub x: i32, pub y: i32, pub data_type: DragnDropType, pub data: DragnDropData }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventImeData { pub result: String, pub composite: String, pub cursor_position: i32, pub target_start: i32, pub target_end: i32 }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StringArray { pub strings: Vec<Vec<u8>> }
impl StringArray { pub fn count(&self) -> i32 { self.strings.len() as i32 } }
/// GHOST_TProgress.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Progress {
    NotStarted = 0,
    Starting,
    InProgress,
    Finishing,
    Finished,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventNdofMotionData { pub tx: f32, pub ty: f32, pub tz: f32, pub rx: f32, pub ry: f32, pub rz: f32, pub dt: f32, pub progress: Progress }
/// GHOST_TButtonAction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ButtonAction {
    Press = 0,
    Release,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventNdofButtonData { pub action: ButtonAction, pub button: i16 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventKeyData { pub key: Key, pub utf8_buf: [u8; 4], pub is_repeat: bool }
impl EventKeyData {
    pub fn utf8_text(&self) -> String {
        let end = self.utf8_buf.iter().position(|b| *b == 0).unwrap_or(4);
        String::from_utf8_lossy(&self.utf8_buf[..end]).into_owned()
    }
}
/// GHOST_TUserSpecialDirTypes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum UserSpecialDirType {
    Desktop = 0,
    Documents = 1,
    Downloads = 2,
    Music = 3,
    Pictures = 4,
    Videos = 5,
    Caches = 6,
}
pub const USER_SPECIAL_DIR_TYPE_NUM: i32 = 7;
pub mod decoration_style { pub const NONE: i32 = 0; pub const COLORED_TITLEBAR: i32 = 1 << 0; }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuDevice { pub is_override: bool, pub fail_on_invalid_override: bool, pub index: i32, pub vendor_id: u32, pub device_id: u32, pub fallback_index: i32, pub fallback_vendor_id: u32, pub fallback_device_id: u32 }
/// GHOST_TVSyncModes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum VSyncMode {
    Unset = -2,
    Auto = -1,
    Off = 0,
    On = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextParams { pub is_stereo_visual: bool, pub is_debug: bool, pub no_hw_rt: bool, pub use_alpha: bool, pub vsync: VSyncMode }
impl ContextParams {
    pub const NONE: Self = Self { is_stereo_visual: false, is_debug: false, no_hw_rt: false, use_alpha: false, vsync: VSyncMode::Unset };
    pub fn from_gpu_settings_offscreen(flags: i32) -> Self {
        Self { is_stereo_visual: false, is_debug: flags & gpu_flags::DEBUG_CONTEXT != 0,
               no_hw_rt: flags & gpu_flags::NO_HW_RAYTRACING != 0, use_alpha: false, vsync: VSyncMode::Unset }
    }
    pub fn from_gpu_settings(settings: &GpuSettings) -> Self {
        Self { is_stereo_visual: settings.flags & gpu_flags::STEREO_VISUAL != 0,
               is_debug: settings.flags & gpu_flags::DEBUG_CONTEXT != 0,
               no_hw_rt: settings.flags & gpu_flags::NO_HW_RAYTRACING != 0, use_alpha: false,
               vsync: if settings.flags & gpu_flags::VSYNC_IS_OVERRIDDEN != 0 { settings.vsync } else { VSyncMode::Unset } }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuSettings { pub flags: i32, pub vsync: VSyncMode, pub context_type: DrawingContextType, pub preferred_device: GpuDevice }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowDecorationStyleSettings { pub colored_titlebar_bg_color: [f32; 3] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowHdrInfo { pub hdr_enabled: bool, pub wide_gamut_enabled: bool, pub sdr_white_level: f32 }
pub const WINDOW_HDR_INFO_NONE: WindowHdrInfo = WindowHdrInfo { hdr_enabled: false, wide_gamut_enabled: false, sdr_white_level: 1.0 };
/// Vulkan handles as stand-in ids (0 = VK_NULL_HANDLE).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VulkanSwapChainData { pub image: u64, pub surface_format: u32, pub color_space: u32, pub extent: [u32; 2], pub acquire_semaphore: u64, pub present_semaphore: u64, pub submission_fence: u64, pub sdr_scale: f32 }
/// GHOST_TVulkanXRModes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum VulkanXrMode {
    Cpu = 0,
    Fd,
    Win32,
    RenderGraph,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VulkanOpenXrPayload { Cpu { image_data: u64 }, Gpu { vk_image_blender: u64, new_handle: bool, image_handle: u64, image_format: u32, memory_size: u64, memory_offset: u64 } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VulkanOpenXrData { pub data_transfer_mode: VulkanXrMode, pub extent: [u32; 2], pub payload: VulkanOpenXrPayload }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VulkanHandles { pub instance: u64, pub physical_device: u64, pub device: u64, pub graphic_queue_family: u32, pub queue: u64, pub queue_mutex: u64, pub vma_allocator: u64 }
pub mod debug_flags { pub const DEFAULT: i32 = 1 << 1; pub const WINTAB: i32 = 1 << 2; }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Debug { pub flags: i32 }
pub type EmbedderWindowId = i64;
pub type TimerProc = fn(task: u64, time: u64);
/// GHOST_TCSD_Type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum CsdType {
    Body = 0,
    BorderTopLeft = 1,
    BorderTopRight = 2,
    BorderBottomLeft = 3,
    BorderBottomRight = 4,
    BorderTop = 5,
    BorderBottom = 6,
    BorderLeft = 7,
    BorderRight = 8,
    ButtonClose = 9,
    ButtonMaximize = 10,
    ButtonMinimize = 11,
    ButtonMenu = 12,
    Titlebar = 13,
}
pub const CSD_TYPE_NUM: i32 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsdElem { pub bounds: [[i32; 2]; 2], pub elem_type: CsdType }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsdLayout { pub buttons_num: i32, pub buttons: [CsdType; 5] }
pub const CSD_DPI_FRACTIONAL_BASE: i32 = 96;
pub type CsdLayoutCallback = fn(window_size: [i32; 2], fractional_scale: [i32; 2], window_state: WindowState, layout: &CsdLayout, elems: &mut [CsdElem]) -> i32;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsdParams { pub layout_callback: Option<CsdLayoutCallback>, pub cursor_drag_threshold: i32, pub cursor_double_click_ms: i32, pub resize_margin_size: i32, pub corner_radius: i32 }
/// GHOST_TXrGraphicsBinding (D3D11 variants are WIN32-only upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum XrGraphicsBinding {
    Unknown = 0,
    OpenGl,
    Vulkan,
    Metal,
    OpenGlD3d11,
    VulkanD3d11,
}

pub type XrErrorHandlerFn = fn(error: &XrError);
pub type XrSessionCreateFn = fn();
pub type XrSessionExitFn = fn(customdata: u64);
pub type XrCustomdataFreeFn = fn(customdata: u64);
pub type XrGraphicsContextBindFn = fn() -> u64;
pub type XrGraphicsContextUnbindFn = fn(graphics_context: u64);
pub type XrDrawViewFn = fn(draw_view: &XrDrawViewInfo, customdata: u64);
pub type XrPassthroughEnabledFn = fn(customdata: u64) -> bool;
pub type XrDisablePassthroughFn = fn(customdata: u64);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrPose { pub is_active: bool, pub position: [f32; 3], pub orientation_quat: [f32; 4] }
pub mod xr_context_flags { pub const DEBUG: u32 = 1 << 0; pub const DEBUG_TIME: u32 = 1 << 1; pub const GPU_NVIDIA: u32 = 1 << 2; }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XrContextCreateInfo { pub gpu_binding_candidates: Vec<XrGraphicsBinding>, pub context_flag: u32 }
impl XrContextCreateInfo { pub fn candidate_count(&self) -> u32 { self.gpu_binding_candidates.len() as u32 } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XrSessionBeginInfo { pub create_fn: Option<XrSessionCreateFn>, pub exit_fn: Option<XrSessionExitFn>, pub exit_customdata: u64 }
/// GHOST_TXrSwapchainFormat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum XrSwapchainFormat {
    Rgba8 = 0,
    Rgba16,
    Rgba16f,
    Rgb10A2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrFov { pub angle_left: f32, pub angle_right: f32, pub angle_up: f32, pub angle_down: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrDrawViewInfo { pub ofsx: i32, pub ofsy: i32, pub width: i32, pub height: i32, pub eye_pose: XrPose, pub local_pose: XrPose, pub fov: XrFov, pub swapchain_format: XrSwapchainFormat, pub gpu_swapchain_format: i64, pub expects_srgb_buffer: bool, pub view_idx: i8 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XrError { pub user_message: String, pub customdata: u64 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XrActionSetInfo { pub name: String, pub customdata_free_fn: Option<XrCustomdataFreeFn>, pub customdata: u64 }
/// GHOST_XrActionType.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum XrActionType {
    BooleanInput = 1,
    FloatInput = 2,
    Vector2fInput = 3,
    PoseInput = 4,
    VibrationOutput = 100,
}

#[derive(Clone, Debug, PartialEq)]
pub struct XrActionInfo { pub name: String, pub action_type: XrActionType, pub subaction_paths: Vec<String>, pub states: u64, pub float_thresholds: Vec<f32>, pub axis_flags: Vec<i16>, pub customdata_free_fn: Option<XrCustomdataFreeFn>, pub customdata: u64 }
#[derive(Clone, Debug, PartialEq)]
pub struct XrActionBindingInfo { pub component_path: String, pub float_threshold: f32, pub axis_flag: i16, pub pose: XrPose }
#[derive(Clone, Debug, PartialEq)]
pub struct XrActionProfileInfo { pub action_name: String, pub profile_path: String, pub subaction_paths: Vec<String>, pub bindings: Vec<XrActionBindingInfo> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrControllerModelVertex { pub position: [f32; 3], pub normal: [f32; 3] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XrControllerModelComponent { pub transform: [[f32; 4]; 4], pub vertex_offset: u32, pub vertex_count: u32, pub index_offset: u32, pub index_count: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XrControllerModelData { pub vertices: Vec<XrControllerModelVertex>, pub indices: Vec<u32>, pub components: Vec<XrControllerModelComponent> }
/// GHOST_NDOF_ButtonT.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NdofButton {
    None = -1,
    Invalid = 0,
    Menu = 1,
    Fit = 2,
    Top = 3,
    Left = 4,
    Right = 5,
    Front = 6,
    Bottom = 7,
    Back = 8,
    RollCw = 9,
    RollCcw = 10,
    Iso1 = 11,
    Iso2 = 12,
    Button1 = 13,
    Button2 = 14,
    Button3 = 15,
    Button4 = 16,
    Button5 = 17,
    Button6 = 18,
    Button7 = 19,
    Button8 = 20,
    Button9 = 21,
    Button10 = 22,
    Esc = 23,
    Alt = 24,
    Shift = 25,
    Ctrl = 26,
    Rotate = 27,
    Panzoom = 28,
    Dominant = 29,
    Plus = 30,
    Minus = 31,
    SpinCw = 32,
    SpinCcw = 33,
    TiltCw = 34,
    TiltCcw = 35,
    Enter = 36,
    Delete = 37,
    KbpF1 = 41,
    KbpF2 = 42,
    KbpF3 = 43,
    KbpF4 = 44,
    KbpF5 = 45,
    KbpF6 = 46,
    KbpF7 = 47,
    KbpF8 = 48,
    KbpF9 = 49,
    KbpF10 = 50,
    KbpF11 = 51,
    KbpF12 = 52,
    Button11 = 77,
    Button12 = 78,
    V1 = 103,
    V2 = 104,
    V3 = 105,
    SaveV1 = 139,
    SaveV2 = 140,
    SaveV3 = 141,
    Tab = 175,
    Space = 176,
    NpF1 = 229,
    NpF2 = 230,
    NpF3 = 231,
    NpF4 = 232,
    User = 65536,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_constants() {
        assert_eq!(Success::Failure as i32, 0);
        assert_eq!(capability::ALL, (1 << 15) - 1);
        assert_eq!(TABLET_DATA_NONE.pressure, 1.0);
        assert_eq!(Button::None as i32, -1);
        assert_eq!(Button::Button7 as i32, 6);
        assert_eq!(BUTTON_NUM, 7);
        assert_eq!(Key::Enter as i32, 0x0D);
        assert_eq!(Key::LeftShift as i32, 0x100);
        assert_eq!(Key::MediaLast as i32, 0x100 + 70);
        assert!(key_modifier_check(Key::RightHyper as i32));
        assert!(!key_modifier_check(Key::GrLess as i32));
        assert_eq!(VSyncMode::Unset as i32, -2);
        assert_eq!(XrActionType::VibrationOutput as i32, 100);
        assert_eq!(NdofButton::User as i32, 0x10000);
        assert_eq!(CSD_DPI_FRACTIONAL_BASE, 96);
        let s = GpuSettings { flags: gpu_flags::STEREO_VISUAL | gpu_flags::VSYNC_IS_OVERRIDDEN,
            vsync: VSyncMode::Off, context_type: DrawingContextType::Vulkan, preferred_device: GpuDevice::default() };
        let p = ContextParams::from_gpu_settings(&s);
        assert!(p.is_stereo_visual && p.vsync == VSyncMode::Off && !p.use_alpha);
        assert_eq!(ContextParams::from_gpu_settings_offscreen(gpu_flags::STEREO_VISUAL).is_stereo_visual, false);
    }
}
