//! Cloth modifier regression specs.
pub const ORIGINAL_PATH: &str = "tests/python/physics_cloth.py";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written-partial: cloth simulation replaced by spec records for the mesh_test harness";
#[derive(Clone, Debug, PartialEq)]
pub struct ClothSpec { pub name: &'static str, pub test_object: &'static str,
    pub expected_object: &'static str, pub modifier_name: &'static str,
    pub settings: &'static [(&'static str, &'static str)],
    pub frame_end: i32, pub threshold: f64 }
pub const TESTS: &[ClothSpec] = &[
    ClothSpec { name: "ClothSimple", test_object: "testClothPlane",
        expected_object: "expectedClothPlane", modifier_name: "Cloth",
        settings: &[("quality", "5")], frame_end: 15, threshold: 1e-3 },
    // ClothPressure and ClothSelfCollision are disabled upstream:
    // not reproducible.
    ClothSpec { name: "ClothSpring", test_object: "testTorusClothSpring",
        expected_object: "expTorusClothSpring", modifier_name: "Cloth2",
        settings: &[("use_internal_springs", "True")], frame_end: 10,
        threshold: 1e-3 },
];
pub const MODIFIER_TYPE: &str = "CLOTH";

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
    #[test] fn cloth_specs() {
        assert_eq!(TESTS.len(), 2);
        assert_eq!(TESTS[0].frame_end, 15);
        assert!(TESTS.iter().all(|t| t.threshold == 1e-3));
        assert_eq!(main_mode(&["--run-all-tests".into()]), Some((true, None)));
        assert_eq!(main_mode(&["--run-test".into(), "ClothSimple".into()]),
                   Some((false, Some("ClothSimple".into()))));
    }
}
