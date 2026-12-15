//! Shared interface type aliases, size limits and callback signatures.
//! Callback execution (menus, tooltips) is recorded as actions; the
//! limits, alignment enum and truncation logic are computed for real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_interface_types.hh";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";

pub const UI_MAX_DRAW_STR: usize = 550;
pub const UI_MAX_NAME_STR: usize = 256;
pub const UI_MAX_SHORTCUT_STR: usize = 64;
pub const RNA_NO_INDEX: i32 = -1;

/// `uiFontStyle.align` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum FontStyleAlign {
    Left = 0,
    Center = 1,
    Right = 2,
}

impl FontStyleAlign {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 0 => Some(Self::Left), 1 => Some(Self::Center), 2 => Some(Self::Right), _ => None }
    }
    /// Horizontal offset of `text_w` inside a box of `box_w` for this alignment.
    pub fn offset(self, box_w: f32, text_w: f32) -> f32 {
        let slack = (box_w - text_w).max(0.0);
        match self { Self::Left => 0.0, Self::Center => slack * 0.5, Self::Right => slack }
    }
}

/// Opaque stand-ins for the forward-declared types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockRef(pub u64);
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ButtonRef(pub u64);
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LayoutRef(pub u64);
#[derive(Clone, Debug, Default)]
pub struct TooltipData { pub title: String, pub body: String, pub shortcut: String }
/// `ocio::Display`, aliased `ColorManagedDisplay` upstream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColorManagedDisplay { pub name: String }

/// Recorded invocations of the C function-pointer callbacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallbackAction {
    MenuCreate { layout: LayoutRef, arg: u64 },
    MenuHandle { arg: u64, event: i32 },
    /// Ctrl-wheel cycling; direction is +1 / -1.
    MenuStep { direction: i32, arg: u64 },
    CopyArg { arg: u64 },
    FreeArg { arg: u64 },
    Tooltip { arg: u64, tip: String },
    TooltipCustom { button: ButtonRef, arg: u64 },
}

impl CallbackAction {
    pub fn menu_step(direction: i32, arg: u64) -> Self {
        Self::MenuStep { direction: direction.signum(), arg }
    }
}

/// Truncate to a UI string limit on a char boundary (draw/name/shortcut).
pub fn truncate_ui_str(s: &str, limit: usize) -> &str {
    if s.len() <= limit { return s; }
    let mut end = limit;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    &s[..end]
}
pub fn draw_str(s: &str) -> &str { truncate_ui_str(s, UI_MAX_DRAW_STR) }
pub fn name_str(s: &str) -> &str { truncate_ui_str(s, UI_MAX_NAME_STR) }
pub fn shortcut_str(s: &str) -> &str { truncate_ui_str(s, UI_MAX_SHORTCUT_STR) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn align_offsets() {
        assert_eq!(FontStyleAlign::Center.offset(100.0, 40.0), 30.0);
        assert_eq!(FontStyleAlign::Right.offset(100.0, 140.0), 0.0);
        assert_eq!(FontStyleAlign::from_i32(2), Some(FontStyleAlign::Right));
        assert_eq!(FontStyleAlign::from_i32(9), None);
    }
    #[test]
    fn truncation_is_char_safe() {
        let s = "é".repeat(200);
        assert!(name_str(&s).len() <= UI_MAX_NAME_STR);
        assert_eq!(CallbackAction::menu_step(-5, 1), CallbackAction::MenuStep { direction: -1, arg: 1 });
    }
}
