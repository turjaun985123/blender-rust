//! Conversion of upstream Blender file `intern/ghost/GHOST_ISystem.hh`.
//!
//! The GHOST system interface: singleton lifecycle, timers, displays,
//! window/context creation, event processing/dispatch and consumers,
//! cursor position/state, clipboard (text + image), CSD, icon generator,
//! message box, debug, console window. Ghost convention: system logic
//! over stand-in ids; OS calls recorded as actions, never executed.
//! Enum/flag values verified in `GHOST_Types.hh`.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_ISystem.hh";
pub const ORIGINAL_LINES: u32 = 557;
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
pub enum WindowState { Normal = 0, Maximized = 1, Minimized = 2, FullScreen = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DrawingContextType { None = 0, OpenGl = 1, D3d = 2, Metal = 3, Vulkan = 4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ConsoleWindowState {
    Hide = 0, Show = 1, Toggle = 2, HideForNonConsoleLaunch = 3,
}
/// `GHOST_TModifierKey` (Num sentinel = 10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ModifierKey {
    LeftShift = 0, RightShift = 1, LeftAlt = 2, RightAlt = 3,
    LeftControl = 4, RightControl = 5, LeftOs = 6, RightOs = 7,
    LeftHyper = 8, RightHyper = 9,
}
pub const MODIFIER_KEY_NUM: i32 = 10;
/// `GHOST_TButton` (None = -1; `GHOST_kButtonNum` = Button7 + 1 = 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Button {
    None = -1, Left = 0, Middle = 1, Right = 2,
    Button4 = 3, Button5 = 4, Button6 = 5, Button7 = 6,
}
pub const BUTTON_NUM: i32 = 7;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TabletApi { Automatic = 0, WinPointer = 1, Wintab = 2 }

/// `GHOST_TCapabilityFlag` bits.
pub mod capability {
    pub const CURSOR_WARP: i32 = 1 << 0;
    pub const WINDOW_POSITION: i32 = 1 << 1;
    pub const CLIPBOARD_PRIMARY: i32 = 1 << 2;
    pub const GPU_READ_FRONT_BUFFER: i32 = 1 << 3;
    pub const CLIPBOARD_IMAGE: i32 = 1 << 4;
    pub const DESKTOP_SAMPLE: i32 = 1 << 5;
    pub const INPUT_IME: i32 = 1 << 6;
    pub const TRACKPAD_PHYSICAL_DIRECTION: i32 = 1 << 7;
    pub const WINDOW_DECORATION_STYLES: i32 = 1 << 8;
    pub const KEYBOARD_HYPER_KEY: i32 = 1 << 9;
    pub const CURSOR_RGBA: i32 = 1 << 10;
    pub const CURSOR_GENERATOR: i32 = 1 << 11;
    pub const MULTI_MONITOR_PLACEMENT: i32 = 1 << 12;
    pub const WINDOW_PATH: i32 = 1 << 13;
    pub const WINDOW_DECORATION_SERVER_SIDE: i32 = 1 << 14;
}
/// `GHOST_gpu*` flags used in `GHOST_GPUSettings::flags`.
pub mod gpu_flags {
    pub const STEREO_VISUAL: i32 = 1 << 0;
    pub const DEBUG_CONTEXT: i32 = 1 << 1;
    pub const VSYNC_IS_OVERRIDDEN: i32 = 1 << 2;
    pub const NO_HW_RAYTRACING: i32 = 1 << 3;
}
/// `GHOST_DialogOptions` bits.
pub mod dialog_options {
    pub const WARNING: i32 = 1 << 0;
    pub const ERROR: i32 = 1 << 1;
}

pub type WindowId = u64;
pub type ContextId = u64;
pub type TimerTaskId = u64;
pub type ConsumerId = u64;
pub type UserDataId = u64;
/// `GHOST_TBacktraceFn` stand-in.
pub type BacktraceFn = fn(out: &mut String);
/// `GHOST_TimerProcPtr` stand-in (task by id).
pub type TimerProc = fn(task: TimerTaskId, time_ms: u64);

