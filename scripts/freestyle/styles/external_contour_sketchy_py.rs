//! Freestyle style module: Draws the external contour of the scene using a sketchy
//! Pipeline (select/chain/split/sort/create) extracted in full as data;
//! execution against the Freestyle kernel (bpy/freestyle bindings) is the named omission.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/styles/external_contour_sketchy.py";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: freestyle kernel execution (Operators/predicates/shaders are data, not run)";
pub const PURPOSE: &str = "Draws the external contour of the scene using a sketchy";
pub const AUTHOR: &str = "Stephane Grabli";
pub const DATE: &str = "04/08/2005";
/// (module, imported names) in source order, complete.
pub const IMPORTS: &[(&str, &[&str])] = &[("freestyle.chainingiterators", &["pySketchyChainingIterator"]), ("freestyle.predicates", &["AndUP1D", "ExternalContourUP1D", "NotUP1D", "QuantitativeInvisibilityUP1D", "TrueUP1D"]), ("freestyle.shaders", &["IncreasingColorShader", "IncreasingThicknessShader", "SamplingShader", "SmoothingShader", "SpatialNoiseShader"]), ("freestyle.types", &["Operators"])];
#[derive(Clone, Debug, PartialEq)]
pub enum Expr { Call(&'static str, Vec<Expr>), Kw(&'static str, Box<Expr>), Name(&'static str),
    Attr(&'static str, &'static str), Num(f64), Str(&'static str), Bool(bool), Neg(Box<Expr>), List(Vec<Expr>) }
impl Expr {
    pub fn head(&self) -> Option<&'static str> { match self { Expr::Call(n, _) => Some(n), _ => None } }
    pub fn args(&self) -> &[Expr] { match self { Expr::Call(_, a) => a, _ => &[] } }
    /// All call heads in this tree, depth-first (predicate/shader/iterator names used).
    pub fn call_heads(&self, out: &mut Vec<&'static str>) {
        if let Expr::Call(n, a) = self { out.push(n); for x in a { x.call_heads(out); } }
        if let Expr::List(a) = self { for x in a { x.call_heads(out); } }
        if let Expr::Kw(_, v) | Expr::Neg(v) = self { v.call_heads(out); }
    }
    pub fn numeric_args(&self) -> Vec<f64> {
        self.args().iter().filter_map(|a| match a { Expr::Num(v) => Some(*v),
            Expr::Neg(v) => if let Expr::Num(x) = **v { Some(-x) } else { None }, _ => None }).collect()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Step { Assign(&'static str, Expr), Op(&'static str, Vec<Expr>) }
impl Step {
    pub fn op_name(&self) -> Option<&'static str> { match self { Step::Op(n, _) => Some(n), _ => None } }
}
/// The module body in source order: assignments and Operators.* calls, complete.
pub fn pipeline() -> Vec<Step> { vec![Step::Assign("upred", Expr::Call("AndUP1D", vec![Expr::Call("QuantitativeInvisibilityUP1D", vec![Expr::Num(0.0)]), Expr::Call("ExternalContourUP1D", vec![])])),
    Step::Op("select", vec![Expr::Name("upred")]),
    Step::Op("bidirectional_chain", vec![Expr::Call("pySketchyChainingIterator", vec![]), Expr::Call("NotUP1D", vec![Expr::Name("upred")])]),
    Step::Assign("shaders_list", Expr::List(vec![Expr::Call("SamplingShader", vec![Expr::Num(4.0)]), Expr::Call("SpatialNoiseShader", vec![Expr::Num(10.0), Expr::Num(150.0), Expr::Num(2.0), Expr::Bool(true), Expr::Bool(true)]), Expr::Call("IncreasingThicknessShader", vec![Expr::Num(4.0), Expr::Num(10.0)]), Expr::Call("SmoothingShader", vec![Expr::Num(400.0), Expr::Num(0.1), Expr::Num(0.0), Expr::Num(0.2), Expr::Num(0.0), Expr::Num(0.0), Expr::Num(0.0), Expr::Num(1.0)]), Expr::Call("IncreasingColorShader", vec![Expr::Num(1.0), Expr::Num(0.0), Expr::Num(0.0), Expr::Num(1.0), Expr::Num(0.0), Expr::Num(1.0), Expr::Num(0.0), Expr::Num(1.0)])])),
    Step::Op("create", vec![Expr::Call("TrueUP1D", vec![]), Expr::Name("shaders_list")])] }
pub fn operator_sequence() -> Vec<&'static str> {
    pipeline().iter().filter_map(|s| s.op_name()).collect()
}
/// Shader constructors from the `shaders_list` assignment, in order.
pub fn shaders() -> Vec<Expr> {
    for s in pipeline() { if let Step::Assign("shaders_list", Expr::List(items)) = s { return items; } }
    Vec::new()
}
pub fn shader_names() -> Vec<&'static str> { shaders().iter().filter_map(|e| e.head()).collect() }
/// Sanity invariants every style module satisfies: a selection happens,
/// chaining precedes creation, and creation is the final operator call.
pub fn validate() -> Result<(), &'static str> {
    let ops = operator_sequence();
    if !ops.contains(&"select") { return Err("no select"); }
    if ops.last() != Some(&"create") { return Err("create is not last"); }
    if shaders().is_empty() { return Err("empty shaders_list"); }
    Ok(())
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn pipeline_shape() { assert!(validate().is_ok()); assert!(!shader_names().is_empty());
        assert_eq!(operator_sequence().last(), Some(&"create")); } }
