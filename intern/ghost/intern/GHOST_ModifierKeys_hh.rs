//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ModifierKeys.hh`.
//!
//! Declaration of the modifier-key state struct: ten left/right bits
//! (shift, alt, control, OS, hyper). Behaviour lives in the `.cc` twin;
//! the same type is re-declared here so this file stands alone.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ModifierKeys.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 76;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Mirrors `GHOST_TModifierKey` (values 0..=9, then the count sentinel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
impl ModifierKey {
    pub const ALL: [ModifierKey; 10] = [
        ModifierKey::LeftShift, ModifierKey::RightShift, ModifierKey::LeftAlt,
        ModifierKey::RightAlt, ModifierKey::LeftControl, ModifierKey::RightControl,
        ModifierKey::LeftOs, ModifierKey::RightOs, ModifierKey::LeftHyper,
        ModifierKey::RightHyper,
    ];
    /// `GHOST_kModifierKeyNum`.
    pub const NUM: i32 = 10;
}

/// Subset of `GHOST_TKey` the modifier mapping can produce. Modifier keys
/// start at `0x100` upstream, in shift/control/alt/OS/hyper order (note:
/// not the same order as `GHOST_TModifierKey`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Key {
    #[default]
    Unknown = -1,
    LeftShift = 0x100,
    RightShift = 0x101,
    LeftControl = 0x102,
    RightControl = 0x103,
    LeftAlt = 0x104,
    RightAlt = 0x105,
    LeftOs = 0x106,
    RightOs = 0x107,
    LeftHyper = 0x108,
    RightHyper = 0x109,
}

/// `GHOST_ModifierKeys`: one bit per modifier, left/right discriminated.
/// Stored as a `u16` mask in `ModifierKey` order instead of C++ bit-fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierKeys {
    bits: u16,
}
impl ModifierKeys {
    pub fn new() -> Self {
        Self { bits: 0 }
    }
    /// `getModifierKeyCode(mask)`.
    pub fn modifier_key_code(mask: ModifierKey) -> Key {
        match mask {
            ModifierKey::LeftShift => Key::LeftShift,
            ModifierKey::RightShift => Key::RightShift,
            ModifierKey::LeftAlt => Key::LeftAlt,
            ModifierKey::RightAlt => Key::RightAlt,
            ModifierKey::LeftControl => Key::LeftControl,
            ModifierKey::RightControl => Key::RightControl,
            ModifierKey::LeftOs => Key::LeftOs,
            ModifierKey::RightOs => Key::RightOs,
            ModifierKey::LeftHyper => Key::LeftHyper,
            ModifierKey::RightHyper => Key::RightHyper,
        }
    }
    pub fn get(&self, mask: ModifierKey) -> bool {
        self.bits & (1u16 << mask as u16) != 0
    }
    pub fn set(&mut self, mask: ModifierKey, down: bool) {
        if down {
            self.bits |= 1u16 << mask as u16;
        } else {
            self.bits &= !(1u16 << mask as u16);
        }
    }
    pub fn clear(&mut self) {
        self.bits = 0;
    }
    pub fn equals(&self, other: &ModifierKeys) -> bool {
        self.bits == other.bits
    }
    pub fn bits(&self) -> u16 {
        self.bits
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bits_round_trip() {
        let mut k = ModifierKeys::new();
        assert!(!k.get(ModifierKey::LeftShift));
        k.set(ModifierKey::RightHyper, true);
        assert!(k.get(ModifierKey::RightHyper));
        assert_eq!(ModifierKeys::modifier_key_code(ModifierKey::LeftAlt), Key::LeftAlt);
        let mut other = ModifierKeys::new();
        other.set(ModifierKey::RightHyper, true);
        assert!(k.equals(&other));
        k.clear();
        assert_eq!(k.bits(), 0);
    }
}
