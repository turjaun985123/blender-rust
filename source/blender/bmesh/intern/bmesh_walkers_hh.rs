//! Rust port of upstream `source/blender/bmesh/intern/bmesh_walkers.hh`.
//! Status: written (written, unverified; no build run).
//! Walker kinds, order/flag/delimit enums and per-kind metadata. The
//! function-pointer table upstream becomes a `WalkerKind::descriptor`
//! match; element kinds are a bitmask instead of `char` header types.
//! Topology must not be modified while walking. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_walkers.hh";
pub const ORIGINAL_LINES: u32 = 197;
pub const STATUS: &str = "written";

pub mod elem_kind { pub const VERT: u8 = 1; pub const EDGE: u8 = 2;
    pub const LOOP: u8 = 4; pub const FACE: u8 = 8; }
pub const MASK_NOP: i16 = 0;
pub const NIL_LAY: i32 = 0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WalkerOrder { DepthFirst, BreadthFirst }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct WalkerFlag(pub u32);
impl WalkerFlag {
    pub const NOP: Self = Self(0);
    pub const TEST_HIDDEN: Self = Self(1 << 0);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DelimitFlag(pub u32);
impl DelimitFlag {
    pub const NONE: Self = Self(0);
    pub const EDGE_LOOP_INNER_CORNERS: Self = Self(1 << 0);
    pub const EDGE_LOOP_OUTER_CORNERS: Self = Self(1 << 1);
    pub const EDGE_LOOP_NGONS: Self = Self(1 << 2);
    pub const EDGE_RING_NGONS: Self = Self(1 << 3);
    pub const EDGE_MARK_SEAM: Self = Self(1 << 4);
    pub const EDGE_MARK_SHARP: Self = Self(1 << 5);
    pub const FACE_MARK_MATERIAL: Self = Self(1 << 6);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn union(self, o: Self) -> Self { Self(self.0 | o.0) }
    pub fn unsupported(self, supported: Self) -> Self { Self(self.0 & !supported.0) }
}

/// Index order matches upstream `BMW_*` so numeric ids round-trip.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum WalkerKind {
    VertShell = 0, LoopShell, LoopShellWire, FaceShell, EdgeLoop, FaceLoop,
    EdgeRing, EdgeBoundary, EdgeLoopNonManifold, LoopDataIsland,
    IslandBound, Island, IslandManifold, ConnectedVertex,
    /// Caller supplies begin/step/yield; no descriptor initialisation.
    Custom, MaxWalkers,
}
impl WalkerKind {
    pub fn from_index(i: i32) -> Option<Self> {
        use WalkerKind::*;
        Some(match i { 0=>VertShell,1=>LoopShell,2=>LoopShellWire,3=>FaceShell,
            4=>EdgeLoop,5=>FaceLoop,6=>EdgeRing,7=>EdgeBoundary,
            8=>EdgeLoopNonManifold,9=>LoopDataIsland,10=>IslandBound,
            11=>Island,12=>IslandManifold,13=>ConnectedVertex,14=>Custom,
            _=>return None })
    }
    pub const BUILTIN_COUNT: usize = 14;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalkerDescriptor {
    pub begin_kinds: u8,
    pub order: WalkerOrder,
    /// Which of vert/edge/face restrict masks the kind accepts.
    pub valid_mask: u8,
    pub delimit_supported: DelimitFlag,
}
impl WalkerKind {
    pub fn descriptor(self) -> Option<WalkerDescriptor> {
        use WalkerKind::*; use WalkerOrder::*; use elem_kind as k;
        let d = |begin_kinds, order, valid_mask, delimit_supported|
            Some(WalkerDescriptor { begin_kinds, order, valid_mask, delimit_supported });
        let none = DelimitFlag::NONE;
        match self {
            VertShell => d(k::VERT|k::EDGE, BreadthFirst, k::EDGE, none),
            LoopShell|LoopShellWire =>
                d(k::FACE|k::LOOP|k::EDGE|k::VERT, BreadthFirst, k::EDGE, none),
            FaceShell => d(k::EDGE, BreadthFirst, k::EDGE, none),
            EdgeLoop => d(k::EDGE, DepthFirst, 0, DelimitFlag::EDGE_LOOP_INNER_CORNERS
                .union(DelimitFlag::EDGE_LOOP_OUTER_CORNERS)
                .union(DelimitFlag::EDGE_LOOP_NGONS)
                .union(DelimitFlag::EDGE_MARK_SEAM)
                .union(DelimitFlag::EDGE_MARK_SHARP)),
            FaceLoop => d(k::EDGE, DepthFirst, 0, DelimitFlag::EDGE_MARK_SEAM
                .union(DelimitFlag::EDGE_MARK_SHARP)
                .union(DelimitFlag::FACE_MARK_MATERIAL)),
            EdgeRing => d(k::EDGE, DepthFirst, k::EDGE, DelimitFlag::EDGE_RING_NGONS
                .union(DelimitFlag::EDGE_MARK_SEAM)
                .union(DelimitFlag::EDGE_MARK_SHARP)
                .union(DelimitFlag::FACE_MARK_MATERIAL)),
            EdgeBoundary|EdgeLoopNonManifold => d(k::EDGE, DepthFirst, 0, none),
            LoopDataIsland => d(k::LOOP, DepthFirst, k::EDGE, none),
            IslandBound => d(k::LOOP, DepthFirst, k::FACE, none),
            Island|IslandManifold =>
                d(k::FACE, BreadthFirst, k::EDGE|k::FACE, none),
            ConnectedVertex => d(k::VERT, BreadthFirst, k::VERT, none),
            Custom|MaxWalkers => None,
        }
    }
    /// Validate restrict masks / delimiters the way `BMW_init` asserts.
    pub fn validate(self, mask_vert: i16, mask_edge: i16, mask_face: i16,
                    delimit: DelimitFlag) -> Result<(), &'static str> {
        let Some(desc) = self.descriptor() else { return Ok(()) };
        if mask_vert != 0 && desc.valid_mask & elem_kind::VERT == 0 {
            return Err("vert mask not valid for walker kind"); }
        if mask_edge != 0 && desc.valid_mask & elem_kind::EDGE == 0 {
            return Err("edge mask not valid for walker kind"); }
        if mask_face != 0 && desc.valid_mask & elem_kind::FACE == 0 {
            return Err("face mask not valid for walker kind"); }
        if delimit.unsupported(desc.delimit_supported).0 != 0 {
            return Err("delimit flag not supported by walker kind"); }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn kinds_and_validation() {
        assert_eq!(WalkerKind::from_index(13), Some(WalkerKind::ConnectedVertex));
        assert_eq!(WalkerKind::from_index(99), None);
        assert!(WalkerKind::Island.validate(1, 0, 0, DelimitFlag::NONE).is_err());
        assert!(WalkerKind::EdgeRing.validate(0, 1, 0,
            DelimitFlag::EDGE_RING_NGONS).is_ok());
        assert!(WalkerKind::Custom.descriptor().is_none());
    }
}
