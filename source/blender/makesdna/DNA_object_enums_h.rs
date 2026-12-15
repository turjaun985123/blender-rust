//! Rust port of upstream Blender DNA header `DNA_object_enums.h` (makesdna).
//!
//! DNA structs are the on-disk `.blend` data definitions: field order and the
//! explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
//! intent (alignment/padding) matches the C++ definition. C++ pointers become
//! `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
//! stored as remapped addresses, not inline data. Enums are transparent
//! newtypes over their C++ underlying type so flag combinations and values
//! without a named variant stay representable, exactly as in C++.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_object_enums.h";
pub const ORIGINAL_LINES: usize = 76;
pub const STATUS: &str = "written";

// Constants from `#define`s in the original header.
pub const OB_MODE_ALL_PAINT_MESH: i32 = ((eObjectMode::OB_MODE_SCULPT.0 | eObjectMode::OB_MODE_VERTEX_PAINT.0 | eObjectMode::OB_MODE_WEIGHT_PAINT.0 | eObjectMode::OB_MODE_TEXTURE_PAINT.0)) as i32;
pub const OB_MODE_ALL_PAINT_GPENCIL: i32 = ((eObjectMode::OB_MODE_PAINT_GREASE_PENCIL.0 | eObjectMode::OB_MODE_SCULPT_GREASE_PENCIL.0 | eObjectMode::OB_MODE_WEIGHT_GREASE_PENCIL.0 | eObjectMode::OB_MODE_VERTEX_GREASE_PENCIL.0)) as i32;
pub const OB_MODE_ALL_PAINT: i32 = ((OB_MODE_ALL_PAINT_MESH | OB_MODE_ALL_PAINT_GPENCIL | eObjectMode::OB_MODE_SCULPT_CURVES.0)) as i32;
pub const OB_MODE_ALL_SCULPT: i32 = ((eObjectMode::OB_MODE_SCULPT.0 | eObjectMode::OB_MODE_VERTEX_PAINT.0 | eObjectMode::OB_MODE_WEIGHT_PAINT.0)) as i32;
pub const OB_MODE_ALL_WEIGHT_PAINT: i32 = ((eObjectMode::OB_MODE_WEIGHT_PAINT.0 | eObjectMode::OB_MODE_WEIGHT_GREASE_PENCIL.0)) as i32;
pub const OB_MODE_ALL_MODE_DATA: i32 = ((eObjectMode::OB_MODE_EDIT.0 | eObjectMode::OB_MODE_VERTEX_PAINT.0 | eObjectMode::OB_MODE_WEIGHT_PAINT.0 | eObjectMode::OB_MODE_SCULPT.0 | eObjectMode::OB_MODE_POSE.0 | eObjectMode::OB_MODE_PAINT_GREASE_PENCIL.0 | eObjectMode::OB_MODE_EDIT_GPENCIL_LEGACY.0 | eObjectMode::OB_MODE_SCULPT_GREASE_PENCIL.0 | eObjectMode::OB_MODE_WEIGHT_GREASE_PENCIL.0 | eObjectMode::OB_MODE_VERTEX_GREASE_PENCIL.0 | eObjectMode::OB_MODE_SCULPT_CURVES.0)) as i32;

/// DNA enum `eObjectMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eObjectMode(pub i32);
impl eObjectMode {
    pub const OB_MODE_OBJECT: Self = Self((0) as i32);
    pub const OB_MODE_EDIT: Self = Self((1 << 0) as i32);
    pub const OB_MODE_SCULPT: Self = Self((1 << 1) as i32);
    pub const OB_MODE_VERTEX_PAINT: Self = Self((1 << 2) as i32);
    pub const OB_MODE_WEIGHT_PAINT: Self = Self((1 << 3) as i32);
    pub const OB_MODE_TEXTURE_PAINT: Self = Self((1 << 4) as i32);
    pub const OB_MODE_PARTICLE_EDIT: Self = Self((1 << 5) as i32);
    pub const OB_MODE_POSE: Self = Self((1 << 6) as i32);
    pub const OB_MODE_EDIT_GPENCIL_LEGACY: Self = Self((1 << 7) as i32);
    pub const OB_MODE_PAINT_GREASE_PENCIL: Self = Self((1 << 8) as i32);
    pub const OB_MODE_SCULPT_GREASE_PENCIL: Self = Self((1 << 9) as i32);
    pub const OB_MODE_WEIGHT_GREASE_PENCIL: Self = Self((1 << 10) as i32);
    pub const OB_MODE_VERTEX_GREASE_PENCIL: Self = Self((1 << 11) as i32);
    pub const OB_MODE_SCULPT_CURVES: Self = Self((1 << 12) as i32);
}
impl core::ops::BitOr for eObjectMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eObjectMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eObjectMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eObjectMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eObjectMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eObjectMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eDrawType` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eDrawType(pub i8);
impl eDrawType {
    pub const OB_BOUNDBOX: Self = Self((1) as i8);
    pub const OB_WIRE: Self = Self((2) as i8);
    pub const OB_SOLID: Self = Self((3) as i8);
    pub const OB_MATERIAL: Self = Self((4) as i8);
    pub const OB_TEXTURE: Self = Self((5) as i8);
    pub const OB_RENDER: Self = Self((6) as i8);
}
impl core::ops::BitOr for eDrawType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDrawType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDrawType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDrawType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eDrawType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDrawType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(eObjectMode::OB_MODE_OBJECT.0, 0 as i32);
        assert_eq!(eObjectMode::OB_MODE_EDIT.0, 1 as i32);
        assert_eq!(eObjectMode::OB_MODE_SCULPT.0, 2 as i32);
        assert_eq!(eDrawType::OB_BOUNDBOX.0, 1 as i8);
        assert_eq!(eDrawType::OB_WIRE.0, 2 as i8);
        assert_eq!(eDrawType::OB_SOLID.0, 3 as i8);
    }
}
