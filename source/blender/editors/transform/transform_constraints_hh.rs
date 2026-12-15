//! Rust conversion of `transform_constraints.hh`: the constraint API surface.
//!
//! The header declares the functions implemented in
//! `transform_constraints.cc`. Here the declarations become a trait plus the
//! small value types the signatures need, so callers can depend on the
//! interface without the implementation. Flag values match `eTConstraint`
//! in `transform.hh`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_constraints.hh";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

/// Draw-line option flag (`DRAWLIGHT` in the header).
pub const DRAWLIGHT: i32 = 1;

/// Constraint mode bits (`eTConstraint`).
pub mod con {
    pub const APPLY: i32 = 1 << 0;
    pub const AXIS0: i32 = 1 << 1;
    pub const AXIS1: i32 = 1 << 2;
    pub const AXIS2: i32 = 1 << 3;
    pub const SELECT: i32 = 1 << 4;
    pub const USER: i32 = 1 << 5;
}

/// Minimal stand-in for the transform session state the API operates on.
#[derive(Clone, Debug, Default)]
pub struct TransInfo {
    pub con_mode: i32,
    pub con_mtx: [[f32; 3]; 3],
    pub center: [f32; 3],
    pub text: String,
    pub draw_constraint: bool,
    pub prop_size: f32,
    pub is_2d: bool,
}

/// The constraint operations declared by the header. The `.cc` conversion
/// provides the concrete implementation; tests may provide fakes.
pub trait ConstraintApi {
    fn constraint_num_input(&self, t: &TransInfo, vec: &mut [f32; 3]);
    fn snap_axis_to_edge(&self, t: &TransInfo, axis: [f32; 3]) -> [f32; 3];
    fn snap_axis_to_face(&self, t: &TransInfo, axis: [f32; 3]) -> [f32; 3];
    fn get_nearest(&self, t: &TransInfo, vec: [f32; 3]) -> [f32; 3];
    fn set_constraint(&self, t: &mut TransInfo, mode: i32, text: &str);
    fn set_axis_matrix_constraint(&self, t: &mut TransInfo, mode: i32, text: &str);
    fn set_local_constraint(&self, t: &mut TransInfo, mode: i32, text: &str);
    fn set_user_constraint(&self, t: &mut TransInfo, mode: i32, text: &str);
    fn draw_constraint(&self, t: &TransInfo) -> Vec<DrawLine>;
    fn draw_prop_circle(&self, t: &TransInfo) -> Option<PropCircle>;
    fn draw_prop_range(&self, t: &TransInfo) -> Vec<DrawLine>;
    fn start_constraint(&self, t: &mut TransInfo);
    fn stop_constraint(&self, t: &mut TransInfo);
    fn init_select_constraint(&self, t: &mut TransInfo);
    fn select_constraint(&self, t: &mut TransInfo);
    fn post_select_constraint(&self, t: &mut TransInfo);
    fn set_nearest_axis(&self, t: &mut TransInfo);
    fn constraint_mode_to_index(&self, t: &TransInfo) -> i32;
    fn constraint_mode_to_char(&self, t: &TransInfo) -> char;
    fn is_lock_constraint(&self, t: &TransInfo) -> bool;
    fn constraint_space_dimension(&self, t: &TransInfo) -> i32;
}

/// A line segment emitted by the draw callbacks (GPU drawing is out of scope
/// for the standalone conversion; geometry is returned instead).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawLine {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub flags: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropCircle {
    pub center: [f32; 3],
    pub radius: f32,
}

pub fn mode_has_axis(mode: i32, axis: usize) -> bool {
    let bit = [con::AXIS0, con::AXIS1, con::AXIS2][axis.min(2)];
    mode & bit != 0
}

pub fn mode_axis_count(mode: i32) -> i32 {
    [con::AXIS0, con::AXIS1, con::AXIS2]
        .iter()
        .filter(|b| mode & **b != 0)
        .count() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_bits() {
        assert!(mode_has_axis(con::APPLY | con::AXIS1, 1));
        assert!(!mode_has_axis(con::APPLY | con::AXIS1, 0));
        assert_eq!(mode_axis_count(con::AXIS0 | con::AXIS2), 2);
        assert_eq!(DRAWLIGHT, 1);
    }
}