/// `GHOST_GPUSettings` (vsync/preferred-device as discriminants).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuSettings {
    pub flags: i32,
    pub vsync: i32,
    pub context_type: DrawingContextType,
    pub preferred_device: i32,
}
impl Default for GpuSettings {
    fn default() -> Self {
        Self { flags: 0, vsync: 0, context_type: DrawingContextType::OpenGl,
               preferred_device: 0 }
    }
}
/// Window-creation parameters (`createWindow` argument bundle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateWindowParams {
    pub title: String,
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub state: WindowState,
    pub gpu_settings: GpuSettings,
    pub exclusive: bool,
    pub is_dialog: bool,
    pub parent_window: Option<WindowId>,
}
/// `GHOST_CSD_Params` / `GHOST_CSD_Layout` stand-ins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CsdParams {
    pub layout_callback_id: u64,
    pub cursor_drag_threshold: i32,
    pub cursor_double_click_ms: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CsdLayout {
    pub buttons_num: i32,
    pub buttons: [i32; 5],
}
/// `GHOST_IconGenerator` / `GHOST_Debug` stand-ins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IconGenerator { pub generate_fn_id: u64, pub user_data: UserDataId }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Debug { pub flags: i32 }
/// Message-box parameters (`showMessageBox`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageBox {
    pub title: String,
    pub message: String,
    pub help_label: String,
    pub continue_label: String,
    pub link: String,
    pub dialog_options: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SystemAction {
    InstallTimer(TimerTaskId),
    RemoveTimer(TimerTaskId),
    CreateWindow(WindowId),
    DisposeWindow(WindowId),
    CreateOffscreenContext(ContextId),
    DisposeContext(ContextId),
    ProcessEvents { wait: bool },
    DispatchEvents,
    AddEventConsumer(ConsumerId),
    RemoveEventConsumer(ConsumerId),
    SetCursorPosition(i32, i32),
    PutClipboard { selection: bool },
    PutClipboardImage { width: i32, height: i32 },
    ShowMessageBox(String),
    SetConsoleWindowState(ConsoleWindowState),
}

/// Singleton statics stand-in: `system_`, `system_backend_id_`,
/// `backtrace_fn_`, `use_window_frame_`, plus create/dispose lifecycle
/// (`createSystem(verbose, background)`, `createSystemBackground`).
#[derive(Debug, Default)]
pub struct SystemSingleton {
    pub created: bool,
    pub verbose: bool,
    pub background: bool,
    pub backend_id: &'static str,
    pub backtrace_fn: Option<BacktraceFn>,
    pub use_window_frame: bool,
}
impl SystemSingleton {
    pub fn create_system(&mut self, verbose: bool, background: bool) -> Success {
        if self.created {
            return Success::Failure;
        }
        self.created = true;
        self.verbose = verbose;
        self.background = background;
        Success::Success
    }
    pub fn create_system_background(&mut self) -> Success {
        self.create_system(false, true)
    }
    pub fn dispose_system(&mut self) -> Success {
        if !self.created {
            return Success::Failure;
        }
        self.created = false;
        Success::Success
    }
    pub fn get_system(&self) -> bool { self.created }
    pub fn system_backend(&self) -> &'static str { self.backend_id }
}

