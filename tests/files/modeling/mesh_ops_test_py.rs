//! Rust transcription of upstream `tests/files/modeling/mesh_ops_test.py`:
//! a framework for regression-testing mesh operators.
//!
//! A test duplicates the test object, selects elements per a declarative
//! spec, applies a mesh operator with parsed parameters, then compares
//! the result mesh against the expected object (`unit_test_compare`).
//! `bpy` is modelled by a recording stand-in preserving the call order
//! and the original success/failure branches.

pub const ORIGINAL_PATH: &str = "tests/files/modeling/mesh_ops_test.py";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str =
    "written-partial: ParseParams eval() of arbitrary Python expressions replaced by a literal parser (numbers, bools, strings, tuples/lists); bpy modelled by stand-in";

use std::collections::{BTreeMap, BTreeSet};

/// A parsed operator parameter value (the subset of Python literals the
/// test specs use).
#[derive(Clone, Debug, PartialEq)]
pub enum ParamValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Tuple(Vec<ParamValue>),
}

/// Test specification: names of test and expected objects, a selection
/// spec, a mesh op and its arguments.
#[derive(Clone, Debug)]
pub struct TestSpec {
    pub op: String,
    pub test_obj: String,
    pub expected_obj: String,
    /// `V`, `E` or `F` followed by space-separated element indices.
    pub select: String,
    /// Space-separated `name=value` pairs.
    pub params: String,
}

impl TestSpec {
    pub fn new(op: &str, test_obj: &str, expected_obj: &str, select: &str, params: &str) -> Self {
        TestSpec {
            op: op.to_string(),
            test_obj: test_obj.to_string(),
            expected_obj: expected_obj.to_string(),
            select: select.to_string(),
            params: params.to_string(),
        }
    }

    /// `__str__`: `op(params) on test_obj selecting select`.
    pub fn describe(&self) -> String {
        format!(
            "{}({}) on {} selecting {}",
            self.op, self.params, self.test_obj, self.select
        )
    }

    /// `ParseParams`: parse the space-separated `name=value` list. A
    /// malformed pair stops parsing (after an optional message), keeping
    /// the pairs parsed so far — as in the original.
    pub fn parse_params(&self, verbose: bool) -> BTreeMap<String, ParamValue> {
        let mut ans = BTreeMap::new();
        for nv in self.params.split_whitespace() {
            let parts: Vec<&str> = nv.split('=').collect();
            if parts.len() != 2 {
                if verbose {
                    println!("Parameter syntax error at {nv}");
                }
                break;
            }
            match parse_literal(parts[1]) {
                Some(val) => {
                    ans.insert(parts[0].to_string(), val);
                }
                None => {
                    if verbose {
                        println!("Parameter value syntax error at {nv}");
                    }
                    break;
                }
            }
        }
        ans
    }
}

/// Literal parser standing in for `eval` on parameter values.
pub fn parse_literal(text: &str) -> Option<ParamValue> {
    let text = text.trim();
    match text {
        "True" => return Some(ParamValue::Bool(true)),
        "False" => return Some(ParamValue::Bool(false)),
        _ => {}
    }
    if let Ok(i) = text.parse::<i64>() {
        return Some(ParamValue::Int(i));
    }
    if let Ok(f) = text.parse::<f64>() {
        return Some(ParamValue::Float(f));
    }
    if text.len() >= 2
        && ((text.starts_with('\'') && text.ends_with('\''))
            || (text.starts_with('"') && text.ends_with('"')))
    {
        return Some(ParamValue::Str(text[1..text.len() - 1].to_string()));
    }
    if (text.starts_with('(') && text.ends_with(')'))
        || (text.starts_with('[') && text.ends_with(']'))
    {
        let inner = &text[1..text.len() - 1];
        if inner.trim().is_empty() {
            return Some(ParamValue::Tuple(Vec::new()));
        }
        let mut items = Vec::new();
        for part in split_top_level(inner) {
            items.push(parse_literal(part.trim())?);
        }
        return Some(ParamValue::Tuple(items));
    }
    None
}

