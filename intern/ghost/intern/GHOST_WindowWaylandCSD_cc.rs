//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowWaylandCSD.cc`.
//!
//! Wayland CSD layout parsing: button string, default layout, GNOME check.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowWaylandCSD.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 127;
/// Conversion status of this file.
pub const STATUS: &str = "written";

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

/// `GHOST_TCSD_Type` values verified against `GHOST_Types.hh`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CsdType { #[default] Body = 0, BorderTopLeft = 1, BorderTopRight = 2,
    BorderBottomLeft = 3, BorderBottomRight = 4, BorderTop = 5, BorderBottom = 6,
    BorderLeft = 7, BorderRight = 8, ButtonClose = 9, ButtonMaximize = 10,
    ButtonMinimize = 11, ButtonMenu = 12, Titlebar = 13 }
pub const CSD_TYPE_NUM: i32 = CsdType::Titlebar as i32 + 1;
/// Layout capacity: `buttons[5]` in the original struct.
pub const CSD_BUTTONS_CAPACITY: usize = 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsdLayout { pub buttons: [CsdType; CSD_BUTTONS_CAPACITY], pub buttons_num: usize }
impl Default for CsdLayout {
    fn default() -> Self { Self { buttons: [CsdType::Body; CSD_BUTTONS_CAPACITY], buttons_num: 0 } }
}
impl CsdLayout {
    pub fn active(&self) -> &[CsdType] { &self.buttons[..self.buttons_num] }
}
/// Desktop kinds (`GWL_CurrentDesktopType`: Other=0, Gnome, KDE).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CurrentDesktopType { #[default] Other = 0, Gnome = 1, Kde = 2 }
/// CSD is used on GNOME only (original `GHOST_WindowCSD_Check`).
pub fn csd_check(desktop: CurrentDesktopType) -> bool {
    desktop == CurrentDesktopType::Gnome
}
fn parse_buttons(buttons: &str, mask: &mut u32, out: &mut Vec<CsdType>, capacity: usize) {
    for button_id in buttons.split(',') {
        if out.len() >= capacity { break; }
        if button_id.is_empty() && buttons.is_empty() { break; }
        let value = match button_id {
            "close" => CsdType::ButtonClose,
            "maximize" => CsdType::ButtonMaximize,
            "minimize" => CsdType::ButtonMinimize,
            "icon" => CsdType::ButtonMenu,
            _ => CsdType::Body,
        };
        if value != CsdType::Body {
            let value_mask = 1u32 << (value as u32);
            if *mask & value_mask == 0 {
                *mask |= value_mask;
                out.push(value);
            }
        }
    }
}
/// Fill layout from e.g. `icon:minimize,maximize,close`; false when no
/// known buttons are found. Unknown names are skipped, duplicates once.
pub fn layout_from_string(layout: &mut CsdLayout, buttons: &str) -> bool {
    let (left, right) = match buttons.split_once(':') {
        Some((l, r)) => (l, r),
        None => ("", buttons),
    };
    let mut items: Vec<CsdType> = Vec::new();
    let mut mask: u32 = 0;
    parse_buttons(left, &mut mask, &mut items, CSD_BUTTONS_CAPACITY);
    if items.len() < CSD_BUTTONS_CAPACITY { items.push(CsdType::Titlebar); }
    let capacity = CSD_BUTTONS_CAPACITY;
    parse_buttons(right, &mut mask, &mut items, capacity);
    layout.buttons = [CsdType::Body; CSD_BUTTONS_CAPACITY];
    for (i, item) in items.iter().enumerate() { layout.buttons[i] = *item; }
    layout.buttons_num = items.len();
    mask != 0
}
pub fn layout_default(layout: &mut CsdLayout) {
    layout.buttons = [CsdType::ButtonMenu, CsdType::Titlebar, CsdType::ButtonMinimize,
                      CsdType::ButtonMaximize, CsdType::ButtonClose];
    layout.buttons_num = 5;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csd_logic() {
        let mut layout = CsdLayout::default();
        assert!(layout_from_string(&mut layout, "icon:minimize,maximize,close"));
        assert_eq!(layout.active(), &[CsdType::ButtonMenu, CsdType::Titlebar,
            CsdType::ButtonMinimize, CsdType::ButtonMaximize, CsdType::ButtonClose]);
        assert!(!layout_from_string(&mut layout, "bogus:also-bogus"));
        let mut def = CsdLayout::default();
        layout_default(&mut def);
        assert_eq!(def.buttons_num, 5);
        assert!(csd_check(CurrentDesktopType::Gnome));
        assert!(!csd_check(CurrentDesktopType::Kde));
        assert_eq!(CSD_TYPE_NUM, 14);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowWaylandCSD.cc");
        assert_eq!(ORIGINAL_LINES, 127);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