/// `GHOST_ISystem` interface (protected `init`/`exit` included).
pub trait ISystem {
    fn milli_seconds(&self) -> u64;
    fn install_timer(&mut self, delay: u64, interval: u64,
                     proc_: Option<TimerProc>, user_data: UserDataId)
        -> Option<TimerTaskId>;
    fn remove_timer(&mut self, task: TimerTaskId) -> Success;
    fn num_displays(&self) -> u8;
    fn main_display_dimensions(&self) -> (u32, u32);
    fn all_display_dimensions(&self) -> (u32, u32);
    fn create_window(&mut self, params: &CreateWindowParams) -> Option<WindowId>;
    fn dispose_window(&mut self, window: WindowId) -> Success;
    fn create_offscreen_context(&mut self, gpu: GpuSettings) -> Option<ContextId>;
    fn dispose_context(&mut self, context: ContextId) -> Success;
    fn valid_window(&self, window: WindowId) -> bool;
    fn use_native_pixel(&self) -> bool;
    fn capabilities(&self) -> i32;
    fn use_window_focus(&mut self, use_focus: bool);
    fn set_auto_focus(&mut self, auto_focus: bool);
    fn window_under_cursor(&self, x: i32, y: i32) -> Option<WindowId>;
    /// Returns whether events were processed.
    fn process_events(&mut self, wait_for_event: bool) -> bool;
    fn dispatch_events(&mut self);
    fn add_event_consumer(&mut self, consumer: ConsumerId) -> Success;
    fn remove_event_consumer(&mut self, consumer: ConsumerId) -> Success;
    fn cursor_position_client_relative(&self, window: WindowId)
        -> Option<(i32, i32)>;
    fn set_cursor_position_client_relative(&mut self, window: WindowId,
                                           x: i32, y: i32) -> Success;
    fn cursor_position(&self) -> Option<(i32, i32)>;
    fn cursor_preferred_logical_size(&self) -> u32;
    fn set_cursor_position(&mut self, x: i32, y: i32) -> Success;
    fn modifier_key_state(&self, mask: ModifierKey) -> Option<bool>;
    fn button_state(&self, mask: Button) -> Option<bool>;
    fn set_multitouch_gestures(&mut self, use_: bool);
    fn set_tablet_api(&mut self, api: TabletApi);
    fn pixel_at_cursor(&self) -> Option<[f32; 3]>;
    /// NDOF dead-zone (upstream `WITH_INPUT_NDOF`).
    fn set_ndof_dead_zone(&mut self, dead_zone: f32) { let _ = dead_zone; }
    fn set_console_window_state(&mut self, action: ConsoleWindowState) -> bool;
    fn clipboard(&self, selection: bool) -> Option<String>;
    fn put_clipboard(&mut self, buffer: &str, selection: bool);
    fn has_clipboard_image(&self) -> Success;
    /// RGBA pixels + (width, height).
    fn clipboard_image(&self) -> Option<(Vec<u32>, i32, i32)>;
    fn put_clipboard_image(&mut self, rgba: &[u32], width: i32, height: i32)
        -> Success;
    fn set_window_csd(&mut self, params: CsdParams);
    fn window_csd_layout(&self) -> CsdLayout;
    fn set_icon_generator(&mut self, gen: Option<IconGenerator>);
    fn show_message_box(&mut self, msg: &MessageBox) -> Success;
    fn init_debug(&mut self, debug: Debug);
    fn is_debug_enabled(&self) -> bool;
    fn init(&mut self) -> Success;
    fn exit(&mut self) -> Success;
}

#[derive(Clone, Debug)]
struct WindowRec { params: CreateWindowParams }
#[derive(Clone, Copy, Debug)]
struct TimerRec { delay: u64, interval: u64, proc_: Option<TimerProc>,
                  user_data: UserDataId }

