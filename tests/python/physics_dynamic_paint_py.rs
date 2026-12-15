//! Dynamic paint canvas (wave surface) regression spec.
pub const ORIGINAL_PATH: &str = "tests/python/physics_dynamic_paint.py";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written-partial: dynamic paint simulation replaced by spec record";
#[derive(Clone, Debug, PartialEq)]
pub struct DynamicPaintSpec { pub name: &'static str,
    pub test_object: &'static str, pub expected_object: &'static str,
    pub modifier_name: &'static str, pub ui_type: &'static str,
    pub surface_type: &'static str, pub frame_end: i32 }
pub const TESTS: &[DynamicPaintSpec] = &[
    DynamicPaintSpec { name: "DynamicPaintSimple",
        test_object: "testObjDynamicPaintPlane",
        expected_object: "expObjDynamicPaintPlane",
        modifier_name: "dynamic_paint", ui_type: "CANVAS",
        surface_type: "WAVE", frame_end: 15 },
];
pub const MODIFIER_TYPE: &str = "DYNAMIC_PAINT";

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
    #[test] fn dynamic_paint_spec() {
        assert_eq!(TESTS[0].surface_type, "WAVE");
        assert_eq!(TESTS[0].frame_end, 15);
        assert_eq!(main_mode(&["--run-all-tests".into()]), Some((true, None)));
    }
}
