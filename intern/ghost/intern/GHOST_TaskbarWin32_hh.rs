//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_TaskbarWin32.hh`.
//!
//! Win32 taskbar COM interface declarations: GUIDs, thumb-button and progress flags.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_TaskbarWin32.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 116;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: COM ITaskbarList interfaces are stand-ins; shell calls recorded as actions";

/// Mirrors `GHOST_TSuccess` (`GHOST_kFailure = 0`, `GHOST_kSuccess = 1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { #[default] Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }
/// Mirrors `GHOST_TWindowState` values 0..=3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WindowState { #[default] Normal = 0, Maximized = 1, Minimized = 2, FullScreen = 3 }
/// Axis-aligned bounds stand-in for `GHOST_Rect` (left/top/right/bottom).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
impl Rect {
    pub fn new(left: i32, top: i32, width: u32, height: u32) -> Self {
        Self { left, top, right: left + width as i32, bottom: top + height as i32 }
    }
    pub fn width(&self) -> i32 { self.right - self.left }
    pub fn height(&self) -> i32 { self.bottom - self.top }
    pub fn is_inside(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
    pub fn screen_to_client(&self, x: i32, y: i32) -> (i32, i32) { (x - self.left, y - self.top) }
    pub fn client_to_screen(&self, x: i32, y: i32) -> (i32, i32) { (x + self.left, y + self.top) }
}

/// A platform/runtime operation recorded instead of executed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction { HrInit, AddTab, DeleteTab, ActivateTab, SetActiveAlt, MarkFullscreenWindow, SetProgressValue, SetProgressState, RegisterTab, UnregisterTab, SetTabOrder, SetTabActive, ThumbBarAddButtons, ThumbBarUpdateButtons, ThumbBarSetImageList, SetOverlayIcon, SetThumbnailTooltip, SetThumbnailClip }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::HrInit=>"HrInit", RecordedAction::AddTab=>"AddTab", RecordedAction::DeleteTab=>"DeleteTab", RecordedAction::ActivateTab=>"ActivateTab", RecordedAction::SetActiveAlt=>"SetActiveAlt", RecordedAction::MarkFullscreenWindow=>"MarkFullscreenWindow", RecordedAction::SetProgressValue=>"SetProgressValue", RecordedAction::SetProgressState=>"SetProgressState", RecordedAction::RegisterTab=>"RegisterTab", RecordedAction::UnregisterTab=>"UnregisterTab", RecordedAction::SetTabOrder=>"SetTabOrder", RecordedAction::SetTabActive=>"SetTabActive", RecordedAction::ThumbBarAddButtons=>"ThumbBarAddButtons", RecordedAction::ThumbBarUpdateButtons=>"ThumbBarUpdateButtons", RecordedAction::ThumbBarSetImageList=>"ThumbBarSetImageList", RecordedAction::SetOverlayIcon=>"SetOverlayIcon", RecordedAction::SetThumbnailTooltip=>"SetThumbnailTooltip", RecordedAction::SetThumbnailClip=>"SetThumbnailClip", } }
}

/// GUID stand-in (fields mirror the Win32 `GUID` layout).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Guid { pub data1: u32, pub data2: u16, pub data3: u16, pub data4: [u8; 8] }
pub const CLSID_TASKBAR_LIST: Guid = Guid { data1: 0x56FDF344, data2: 0xFD6D, data3: 0x11D0,
    data4: [0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90] };
pub const IID_ITASKBAR_LIST: Guid = Guid { data1: 0x56FDF342, data2: 0xFD6D, data3: 0x11D0,
    data4: [0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90] };
pub const IID_ITASKBAR_LIST2: Guid = Guid { data1: 0x602D4995, data2: 0xB13A, data3: 0x429b,
    data4: [0xA6, 0x6E, 0x19, 0x35, 0xE4, 0x4F, 0x43, 0x17] };
pub const IID_ITASK_LIST3: Guid = Guid { data1: 0xEA1AFB91, data2: 0x9E28, data3: 0x4B86,
    data4: [0x90, 0xE9, 0x9E, 0x9F, 0x8A, 0x5E, 0xEF, 0xAF] };
/// `THUMBBUTTONFLAGS` values verified against the original.
pub mod thumb_button_flags {
    pub const ENABLED: u32 = 0; pub const DISABLED: u32 = 0x1;
    pub const DISMISSONCLICK: u32 = 0x2; pub const NOBACKGROUND: u32 = 0x4;
    pub const HIDDEN: u32 = 0x8; pub const NONINTERACTIVE: u32 = 0x10;
}
/// `THUMBBUTTONMASK` values verified against the original.
pub mod thumb_button_mask {
    pub const BITMAP: u32 = 0x1; pub const ICON: u32 = 0x2;
    pub const TOOLTIP: u32 = 0x4; pub const FLAGS: u32 = 0x8;
}
/// `TBPFLAG` progress states verified against the original.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum ProgressState { #[default] NoProgress = 0, Indeterminate = 0x1, Normal = 0x2,
    Error = 0x4, Paused = 0x8 }
pub const THBN_CLICKED: u32 = 0x1800;
/// `THUMBBUTTON` stand-in; tooltip capacity is 260 wide chars in the original.
pub const THUMB_TIP_CAPACITY: usize = 260;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThumbButton { pub mask: u32, pub id: u32, pub bitmap: u32, pub icon: u64,
    pub tip: String, pub flags: u32 }
impl ThumbButton {
    pub fn tip_truncated(&self) -> String { self.tip.chars().take(THUMB_TIP_CAPACITY - 1).collect() }
}
/// Progress fraction clamped to 0..=1 (zero total means indeterminate).
pub fn progress_fraction(completed: u64, total: u64) -> Option<f64> {
    if total == 0 { None } else { Some((completed as f64 / total as f64).clamp(0.0, 1.0)) }
}
#[derive(Clone, Debug, Default)]
pub struct TaskbarWin32 { initialized: bool, tabs: Vec<u64>, progress: ProgressState,
    actions: Vec<RecordedAction> }
impl TaskbarWin32 {
    pub fn hr_init(&mut self) -> Success {
        self.initialized = true; self.actions.push(RecordedAction::HrInit); Success::Success
    }
    pub fn add_tab(&mut self, hwnd: u64) -> Success {
        if !self.initialized || self.tabs.contains(&hwnd) { return Success::Failure; }
        self.tabs.push(hwnd); self.actions.push(RecordedAction::AddTab); Success::Success
    }
    pub fn delete_tab(&mut self, hwnd: u64) -> Success {
        let before = self.tabs.len(); self.tabs.retain(|t| *t != hwnd);
        if self.tabs.len() < before { Success::Success } else { Success::Failure }
    }
    pub fn set_progress_state(&mut self, state: ProgressState) { self.progress = state; }
    pub fn progress_state(&self) -> ProgressState { self.progress }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn taskbar_logic() {
        assert_eq!(CLSID_TASKBAR_LIST.data1, 0x56FDF344);
        assert_eq!(ProgressState::Paused as u32, 0x8);
        assert_eq!(THBN_CLICKED, 0x1800);
        assert_eq!(progress_fraction(1, 4), Some(0.25));
        assert_eq!(progress_fraction(1, 0), None);
        let mut t = TaskbarWin32::default();
        assert_eq!(t.add_tab(1), Success::Failure);
        t.hr_init(); assert_eq!(t.add_tab(1), Success::Success);
        assert_eq!(t.delete_tab(1), Success::Success);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_TaskbarWin32.hh");
        assert_eq!(ORIGINAL_LINES, 116);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
