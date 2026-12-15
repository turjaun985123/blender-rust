//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Buttons.cc`.
//!
//! Button state get/set/clear; unknown masks read false and ignore writes.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Buttons.cc";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Button { None = -1, Left = 0, Middle = 1, Right = 2, Button4 = 3, Button5 = 4, Button6 = 5, Button7 = 6 }
pub const BUTTON_NUM: i32 = 7;
/// Seven one-bit button states (left..button7), stored as a mask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Buttons { bits: u8 }
impl Buttons {
    pub fn new() -> Self { Self { bits: 0 } }
    pub fn get(&self, mask: Button) -> bool {
        match mask { Button::None => false, b => self.bits & (1u8 << b as u8) != 0 }
    }
    pub fn set(&mut self, mask: Button, down: bool) {
        if mask == Button::None { return; }
        if down { self.bits |= 1u8 << mask as u8; } else { self.bits &= !(1u8 << mask as u8); }
    }
    pub fn clear(&mut self) { self.bits = 0; }
    pub fn bits(&self) -> u8 { self.bits }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn get_set_clear() {
        let mut b = Buttons::new();
        assert!(!b.get(Button::Left));
        b.set(Button::Left, true); b.set(Button::Button7, true); b.set(Button::None, true);
        assert!(b.get(Button::Left) && b.get(Button::Button7) && !b.get(Button::None));
        assert_eq!(b.bits(), 0b100_0001);
        b.set(Button::Left, false); assert!(!b.get(Button::Left));
        b.clear(); assert_eq!(b.bits(), 0);
    }
}
