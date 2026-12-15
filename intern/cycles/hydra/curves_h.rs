//! Rust port of `intern/cycles/hydra/curves.h`: the basis-curves rprim
//! declaration. Behaviour lives in the curves_cpp port; this file fixes the
//! type's identity, its geometry base pairing and its populate surface.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/curves.h";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: HdBasisCurves/Hair bases are stand-ins";

/// Hydra prim type token this rprim answers to.
pub const PRIM_TYPE: &str = "basisCurves";
/// Cycles geometry kind the prim populates.
pub const CYCLES_GEOMETRY: &str = "Hair";

/// Dirty-bit categories the class reacts to (mirrors the .cpp masks).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CurvesDirty {
    pub points: bool, pub widths: bool, pub primvar: bool, pub topology: bool,
}
impl CurvesDirty {
    pub const INITIAL: Self = Self { points: true, widths: true, primvar: true, topology: true };
    pub const CLEAN: Self = Self { points: false, widths: false, primvar: false, topology: false };
    pub fn any(&self) -> bool { self.points || self.widths || self.primvar || self.topology }
    /// Topology changes invalidate every per-key array.
    pub fn propagated(mut self) -> Self {
        if self.topology { self.points = true; self.widths = true; self.primvar = true; }
        self
    }
}

/// Declaration-level state of one curves prim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HdCyclesCurves {
    pub id: String,
    pub dirty: CurvesDirty,
    pub finalized: bool,
}
impl HdCyclesCurves {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), dirty: CurvesDirty::INITIAL, finalized: false }
    }
    pub fn initial_dirty_bits_mask(&self) -> CurvesDirty { CurvesDirty::INITIAL }
    pub fn propagate_dirty_bits(&self, bits: CurvesDirty) -> CurvesDirty { bits.propagated() }
    /// Populate steps the .cpp runs, in order, for a dirty mask.
    pub fn populate_steps(&self, bits: CurvesDirty) -> Vec<&'static str> {
        let mut steps = Vec::new();
        if bits.topology { steps.push("topology"); }
        if bits.points { steps.push("points"); }
        if bits.widths { steps.push("widths"); }
        if bits.primvar { steps.push("primvars"); }
        steps
    }
    pub fn mark_clean(&mut self) { self.dirty = CurvesDirty::CLEAN; }
    pub fn finalize(&mut self) { self.finalized = true; self.mark_clean(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn topology_dirties_everything() {
        let c = HdCyclesCurves::new("/hair");
        let bits = CurvesDirty { topology: true, ..CurvesDirty::CLEAN };
        assert_eq!(c.populate_steps(c.propagate_dirty_bits(bits)),
                   ["topology", "points", "widths", "primvars"]);
        assert_eq!(c.initial_dirty_bits_mask(), CurvesDirty::INITIAL);
    }
}