fn split_top_level(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    let tail = text[start..].trim();
    if !tail.is_empty() {
        parts.push(&text[start..]);
    }
    parts
}

/// Selection element kind from the spec's first character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode {
    Vert,
    Edge,
    Face,
}

impl SelectMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            SelectMode::Vert => "VERT",
            SelectMode::Edge => "EDGE",
            SelectMode::Face => "FACE",
        }
    }
    /// `mesh_select_mode` triple.
    pub fn triple(&self) -> (bool, bool, bool) {
        (
            *self == SelectMode::Vert,
            *self == SelectMode::Edge,
            *self == SelectMode::Face,
        )
    }
}

/// Stand-in for the `bpy` surface the framework drives. Implementations
/// record/perform the same steps in the same order.
pub trait Bpy {
    fn object_exists(&self, name: &str) -> bool;
    /// `bpy.ops.object.mode_set(mode=...)`.
    fn mode_set(&mut self, mode: &str);
    /// `bpy.ops.object.select_all(action='DESELECT')`.
    fn select_all_deselect(&mut self);
    /// Make `name` the active object and select it.
    fn activate_and_select(&mut self, name: &str);
    /// `bpy.ops.object.duplicate()`; returns the duplicate's name.
    fn duplicate_active(&mut self) -> String;
    fn active_object_name(&self) -> String;
    /// `bpy.ops.mesh.select_all(action='DESELECT')`.
    fn mesh_select_all_deselect(&mut self);
    /// Whether the active mesh is still in edit mode after returning to
    /// object mode (`m.is_editmode`).
    fn active_mesh_is_editmode(&self) -> bool;
    fn set_mesh_select_mode(&mut self, mode: (bool, bool, bool));
    /// Set `select = True` on the given element indices of the active mesh.
    fn select_elements(&mut self, mode: SelectMode, indices: &BTreeSet<i64>);
    /// `bpy.ops.mesh.select_mode(type=...)`.
    fn mesh_select_mode(&mut self, mode: &str);
    /// Whether `bpy.ops.mesh.<op>` exists.
    fn mesh_op_exists(&self, op: &str) -> bool;
    /// Call the mesh operator; returns its result set, e.g. `{"FINISHED"}`.
    fn call_mesh_op(&mut self, op: &str, params: &BTreeMap<String, ParamValue>)
        -> BTreeSet<String>;
    /// `bpy.ops.object.delete()` on the active object.
    fn delete_active(&mut self);
    /// `mtest.unit_test_compare(mesh=mexpected)` result string.
    fn unit_test_compare(&self, test_obj: &str, expected_obj: &str) -> String;
    /// Replace the expected object with the duplicate (update_expected
    /// path): rename expected aside, move duplicate into its collection
    /// and location, delete the old expected, rename duplicate.
    fn replace_expected_with_duplicate(&mut self, duplicate: &str, expected: &str);
    /// Reselect `name` and make it active (cleanup path).
    fn reselect(&mut self, name: &str);
    /// Areas of the current screen, as `(type, region types)` pairs, for
    /// `GetView3DContext`.
    fn screen_areas(&self) -> Vec<(String, Vec<String>)>;
}

/// Context override keys `GetView3DContext` returns.
pub const VIEW3D_CONTEXT_KEYS: &[&str] = &["window", "screen", "area", "region", "scene"];

/// `GetView3DContext`: only works if a 3D View area is visible somewhere
/// in the current window. Returns the area index when found.
pub fn get_view3d_context<B: Bpy>(bpy: &B, verbose: bool) -> Option<usize> {
    let areas = bpy.screen_areas();
    let Some(index) = areas.iter().position(|(t, _)| t == "VIEW_3D") else {
        if verbose {
            println!("No 3d view area");
        }
        return None;
    };
    if !areas[index].1.iter().any(|r| r == "WINDOW") {
        if verbose {
            println!("No window in 3d view area");
        }
        return None;
    }
    Some(index)
}

