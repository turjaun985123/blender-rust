//! Rust port of upstream Blender `source/blender/blenfont/BLF_enums.hh`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Shadow kinds, word-wrap modes and text-style flags, with the flag
//! arithmetic upstream gets from its enum-operators helper.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/BLF_enums.hh";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written";

/// How a drop shadow / outline is rendered behind glyphs. Discriminants
/// match upstream (note the gap: blur sizes double as kernel widths).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum FontShadowType {
    #[default]
    None = 0,
    /// Offset copy without blur.
    Sharp = 1,
    Blur3x3 = 3,
    Blur5x5 = 5,
    Outline = 6,
}

impl FontShadowType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::None,
            1 => Self::Sharp,
            3 => Self::Blur3x3,
            5 => Self::Blur5x5,
            6 => Self::Outline,
            _ => return None,
        })
    }
    pub fn blur_radius(self) -> i32 {
        match self {
            Self::Blur3x3 => 1,
            Self::Blur5x5 => 2,
            _ => 0,
        }
    }
    pub fn is_shadow(self) -> bool { self != Self::None }
}

/// Word-wrap strategy; combinable flags (e.g. Typographical | HardLimit).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BlfWrapMode(pub i32);

impl BlfWrapMode {
    /// Only on ASCII space and line feed. Legacy and invariant.
    pub const MINIMAL: Self = Self(0);
    /// Multilingual, informed by Unicode Standard Annex #14.
    pub const TYPOGRAPHICAL: Self = Self(1 << 0);
    /// Wrap on file-path separators, space, underscores.
    pub const PATH: Self = Self(1 << 1);
    /// Line break at the width limit even mid-word.
    pub const HARD_LIMIT: Self = Self(1 << 2);
    pub fn contains(self, other: Self) -> bool {
        other.0 == 0 || (self.0 & other.0) == other.0
    }
    pub fn is_minimal(self) -> bool { self.0 == 0 }
}
impl std::ops::BitOr for BlfWrapMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for BlfWrapMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl std::ops::BitOrAssign for BlfWrapMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}

/// Text style options. Bit positions match upstream exactly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontFlags(pub i32);

impl FontFlags {
    pub const NONE: Self = Self(0);
    pub const WORD_WRAP: Self = Self(1 << 6);
    pub const MONOCHROME: Self = Self(1 << 7);
    pub const HINTING_NONE: Self = Self(1 << 8);
    pub const HINTING_SLIGHT: Self = Self(1 << 9);
    pub const HINTING_FULL: Self = Self(1 << 10);
    pub const BOLD: Self = Self(1 << 11);
    pub const ITALIC: Self = Self(1 << 12);
    pub const RENDER_SUBPIXELAA: Self = Self(1 << 18);
    pub const NO_FALLBACK: Self = Self(1 << 19);
    pub fn contains(self, other: Self) -> bool { (self.0 & other.0) == other.0 }
    pub fn without(self, other: Self) -> Self { Self(self.0 & !other.0) }
    /// Selected hinting level; full wins over slight/none.
    pub fn hinting(self) -> Option<Hinting> {
        if self.contains(Self::HINTING_FULL) { Some(Hinting::Full) }
        else if self.contains(Self::HINTING_SLIGHT) { Some(Hinting::Slight) }
        else if self.contains(Self::HINTING_NONE) { Some(Hinting::None) }
        else { None }
    }
}
impl std::ops::BitOr for FontFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for FontFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl std::ops::BitOrAssign for FontFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hinting { None, Slight, Full }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discriminants_and_flags() {
        assert_eq!(FontShadowType::Blur5x5 as i32, 5);
        assert_eq!(FontShadowType::from_i32(2), None);
        assert_eq!(FontShadowType::Blur3x3.blur_radius(), 1);
        let m = BlfWrapMode::TYPOGRAPHICAL | BlfWrapMode::HARD_LIMIT;
        assert!(m.contains(BlfWrapMode::HARD_LIMIT) && !m.is_minimal());
        let f = FontFlags::BOLD | FontFlags::HINTING_SLIGHT | FontFlags::HINTING_FULL;
        assert_eq!(f.hinting(), Some(Hinting::Full));
        assert!(!f.without(FontFlags::BOLD).contains(FontFlags::BOLD));
        assert_eq!(FontFlags::WORD_WRAP.0, 64);
    }
}
