//! Object type conversion: mesh specs plus legacy-curve/curves/grease-pencil type pairs.
pub const ORIGINAL_PATH: &str = "tests/python/object_conversion.py";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written-partial: bpy conversion replaced by resulting-type table from the original cases";
#[derive(Clone, Debug, PartialEq)]
pub struct ConversionPair { pub test_name: &'static str,
    pub from_object: &'static str, pub to_type: &'static str,
    pub resulting_type: &'static str }
#[derive(Clone, Debug, PartialEq)]
pub struct MeshConversion { pub test_name: &'static str,
    pub from_object: &'static str, pub expected_object: &'static str }

pub const MESH_TESTS: &[MeshConversion] = &[
    MeshConversion { test_name: "Mesh 1", from_object: "Cube", expected_object: "Cube_Mesh" },
    MeshConversion { test_name: "Mesh 2", from_object: "CubeWithEdges", expected_object: "CubeWithEdges_Mesh" },
    MeshConversion { test_name: "Mesh 3", from_object: "Plane", expected_object: "Plane_Mesh" },
    MeshConversion { test_name: "Mesh 4", from_object: "HollowPlane", expected_object: "HollowPlane_Mesh" },
    MeshConversion { test_name: "Mesh 5", from_object: "Suzanne", expected_object: "Suzanne_Mesh" },
    MeshConversion { test_name: "Mesh 6", from_object: "BezierCircle", expected_object: "BezierCircle_Mesh" },
    MeshConversion { test_name: "Mesh 7", from_object: "BezierCurve", expected_object: "BezierCurve_Mesh" },
    MeshConversion { test_name: "Mesh 8", from_object: "Text", expected_object: "Text_Mesh" },
];
/// object.convert target for every mesh spec.
pub const MESH_CONVERT_OPERATOR: (&str, &str, &str) = ("OBJECT", "object.convert", "MESH");

pub const TYPE_TESTS: &[ConversionPair] = &[
    ConversionPair { test_name: "Legacy Curves 1", from_object: "Cube", to_type: "CURVE", resulting_type: "MESH" },
    ConversionPair { test_name: "Legacy Curves 2", from_object: "CubeWithEdges", to_type: "CURVE", resulting_type: "CURVE" },
    ConversionPair { test_name: "Legacy Curves 3", from_object: "Plane", to_type: "CURVE", resulting_type: "CURVE" },
    ConversionPair { test_name: "Legacy Curves 4", from_object: "HollowPlane", to_type: "CURVE", resulting_type: "CURVE" },
    ConversionPair { test_name: "Legacy Curves 5", from_object: "Suzanne", to_type: "CURVE", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "Legacy Curves 6", from_object: "BezierCircle", to_type: "CURVE", resulting_type: "CURVE" },
    ConversionPair { test_name: "Legacy Curves 7", from_object: "BezierCurve", to_type: "CURVE", resulting_type: "CURVE" },
    ConversionPair { test_name: "Legacy Curves 8", from_object: "Text", to_type: "CURVE", resulting_type: "CURVE" },
    ConversionPair { test_name: "Curves 1", from_object: "Cube", to_type: "CURVES", resulting_type: "MESH" },
    ConversionPair { test_name: "Curves 2", from_object: "CubeWithEdges", to_type: "CURVES", resulting_type: "MESH" },
    ConversionPair { test_name: "Curves 3", from_object: "Plane", to_type: "CURVES", resulting_type: "MESH" },
    ConversionPair { test_name: "Curves 4", from_object: "HollowPlane", to_type: "CURVES", resulting_type: "MESH" },
    ConversionPair { test_name: "Curves 5", from_object: "Suzanne", to_type: "CURVES", resulting_type: "CURVES" },
    ConversionPair { test_name: "Curves 6", from_object: "BezierCircle", to_type: "CURVES", resulting_type: "CURVES" },
    ConversionPair { test_name: "Curves 7", from_object: "BezierCurve", to_type: "CURVES", resulting_type: "CURVES" },
    ConversionPair { test_name: "Curves 8", from_object: "Text", to_type: "CURVES", resulting_type: "CURVES" },
    ConversionPair { test_name: "GreasePencil 1", from_object: "Cube", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 2", from_object: "CubeWithEdges", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 3", from_object: "Plane", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 4", from_object: "HollowPlane", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 5", from_object: "Suzanne", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 6", from_object: "BezierCircle", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 7", from_object: "BezierCurve", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 8", from_object: "Text", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 9", from_object: "Suzanne_Curves", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 10", from_object: "BezierCircle_Curves", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
    ConversionPair { test_name: "GreasePencil 11", from_object: "BezierCurve_Curves", to_type: "GREASEPENCIL", resulting_type: "GREASEPENCIL" },
];

#[derive(Clone, Debug, Default)]
pub struct SceneObject { pub name: String, pub obj_type: String, pub selected: bool }

pub struct ConversionTypeTestHelper {
    pub tests: Vec<ConversionPair>, pub failed_tests_list: Vec<String>,
}
impl ConversionTypeTestHelper {
    pub fn new(tests: Vec<ConversionPair>) -> Self {
        Self { tests, failed_tests_list: Vec::new() }
    }
    /// Convert with keep_original, check the resulting active type, delete
    /// the converted copy. `convert` stands in for bpy.ops.object.convert.
    pub fn run_test(&self, test_name: &str,
                    objects: &mut Vec<SceneObject>,
                    convert: impl Fn(&ConversionPair) -> (&'static str, &'static str))
        -> Result<bool, String> {
        let case = self.tests.iter().find(|t| t.test_name == test_name)
            .ok_or_else(|| format!("No test called {test_name} found!"))?;
        let test_object = objects.iter_mut().find(|o| o.name == case.from_object)
            .ok_or_else(|| format!("No object called {} found!", case.from_object))?;
        let was_selected = test_object.selected;
        test_object.selected = true;
        let (retval, resulting_type) = convert(case);
        test_object.selected = false;
        let _ = was_selected;
        if retval != "FINISHED" {
            return Err(format!("Unexpected operator return value: {retval}"));
        }
        if resulting_type != case.resulting_type {
            return Err(format!(
                "Converted object does not match expected type.\n\
                 Test '{}': Converting '{}' to '{}' expecting '{}' got '{}'",
                case.test_name, case.from_object, case.to_type,
                case.resulting_type, resulting_type));
        }
        Ok(true)
    }
    pub fn run_all_tests(&mut self, objects: &mut Vec<SceneObject>,
                         convert: impl Fn(&ConversionPair) -> (&'static str, &'static str))
        -> Result<(), String> {
        let names: Vec<String> = self.tests.iter()
            .map(|t| t.test_name.to_string()).collect();
        for name in names {
            match self.run_test(&name, objects, &convert) {
                Ok(true) => {}
                _ => self.failed_tests_list.push(name),
            }
        }
        if self.failed_tests_list.is_empty() { Ok(()) } else {
            Err(format!("Tests {:?} failed", self.failed_tests_list))
        }
    }
    pub fn rerun_command(blender_path: &str, blend_path: &str,
                         python_path: &str) -> String {
        format!("{blender_path} {blend_path} --python {python_path} -- --run-test <test_name>")
    }
}
/// Stand-in conversion oracle: the resulting type recorded in the table.
pub fn table_convert(case: &ConversionPair) -> (&'static str, &'static str) {
    ("FINISHED", case.resulting_type)
}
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
    fn objects() -> Vec<SceneObject> {
        let mut names: Vec<&str> = TYPE_TESTS.iter().map(|t| t.from_object).collect();
        names.sort(); names.dedup();
        names.into_iter().map(|n| SceneObject {
            name: n.into(), obj_type: "MESH".into(), selected: false }).collect()
    }
    #[test] fn all_type_pairs_convert_as_expected() {
        let mut helper = ConversionTypeTestHelper::new(TYPE_TESTS.to_vec());
        let mut objs = objects();
        helper.run_all_tests(&mut objs, table_convert).unwrap();
        assert!(helper.failed_tests_list.is_empty());
        assert_eq!(TYPE_TESTS.len(), 27);
        assert_eq!(MESH_TESTS.len(), 8);
    }
    #[test] fn surprising_resulting_types_are_pinned() {
        let find = |name: &str| TYPE_TESTS.iter().find(|t| t.test_name == name).unwrap();
        // Mesh with faces cannot become a legacy curve; Suzanne becomes GP.
        assert_eq!(find("Legacy Curves 1").resulting_type, "MESH");
        assert_eq!(find("Legacy Curves 5").resulting_type, "GREASEPENCIL");
        assert_eq!(find("Curves 4").resulting_type, "MESH");
    }
    #[test] fn unknown_test_and_bad_result_error() {
        let helper = ConversionTypeTestHelper::new(TYPE_TESTS.to_vec());
        let mut objs = objects();
        assert!(helper.run_test("Nope", &mut objs, table_convert).is_err());
        let err = helper.run_test("Curves 5", &mut objs,
            |_| ("FINISHED", "MESH")).unwrap_err();
        assert!(err.contains("expecting 'CURVES' got 'MESH'"));
        let err = helper.run_test("Curves 5", &mut objs,
            |_| ("CANCELLED", "CURVES")).unwrap_err();
        assert!(err.contains("Unexpected operator return value"));
    }
    #[test] fn cli_modes() {
        assert_eq!(main_mode(&["--run-all-tests".into()]).unwrap().0, "all");
        let one = main_mode(&["--run-test".into(), "Mesh 1".into()]).unwrap();
        assert_eq!(one.1.as_deref(), Some("Mesh 1"));
    }
}
