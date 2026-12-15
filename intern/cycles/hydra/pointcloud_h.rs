//! Rust port of `intern/cycles/hydra/pointcloud.h`: declaration of the
//! points rprim populating a Cycles point cloud.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/pointcloud.h";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written-partial: HdPoints/PointCloud bases are stand-ins";

pub const PRIM_TYPE: &str = "points";
pub const CYCLES_GEOMETRY: &str = "PointCloud";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointsDirty { pub points: bool, pub widths: bool, pub primvar: bool }
impl PointsDirty {
    pub const INITIAL: Self = Self { points: true, widths: true, primvar: true };
    pub const CLEAN: Self = Self { points: false, widths: false, primvar: false };
    /// Points and widths dirty each other (resize coupling).
    pub fn propagated(mut self) -> Self {
        if self.points || self.widths { self.points = true; self.widths = true; }
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HdCyclesPoints {
    pub id: String,
    pub dirty: PointsDirty,
    pub finalized: bool,
}
impl HdCyclesPoints {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), dirty: PointsDirty::INITIAL, finalized: false }
    }
    pub fn initial_dirty_bits_mask(&self) -> PointsDirty { PointsDirty::INITIAL }
    pub fn propagate_dirty_bits(&self, bits: PointsDirty) -> PointsDirty { bits.propagated() }
    pub fn populate_steps(&self, bits: PointsDirty) -> Vec<&'static str> {
        let mut s = Vec::new();
        if bits.points || bits.widths { s.push("points+widths"); }
        if bits.primvar { s.push("primvars"); }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn points_widths_couple() {
        let bits = PointsDirty { widths: true, ..PointsDirty::CLEAN }.propagated();
        assert!(bits.points && bits.widths && !bits.primvar);
    }
}
