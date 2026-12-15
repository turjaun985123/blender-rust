// Rust port of upstream Blender file `source/blender/blenlib/BLI_enum_flags.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_enum_flags.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 88;
/// Conversion status of this file.
pub const STATUS: &str = "written";


// Bit-flag operators for enum-like types. Implement `EnumFlags` (or use
// `enum_operators!` on a `#[repr(u64)]` enum with a `from_bits`
// constructor) to get `|`, `&`, `~` (via `BitwiseNotEnumValue`, so
// masking cannot manufacture invalid enum values), `|=`, `&=`, `^=`,
// plus `flag_is_set` / `flag_update`.

use std::marker::PhantomData;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXorAssign, Not};

pub trait EnumFlags: Copy {
    fn bits(self) -> u64;
    fn from_bits(bits: u64) -> Self;
}

/// Result of `~flag`: a raw mask, not a (possibly invalid) enum value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitwiseNotEnumValue<T> {
    pub value: u64,
    marker: PhantomData<T>,
}
impl<T> BitwiseNotEnumValue<T> {
    pub const fn new(value: u64) -> Self { Self { value, marker: PhantomData } }
}
impl<T> From<BitwiseNotEnumValue<T>> for u64 {
    fn from(v: BitwiseNotEnumValue<T>) -> u64 { v.value }
}

pub fn flag_is_set<T: EnumFlags>(flags: T, flag_to_test: T) -> bool {
    flags.bits() & flag_to_test.bits() != 0
}
pub fn flag_update<T: EnumFlags>(flags: &mut T, flag_to_set: T, new_flag_value: bool) {
    if new_flag_value {
        *flags = T::from_bits(flags.bits() | flag_to_set.bits());
    } else {
        *flags = T::from_bits(flags.bits() & !flag_to_set.bits());
    }
}

/// Generate the full operator set for a type implementing `EnumFlags`.
///
/// Coupling: the expansion refers to `$crate::bli_enum_flags_hh::...`,
/// i.e. it assumes this file is mounted as module `bli_enum_flags_hh`
/// at the root of the invoking crate (as in the blenlib check crate,
/// `crates/blenlib/src/lib.rs`). `#[macro_export]` puts the macro itself
/// at the crate root, but `EnumFlags`/`BitwiseNotEnumValue` live in this
/// module, not at the root. If the mount point is renamed, update these
/// paths to match.
#[macro_export]
macro_rules! enum_operators {
    ($t:ty) => {
        impl core::ops::BitOr for $t {
            type Output = Self;
            fn bitor(self, rhs: Self) -> Self {
                <$t as $crate::bli_enum_flags_hh::EnumFlags>::from_bits(
                    <$t as $crate::bli_enum_flags_hh::EnumFlags>::bits(self)
                        | <$t as $crate::bli_enum_flags_hh::EnumFlags>::bits(rhs),
                )
            }
        }
        impl core::ops::BitAnd for $t {
            type Output = Self;
            fn bitand(self, rhs: Self) -> Self {
                <$t as $crate::bli_enum_flags_hh::EnumFlags>::from_bits(
                    <$t as $crate::bli_enum_flags_hh::EnumFlags>::bits(self)
                        & <$t as $crate::bli_enum_flags_hh::EnumFlags>::bits(rhs),
                )
            }
        }
        impl core::ops::BitAnd<$crate::bli_enum_flags_hh::BitwiseNotEnumValue<$t>> for $t {
            type Output = Self;
            fn bitand(self, rhs: $crate::bli_enum_flags_hh::BitwiseNotEnumValue<$t>) -> Self {
                <$t as $crate::bli_enum_flags_hh::EnumFlags>::from_bits(
                    <$t as $crate::bli_enum_flags_hh::EnumFlags>::bits(self) & rhs.value,
                )
            }
        }
        impl core::ops::Not for $t {
            type Output = $crate::bli_enum_flags_hh::BitwiseNotEnumValue<$t>;
            fn not(self) -> Self::Output {
                $crate::bli_enum_flags_hh::BitwiseNotEnumValue::new(!<$t as $crate::bli_enum_flags_hh::EnumFlags>::bits(self))
            }
        }
        impl core::ops::BitOrAssign for $t {
            fn bitor_assign(&mut self, rhs: Self) { *self = *self | rhs; }
        }
        impl core::ops::BitAndAssign for $t {
            fn bitand_assign(&mut self, rhs: Self) { *self = *self & rhs; }
        }
        impl core::ops::BitAndAssign<$crate::bli_enum_flags_hh::BitwiseNotEnumValue<$t>> for $t {
            fn bitand_assign(&mut self, rhs: $crate::bli_enum_flags_hh::BitwiseNotEnumValue<$t>) {
                *self = *self & rhs;
            }
        }
        impl core::ops::BitXorAssign for $t {
            fn bitxor_assign(&mut self, rhs: Self) {
                *self = <$t as $crate::bli_enum_flags_hh::EnumFlags>::from_bits(
                    <$t as $crate::bli_enum_flags_hh::EnumFlags>::bits(*self)
                        ^ <$t as $crate::bli_enum_flags_hh::EnumFlags>::bits(rhs),
                );
            }
        }
    };
}

// Keep the trait-object-free operator traits referenced for docs.
#[allow(dead_code)]
fn _ops_in_scope<T: BitOr + BitAnd + Not + BitOrAssign + BitAndAssign + BitXorAssign>() {}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Flags(u64);
    impl EnumFlags for Flags {
        fn bits(self) -> u64 { self.0 }
        fn from_bits(bits: u64) -> Self { Self(bits) }
    }
    crate::enum_operators!(Flags);
    #[test]
    fn operators() {
        let a = Flags(0b001) | Flags(0b010);
        assert_eq!(a, Flags(0b011));
        assert_eq!(a & !Flags(0b001), Flags(0b010));
        assert!(flag_is_set(a, Flags(0b010)));
        let mut b = a;
        flag_update(&mut b, Flags(0b100), true);
        assert_eq!(b, Flags(0b111));
        flag_update(&mut b, Flags(0b001), false);
        assert_eq!(b, Flags(0b110));
        b ^= Flags(0b110);
        assert_eq!(b, Flags(0));
    }
}