/// `DoMeshSelect`: switch to the desired selection mode and select the
/// spec's elements. Assumes object mode on a mesh object. Returns the
/// select mode to switch to, or `None` on a bad index list (the original
/// returns `None` there).
pub fn do_mesh_select<B: Bpy>(bpy: &mut B, select: &str, verbose: bool) -> Option<SelectMode> {
    bpy.mode_set("EDIT");
    bpy.mesh_select_all_deselect();
    bpy.mode_set("OBJECT");
    if bpy.active_mesh_is_editmode() {
        if verbose {
            println!("Select failed, not in Object mode");
        }
        return Some(SelectMode::Vert);
    }
    if select.is_empty() {
        if verbose {
            println!("No select spec");
        }
        return Some(SelectMode::Vert);
    }
    let seltype = match select.chars().next() {
        Some('V') => SelectMode::Vert,
        Some('E') => SelectMode::Edge,
        Some('F') => SelectMode::Face,
        other => {
            if verbose {
                println!("Bad select type {:?}", other.unwrap_or(' '));
            }
            return Some(SelectMode::Vert);
        }
    };
    bpy.set_mesh_select_mode(seltype.triple());
    let mut elems = BTreeSet::new();
    for part in select[1..].split_whitespace() {
        match part.parse::<i64>() {
            Ok(i) => {
                elems.insert(i);
            }
            Err(_) => {
                if verbose {
                    println!("Bad syntax in select spec {select}");
                }
                return None;
            }
        }
    }
    bpy.select_elements(seltype, &elems);
    Some(seltype)
}

/// `RunTest`: run one TestSpec; true iff the result matches expected
/// (or there is no expected object — run just for effect).
pub fn run_test<B: Bpy>(
    bpy: &mut B,
    t: &TestSpec,
    cleanup: bool,
    verbose: bool,
    update_expected: bool,
) -> bool {
    if verbose {
        println!("Run test: {}", t.describe());
    }
    if !bpy.object_exists(&t.test_obj) {
        if verbose {
            println!("No test object {}", t.test_obj);
        }
        return false;
    }
    bpy.mode_set("OBJECT");
    bpy.select_all_deselect();
    bpy.activate_and_select(&t.test_obj);
    let duplicate = bpy.duplicate_active();
    let smode = do_mesh_select(bpy, &t.select, verbose);
    bpy.mode_set("EDIT");
    bpy.mesh_select_mode(smode.map(|m| m.as_str()).unwrap_or("VERT"));
    if !bpy.mesh_op_exists(&t.op) {
        if verbose {
            println!("No mesh op {}", t.op);
        }
        if cleanup {
            bpy.delete_active();
        }
        return false;
    }
    let kw = t.parse_params(verbose);
    let retval = bpy.call_mesh_op(&t.op, &kw);
    if retval != BTreeSet::from(["FINISHED".to_string()]) {
        if verbose {
            println!("unexpected operator return value {retval:?}");
        }
        if cleanup {
            bpy.delete_active();
        }
        return false;
    }
    bpy.mode_set("OBJECT");
    if !bpy.object_exists(&t.expected_obj) {
        // If no expected object, test is run just for effect.
        if verbose {
            println!("No expected object {}", t.expected_obj);
        }
        return true;
    }
    let cmpret = bpy.unit_test_compare(&duplicate, &t.expected_obj);
    let success = cmpret == "Same";
    if verbose {
        if success {
            println!("Success");
        } else {
            println!("Fail {cmpret}");
        }
    }
    if cleanup {
        bpy.delete_active();
        bpy.reselect(&t.test_obj);
    } else if update_expected {
        if verbose {
            println!("Updating expected object {}", t.expected_obj);
        }
        bpy.replace_expected_with_duplicate(&duplicate, &t.expected_obj);
        bpy.reselect(&t.test_obj);
    }
    success
}

