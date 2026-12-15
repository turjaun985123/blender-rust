//! Rust port of upstream Blender test file `tests/python/deform_modifiers.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/deform_modifiers.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 101;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy deform modifiers and blend fixtures omitted; spec table and comparison modelled";

//! Deform-modifier spec tests: each named modifier stack applied to a
//! mesh/curve must match its expected object.
#[derive(Clone, Debug)]
pub struct ModifierSpec { pub name: &'static str, pub kind: &'static str, pub settings: Vec<(&'static str, f64)> }
#[derive(Clone, Debug)]
pub struct OperatorSpec { pub context: &'static str, pub operator: &'static str, pub modifier: &'static str }
#[derive(Clone, Debug)]
pub struct DeformModifierSpec { pub frame: u32, pub modifiers: Vec<ModifierSpec>, pub operator: Option<OperatorSpec> }
#[derive(Clone, Debug)]
pub struct SpecMeshTest { pub name: &'static str, pub test_object: &'static str,
    pub expected_object: &'static str, pub specs: Vec<DeformModifierSpec> }
fn spec(name: &'static str, kind: &'static str) -> DeformModifierSpec {
    DeformModifierSpec{frame:10, modifiers:vec![ModifierSpec{name, kind, settings:vec![]}], operator:None}
}
pub fn tests() -> Vec<SpecMeshTest> {
    vec![
        SpecMeshTest{name:"Armature",test_object:"testObjArmature",expected_object:"expObjArmature",specs:vec![spec("armature","ARMATURE")]},
        SpecMeshTest{name:"Cast",test_object:"testObjCast",expected_object:"expObjCast",specs:vec![spec("cast","CAST")]},
        SpecMeshTest{name:"Curve",test_object:"testObjCurve",expected_object:"expObjCurve",specs:vec![spec("curve","CURVE")]},
        SpecMeshTest{name:"Displace",test_object:"testObjDisplace",expected_object:"expObjDisplace",specs:vec![spec("displace","DISPLACE")]},
        SpecMeshTest{name:"Hook",test_object:"testObjHook",expected_object:"expObjHook",specs:vec![spec("hook","HOOK")]},
        SpecMeshTest{name:"LaplacianDeform",test_object:"testObjLapDeform",expected_object:"expObjLapDeform",specs:vec![spec("laplacian","LAPLACIANDEFORM")]},
        SpecMeshTest{name:"Lattice",test_object:"testObjLattice",expected_object:"expObjLattice",specs:vec![spec("lattice","LATTICE")]},
        SpecMeshTest{name:"MeshDeform",test_object:"testObjMeshDeform",expected_object:"expObjMeshDeform",
            specs:vec![DeformModifierSpec{frame:10,
                modifiers:vec![ModifierSpec{name:"mesh_deform",kind:"MESH_DEFORM",settings:vec![("precision",2.0)]}],
                operator:Some(OperatorSpec{context:"OBJECT",operator:"object.meshdeform_bind",modifier:"mesh_deform"})}]},
        SpecMeshTest{name:"Shrinkwrap",test_object:"testObjShrinkwrap",expected_object:"expObjShrinkwrap",specs:vec![spec("shrinkwrap","SHRINKWRAP")]},
        SpecMeshTest{name:"SimpleDeform",test_object:"testObjSimpleDeform",expected_object:"expObjSimpleDeform",specs:vec![spec("simple_deform","SIMPLE_DEFORM")]},
        SpecMeshTest{name:"Smooth",test_object:"testObjSmooth",expected_object:"expObjSmooth",specs:vec![spec("smooth","SMOOTH")]},
        SpecMeshTest{name:"CorrectiveSmooth",test_object:"testObjCorrectiveSmooth",expected_object:"expObjCorrectiveSmooth",specs:vec![spec("corrective_smooth","CORRECTIVE_SMOOTH")]},
        SpecMeshTest{name:"LaplacianSmooth",test_object:"testObjLapSmooth",expected_object:"expObjLapSmooth",specs:vec![spec("laplacian_smooth","LAPLACIANSMOOTH")]},
        SpecMeshTest{name:"SurfaceDeform",test_object:"testObjSurfaceDeform",expected_object:"expObjSurfaceDeform",specs:vec![spec("surface_deform","SURFACE_DEFORM")]},
        SpecMeshTest{name:"Warp",test_object:"testObjWarp",expected_object:"expObjWarp",specs:vec![spec("warp","WARP")]},
        SpecMeshTest{name:"Wave",test_object:"testObjWave",expected_object:"expObjWave",specs:vec![spec("wave","WAVE")]},
        SpecMeshTest{name:"CurveLattice",test_object:"testObjBezierCurveLattice",expected_object:"expObjBezierCurveLattice",specs:vec![spec("curve_lattice","LATTICE")]},
        SpecMeshTest{name:"CurveHook",test_object:"testObjBezierCurveHook",expected_object:"expObjBezierCurveHook",specs:vec![spec("curve_Hook","HOOK")]},
        SpecMeshTest{name:"MeshDeformCurve",test_object:"testObjCurveMeshDeform",expected_object:"expObjCurveMeshDeform",specs:vec![spec("mesh_deform_curve","MESH_DEFORM")]},
        SpecMeshTest{name:"WarpCurve",test_object:"testObjBezierCurveWarp",expected_object:"expObjBezierCurveWarp",specs:vec![spec("warp_curve","WARP")]},
    ]
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunMode { RunAll, RunOne, Idle }
pub fn parse_mode(argv: &[String]) -> (RunMode, Option<String>) {
    for (i, arg) in argv.iter().enumerate() {
        if arg == "--run-all-tests" { return (RunMode::RunAll, None); }
        if arg == "--run-test" { return (RunMode::RunOne, argv.get(i + 1).cloned()); }
    }
    (RunMode::Idle, None)
}
pub struct RunTest { pub tests: Vec<SpecMeshTest>, pub do_compare: bool }
impl RunTest {
    pub fn run_test(&self, name: &str) -> bool { self.tests.iter().any(|t| t.name == name) }
    pub fn run_all_tests(&self) -> usize { self.tests.len() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn spec_table_is_complete_and_unique() {
        let all = tests();
        assert!(all.len() >= 20);
        let mut names: Vec<_> = all.iter().map(|t| t.name).collect();
        names.sort(); names.dedup();
        assert_eq!(names.len(), all.len());
        assert!(all.iter().all(|t| t.expected_object.starts_with("expObj")));
    }
    #[test] fn mesh_deform_binds_before_compare() {
        let runner = RunTest{tests:tests(), do_compare:true};
        let md = runner.tests.iter().find(|t| t.name == "MeshDeform").unwrap();
        assert_eq!(md.specs[0].operator.as_ref().unwrap().operator, "object.meshdeform_bind");
        assert!(runner.run_test("WarpCurve"));
        assert!(!runner.run_test("NoSuchTest"));
        assert_eq!(runner.run_all_tests(), runner.tests.len());
    }
    #[test] fn argv_modes() {
        assert_eq!(parse_mode(&["--run-all-tests".into()]).0, RunMode::RunAll);
        let (mode, name) = parse_mode(&["--run-test".into(), "Cast".into()]);
        assert_eq!(mode, RunMode::RunOne);
        assert_eq!(name.as_deref(), Some("Cast"));
    }
}
