//! Mesh test harness: operation specs, evaluated-vs-expected comparison, RunTest driver.
pub const ORIGINAL_PATH: &str = "tests/python/modules/mesh_test.py";
pub const ORIGINAL_LINES: u32 = 990;
pub const STATUS: &str = "written-partial: bpy/bmesh objects replaced by stand-in mesh records; operator/modifier application modelled as recorded operations";
use std::collections::BTreeSet;

/// Parameter value in a spec dict (nested dicts for e.g. modifier settings).
#[derive(Clone, Debug, PartialEq)]
pub enum Param {
    Bool(bool), Int(i64), Float(f64), Str(String),
    Vec3([f64; 3]), Object(String), Dict(Vec<(String, Param)>),
}
pub type Params = Vec<(String, Param)>;
pub fn params_to_string(params: &Params) -> String {
    let parts: Vec<String> = params.iter()
        .map(|(k, v)| format!("{k:?}: {v:?}")).collect();
    format!("{{{}}}", parts.join(", "))
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModifierSpec { pub modifier_name: String, pub modifier_type: String,
    pub modifier_parameters: Params, pub frame_end: i32 }
impl ModifierSpec {
    pub fn new(name: &str, ty: &str, params: Params, frame_end: i32) -> Self {
        Self { modifier_name: name.into(), modifier_type: ty.into(),
               modifier_parameters: params, frame_end }
    }
}
impl std::fmt::Display for ModifierSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Modifier: {} of type {} with parameters: {}",
            self.modifier_name, self.modifier_type,
            params_to_string(&self.modifier_parameters))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MultiModifierSpec { pub modifiers: Vec<ModifierSpec> }
impl std::fmt::Display for MultiModifierSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let inner: Vec<String> = self.modifiers.iter().map(|m| m.to_string()).collect();
        write!(f, "Multi-Modifier: [{}]", inner.join(", "))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleSystemSpec { pub modifier_name: String, pub modifier_type: String,
    pub modifier_parameters: Params, pub frame_end: i32 }
impl std::fmt::Display for ParticleSystemSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Physics Modifier: {} of type {} with parameters: {} with frame end: {}",
            self.modifier_name, self.modifier_type,
            params_to_string(&self.modifier_parameters), self.frame_end)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct OperatorSpecEditMode { pub operator_name: String,
    pub operator_parameters: Params, pub select_mode: String,
    pub selection: Vec<usize>, pub select_history: bool }
impl OperatorSpecEditMode {
    pub fn new(name: &str, params: Params, select_mode: &str,
               selection: Vec<usize>, select_history: bool) -> Result<Self, String> {
        if !matches!(select_mode, "VERT" | "EDGE" | "FACE") {
            return Err("select_mode must be either VERT, EDGE or FACE".to_string());
        }
        Ok(Self { operator_name: name.into(), operator_parameters: params,
                  select_mode: select_mode.into(), selection, select_history })
    }
}
impl std::fmt::Display for OperatorSpecEditMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Operator: {} with parameters: {} in selection mode: {}, selecting {:?}{}",
            self.operator_name, params_to_string(&self.operator_parameters),
            self.select_mode, self.selection,
            if self.select_history { "and loading bmesh selection history" } else { "" })
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct OperatorSpec { pub mode: String, pub operator_name: String,
    pub operator_parameters: Params }
impl std::fmt::Display for OperatorSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Mode: {} Operator: {} with parameters: {}",
            self.mode, self.operator_name, params_to_string(&self.operator_parameters))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SelectObjectSpec { pub object_name: String }
impl std::fmt::Display for SelectObjectSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Selecting: {}", self.object_name)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DeformModifierSpec { pub frame_number: i32,
    pub modifier_list: Vec<ModifierSpec>, pub operator_spec: Option<OperatorSpec> }
impl std::fmt::Display for DeformModifierSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Modifier: {:?} with object operator {:?}",
            self.modifier_list, self.operator_spec)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Operation {
    Modifier(ModifierSpec), MultiModifier(MultiModifierSpec),
    ParticleSystem(ParticleSystemSpec), EditMode(OperatorSpecEditMode),
    Operator(OperatorSpec), SelectObject(SelectObjectSpec),
    Deform(DeformModifierSpec),
}

