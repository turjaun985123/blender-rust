//! Velocity step indexing shared CPU/GPU for motion-blur geometry steps.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_velocity_shared.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Which time step a velocity record belongs to. Motion blur keeps
/// geometry at the previous, current and next shutter positions and
/// interpolates between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VelocityStep { Previous=0, Current=1, Next=2 }
impl VelocityStep {
    pub const ALL: [Self; 3] = [Self::Previous, Self::Current, Self::Next];
    pub fn index(self) -> usize { self as usize }
    pub fn from_index(i: usize) -> Option<Self> { Self::ALL.get(i).copied() }
    /// Signed offset from the current step, in frames.
    pub fn frame_offset(self) -> i32 {
        match self { Self::Previous => -1, Self::Current => 0, Self::Next => 1 }
    }
}

/// Index of an object's transform record for one step; -1 = absent
/// (object did not exist / was not moving at that step).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VelocityObjectIndex(pub i32);
impl Default for VelocityObjectIndex { fn default() -> Self { Self(-1) } }
impl VelocityObjectIndex {
    pub fn is_valid(self) -> bool { self.0 >= 0 }
}

/// Index of a geometry (deformed vertex) record for one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VelocityGeometryIndex(pub i32);
impl Default for VelocityGeometryIndex { fn default() -> Self { Self(-1) } }
impl VelocityGeometryIndex {
    pub fn is_valid(self) -> bool { self.0 >= 0 }
}

/// Combined per-object velocity indices across all steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VelocityIndex {
    pub obj: [VelocityObjectIndex; 3],
    pub geo: [VelocityGeometryIndex; 3],
}
impl VelocityIndex {
    pub fn new() -> Self { Self::default() }
    pub fn set_object(&mut self, step: VelocityStep, index: i32) {
        self.obj[step.index()] = VelocityObjectIndex(index);
    }
    pub fn set_geometry(&mut self, step: VelocityStep, index: i32) {
        self.geo[step.index()] = VelocityGeometryIndex(index);
    }
    /// Motion exists when any non-current step has a record.
    pub fn has_motion(&self) -> bool {
        [VelocityStep::Previous, VelocityStep::Next].iter()
            .any(|s| self.obj[s.index()].is_valid() || self.geo[s.index()].is_valid())
    }
    pub fn has_deform(&self) -> bool {
        self.geo.iter().any(|g| g.is_valid())
    }
    /// Steps that actually have data, for buffer upload planning.
    pub fn present_steps(&self) -> Vec<VelocityStep> {
        VelocityStep::ALL.iter().copied()
            .filter(|s| self.obj[s.index()].is_valid() || self.geo[s.index()].is_valid())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motion_detection() {
        let mut v = VelocityIndex::new();
        assert!(!v.has_motion());
        v.set_object(VelocityStep::Current, 3);
        assert!(!v.has_motion());
        v.set_geometry(VelocityStep::Next, 1);
        assert!(v.has_motion());
        assert!(v.has_deform());
        assert_eq!(v.present_steps().len(), 2);
    }
    #[test]
    fn step_offsets() {
        assert_eq!(VelocityStep::Previous.frame_offset(), -1);
        assert_eq!(VelocityStep::from_index(2), Some(VelocityStep::Next));
        assert_eq!(VelocityStep::from_index(3), None);
    }
}
