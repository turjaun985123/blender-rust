//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/error.h`.
//! Upstream commit: 7d892b4e. Error hierarchy with type numbers and descriptions.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/error.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 243;
/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct KdlError {
    pub type_nr: i32,
    pub description: String,
}
impl KdlError {
    pub fn new(type_nr: i32, description: &str) -> Self {
        Self { type_nr, description: description.to_string() } }
    pub fn description(&self) -> &str { &self.description }
    pub fn get_type(&self) -> i32 { self.type_nr }
}
impl std::fmt::Display for KdlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.description) } }
impl std::error::Error for KdlError {}

pub fn error() -> KdlError { KdlError::new(0, "Unspecified Error\n") }
pub fn error_io(msg: &str, type_nr: i32) -> KdlError {
    // Upstream Error_IO stores msg but its typenr member is never
    // initialized from the constructor argument (only msg is);
    // GetType returns the uninitialized member. We store the argument.
    KdlError::new(type_nr, msg) }
pub fn error_basic_io_file() -> KdlError {
    KdlError::new(1, "Error while reading stream") }
pub fn error_basic_io_exp_delim() -> KdlError {
    KdlError::new(2, "Expected Delimiter not encountered") }
pub fn error_basic_io_not_a_space() -> KdlError {
    KdlError::new(3, "Expected space,tab or newline not encountered") }
pub fn error_basic_io_unexpected() -> KdlError {
    KdlError::new(4, "Unexpected character") }
pub fn error_basic_io_to_big() -> KdlError {
    KdlError::new(5, "Word that is read out of stream is bigger than maxsize") }
pub fn error_basic_io_not_opened() -> KdlError {
    KdlError::new(6, "File cannot be opened") }
pub fn error_frame_vector_unexpected_id() -> KdlError {
    KdlError::new(101, "Unexpected identifier, expecting a vector (explicit or ZERO)") }
pub fn error_frame_frame_unexpected_id() -> KdlError {
    KdlError::new(102, "Unexpected identifier, expecting a Frame (explicit or DH)") }
pub fn error_frame_rotation_unexpected_id() -> KdlError {
    KdlError::new(103, "Unexpected identifier, expecting a Rotation (explicit or EULERZYX, EULERZYZ, RPY,ROT,IDENTITY)") }
pub fn error_chain_unexpected_id() -> KdlError {
    KdlError::new(201, "Unexpected identifier, expecting TRANS or ROT") }
pub fn error_redundancy_illegal_resolution_type() -> KdlError {
    KdlError::new(301, "Illegal Resolutiontype is used in I/O with ResolutionTask") }
pub fn error_redundancy_unavoidable() -> KdlError {
    KdlError::new(1002, "Joint limits cannot be avoided") }
pub fn error_redundancy_low_manip() -> KdlError {
    KdlError::new(1003, "Manipulability is very low") }
pub fn error_motion_io_unexpected_mot_prof() -> KdlError {
    KdlError::new(2001, "Wrong keyword while reading motion profile") }
pub fn error_motion_io_unexpected_traj() -> KdlError {
    KdlError::new(2002, "Trajectory type keyword not known") }
pub fn error_motion_planning_circle_to_small() -> KdlError {
    KdlError::new(3001, "Circle : radius is too small") }
pub fn error_motion_planning_circle_no_plane() -> KdlError {
    KdlError::new(3002, "Circle : Plane for motion is not properly defined") }
pub fn error_motion_planning_incompatible() -> KdlError {
    KdlError::new(3003, "Acceleration of a rectangular velocityprofile cannot be used") }
pub fn error_motion_planning_not_feasible() -> KdlError {
    KdlError::new(3004, "Motion Profile with requested parameters is not feasible") }
pub fn error_motion_planning_not_applicable() -> KdlError {
    // Upstream reuses 3004 for Not_Applicable as well.
    KdlError::new(3004, "Method is not applicable for this derived object") }
pub fn error_stepsize_underflow() -> KdlError {
    KdlError::new(4001, "Stepsize Underflow") }
pub fn error_to_many_steps() -> KdlError {
    KdlError::new(4002, "To many steps") }
pub fn error_stepsize_to_small() -> KdlError {
    KdlError::new(4003, "Stepsize to small") }
pub fn error_criterium_unexpected_id() -> KdlError {
    KdlError::new(5001, "Unexpected identifier while reading a criterium") }
pub fn error_limits_unexpected_id() -> KdlError {
    KdlError::new(6001, "Unexpected identifier while reading a jointlimits") }
pub fn error_not_implemented() -> KdlError {
    KdlError::new(7000, "The requested object/method/function is not implemented") }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn type_numbers() {
        assert_eq!(error().get_type(), 0);
        assert_eq!(error_basic_io_exp_delim().get_type(), 2);
        assert_eq!(error_frame_rotation_unexpected_id().get_type(), 103);
        assert_eq!(error_not_implemented().get_type(), 7000);
        assert_eq!(error_motion_planning_not_applicable().get_type(), 3004);
    }
}
