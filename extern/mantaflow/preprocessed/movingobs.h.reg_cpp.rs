//! Python registration for movingobs.h (MantaFlow `movingobs.h.reg.cpp`,
//! preprocessor-generated). Third-party: MantaFlow, Apache License 2.0.
//! No verbatim upstream code; the registry table is data, not the Pb glue.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/movingobs.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisteredClass { pub name: &'static str, pub base: &'static str,
    pub methods: &'static [&'static str] }
pub const MOVING_OBSTACLE: RegisteredClass = RegisteredClass {
    name: "MovingObstacle", base: "PbClass",
    methods: &["MovingObstacle", "add", "moveLinear", "projectOutside"],
};
/// Upstream `PbRegister_file_17` (registrations _R_17.._R_21).
pub fn register_file_17() -> &'static [RegisteredClass] { &[MOVING_OBSTACLE] }
pub fn find_method(name: &str) -> Option<usize> {
    MOVING_OBSTACLE.methods.iter().position(|m| *m == name)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn registry_shape() {
        let r = register_file_17();
        assert_eq!(r.len(), 1); assert_eq!(r[0].methods.len(), 4);
        assert_eq!(find_method("moveLinear"), Some(2));
        assert!(find_method("nope").is_none());
    } }
