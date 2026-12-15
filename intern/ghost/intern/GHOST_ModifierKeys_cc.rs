//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ModifierKeys.cc`.
//!
//! Implementation of the modifier-key state: mask-to-key-code mapping and
//! per-key get/set/clear/equals over ten left/right bits. Upstream asserts
//! on an out-of-range mask; here the mask is an enum, and the raw-integer
//! entry points reproduce the assert-and-default behaviour explicitly.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ModifierKeys.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 155;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Mirrors `GHOST_TModifierKey` (0..=9 plus count sentinel 10).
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
    pub fn from_raw(raw: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|k| *k as i32 == raw)
    }
}

/// Modifier subset of `GHOST_TKey`; values from `0x100` in
/// shift/control/alt/OS/hyper order.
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

/// `GHOST_ModifierKeys`, packed as a mask in `ModifierKey` order.
/// The constructor clears every bit, exactly like upstream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierKeys {
    bits: u16,
}
impl ModifierKeys {
    pub fn new() -> Self {
        let mut keys = Self { bits: 0 };
        keys.clear();
        keys
    }
    /// `getModifierKeyCode`: note alt/control swap relative to key values.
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
    /// Raw-mask variant: invalid masks yield `Key::Unknown`
    /// (upstream asserts, then returns the same).
    pub fn modifier_key_code_raw(raw: i32) -> Key {
        ModifierKey::from_raw(raw).map_or(Key::Unknown, Self::modifier_key_code)
    }
    pub fn get(&self, mask: ModifierKey) -> bool {
        self.bits & (1u16 << mask as u16) != 0
    }
    /// Invalid raw mask reads as `false` upstream.
    pub fn get_raw(&self, raw: i32) -> bool {
        ModifierKey::from_raw(raw).is_some_and(|m| self.get(m))
    }
    pub fn set(&mut self, mask: ModifierKey, down: bool) {
        if down {
            self.bits |= 1u16 << mask as u16;
        } else {
            self.bits &= !(1u16 << mask as u16);
        }
    }
    /// Invalid raw mask is a no-op upstream.
    pub fn set_raw(&mut self, raw: i32, down: bool) {
        if let Some(mask) = ModifierKey::from_raw(raw) {
            self.set(mask, down);
        }
    }
    pub fn clear(&mut self) {
        self.bits = 0;
    }
    pub fn equals(&self, other: &ModifierKeys) -> bool {
        ModifierKey::ALL.into_iter().all(|m| self.get(m) == other.get(m))
    }
    pub fn any_down(&self) -> bool {
        self.bits != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping_and_state() {
        assert_eq!(ModifierKeys::modifier_key_code_raw(2), Key::LeftAlt);
        assert_eq!(ModifierKeys::modifier_key_code_raw(99), Key::Unknown);
        let mut k = ModifierKeys::new();
        assert!(!k.any_down());
        k.set_raw(0, true);
        k.set_raw(99, true);
        assert!(k.get(ModifierKey::LeftShift));
        assert!(!k.get_raw(99));
        let mut other = ModifierKeys::new();
        other.set(ModifierKey::LeftShift, true);
        assert!(k.equals(&other));
        k.clear();
        assert!(!k.equals(&other));
    }
}
