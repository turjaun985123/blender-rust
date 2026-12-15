//! Public IK solver interface (mirror of `extern/IK_solver.h`).
//!
//! Segments form a tree; goals state where a tip should reach (position
//! and/or orientation, weighted 0..1); solving modifies segment basis /
//! translation, read back as basis-change and translation-change. The
//! method is an inverse-Jacobian (SDLS) iteration: smooth, flexible,
//! not real-time. Segments point along local +Y; local transform is
//! `start * rest_basis * basis * basis_change * translation_change *
//! translate(0, length, 0)` with column-major 3x3 bases at this boundary.
//! Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/extern/IK_solver.h";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written";

/// Degrees-of-freedom flags for segment creation (bitmask).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IkSegmentFlag(pub i32);
impl IkSegmentFlag {
    pub const X_DOF: Self = Self(1);
    pub const Y_DOF: Self = Self(2);
    pub const Z_DOF: Self = Self(4);
    pub const TRANS_X_DOF: Self = Self(8);
    pub const TRANS_Y_DOF: Self = Self(16);
    pub const TRANS_Z_DOF: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
    pub fn rotation_dof(self) -> u32 { (self.0 & 0b111).count_ones() }
    pub fn translation_dof(self) -> u32 { ((self.0 >> 3) & 0b111).count_ones() }
}
impl std::ops::BitOr for IkSegmentFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { self.union(rhs) }
}

/// Axis selector for limits / stiffness.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum IkSegmentAxis {
    X = 0, Y = 1, Z = 2, TransX = 3, TransY = 4, TransZ = 5,
}
impl IkSegmentAxis {
    pub const fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::X, 1 => Self::Y, 2 => Self::Z,
            3 => Self::TransX, 4 => Self::TransY, 5 => Self::TransZ,
            _ => return None,
        })
    }
    pub const fn is_translation(self) -> bool { self as i32 >= 3 }
    pub const fn local_index(self) -> usize { (self as i32 % 3) as usize }
}

pub const IK_STRETCH_STIFF_EPS: f32 = 0.01;
pub const IK_STRETCH_STIFF_MIN: f32 = 0.001;
pub const IK_STRETCH_STIFF_MAX: f64 = 1e10;

/// Opaque segment handle (arena index in this port).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IkSegment(pub usize);
/// Opaque solver handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IkSolver(pub usize);

/// Column-major 3x3 as exchanged with callers: `m[col][row]`.
pub type Basis3 = [[f32; 3]; 3];
pub const IDENTITY_BASIS: Basis3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The C API surface as a trait. Typical order: create segments, set
/// parents/transforms, create solver, add goals, solve, free solver,
/// read back basis/translation changes, free segments.
pub trait IkSolverApi {
    fn create_segment(&mut self, flag: IkSegmentFlag) -> IkSegment;
    fn free_segment(&mut self, seg: IkSegment);
    fn set_parent(&mut self, seg: IkSegment, parent: Option<IkSegment>);
    fn set_transform(&mut self, seg: IkSegment, start: [f32; 3],
                     rest_basis: &Basis3, basis: &Basis3, length: f32);
    fn set_limit(&mut self, seg: IkSegment, axis: IkSegmentAxis, lmin: f32, lmax: f32);
    fn set_stiffness(&mut self, seg: IkSegment, axis: IkSegmentAxis, stiffness: f32);
    fn basis_change(&self, seg: IkSegment) -> Basis3;
    fn translation_change(&self, seg: IkSegment) -> [f32; 3];
    fn create_solver(&mut self, root: IkSegment) -> Option<IkSolver>;
    fn free_solver(&mut self, solver: IkSolver);
    fn solver_add_goal(&mut self, solver: IkSolver, tip: IkSegment,
                       goal: [f32; 3], weight: f32);
    fn solver_add_goal_orientation(&mut self, solver: IkSolver, tip: IkSegment,
                                   goal: &Basis3, weight: f32);
    fn solver_set_pole_vector_constraint(&mut self, solver: IkSolver, tip: IkSegment,
                                         goal: [f32; 3], pole_goal: [f32; 3],
                                         pole_angle: f32, get_angle: bool);
    fn solver_get_pole_angle(&self, solver: IkSolver) -> f32;
    /// True if converged before `max_iterations`.
    fn solve(&mut self, solver: IkSolver, tolerance: f32, max_iterations: i32) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_and_axes() {
        let f = IkSegmentFlag::X_DOF | IkSegmentFlag::Z_DOF | IkSegmentFlag::TRANS_Y_DOF;
        assert_eq!(f.bits(), 1 | 4 | 16);
        assert_eq!(f.rotation_dof(), 2);
        assert_eq!(f.translation_dof(), 1);
        assert!(f.contains(IkSegmentFlag::Z_DOF));
        assert_eq!(IkSegmentAxis::from_i32(4), Some(IkSegmentAxis::TransY));
        assert_eq!(IkSegmentAxis::from_i32(6), None);
        assert!(IkSegmentAxis::TransZ.is_translation());
        assert_eq!(IkSegmentAxis::TransZ.local_index(), 2);
    }
}