/// Stand-in system with full bookkeeping + recorded actions.
#[derive(Debug, Default)]
pub struct FakeSystem {
    pub clock_ms: u64,
    pub displays: Vec<(u32, u32)>,
    windows: Vec<(WindowId, WindowRec)>,
    contexts: Vec<ContextId>,
    timers: Vec<(TimerTaskId, TimerRec)>,
    consumers: Vec<ConsumerId>,
    next_id: u64,
    pub native_pixel: bool,
    pub capability_flags: i32,
    pub window_focus: bool,
    pub auto_focus: bool,
    pub cursor: (i32, i32),
    pub modifiers_down: [bool; MODIFIER_KEY_NUM as usize],
    pub buttons_down: [bool; BUTTON_NUM as usize],
    pub multitouch: bool,
    pub tablet_api: Option<TabletApi>,
    pub pixel: Option<[f32; 3]>,
    pub ndof_dead_zone: f32,
    pub console_visible: bool,
    pub clipboard_text: Option<String>,
    pub clipboard_selection: Option<String>,
    pub clipboard_image: Option<(Vec<u32>, i32, i32)>,
    pub csd_params: CsdParams,
    pub csd_layout: CsdLayout,
    pub icon_generator: Option<IconGenerator>,
    pub debug: Option<Debug>,
    pub queued_events: usize,
    pub actions: Vec<SystemAction>,
}
impl FakeSystem {
    fn alloc(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
    pub fn window_count(&self) -> usize { self.windows.len() }
    pub fn timer_count(&self) -> usize { self.timers.len() }
    pub fn consumer_count(&self) -> usize { self.consumers.len() }
}
impl ISystem for FakeSystem {
    fn milli_seconds(&self) -> u64 { self.clock_ms }
    fn install_timer(&mut self, delay: u64, interval: u64,
                     proc_: Option<TimerProc>, user_data: UserDataId)
        -> Option<TimerTaskId> {
        let id = self.alloc();
        self.timers.push((id, TimerRec { delay, interval, proc_, user_data }));
        self.actions.push(SystemAction::InstallTimer(id));
        Some(id)
    }
    fn remove_timer(&mut self, task: TimerTaskId) -> Success {
        let before = self.timers.len();
        self.timers.retain(|(id, _)| *id != task);
        if self.timers.len() != before {
            self.actions.push(SystemAction::RemoveTimer(task));
            Success::Success
        } else {
            Success::Failure
        }
    }
    fn num_displays(&self) -> u8 { self.displays.len().min(255) as u8 }
    fn main_display_dimensions(&self) -> (u32, u32) {
        self.displays.first().copied().unwrap_or((0, 0))
    }
    fn all_display_dimensions(&self) -> (u32, u32) {
        self.displays.iter().fold((0, 0), |(w, h), d| (w + d.0, h.max(d.1)))
    }
    fn create_window(&mut self, params: &CreateWindowParams) -> Option<WindowId> {
        if params.width == 0 || params.height == 0 {
            return None;
        }
        let id = self.alloc();
        self.windows.push((id, WindowRec { params: params.clone() }));
        self.actions.push(SystemAction::CreateWindow(id));
        Some(id)
    }
    fn dispose_window(&mut self, window: WindowId) -> Success {
        let before = self.windows.len();
        self.windows.retain(|(id, _)| *id != window);
        if self.windows.len() != before {
            self.actions.push(SystemAction::DisposeWindow(window));
            Success::Success
        } else {
            Success::Failure
        }
    }
    fn create_offscreen_context(&mut self, _gpu: GpuSettings) -> Option<ContextId> {
        let id = self.alloc();
        self.contexts.push(id);
        self.actions.push(SystemAction::CreateOffscreenContext(id));
        Some(id)
    }
    fn dispose_context(&mut self, context: ContextId) -> Success {
        let before = self.contexts.len();
        self.contexts.retain(|id| *id != context);
        if self.contexts.len() != before {
            self.actions.push(SystemAction::DisposeContext(context));
            Success::Success
        } else {
            Success::Failure
        }
    }
    fn valid_window(&self, window: WindowId) -> bool {
        self.windows.iter().any(|(id, _)| *id == window)
    }
    fn use_native_pixel(&self) -> bool { self.native_pixel }
    fn capabilities(&self) -> i32 { self.capability_flags }
    fn use_window_focus(&mut self, use_focus: bool) { self.window_focus = use_focus; }
    fn set_auto_focus(&mut self, auto_focus: bool) { self.auto_focus = auto_focus; }
    fn window_under_cursor(&self, x: i32, y: i32) -> Option<WindowId> {
        self.windows.iter().rev().find(|(_, w)| {
            let p = &w.params;
            x >= p.left && y >= p.top
                && x < p.left + p.width as i32 && y < p.top + p.height as i32
        }).map(|(id, _)| *id)
    }
    fn process_events(&mut self, wait_for_event: bool) -> bool {
        self.actions.push(SystemAction::ProcessEvents { wait: wait_for_event });
        let had = self.queued_events > 0;
        self.queued_events = 0;
        had
    }
    fn dispatch_events(&mut self) {
        self.actions.push(SystemAction::DispatchEvents);
    }
    fn add_event_consumer(&mut self, consumer: ConsumerId) -> Success {
        if self.consumers.contains(&consumer) {
            return Success::Failure;
        }
        self.consumers.push(consumer);
        self.actions.push(SystemAction::AddEventConsumer(consumer));
        Success::Success
    }
    fn remove_event_consumer(&mut self, consumer: ConsumerId) -> Success {
        let before = self.consumers.len();
        self.consumers.retain(|id| *id != consumer);
        if self.consumers.len() != before {
            self.actions.push(SystemAction::RemoveEventConsumer(consumer));
            Success::Success
        } else {
            Success::Failure
        }
    }
    fn cursor_position_client_relative(&self, window: WindowId)
        -> Option<(i32, i32)> {
        self.windows.iter().find(|(id, _)| *id == window).map(|(_, w)| {
            (self.cursor.0 - w.params.left, self.cursor.1 - w.params.top)
        })
    }
    fn set_cursor_position_client_relative(&mut self, window: WindowId,
                                           x: i32, y: i32) -> Success {
        match self.windows.iter().find(|(id, _)| *id == window) {
            Some((_, w)) => {
                let (left, top) = (w.params.left, w.params.top);
                self.set_cursor_position(left + x, top + y)
            }
            None => Success::Failure,
        }
    }
    fn cursor_position(&self) -> Option<(i32, i32)> { Some(self.cursor) }
    fn cursor_preferred_logical_size(&self) -> u32 { 24 }
    fn set_cursor_position(&mut self, x: i32, y: i32) -> Success {
        self.cursor = (x, y);
        self.actions.push(SystemAction::SetCursorPosition(x, y));
        Success::Success
    }
    fn modifier_key_state(&self, mask: ModifierKey) -> Option<bool> {
        self.modifiers_down.get(mask as usize).copied()
    }
    fn button_state(&self, mask: Button) -> Option<bool> {
        if mask == Button::None {
            return None;
        }
        self.buttons_down.get(mask as usize).copied()
    }
    fn set_multitouch_gestures(&mut self, use_: bool) { self.multitouch = use_; }
    fn set_tablet_api(&mut self, api: TabletApi) { self.tablet_api = Some(api); }
    fn pixel_at_cursor(&self) -> Option<[f32; 3]> { self.pixel }
    fn set_ndof_dead_zone(&mut self, dead_zone: f32) {
        self.ndof_dead_zone = dead_zone;
    }
    fn set_console_window_state(&mut self, action: ConsoleWindowState) -> bool {
        self.console_visible = match action {
            ConsoleWindowState::Show => true,
            ConsoleWindowState::Hide
            | ConsoleWindowState::HideForNonConsoleLaunch => false,
            ConsoleWindowState::Toggle => !self.console_visible,
        };
        self.actions.push(SystemAction::SetConsoleWindowState(action));
        self.console_visible
    }
    fn clipboard(&self, selection: bool) -> Option<String> {
        if selection { self.clipboard_selection.clone() }
        else { self.clipboard_text.clone() }
    }
    fn put_clipboard(&mut self, buffer: &str, selection: bool) {
        if selection {
            self.clipboard_selection = Some(buffer.into());
        } else {
            self.clipboard_text = Some(buffer.into());
        }
        self.actions.push(SystemAction::PutClipboard { selection });
    }
    fn has_clipboard_image(&self) -> Success {
        Success::from_bool(self.clipboard_image.is_some())
    }
    fn clipboard_image(&self) -> Option<(Vec<u32>, i32, i32)> {
        self.clipboard_image.clone()
    }
    fn put_clipboard_image(&mut self, rgba: &[u32], width: i32, height: i32)
        -> Success {
        if width <= 0 || height <= 0
            || rgba.len() != (width as usize) * (height as usize) {
            return Success::Failure;
        }
        self.clipboard_image = Some((rgba.to_vec(), width, height));
        self.actions.push(SystemAction::PutClipboardImage { width, height });
        Success::Success
    }
    fn set_window_csd(&mut self, params: CsdParams) { self.csd_params = params; }
    fn window_csd_layout(&self) -> CsdLayout { self.csd_layout }
    fn set_icon_generator(&mut self, gen: Option<IconGenerator>) {
        self.icon_generator = gen;
    }
    fn show_message_box(&mut self, msg: &MessageBox) -> Success {
        self.actions.push(SystemAction::ShowMessageBox(msg.title.clone()));
        Success::Success
    }
    fn init_debug(&mut self, debug: Debug) { self.debug = Some(debug); }
    fn is_debug_enabled(&self) -> bool { self.debug.is_some() }
    fn init(&mut self) -> Success { Success::Success }
    fn exit(&mut self) -> Success { Success::Success }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> CreateWindowParams {
        CreateWindowParams {
            title: "Blender".into(), left: 10, top: 20, width: 800, height: 600,
            state: WindowState::Normal, gpu_settings: GpuSettings::default(),
            exclusive: false, is_dialog: false, parent_window: None,
        }
    }
    #[test]
    fn verified_values() {
        assert_eq!(MODIFIER_KEY_NUM, 10);
        assert_eq!(Button::None as i32, -1);
        assert_eq!(BUTTON_NUM, 7);
        assert_eq!(capability::WINDOW_PATH, 1 << 13);
        assert_eq!(ConsoleWindowState::Toggle as i32, 2);
    }
    #[test]
    fn singleton_and_system_logic() {
        let mut single = SystemSingleton { backend_id: "X11", ..Default::default() };
        assert_eq!(single.create_system(true, false), Success::Success);
        assert_eq!(single.create_system(true, false), Success::Failure);
        assert!(single.get_system() && single.system_backend() == "X11");
        assert_eq!(single.dispose_system(), Success::Success);

        let mut sys = FakeSystem {
            displays: vec![(1920, 1080), (1280, 720)],
            capability_flags: capability::CURSOR_WARP | capability::CLIPBOARD_IMAGE,
            ..Default::default()
        };
        assert_eq!(sys.num_displays(), 2);
        assert_eq!(sys.main_display_dimensions(), (1920, 1080));
        assert_eq!(sys.all_display_dimensions(), (3200, 1080));
        let win = sys.create_window(&params()).unwrap();
        assert!(sys.valid_window(win));
        assert_eq!(sys.window_under_cursor(100, 100), Some(win));
        assert_eq!(sys.window_under_cursor(5000, 100), None);
        sys.set_cursor_position(110, 120);
        assert_eq!(sys.cursor_position_client_relative(win), Some((100, 100)));
        let timer = sys.install_timer(100, 50, None, 0).unwrap();
        assert_eq!(sys.timer_count(), 1);
        assert_eq!(sys.remove_timer(timer), Success::Success);
        assert_eq!(sys.remove_timer(timer), Success::Failure);
        assert_eq!(sys.add_event_consumer(1), Success::Success);
        assert_eq!(sys.add_event_consumer(1), Success::Failure);
        sys.put_clipboard("hello", false);
        assert_eq!(sys.clipboard(false).unwrap(), "hello");
        assert_eq!(sys.clipboard(true), None);
        assert_eq!(sys.has_clipboard_image(), Success::Failure);
        assert_eq!(sys.put_clipboard_image(&[0; 3], 2, 2), Success::Failure);
        assert_eq!(sys.put_clipboard_image(&[0; 4], 2, 2), Success::Success);
        sys.modifiers_down[ModifierKey::LeftShift as usize] = true;
        assert_eq!(sys.modifier_key_state(ModifierKey::LeftShift), Some(true));
        assert_eq!(sys.button_state(Button::None), None);
        sys.queued_events = 3;
        assert!(sys.process_events(false));
        assert!(!sys.process_events(false));
        assert_eq!(sys.dispose_window(win), Success::Success);
        assert!(!sys.valid_window(win));
    }
}
