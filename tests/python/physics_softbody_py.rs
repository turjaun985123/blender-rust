//! Soft body modifier regression spec.
pub const ORIGINAL_PATH: &str = "tests/python/physics_softbody.py";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial: soft body simulation replaced by spec record";
#[derive(Clone, Debug, PartialEq)]
pub struct SoftBodySpec { pub name: &'static str,
    pub test_object: &'static str, pub expected_object: &'static str,
    pub modifier_name: &'static str, pub use_goal: bool, pub bend: f64,
    pub pull: f64, pub push: f64, pub frame_end: i32 }
pub const TESTS: &[SoftBodySpec] = &[
    SoftBodySpec { name: "SoftBodySimple", test_object: "testSoftBody",
        expected_object: "expectedSoftBody", modifier_name: "Softbody",
        use_goal: false, bend: 8.0, pull: 0.8, push: 0.8, frame_end: 45 },
];
pub const MODIFIER_TYPE: &str = "SOFT_BODY";

pub fn main_mode(argv: &[String]) -> Option<(bool, Option<String>)> {
    // (do_compare, single test name): --run-all-tests compares,
    // --run-test <name> is visualization only.
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--run-all-tests" => return Some((true, None)),
            "--run-test" => return Some((false, argv.get(i + 1).cloned())),
            _ => i += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn softbody_spec() {
        assert!(!TESTS[0].use_goal);
        assert_eq!(TESTS[0].frame_end, 45);
        assert_eq!(main_mode(&["--run-all-tests".into()]), Some((true, None)));
    }
}