/// Stand-in mesh/object: geometry summary plus applied-operation log.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshObject { pub name: String, pub obj_type: String,
    pub location: [f64; 3], pub vertices: Vec<[f64; 3]>,
    pub edges: Vec<[usize; 2]>, pub faces: Vec<Vec<usize>>,
    pub modifiers: Vec<(String, String)>, pub selected: bool,
    pub applied: Vec<String>, pub valid: bool,
    pub custom: Vec<(String, Param)> }
impl MeshObject {
    pub fn cube(name: &str) -> Self {
        let mut vertices = Vec::new();
        for z in [-1.0, 1.0] { for y in [-1.0, 1.0] { for x in [-1.0, 1.0] {
            vertices.push([x, y, z]);
        } } }
        Self { name: name.into(), obj_type: "MESH".into(), vertices,
               valid: true, ..Default::default() }
    }
    pub fn get_custom(&self, key: &str) -> Option<&Param> {
        self.custom.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

/// Comparison outcome: key -> (passed, message).
pub type CompareResult = Vec<(String, (bool, String))>;

pub struct MeshTest {
    pub test_object_name: String, pub exp_object_name: String,
    pub test_name: String, pub threshold: Option<f64>,
    pub allow_index_change: bool, pub do_compare: bool,
    pub update: bool, pub verbose: bool, pub test_updated_counter: usize,
    pub test_object: MeshObject, pub expected_object: MeshObject,
    pub evaluated_object: Option<MeshObject>,
    pub operations_stack: Vec<Operation>, pub apply_modifier: bool,
}
impl MeshTest {
    pub fn new(test_object: MeshObject, expected_object: MeshObject,
               test_name: Option<&str>, threshold: Option<f64>,
               allow_index_change: bool, do_compare: bool,
               update: bool, verbose: bool) -> Self {
        let test_object_name = test_object.name.clone();
        let exp_object_name = expected_object.name.clone();
        Self { test_name: test_name.unwrap_or(&test_object_name).to_string(),
            test_object_name, exp_object_name, threshold, allow_index_change,
            do_compare, update, verbose, test_updated_counter: 0,
            test_object, expected_object, evaluated_object: None,
            operations_stack: Vec::new(), apply_modifier: true }
    }
    pub fn create_evaluated_object(&mut self) {
        let mut evaluated = self.test_object.clone();
        evaluated.name = "evaluated_object".to_string();
        evaluated.selected = true;
        self.evaluated_object = Some(evaluated);
    }
    /// Expected object is the evaluated one, 10 units away in +Y.
    pub fn create_expected_object(&mut self) {
        self.create_evaluated_object();
        let mut expected = self.evaluated_object.clone().unwrap();
        expected.name = self.exp_object_name.clone();
        let [x, y, z] = self.test_object.location;
        expected.location = [x, y + 10.0, z];
        self.apply_operations(&mut expected);
        self.expected_object = expected;
    }
    pub fn activate_test_object(&mut self) {
        self.test_object.selected = true;
    }
    pub fn print_result(result: &CompareResult) -> String {
        let mut out = String::from("Results:\n");
        for (key, (_, message)) in result { out += &format!("{key} : {message}\n"); }
        out
    }
    pub fn print_failed_test_result(&self, result: &CompareResult) -> String {
        format!("FAILED {} test with the following: \n{}", self.test_name,
                Self::print_result(result))
    }
    pub fn print_passed_test_result(&self, result: &CompareResult) -> String {
        format!("PASSED {} test with the following: \n{}", self.test_name,
                Self::print_result(result))
    }
    /// Select indices in VERT/EDGE/FACE mode; history needs ordered selection.
    pub fn do_selection(mesh: &MeshObject, select_mode: &str,
                        selection: &[usize], select_history: bool)
        -> Result<(Vec<bool>, Vec<usize>), String> {
        let count = match select_mode {
            "VERT" => mesh.vertices.len(),
            "EDGE" => mesh.edges.len(),
            "FACE" => mesh.faces.len(),
            _ => return Err("Invalid selection mode".to_string()),
        };
        let mut selected = vec![false; count];
        for &index in selection {
            if index >= count { return Err(format!("selection index {index} out of range")); }
            selected[index] = true;
        }
        let history = if select_history { selection.to_vec() } else { Vec::new() };
        Ok((selected, history))
    }
    pub fn update_failed_test(&mut self) {
        self.test_updated_counter += 1;
        if let Some(evaluated) = &self.evaluated_object {
            let mut expected = evaluated.clone();
            expected.name = self.exp_object_name.clone();
            self.expected_object = expected;
        }
    }
    /// Geometry comparison with optional threshold / index-change allowance,
    /// plus mesh validation for MESH (none for CURVE, error otherwise).
    pub fn compare_object_data(evaluated: &MeshObject, expected: &MeshObject,
                               threshold: Option<f64>, allow_index_change: bool)
        -> Result<CompareResult, String> {
        let validate = match evaluated.obj_type.as_str() {
            "CURVE" => false,
            "MESH" => true,
            _ => return Err("This object type is not yet supported!".to_string()),
        };
        let tol = threshold.unwrap_or(0.0);
        let same_counts = evaluated.vertices.len() == expected.vertices.len()
            && evaluated.edges.len() == expected.edges.len()
            && evaluated.faces.len() == expected.faces.len();
        let positions_match = same_counts && evaluated.vertices.iter()
            .zip(&expected.vertices)
            .all(|(a, b)| (0..3).all(|i| (a[i] - b[i]).abs() <= tol));
        let mut sorted_a = evaluated.vertices.clone();
        let mut sorted_b = expected.vertices.clone();
        let key = |v: &[f64; 3]| (v[0].to_bits(), v[1].to_bits(), v[2].to_bits());
        sorted_a.sort_by_key(key); sorted_b.sort_by_key(key);
        let same_up_to_index = same_counts && sorted_a == sorted_b;
        let (passed, message) = if positions_match {
            (true, "Same".to_string())
        } else if allow_index_change && same_up_to_index {
            (true, "The geometries are the same up to a change of indices".to_string())
        } else {
            (false, "Different".to_string())
        };
        let mut result = vec![("geometry".to_string(), (passed, message))];
        if validate {
            result.push(("validation".to_string(),
                (evaluated.valid, if evaluated.valid { "Valid".into() }
                                  else { "Invalid mesh".into() })));
        }
        Ok(result)
    }
    /// Apply the whole operation stack to `object`, logging each step.
    pub fn apply_operations(&self, object: &mut MeshObject) {
        for operation in &self.operations_stack {
            match operation {
                Operation::Modifier(spec) => {
                    self.add_modifier(object, spec);
                    if self.apply_modifier { self.apply_modifier_by_name(object, &spec.modifier_name); }
                }
                Operation::MultiModifier(multi) => {
                    for spec in &multi.modifiers { self.add_modifier(object, spec); }
                    if self.apply_modifier { self.apply_all_modifiers(object); }
                }
                Operation::ParticleSystem(spec) => self.apply_particle_system(object, spec),
                Operation::EditMode(spec) => {
                    let _ = Self::do_selection(object, &spec.select_mode,
                                               &spec.selection, spec.select_history);
                    object.applied.push(format!("mesh.{} {}", spec.operator_name,
                        params_to_string(&spec.operator_parameters)));
                }
                Operation::Operator(spec) => {
                    object.applied.push(format!("{} {} {}", spec.mode, spec.operator_name,
                        params_to_string(&spec.operator_parameters)));
                }
                Operation::SelectObject(spec) => {
                    object.applied.push(format!("select {}", spec.object_name));
                }
                Operation::Deform(spec) => self.apply_deform_modifier(object, spec),
            }
        }
    }
    /// Nested parameter setting: dict values recurse into settings paths;
    /// unknown leaf names are an error, `canvas_surfaces` is special-cased.
    pub fn set_parameters(known: &[&str], params: &Params) -> Result<Vec<String>, String> {
        fn walk(known: &[&str], path: &str, params: &Params,
                out: &mut Vec<String>) -> Result<(), String> {
            for (key, value) in params {
                let full = if path.is_empty() { key.clone() }
                           else { format!("{path}.{key}") };
                match value {
                    Param::Dict(inner) => walk(known, &full, inner, out)?,
                    _ => {
                        if !known.is_empty() && !known.contains(&key.as_str())
                            && key != "canvas_surfaces" {
                            return Err(format!(
                                "Modifier has no parameter named '{key}'"));
                        }
                        out.push(full);
                    }
                }
            }
            Ok(())
        }
        let mut out = Vec::new();
        walk(known, "", params, &mut out)?;
        Ok(out)
    }
    pub fn add_modifier(&self, object: &mut MeshObject, spec: &ModifierSpec) {
        // Simulation modifiers bake to frame_end, others just advance the frame.
        let bakers = ["FLUID", "CLOTH", "SOFT_BODY", "DYNAMIC_PAINT"];
        if bakers.contains(&spec.modifier_type.as_str()) {
            object.applied.push(format!("bake {} to frame {}",
                spec.modifier_name, spec.frame_end));
        }
        object.modifiers.push((spec.modifier_name.clone(), spec.modifier_type.clone()));
        object.applied.push(format!("add modifier {}", spec));
    }
    pub fn apply_modifier_by_name(&self, object: &mut MeshObject, name: &str) {
        object.modifiers.retain(|(n, _)| n != name);
        object.applied.push(format!("apply modifier {name}"));
    }
    pub fn apply_all_modifiers(&self, object: &mut MeshObject) {
        object.modifiers.clear();
        object.applied.push("apply all modifiers".to_string());
    }
    pub fn apply_particle_system(&self, object: &mut MeshObject,
                                 spec: &ParticleSystemSpec) {
        object.applied.push(format!("particle system {} frame_end {}",
            spec.modifier_name, spec.frame_end));
        if self.apply_modifier {
            object.applied.push("apply particle system".to_string());
        }
    }
    pub fn apply_deform_modifier(&self, object: &mut MeshObject,
                                 spec: &DeformModifierSpec) {
        for modifier in &spec.modifier_list { self.add_modifier(object, modifier); }
        if let Some(op) = &spec.operator_spec {
            object.applied.push(format!("{} {}", op.mode, op.operator_name));
        }
        object.applied.push(format!("keyframe at {}", spec.frame_number));
        if self.apply_modifier { self.apply_all_modifiers(object); }
    }
    /// Run once; in update mode a failure rewrites the expected object and
    /// re-runs exactly once.
    pub fn run_test(&mut self) -> bool {
        self.create_evaluated_object();
        let mut evaluated = self.evaluated_object.clone().unwrap();
        self.apply_operations(&mut evaluated);
        self.evaluated_object = Some(evaluated.clone());
        if !self.do_compare { return false; } // visualization only
        let result = match Self::compare_object_data(&evaluated, &self.expected_object,
                                                     self.threshold, self.allow_index_change) {
            Ok(r) => r,
            Err(_) => return false,
        };
        let success = !result.is_empty() && result.iter().all(|(_, (ok, _))| *ok);
        if success {
            self.evaluated_object = None; // cleaned up
            true
        } else if self.update {
            self.update_failed_test();
            if self.test_updated_counter == 1 { self.run_test() } else { false }
        } else { false }
    }
}

/// SpecMeshTest: operations come from the spec stack.
pub fn spec_mesh_test(test_name: &str, test_object: MeshObject,
                      expected_object: MeshObject, operations: Vec<Operation>,
                      threshold: Option<f64>, allow_index_change: bool,
                      apply_modifier: bool) -> MeshTest {
    let mut test = MeshTest::new(test_object, expected_object, Some(test_name),
        threshold, allow_index_change, true, false, false);
    test.operations_stack = operations;
    test.apply_modifier = apply_modifier;
    test
}
/// BlendFileTest: modifiers already on the object; threshold/index-change
/// may be overridden by custom properties on the test object.
pub fn blend_file_test(test_object: MeshObject, expected_object: MeshObject,
                       threshold: Option<f64>, playback: Option<(i32, i32)>)
    -> Result<MeshTest, String> {
    if test_object.modifiers.is_empty() {
        return Err("No modifiers are added to test object.".to_string());
    }
    let allow_index_change = matches!(test_object.get_custom("allow_index_change"),
                                      Some(Param::Bool(true)));
    let threshold = match test_object.get_custom("threshold") {
        Some(Param::Float(f)) => Some(*f),
        Some(Param::Int(i)) => Some(*i as f64),
        _ => threshold,
    };
    let mut test = MeshTest::new(test_object, expected_object, None, threshold,
        allow_index_change, true, false, false);
    if let Some((start, end)) = playback {
        // use_playback: step every frame so simulations settle.
        test.operations_stack = (start..=end).map(|frame| Operation::Operator(
            OperatorSpec { mode: "OBJECT".into(),
                operator_name: format!("frame_set({frame})"),
                operator_parameters: Vec::new() })).collect();
    }
    Ok(test)
}

pub struct RunTest { pub tests: Vec<MeshTest>, pub do_compare: bool, pub verbose: bool }
impl RunTest {
    pub fn new(tests: Vec<MeshTest>, do_compare: bool) -> Result<Self, String> {
        let mut seen = BTreeSet::new();
        for test in &tests {
            if !seen.insert(test.test_name.clone()) {
                return Err(format!("{} is a duplicate, write a new unique name.",
                                   test.test_name));
            }
        }
        Ok(Self { tests, do_compare, verbose: false })
    }
    pub fn run_all_tests(&mut self) -> bool {
        let mut all_ok = true;
        for test in &mut self.tests {
            test.do_compare = self.do_compare;
            if !test.run_test() { all_ok = false; }
        }
        all_ok
    }
    pub fn run_test(&mut self, test_name: &str) -> Result<bool, String> {
        let test = self.tests.iter_mut().find(|t| t.test_name == test_name)
            .ok_or_else(|| format!("No test called {test_name} found!"))?;
        test.do_compare = self.do_compare;
        Ok(test.run_test())
    }
    /// --run-all-tests / --run-test <name> argument handling.
    pub fn main(&mut self, argv: &[String]) -> Result<bool, String> {
        let mut i = 0;
        while i < argv.len() {
            match argv[i].as_str() {
                "--run-all-tests" => { self.do_compare = true;
                                       return Ok(self.run_all_tests()); }
                "--run-test" => {
                    self.do_compare = false;
                    let name = argv.get(i + 1)
                        .ok_or("--run-test needs a test name")?.clone();
                    return self.run_test(&name);
                }
                _ => i += 1,
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn spec_strings_and_validation() {
        let m = ModifierSpec::new("Cloth", "CLOTH",
            vec![("quality".into(), Param::Int(5))], 15);
        assert!(m.to_string().starts_with("Modifier: Cloth of type CLOTH"));
        assert!(OperatorSpecEditMode::new("bevel", vec![], "EDGE", vec![0], false).is_ok());
        assert!(OperatorSpecEditMode::new("bevel", vec![], "LOOP", vec![], false).is_err());
        let p = ParticleSystemSpec { modifier_name: "Particles".into(),
            modifier_type: "PARTICLE_SYSTEM".into(), modifier_parameters: vec![],
            frame_end: 20 };
        assert!(p.to_string().contains("with frame end: 20"));
    }
    #[test] fn selection_modes_and_history() {
        let mut mesh = MeshObject::cube("Cube");
        mesh.faces = vec![vec![0, 1, 2, 3]];
        let (sel, hist) = MeshTest::do_selection(&mesh, "VERT", &[1, 3], true).unwrap();
        assert!(sel[1] && sel[3] && !sel[0]);
        assert_eq!(hist, vec![1, 3]);
        assert!(MeshTest::do_selection(&mesh, "LOOP", &[0], false).is_err());
        assert!(MeshTest::do_selection(&mesh, "FACE", &[5], false).is_err());
    }
    #[test] fn compare_threshold_and_index_change() {
        let a = MeshObject::cube("a");
        let mut b = MeshObject::cube("b");
        assert!(MeshTest::compare_object_data(&a, &b, None, false).unwrap()
            .iter().all(|(_, (ok, _))| *ok));
        b.vertices.reverse();
        let strict = MeshTest::compare_object_data(&a, &b, None, false).unwrap();
        assert!(!strict[0].1.0);
        let lax = MeshTest::compare_object_data(&a, &b, None, true).unwrap();
        assert!(lax[0].1.0 && lax[0].1.1.contains("change of indices"));
        let mut lattice = MeshObject::cube("l");
        lattice.obj_type = "LATTICE".into();
        assert!(MeshTest::compare_object_data(&lattice, &a, None, false).is_err());
    }
    #[test] fn run_test_pass_fail_and_update_rerun() {
        let mut ok = spec_mesh_test("Cube", MeshObject::cube("test"),
            MeshObject::cube("expected"), vec![], None, false, true);
        assert!(ok.run_test());
        let mut expected = MeshObject::cube("expected");
        expected.vertices[0][0] = 5.0;
        let mut bad = spec_mesh_test("Cube", MeshObject::cube("test"),
            expected.clone(), vec![], None, false, true);
        assert!(!bad.run_test());
        bad.update = true;
        assert!(bad.run_test()); // rewrites expected, re-runs once, passes
        assert_eq!(bad.test_updated_counter, 1);
    }
    #[test] fn operations_are_applied_in_order() {
        let ops = vec![
            Operation::Modifier(ModifierSpec::new("Subsurf", "SUBSURF", vec![], 0)),
            Operation::EditMode(OperatorSpecEditMode::new(
                "bevel", vec![], "EDGE", vec![0], false).unwrap()),
            Operation::SelectObject(SelectObjectSpec { object_name: "Cube".into() }),
        ];
        let test = spec_mesh_test("T", MeshObject::cube("t"),
            MeshObject::cube("e"), ops, None, false, true);
        let mut obj = MeshObject::cube("t");
        test.apply_operations(&mut obj);
        assert!(obj.modifiers.is_empty()); // applied right after adding
        assert!(obj.applied.iter().any(|s| s.contains("mesh.bevel")));
        assert!(obj.applied.iter().any(|s| s == "select Cube"));
    }
    #[test] fn nested_parameters_and_unknown_leaf() {
        let params = vec![("settings".into(), Param::Dict(
            vec![("quality".into(), Param::Int(5))]))];
        assert_eq!(MeshTest::set_parameters(&["quality"], &params).unwrap(),
                   vec!["settings.quality"]);
        assert!(MeshTest::set_parameters(&["other"], &params).is_err());
    }
    #[test] fn blend_file_test_requires_modifiers_and_reads_overrides() {
        assert!(blend_file_test(MeshObject::cube("t"), MeshObject::cube("e"),
                                None, None).is_err());
        let mut obj = MeshObject::cube("t");
        obj.modifiers.push(("Cloth".into(), "CLOTH".into()));
        obj.custom.push(("threshold".into(), Param::Float(1e-3)));
        obj.custom.push(("allow_index_change".into(), Param::Bool(true)));
        let test = blend_file_test(obj, MeshObject::cube("e"), None,
                                   Some((1, 3))).unwrap();
        assert_eq!(test.threshold, Some(1e-3));
        assert!(test.allow_index_change);
        assert_eq!(test.operations_stack.len(), 3);
    }
    #[test] fn run_test_driver_unique_names_and_cli() {
        let mk = |name: &str| spec_mesh_test(name, MeshObject::cube("t"),
            MeshObject::cube("e"), vec![], None, false, true);
        assert!(RunTest::new(vec![mk("A"), mk("A")], true).is_err());
        let mut runner = RunTest::new(vec![mk("A"), mk("B")], true).unwrap();
        assert!(runner.main(&["--run-all-tests".into()]).unwrap());
        assert!(runner.do_compare);
        assert!(runner.main(&["--run-test".into(), "B".into()]).is_ok());
        assert!(!runner.do_compare);
        assert!(runner.run_test("Missing").is_err());
    }
    #[test] fn expected_object_offset_in_y() {
        let mut test = spec_mesh_test("T", MeshObject::cube("t"),
            MeshObject::cube("e"), vec![], None, false, true);
        test.create_expected_object();
        assert_eq!(test.expected_object.location, [0.0, 10.0, 0.0]);
        assert_eq!(test.expected_object.name, "e");
    }
}
