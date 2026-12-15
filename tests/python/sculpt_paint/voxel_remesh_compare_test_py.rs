//! Voxel remesh color interpolation compared against expected cube.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/voxel_remesh_compare_test.py";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial: voxel remesh compare replaced by spec record (color interpolation)";
#[derive(Clone, Debug, PartialEq)]
pub struct OperatorSpec { pub mode: &'static str,
    pub operator_name: &'static str }
#[derive(Clone, Debug, PartialEq)]
pub struct SpecMeshTest { pub name: &'static str,
    pub test_object: &'static str, pub expected_object: &'static str,
    pub operations: &'static [OperatorSpec] }
pub const TESTS: &[SpecMeshTest] = &[
    SpecMeshTest { name: "Color Interpolation", test_object: "testCube",
        expected_object: "expectedCube",
        operations: &[
            OperatorSpec { mode: "SCULPT", operator_name: "ed.undo_push" },
            OperatorSpec { mode: "SCULPT", operator_name: "object.voxel_remesh" },
        ] },
];
pub fn main_mode(argv: &[String]) -> Option<(&'static str, Option<String>)> {
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--run-all-tests" => return Some(("all", None)),
            "--run-test" => return Some(("one", argv.get(i + 1).cloned())),
            _ => i += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn color_interpolation_spec() {
        assert_eq!(TESTS.len(), 1);
        assert_eq!(TESTS[0].operations[1].operator_name, "object.voxel_remesh");
        assert_eq!(main_mode(&["--run-all-tests".into()]).unwrap().0, "all");
    }
}
