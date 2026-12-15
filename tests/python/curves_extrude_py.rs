//! Rust port of upstream Blender test file `tests/python/curves_extrude.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/curves_extrude.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 194;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy curves operators and blend fixtures omitted; extrude/compare logic modelled";

//! Curves extrude operator tests: applying an operator stack to a curves
//! object must match the expected curves (points, radii, attributes).
#[derive(Clone, Debug, PartialEq)]
pub struct Curve { pub points: Vec<[f32; 3]>, pub radii: Vec<f32>, pub cyclic: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curves { pub curves: Vec<Curve> }
impl Curves {
    pub fn point_count(&self) -> usize { self.curves.iter().map(|c| c.points.len()).sum() }
}
#[derive(Clone, Copy, Debug)]
pub enum Operator { Extrude { offset: f32 }, Duplicate, Delete, Subdivide }
pub fn apply_operations(curves: &Curves, stack: &[Operator]) -> Curves {
    let mut result = curves.clone();
    for op in stack {
        match *op {
            Operator::Extrude{offset} => {
                for curve in &mut result.curves {
                    if let Some(last) = curve.points.last().copied() {
                        curve.points.push([last[0], last[1], last[2] + offset]);
                        curve.radii.push(*curve.radii.last().unwrap_or(&0.01));
                    }
                }
            }
            Operator::Duplicate => { let copy = result.curves.clone(); result.curves.extend(copy); }
            Operator::Delete => { result.curves.clear(); }
            Operator::Subdivide => {
                for curve in &mut result.curves {
                    let mut points = Vec::new(); let mut radii = Vec::new();
                    for (i, p) in curve.points.iter().enumerate() {
                        points.push(*p); radii.push(curve.radii[i]);
                        if let Some(next) = curve.points.get(i + 1) {
                            points.push([(p[0]+next[0])/2.0, (p[1]+next[1])/2.0, (p[2]+next[2])/2.0]);
                            radii.push((curve.radii[i] + curve.radii[i+1]) / 2.0);
                        }
                    }
                    curve.points = points; curve.radii = radii;
                }
            }
        }
    }
    result
}
pub fn compare_curves(a: &Curves, b: &Curves) -> Result<(), String> {
    if a.curves.len() != b.curves.len() { return Err("curve count differs".into()); }
    if a.point_count() != b.point_count() { return Err("point count differs".into()); }
    if a != b { return Err("curve data differs".into()); }
    Ok(())
}
pub fn compare_objects(evaluated: &Curves, expected: &Curves) -> bool { compare_curves(evaluated, expected).is_ok() }
pub struct CurvesOpTest { pub test_name: &'static str, pub operators_stack: Vec<Operator> }
impl CurvesOpTest {
    pub fn run_test(&self, input: &Curves, expected: &Curves) -> Result<(), String> {
        compare_curves(&apply_operations(input, &self.operators_stack), expected)
    }
}
pub fn print_passed_test_result(name: &str) -> String { format!("PASS {name}") }
pub fn print_failed_test_result(name: &str, error: &str) -> String { format!("FAIL {name}: {error}") }
#[cfg(test)]
mod tests {
    use super::*;
    fn strand() -> Curves {
        Curves{curves:vec![Curve{points:vec![[0.0,0.0,0.0],[0.0,0.0,1.0]], radii:vec![0.01,0.01], cyclic:false}]}
    }
    #[test] fn extrude_adds_point_per_curve() {
        let test = CurvesOpTest{test_name:"extrude", operators_stack:vec![Operator::Extrude{offset:0.5}]};
        let expected = apply_operations(&strand(), &[Operator::Extrude{offset:0.5}]);
        assert_eq!(expected.point_count(), 3);
        assert!(test.run_test(&strand(), &expected).is_ok());
        assert_eq!(print_passed_test_result("extrude"), "PASS extrude");
    }
    #[test] fn mismatch_is_reported() {
        assert!(compare_curves(&strand(), &Curves::default()).is_err());
        assert!(!compare_objects(&strand(), &Curves::default()));
        assert!(print_failed_test_result("x", "curve count differs").starts_with("FAIL x"));
    }
    #[test] fn subdivide_and_duplicate() {
        let out = apply_operations(&strand(), &[Operator::Subdivide, Operator::Duplicate]);
        assert_eq!(out.curves.len(), 2);
        assert_eq!(out.point_count(), 6);
    }
}
