//! Task type declarations (mirror of `intern/IK_QTask.h`).
//! A task is a 3-row goal (position, orientation, or center of mass)
//! on a tip segment, primary or secondary (null-space), weighted.
//! Note: upstream `Id()` mistakenly returns the size; that is preserved
//! as `id_upstream()` and a correct `id()` is provided.
//! Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_QTask.h";
pub const ORIGINAL_LINES: u32 = 135;
pub const STATUS: &str = "written";

pub type Vec3 = [f64; 3];
pub type Mat3 = [[f64; 3]; 3];
pub const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TaskKind {
    Position { goal: Vec3, clamp_length: f64 },
    Orientation { goal: Mat3, distance: f64 },
    CenterOfMass { goal_center: Vec3, total_mass_inv: f64, distance: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IkQTask {
    pub id: usize,
    pub size: usize,
    pub primary: bool,
    pub active: bool,
    /// Tip segment arena index.
    pub segment: usize,
    /// Stored as sqrt of the public weight (see `weight()`).
    pub weight_sqrt: f64,
    pub kind: TaskKind,
}

impl IkQTask {
    pub fn new(size: usize, primary: bool, active: bool, segment: usize, kind: TaskKind) -> Self {
        Self { id: 0, size, primary, active, segment, weight_sqrt: 1.0, kind }
    }
    pub fn position(primary: bool, segment: usize, goal: Vec3, clamp_length: f64) -> Self {
        Self::new(3, primary, true, segment,
                  TaskKind::Position { goal, clamp_length })
    }
    pub fn orientation(primary: bool, segment: usize, goal: Mat3) -> Self {
        Self::new(3, primary, true, segment,
                  TaskKind::Orientation { goal, distance: 0.0 })
    }
    pub fn center_of_mass(primary: bool, segment: usize, goal_center: Vec3,
                          total_mass_inv: f64) -> Self {
        Self::new(3, primary, true, segment,
                  TaskKind::CenterOfMass { goal_center, total_mass_inv, distance: 0.0 })
    }

    pub fn id(&self) -> usize { self.id }
    /// Upstream `Id()` returns `m_size` (defect, kept for parity checks).
    pub fn id_upstream(&self) -> usize { self.size }
    pub fn set_id(&mut self, id: usize) { self.id = id; }
    pub fn size(&self) -> usize { self.size }
    pub fn primary(&self) -> bool { self.primary }
    pub fn active(&self) -> bool { self.active }
    /// Public weight is the square of the stored root.
    pub fn weight(&self) -> f64 { self.weight_sqrt * self.weight_sqrt }
    pub fn set_weight(&mut self, weight: f64) { self.weight_sqrt = weight.sqrt(); }
    pub fn position_task(&self) -> bool { matches!(self.kind, TaskKind::Position { .. }) }

    /// Rescale goal quantities with the solver's global scale.
    pub fn scale(&mut self, scale: f64) {
        match &mut self.kind {
            TaskKind::Position { goal, clamp_length } => {
                *goal = [goal[0] * scale, goal[1] * scale, goal[2] * scale];
                *clamp_length *= scale;
            }
            TaskKind::Orientation { .. } => {}
            TaskKind::CenterOfMass { goal_center, distance, .. } => {
                *goal_center = [goal_center[0] * scale,
                                goal_center[1] * scale,
                                goal_center[2] * scale];
                *distance *= scale;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weight_roundtrip_and_scale() {
        let mut t = IkQTask::position(true, 0, [2.0, 0.0, 0.0], 1.0);
        t.set_weight(0.25);
        assert!((t.weight() - 0.25).abs() < 1e-12);
        assert!(t.position_task() && t.primary() && t.active());
        t.scale(0.5);
        match t.kind {
            TaskKind::Position { goal, clamp_length } => {
                assert_eq!(goal, [1.0, 0.0, 0.0]);
                assert_eq!(clamp_length, 0.5);
            }
            _ => panic!("kind changed"),
        }
        assert_eq!(t.id_upstream(), 3);
    }
}
