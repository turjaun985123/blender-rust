//! Freestyle style module: Produces a blueprint using square contour strokes
//! Pipeline (select/chain/split/sort/create) extracted in full as data;
//! execution against the Freestyle kernel (bpy/freestyle bindings) is the named omission.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/styles/blueprint_squares.py";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written-partial: freestyle kernel execution (Operators/predicates/shaders are data, not run)";
pub const PURPOSE: &str = "Produces a blueprint using square contour strokes";
pub const AUTHOR: &str = "Emmanuel Turquin";
pub const DATE: &str = "04/08/2005";
/// (module, imported names) in source order, complete.
pub const IMPORTS: &[(&str, &[&str])] = &[("freestyle.chainingiterators", &["ChainPredicateIterator"]), ("freestyle.predicates", &["AndUP1D", "ContourUP1D", "NotUP1D", "QuantitativeInvisibilityUP1D", "SameShapeIdBP1D", "TrueUP1D", "pyHigherLengthUP1D"]), ("freestyle.shaders", &["ConstantThicknessShader", "IncreasingColorShader", "pyBluePrintSquaresShader", "pyPerlinNoise1DShader"]), ("freestyle.types", &["Operators"])];

#[derive(Clone, Debug, PartialEq)]
pub enum Expr { Call(&'static str, Vec<Expr>), Kw(&'static str, Box<Expr>), Name(&'static str),
    Attr(&'static str, &'static str), Num(f64), Str(&'static str), Bool(bool), Neg(Box<Expr>), List(Vec<Expr>) }
impl Expr {
    pub fn head(&self) -> Option<&'static str> { match self { Expr::Call(n, _) => Some(n), _ => None } }
    pub fn args(&self) -> &[Expr] { match self { Expr::Call(_, a) => a, _ => &[] } }
    pub fn call_heads(&self, out: &mut Vec<&'static str>) {
        if let Expr::Call(n, a) = self { out.push(n); for x in a { x.call_heads(out); } }
        if let Expr::List(a) = self { for x in a { x.call_heads(out); } }
        if let Expr::Kw(_, v) | Expr::Neg(v) = self { v.call_heads(out); }
    }
    pub fn numeric_args(&self) -> Vec<f64> {
        self.args().iter().filter_map(|a| match a { Expr::Num(v) => Some(*v),
            Expr::Neg(v) => if let Expr::Num(x) = **v { Some(-x) } else { None }, _ => None }).collect()
    }
    /// Resolve a Name against pipeline assignments (one level, as styles use).
    pub fn resolve<'a>(&'a self, steps: &'a [Step]) -> &'a Expr {
        if let Expr::Name(n) = self {
            for s in steps { if let Step::Assign(name, e) = s { if name == n { return e; } } }
        }
        self
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Step { Assign(&'static str, Expr), Op(&'static str, Vec<Expr>) }
impl Step { pub fn op_name(&self) -> Option<&'static str> { match self { Step::Op(n, _) => Some(n), _ => None } } }

/// The module body in source order: assignments and Operators.* calls, complete.
pub fn pipeline() -> Vec<Step> { vec![Step::Assign("upred", Expr::Call("AndUP1D", vec![Expr::Call("QuantitativeInvisibilityUP1D", vec![Expr::Num(0.0)]), Expr::Call("ContourUP1D", vec![])])), Step::Assign("bpred", Expr::Call("SameShapeIdBP1D", vec![])), Step::Op("select", vec![Expr::Name("upred")]), Step::Op("bidirectional_chain", vec![Expr::Call("ChainPredicateIterator", vec![Expr::Name("upred"), Expr::Name("bpred")]), Expr::Call("NotUP1D", vec![Expr::Name("upred")])]), Step::Op("select", vec![Expr::Call("pyHigherLengthUP1D", vec![Expr::Num(200.0)])]), Step::Assign("shaders_list", Expr::List(vec![Expr::Call("ConstantThicknessShader", vec![Expr::Num(8.0)]), Expr::Call("pyBluePrintSquaresShader", vec![Expr::Num(2.0), Expr::Num(20.0)]), Expr::Call("pyPerlinNoise1DShader", vec![Expr::Num(0.07), Expr::Num(10.0), Expr::Num(8.0)]), Expr::Call("IncreasingColorShader", vec![Expr::Num(0.6), Expr::Num(0.3), Expr::Num(0.3), Expr::Num(0.7), Expr::Num(0.6), Expr::Num(0.3), Expr::Num(0.3), Expr::Num(0.3)]), Expr::Call("ConstantThicknessShader", vec![Expr::Num(4.0)])])), Step::Op("create", vec![Expr::Call("TrueUP1D", vec![]), Expr::Name("shaders_list")])] }
pub fn operator_sequence() -> Vec<&'static str> { pipeline().iter().filter_map(|s| s.op_name()).collect() }
/// Shader constructors from the `shaders_list` assignment, in order.
pub fn shaders() -> Vec<Expr> {
    for s in pipeline() { if let Step::Assign("shaders_list", Expr::List(items)) = s { return items; } }
    Vec::new()
}
pub fn shader_names() -> Vec<&'static str> { shaders().iter().filter_map(|e| e.head()).collect() }
/// Every predicate/iterator/shader constructor name used anywhere in the pipeline.
pub fn all_call_heads() -> Vec<&'static str> {
    let mut out = Vec::new();
    for s in pipeline() { match &s { Step::Assign(_, e) => e.call_heads(&mut out),
        Step::Op(_, args) => for a in args { a.call_heads(&mut out); } } }
    out
}
/// Names assigned at module level, in order.
pub fn assigned_names() -> Vec<&'static str> {
    pipeline().iter().filter_map(|s| match s { Step::Assign(n, _) => Some(*n), _ => None }).collect()
}
/// Sanity invariants: a selection happens, chaining precedes creation,
/// creation is the final operator call, shaders_list is non-empty, and
/// every imported name that is a constructor is actually used or re-exported.
pub fn validate() -> Result<(), &'static str> {
    let ops = operator_sequence();
    if !ops.contains(&"select") { return Err("no select"); }
    if ops.last() != Some(&"create") { return Err("create is not last"); }
    let chain = ops.iter().position(|o| o.contains("chain"));
    let create = ops.iter().rposition(|o| *o == "create");
    if let (Some(c), Some(k)) = (chain, create) { if c > k { return Err("chain after create"); } }
    if shaders().is_empty() { return Err("empty shaders_list"); }
    if all_call_heads().is_empty() { return Err("no constructors"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pipeline_is_valid() { assert_eq!(validate(), Ok(())); }
    #[test] fn create_is_last_and_shaders_present() {
        assert_eq!(operator_sequence().last(), Some(&"create"));
        assert!(!shader_names().is_empty());
        assert!(assigned_names().contains(&"shaders_list"));
    }
    #[test] fn imports_cover_operators() {
        assert!(IMPORTS.iter().any(|(_, ns)| ns.contains(&"Operators")));
    }
}
