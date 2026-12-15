//! Rust port of the DNA definitions in `source/blender/makesdna/DNA_lineart_types.h`.
//!
//! Field order, field names, fixed array sizes, explicit padding
//! members and enumeration values follow the original header, since
//! DNA layout is part of the .blend file format. Pointers stay raw
//! pointers (null by default) so member sizes match the C layout;
//! ownership/lifetime rules live in the code that uses these types,
//! exactly as in the original. Types defined in other headers are
//! duplicated locally where they are enumerations, and represented
//! by opaque stand-ins where they are structs (see STATUS).

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_lineart_types.h";
pub const ORIGINAL_LINES: usize = 82;
pub const STATUS: &str = "written";

// Constants from preprocessor definitions in the original header.
pub const MOD_LINEART_EDGE_FLAG_ALL_TYPE: i64 = (0x01ff) as i64;
pub const MOD_LINEART_EDGE_FLAG_INIT_TYPE: i64 = (0x37) as i64;
pub const MOD_LINEART_EDGE_FLAG_TYPE_MAX_BITS: i64 = (7) as i64;

/// DNA enumeration `eLineartMainFlags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineartMainFlags(pub i32);
impl eLineartMainFlags {
    pub const MOD_LINEART_INTERSECTION_AS_CONTOUR: Self = Self(((1 << 0)) as i32);
    pub const MOD_LINEART_EVERYTHING_AS_CONTOUR: Self = Self(((1 << 1)) as i32);
    pub const MOD_LINEART_ALLOW_DUPLI_OBJECTS: Self = Self(((1 << 2)) as i32);
    pub const MOD_LINEART_ALLOW_OVERLAPPING_EDGES: Self = Self(((1 << 3)) as i32);
    pub const MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES: Self = Self(((1 << 4)) as i32);
    pub const MOD_LINEART_LOOSE_AS_CONTOUR: Self = Self(((1 << 6)) as i32);
    pub const MOD_LINEART_INVERT_SOURCE_VGROUP: Self = Self(((1 << 7)) as i32);
    pub const MOD_LINEART_MATCH_OUTPUT_VGROUP: Self = Self(((1 << 8)) as i32);
    pub const MOD_LINEART_FILTER_FACE_MARK: Self = Self(((1 << 9)) as i32);
    pub const MOD_LINEART_FILTER_FACE_MARK_INVERT: Self = Self(((1 << 10)) as i32);
    pub const MOD_LINEART_FILTER_FACE_MARK_BOUNDARIES: Self = Self(((1 << 11)) as i32);
    pub const MOD_LINEART_CHAIN_LOOSE_EDGES: Self = Self(((1 << 12)) as i32);
    pub const MOD_LINEART_CHAIN_GEOMETRY_SPACE: Self = Self(((1 << 13)) as i32);
    pub const MOD_LINEART_ALLOW_OVERLAP_EDGE_TYPES: Self = Self(((1 << 14)) as i32);
    pub const MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES: Self = Self(((1 << 15)) as i32);
    pub const MOD_LINEART_USE_CREASE_ON_SHARP_EDGES: Self = Self(((1 << 16)) as i32);
    pub const MOD_LINEART_USE_CUSTOM_CAMERA: Self = Self(((1 << 17)) as i32);
    pub const MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR: Self = Self(((1 << 18)) as i32);
    pub const MOD_LINEART_USE_BACK_FACE_CULLING: Self = Self(((1 << 19)) as i32);
    pub const MOD_LINEART_USE_IMAGE_BOUNDARY_TRIMMING: Self = Self(((1 << 20)) as i32);
    pub const MOD_LINEART_CHAIN_PRESERVE_DETAILS: Self = Self(((1 << 22)) as i32);
    pub const MOD_LINEART_SHADOW_USE_SILHOUETTE: Self = Self(((1 << 24)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineartMainFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineartMainFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineartMainFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineartMainFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_LINEART_INTERSECTION_AS_CONTOUR: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_INTERSECTION_AS_CONTOUR;
pub const MOD_LINEART_EVERYTHING_AS_CONTOUR: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_EVERYTHING_AS_CONTOUR;
pub const MOD_LINEART_ALLOW_DUPLI_OBJECTS: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_ALLOW_DUPLI_OBJECTS;
pub const MOD_LINEART_ALLOW_OVERLAPPING_EDGES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_ALLOW_OVERLAPPING_EDGES;
pub const MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES;
pub const MOD_LINEART_LOOSE_AS_CONTOUR: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_LOOSE_AS_CONTOUR;
pub const MOD_LINEART_INVERT_SOURCE_VGROUP: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_INVERT_SOURCE_VGROUP;
pub const MOD_LINEART_MATCH_OUTPUT_VGROUP: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_MATCH_OUTPUT_VGROUP;
pub const MOD_LINEART_FILTER_FACE_MARK: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK;
pub const MOD_LINEART_FILTER_FACE_MARK_INVERT: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK_INVERT;
pub const MOD_LINEART_FILTER_FACE_MARK_BOUNDARIES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK_BOUNDARIES;
pub const MOD_LINEART_CHAIN_LOOSE_EDGES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_CHAIN_LOOSE_EDGES;
pub const MOD_LINEART_CHAIN_GEOMETRY_SPACE: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_CHAIN_GEOMETRY_SPACE;
pub const MOD_LINEART_ALLOW_OVERLAP_EDGE_TYPES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_ALLOW_OVERLAP_EDGE_TYPES;
pub const MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES;
pub const MOD_LINEART_USE_CREASE_ON_SHARP_EDGES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_CREASE_ON_SHARP_EDGES;
pub const MOD_LINEART_USE_CUSTOM_CAMERA: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_CUSTOM_CAMERA;
pub const MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR;
pub const MOD_LINEART_USE_BACK_FACE_CULLING: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_BACK_FACE_CULLING;
pub const MOD_LINEART_USE_IMAGE_BOUNDARY_TRIMMING: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_IMAGE_BOUNDARY_TRIMMING;
pub const MOD_LINEART_CHAIN_PRESERVE_DETAILS: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_CHAIN_PRESERVE_DETAILS;
pub const MOD_LINEART_SHADOW_USE_SILHOUETTE: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_SHADOW_USE_SILHOUETTE;

/// DNA enumeration `eLineartEdgeFlag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineartEdgeFlag(pub i32);
impl eLineartEdgeFlag {
    pub const MOD_LINEART_EDGE_FLAG_EDGE_MARK: Self = Self(((1 << 0)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_CONTOUR: Self = Self(((1 << 1)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_CREASE: Self = Self(((1 << 2)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_MATERIAL: Self = Self(((1 << 3)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_INTERSECTION: Self = Self(((1 << 4)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_LOOSE: Self = Self(((1 << 5)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR: Self = Self(((1 << 6)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW: Self = Self(((1 << 8)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_SHADOW_FACING_LIGHT: Self = Self(((1 << 9)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_CHAIN_PICKED: Self = Self(((1 << 10)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_CLIPPED: Self = Self(((1 << 11)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_CONTOUR_SECONDARY: Self = Self(((1 << 12)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_INHIBIT: Self = Self(((1 << 14)) as i32);
    pub const MOD_LINEART_EDGE_FLAG_NEXT_IS_DUPLICATION: Self = Self(((1 << 15)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineartEdgeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineartEdgeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineartEdgeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineartEdgeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_LINEART_EDGE_FLAG_EDGE_MARK: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_EDGE_MARK;
pub const MOD_LINEART_EDGE_FLAG_CONTOUR: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CONTOUR;
pub const MOD_LINEART_EDGE_FLAG_CREASE: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CREASE;
pub const MOD_LINEART_EDGE_FLAG_MATERIAL: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_MATERIAL;
pub const MOD_LINEART_EDGE_FLAG_INTERSECTION: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_INTERSECTION;
pub const MOD_LINEART_EDGE_FLAG_LOOSE: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_LOOSE;
pub const MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR;
pub const MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW;
pub const MOD_LINEART_EDGE_FLAG_SHADOW_FACING_LIGHT: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_SHADOW_FACING_LIGHT;
pub const MOD_LINEART_EDGE_FLAG_CHAIN_PICKED: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CHAIN_PICKED;
pub const MOD_LINEART_EDGE_FLAG_CLIPPED: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CLIPPED;
pub const MOD_LINEART_EDGE_FLAG_CONTOUR_SECONDARY: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CONTOUR_SECONDARY;
pub const MOD_LINEART_EDGE_FLAG_INHIBIT: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_INHIBIT;
pub const MOD_LINEART_EDGE_FLAG_NEXT_IS_DUPLICATION: eLineartEdgeFlag = eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_NEXT_IS_DUPLICATION;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        // No structs in this header; constants/enums are checked below.
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eLineartMainFlags::MOD_LINEART_INTERSECTION_AS_CONTOUR.to_raw() as i64, 1);
        assert_eq!(eLineartMainFlags::MOD_LINEART_EVERYTHING_AS_CONTOUR.to_raw() as i64, 2);
        assert_eq!(eLineartMainFlags::MOD_LINEART_ALLOW_DUPLI_OBJECTS.to_raw() as i64, 4);
        assert_eq!(eLineartMainFlags::MOD_LINEART_ALLOW_OVERLAPPING_EDGES.to_raw() as i64, 8);
        assert_eq!(eLineartMainFlags::MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES.to_raw() as i64, 16);
        assert_eq!(eLineartMainFlags::MOD_LINEART_LOOSE_AS_CONTOUR.to_raw() as i64, 64);
        assert_eq!(eLineartMainFlags::MOD_LINEART_INVERT_SOURCE_VGROUP.to_raw() as i64, 128);
        assert_eq!(eLineartMainFlags::MOD_LINEART_MATCH_OUTPUT_VGROUP.to_raw() as i64, 256);
        assert_eq!(eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK.to_raw() as i64, 512);
        assert_eq!(eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK_INVERT.to_raw() as i64, 1024);
        assert_eq!(eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK_BOUNDARIES.to_raw() as i64, 2048);
        assert_eq!(eLineartMainFlags::MOD_LINEART_CHAIN_LOOSE_EDGES.to_raw() as i64, 4096);
        assert_eq!(eLineartMainFlags::MOD_LINEART_CHAIN_GEOMETRY_SPACE.to_raw() as i64, 8192);
        assert_eq!(eLineartMainFlags::MOD_LINEART_ALLOW_OVERLAP_EDGE_TYPES.to_raw() as i64, 16384);
        assert_eq!(eLineartMainFlags::MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES.to_raw() as i64, 32768);
        assert_eq!(eLineartMainFlags::MOD_LINEART_USE_CREASE_ON_SHARP_EDGES.to_raw() as i64, 65536);
        assert_eq!(eLineartMainFlags::MOD_LINEART_USE_CUSTOM_CAMERA.to_raw() as i64, 131072);
        assert_eq!(eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR.to_raw() as i64, 262144);
        assert_eq!(eLineartMainFlags::MOD_LINEART_USE_BACK_FACE_CULLING.to_raw() as i64, 524288);
        assert_eq!(eLineartMainFlags::MOD_LINEART_USE_IMAGE_BOUNDARY_TRIMMING.to_raw() as i64, 1048576);
        assert_eq!(eLineartMainFlags::MOD_LINEART_CHAIN_PRESERVE_DETAILS.to_raw() as i64, 4194304);
        assert_eq!(eLineartMainFlags::MOD_LINEART_SHADOW_USE_SILHOUETTE.to_raw() as i64, 16777216);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_EDGE_MARK.to_raw() as i64, 1);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CONTOUR.to_raw() as i64, 2);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CREASE.to_raw() as i64, 4);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_MATERIAL.to_raw() as i64, 8);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_INTERSECTION.to_raw() as i64, 16);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_LOOSE.to_raw() as i64, 32);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR.to_raw() as i64, 64);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW.to_raw() as i64, 256);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_SHADOW_FACING_LIGHT.to_raw() as i64, 512);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CHAIN_PICKED.to_raw() as i64, 1024);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CLIPPED.to_raw() as i64, 2048);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_CONTOUR_SECONDARY.to_raw() as i64, 4096);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_INHIBIT.to_raw() as i64, 16384);
        assert_eq!(eLineartEdgeFlag::MOD_LINEART_EDGE_FLAG_NEXT_IS_DUPLICATION.to_raw() as i64, 32768);
    }
}
