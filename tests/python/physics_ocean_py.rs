//! Ocean modifier regression spec (world coordinates must match).
pub const ORIGINAL_PATH: &str = "tests/python/physics_ocean.py";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial: ocean simulation replaced by spec record";
#[derive(Clone, Debug, PartialEq)]
pub struct OceanSpec { pub name: &'static str, pub test_object: &'static str,
    pub expected_object: &'static str, pub modifier_name: &'static str,
    pub frame_end: i32 }
pub const TESTS: &[OceanSpec] = &[
    // World coordinates of test and expected object should be same.
    OceanSpec { name: "PlaneOcean", test_object: "testObjPlaneOcean",
        expected_object: "expObjPlaneOcean", modifier_name: "Ocean",
        frame_end: 0 },
];
pub const MODIFIER_TYPE: &str = "OCEAN";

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
    #[test] fn ocean_spec() {
        assert_eq!(TESTS[0].name, "PlaneOcean");
        assert_eq!(main_mode(&["--run-test".into(), "PlaneOcean".into()]),
                   Some((false, Some("PlaneOcean".into()))));
    }
}
