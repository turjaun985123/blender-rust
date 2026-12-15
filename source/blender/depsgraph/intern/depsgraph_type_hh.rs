//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_type.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_type.hh";
pub const ORIGINAL_LINES: usize = 134;
pub const STATUS: &str = "written";

use std::ops::{BitOr, BitOrAssign};

/// Why a node was tagged for update. A bit mask: sources accumulate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct UpdateSource(pub i32);
impl UpdateSource {
    pub const TIME: Self = Self(1 << 0);
    pub const USER_EDIT: Self = Self(1 << 1);
    pub const RELATIONS: Self = Self(1 << 2);
    pub const VISIBILITY: Self = Self(1 << 3);
    pub const SIDE_EFFECT_REQUEST: Self = Self(1 << 4);
    pub const NONE: Self = Self(0);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}
impl BitOr for UpdateSource {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl BitOrAssign for UpdateSource {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}

/// DNA-side mesh custom-data masks, duplicated locally.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub fmask: u64,
    pub lmask: u64,
    pub pmask: u64,
}

/// Wrapper accumulating which custom-data layers evaluation must produce
/// for each mesh element domain.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct DegCustomDataMeshMasks {
    pub vert_mask: u64,
    pub edge_mask: u64,
    pub face_mask: u64,
    pub loop_mask: u64,
    pub poly_mask: u64,
}
impl DegCustomDataMeshMasks {
    pub fn new() -> Self { Self::default() }
    pub fn from_dna(other: &CustomDataMeshMasks) -> Self {
        Self {
            vert_mask: other.vmask,
            edge_mask: other.emask,
            face_mask: other.fmask,
            loop_mask: other.lmask,
            poly_mask: other.pmask,
        }
    }
    pub fn to_dna(self) -> CustomDataMeshMasks {
        CustomDataMeshMasks {
            vmask: self.vert_mask,
            emask: self.edge_mask,
            fmask: self.face_mask,
            lmask: self.loop_mask,
            pmask: self.poly_mask,
        }
    }
    pub fn mask_vert(vert_mask: u64) -> Self { Self { vert_mask, ..Self::default() } }
    pub fn mask_edge(edge_mask: u64) -> Self { Self { edge_mask, ..Self::default() } }
    pub fn mask_face(face_mask: u64) -> Self { Self { face_mask, ..Self::default() } }
    pub fn mask_loop(loop_mask: u64) -> Self { Self { loop_mask, ..Self::default() } }
    pub fn mask_poly(poly_mask: u64) -> Self { Self { poly_mask, ..Self::default() } }
    pub fn is_empty(self) -> bool { self == Self::default() }
    /// True when every layer requested by `other` is present in `self`.
    pub fn covers(self, other: Self) -> bool { (self | other) == self }
}
impl BitOr for DegCustomDataMeshMasks {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self {
            vert_mask: self.vert_mask | rhs.vert_mask,
            edge_mask: self.edge_mask | rhs.edge_mask,
            face_mask: self.face_mask | rhs.face_mask,
            loop_mask: self.loop_mask | rhs.loop_mask,
            poly_mask: self.poly_mask | rhs.poly_mask,
        }
    }
}
impl BitOrAssign for DegCustomDataMeshMasks {
    fn bitor_assign(&mut self, rhs: Self) { *self = *self | rhs; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masks_accumulate() {
        let mut m = DegCustomDataMeshMasks::mask_vert(0b01);
        m |= DegCustomDataMeshMasks::mask_vert(0b10);
        m |= DegCustomDataMeshMasks::mask_poly(0b100);
        assert_eq!(m.vert_mask, 0b11);
        assert!(m.covers(DegCustomDataMeshMasks::mask_vert(0b01)));
        assert!(!m.covers(DegCustomDataMeshMasks::mask_edge(1)));
        assert!(DegCustomDataMeshMasks::new().is_empty());
    }
    #[test]
    fn update_source_bits() {
        let s = UpdateSource::TIME | UpdateSource::USER_EDIT;
        assert!(s.contains(UpdateSource::TIME));
        assert!(!s.contains(UpdateSource::VISIBILITY));
        assert_eq!(UpdateSource::SIDE_EFFECT_REQUEST.0, 16);
    }
}