/// `RunAllTests`: true iff every test passes.
pub fn run_all_tests<B: Bpy>(
    bpy: &mut B,
    tests: &[TestSpec],
    cleanup: bool,
    verbose: bool,
    update_expected: bool,
) -> bool {
    let mut tot = 0;
    let mut failed = 0;
    for t in tests {
        tot += 1;
        if !run_test(bpy, t, cleanup, verbose, update_expected) {
            failed += 1;
        }
    }
    if verbose {
        println!(
            "Ran {tot} {}, {failed} failed",
            if tot > 1 { "tests" } else { "test" }
        );
    }
    if failed > 0 {
        println!("Tests Failed");
    }
    failed == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeBpy {
        objects: BTreeSet<String>,
        ops: BTreeSet<String>,
        compare_result: String,
        op_result: BTreeSet<String>,
        calls: Vec<String>,
        selected: Vec<(SelectMode, Vec<i64>)>,
        areas: Vec<(String, Vec<String>)>,
    }
    impl FakeBpy {
        fn new() -> Self {
            FakeBpy {
                objects: ["Cube".into(), "CubeExpected".into()].into_iter().collect(),
                ops: ["subdivide".into()].into_iter().collect(),
                compare_result: "Same".into(),
                op_result: ["FINISHED".into()].into_iter().collect(),
                ..Default::default()
            }
        }
    }
    impl Bpy for FakeBpy {
        fn object_exists(&self, name: &str) -> bool {
            self.objects.contains(name)
        }
        fn mode_set(&mut self, mode: &str) {
            self.calls.push(format!("mode_set {mode}"));
        }
        fn select_all_deselect(&mut self) {
            self.calls.push("select_all DESELECT".into());
        }
        fn activate_and_select(&mut self, name: &str) {
            self.calls.push(format!("activate {name}"));
        }
        fn duplicate_active(&mut self) -> String {
            self.calls.push("duplicate".into());
            self.objects.insert("Cube.001".into());
            "Cube.001".into()
        }
        fn active_object_name(&self) -> String {
            "Cube.001".into()
        }
        fn mesh_select_all_deselect(&mut self) {
            self.calls.push("mesh select_all DESELECT".into());
        }
        fn active_mesh_is_editmode(&self) -> bool {
            false
        }
        fn set_mesh_select_mode(&mut self, mode: (bool, bool, bool)) {
            self.calls.push(format!("mesh_select_mode {mode:?}"));
        }
        fn select_elements(&mut self, mode: SelectMode, indices: &BTreeSet<i64>) {
            self.selected.push((mode, indices.iter().copied().collect()));
        }
        fn mesh_select_mode(&mut self, mode: &str) {
            self.calls.push(format!("select_mode {mode}"));
        }
        fn mesh_op_exists(&self, op: &str) -> bool {
            self.ops.contains(op)
        }
        fn call_mesh_op(
            &mut self,
            op: &str,
            params: &BTreeMap<String, ParamValue>,
        ) -> BTreeSet<String> {
            self.calls.push(format!("op {op} {params:?}"));
            self.op_result.clone()
        }
        fn delete_active(&mut self) {
            self.calls.push("delete".into());
        }
        fn unit_test_compare(&self, _test: &str, _expected: &str) -> String {
            self.compare_result.clone()
        }
        fn replace_expected_with_duplicate(&mut self, duplicate: &str, expected: &str) {
            self.calls.push(format!("replace {expected} with {duplicate}"));
        }
        fn reselect(&mut self, name: &str) {
            self.calls.push(format!("reselect {name}"));
        }
        fn screen_areas(&self) -> Vec<(String, Vec<String>)> {
            self.areas.clone()
        }
    }

    fn spec() -> TestSpec {
        TestSpec::new("subdivide", "Cube", "CubeExpected", "F 0 2", "number_cuts=2")
    }

    #[test]
    fn describe_and_parse_params() {
        let t = spec();
        assert_eq!(
            t.describe(),
            "subdivide(number_cuts=2) on Cube selecting F 0 2"
        );
        let params = t.parse_params(false);
        assert_eq!(params["number_cuts"], ParamValue::Int(2));
        let t = TestSpec::new("op", "A", "B", "V 0", "a=1 bad b=2");
        let params = t.parse_params(false);
        // Parsing stops at the malformed pair.
        assert_eq!(params.len(), 1);
        assert_eq!(
            parse_literal("(1, 0.5, True)"),
            Some(ParamValue::Tuple(vec![
                ParamValue::Int(1),
                ParamValue::Float(0.5),
                ParamValue::Bool(true)
            ]))
        );
    }

    #[test]
    fn passing_test_selects_faces_and_cleans_up() {
        let mut bpy = FakeBpy::new();
        assert!(run_test(&mut bpy, &spec(), true, false, false));
        assert_eq!(bpy.selected, vec![(SelectMode::Face, vec![0, 2])]);
        assert!(bpy.calls.contains(&"delete".to_string()));
        assert!(bpy.calls.contains(&"reselect Cube".to_string()));
    }

    #[test]
    fn failing_compare_and_missing_objects() {
        let mut bpy = FakeBpy::new();
        bpy.compare_result = "Different".into();
        assert!(!run_test(&mut bpy, &spec(), true, false, false));

        let mut bpy = FakeBpy::new();
        let t = TestSpec::new("subdivide", "Nope", "CubeExpected", "V 0", "");
        assert!(!run_test(&mut bpy, &t, true, false, false));

        // No expected object: run just for effect, passes.
        let mut bpy = FakeBpy::new();
        let t = TestSpec::new("subdivide", "Cube", "Missing", "V 0", "");
        assert!(run_test(&mut bpy, &t, true, false, false));
    }

    #[test]
    fn unknown_op_and_bad_op_result_fail() {
        let mut bpy = FakeBpy::new();
        let t = TestSpec::new("nosuchop", "Cube", "CubeExpected", "V 0", "");
        assert!(!run_test(&mut bpy, &t, true, false, false));
        assert!(bpy.calls.contains(&"delete".to_string()));

        let mut bpy = FakeBpy::new();
        bpy.op_result = ["CANCELLED".into()].into_iter().collect();
        assert!(!run_test(&mut bpy, &spec(), true, false, false));
    }

    #[test]
    fn select_spec_edges() {
        let mut bpy = FakeBpy::new();
        assert_eq!(do_mesh_select(&mut bpy, "", false), Some(SelectMode::Vert));
        assert_eq!(do_mesh_select(&mut bpy, "X 1", false), Some(SelectMode::Vert));
        assert_eq!(do_mesh_select(&mut bpy, "E a", false), None);
        assert_eq!(
            do_mesh_select(&mut bpy, "E 3 1 3", false),
            Some(SelectMode::Edge)
        );
        assert_eq!(bpy.selected.last().unwrap().1, vec![1, 3]);
    }

    #[test]
    fn run_all_and_view3d_context() {
        let mut bpy = FakeBpy::new();
        assert!(run_all_tests(&mut bpy, &[spec(), spec()], true, false, false));
        bpy.compare_result = "Different".into();
        assert!(!run_all_tests(&mut bpy, &[spec()], true, false, false));

        let mut bpy = FakeBpy::new();
        assert_eq!(get_view3d_context(&bpy, false), None);
        bpy.areas = vec![
            ("PROPERTIES".into(), vec!["WINDOW".into()]),
            ("VIEW_3D".into(), vec!["HEADER".into(), "WINDOW".into()]),
        ];
        assert_eq!(get_view3d_context(&bpy, false), Some(1));
        bpy.areas[1].1 = vec!["HEADER".into()];
        assert_eq!(get_view3d_context(&bpy, false), None);
    }

    #[test]
    fn update_expected_replaces_golden() {
        let mut bpy = FakeBpy::new();
        assert!(run_test(&mut bpy, &spec(), false, false, true));
        assert!(bpy
            .calls
            .contains(&"replace CubeExpected with Cube.001".to_string()));
        assert!(!bpy.calls.contains(&"delete".to_string()));
    }
}
