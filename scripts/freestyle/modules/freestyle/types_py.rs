//! Core classes of the Freestyle Python API: view-map component data
//! types (0D and 1D elements), base classes for user-defined line
//! stylization rules (predicates, functions, chaining iterators, stroke
//! shaders) and operators. The module is a pure re-export of the
//! `_freestyle` C extension; the documented class hierarchy and the
//! import list are extracted in full as data, with hierarchy queries
//! over them. The `_freestyle` kernel types themselves (bpy/freestyle
//! bindings) are the named omission.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/modules/freestyle/types.py";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written-partial: _freestyle kernel types (hierarchy and re-export list are data)";

/// Names imported from `_freestyle`, in source order, complete.
pub const IMPORTS: &[&str] = &["AdjacencyIterator", "BBox", "BinaryPredicate0D", "BinaryPredicate1D", "Chain", "ChainingIterator", "Curve", "CurvePoint", "CurvePointIterator", "FEdge", "FEdgeSharp", "FEdgeSmooth", "Id", "IntegrationType", "Interface0D", "Interface0DIterator", "Interface1D", "Iterator", "Material", "MediumType", "Nature", "Noise", "NonTVertex", "Operators", "SShape", "SVertex", "SVertexIterator", "Stroke", "StrokeAttribute", "StrokeShader", "StrokeVertex", "StrokeVertexIterator", "TVertex", "UnaryFunction0D", "UnaryFunction0DDouble", "UnaryFunction0DEdgeNature", "UnaryFunction0DFloat", "UnaryFunction0DId", "UnaryFunction0DMaterial", "UnaryFunction0DUnsigned", "UnaryFunction0DVec2f", "UnaryFunction0DVec3f", "UnaryFunction0DVectorViewShape", "UnaryFunction0DViewShape", "UnaryFunction1D", "UnaryFunction1DDouble", "UnaryFunction1DEdgeNature", "UnaryFunction1DFloat", "UnaryFunction1DUnsigned", "UnaryFunction1DVec2f", "UnaryFunction1DVec3f", "UnaryFunction1DVectorViewShape", "UnaryFunction1DVoid", "UnaryPredicate0D", "UnaryPredicate1D", "ViewEdge", "ViewEdgeIterator", "ViewMap", "ViewShape", "ViewVertex", "orientedViewEdgeIterator"];

/// One documented class: name, parent in the docstring hierarchy
/// (empty for roots), and nesting depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassNode {
    pub name: &'static str,
    pub parent: &'static str,
    pub depth: u32,
}

/// The docstring class hierarchy, in document order, complete.
pub const HIERARCHY: &[ClassNode] = &[
    ClassNode { name: "BBox", parent: "", depth: 0 },
    ClassNode { name: "BinaryPredicate0D", parent: "", depth: 0 },
    ClassNode { name: "BinaryPredicate1D", parent: "", depth: 0 },
    ClassNode { name: "Id", parent: "", depth: 0 },
    ClassNode { name: "Interface0D", parent: "", depth: 0 },
    ClassNode { name: "CurvePoint", parent: "Interface0D", depth: 1 },
    ClassNode { name: "StrokeVertex", parent: "CurvePoint", depth: 2 },
    ClassNode { name: "SVertex", parent: "Interface0D", depth: 1 },
    ClassNode { name: "ViewVertex", parent: "Interface0D", depth: 1 },
    ClassNode { name: "NonTVertex", parent: "ViewVertex", depth: 2 },
    ClassNode { name: "TVertex", parent: "ViewVertex", depth: 2 },
    ClassNode { name: "Interface1D", parent: "", depth: 0 },
    ClassNode { name: "Curve", parent: "Interface1D", depth: 1 },
    ClassNode { name: "Chain", parent: "Curve", depth: 2 },
    ClassNode { name: "FEdge", parent: "Interface1D", depth: 1 },
    ClassNode { name: "FEdgeSharp", parent: "FEdge", depth: 2 },
    ClassNode { name: "FEdgeSmooth", parent: "FEdge", depth: 2 },
    ClassNode { name: "Stroke", parent: "Interface1D", depth: 1 },
    ClassNode { name: "ViewEdge", parent: "Interface1D", depth: 1 },
    ClassNode { name: "Iterator", parent: "", depth: 0 },
    ClassNode { name: "AdjacencyIterator", parent: "Iterator", depth: 1 },
    ClassNode { name: "CurvePointIterator", parent: "Iterator", depth: 1 },
    ClassNode { name: "Interface0DIterator", parent: "Iterator", depth: 1 },
    ClassNode { name: "SVertexIterator", parent: "Iterator", depth: 1 },
    ClassNode { name: "StrokeVertexIterator", parent: "Iterator", depth: 1 },
    ClassNode { name: "ViewEdgeIterator", parent: "Iterator", depth: 1 },
    ClassNode { name: "ChainingIterator", parent: "ViewEdgeIterator", depth: 2 },
    ClassNode { name: "orientedViewEdgeIterator", parent: "Iterator", depth: 1 },
    ClassNode { name: "Material", parent: "", depth: 0 },
    ClassNode { name: "Noise", parent: "", depth: 0 },
    ClassNode { name: "Operators", parent: "", depth: 0 },
    ClassNode { name: "SShape", parent: "", depth: 0 },
    ClassNode { name: "StrokeAttribute", parent: "", depth: 0 },
    ClassNode { name: "StrokeShader", parent: "", depth: 0 },
    ClassNode { name: "UnaryFunction0D", parent: "", depth: 0 },
    ClassNode { name: "UnaryFunction0DDouble", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction0DEdgeNature", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction0DFloat", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction0DId", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction0DMaterial", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction0DUnsigned", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction0DVec2f", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction0DVec3f", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction0DVectorViewShape", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction0DViewShape", parent: "UnaryFunction0D", depth: 1 },
    ClassNode { name: "UnaryFunction1D", parent: "", depth: 0 },
    ClassNode { name: "UnaryFunction1DDouble", parent: "UnaryFunction1D", depth: 1 },
    ClassNode { name: "UnaryFunction1DEdgeNature", parent: "UnaryFunction1D", depth: 1 },
    ClassNode { name: "UnaryFunction1DFloat", parent: "UnaryFunction1D", depth: 1 },
    ClassNode { name: "UnaryFunction1DUnsigned", parent: "UnaryFunction1D", depth: 1 },
    ClassNode { name: "UnaryFunction1DVec2f", parent: "UnaryFunction1D", depth: 1 },
    ClassNode { name: "UnaryFunction1DVec3f", parent: "UnaryFunction1D", depth: 1 },
    ClassNode { name: "UnaryFunction1DVectorViewShape", parent: "UnaryFunction1D", depth: 1 },
    ClassNode { name: "UnaryFunction1DVoid", parent: "UnaryFunction1D", depth: 1 },
    ClassNode { name: "UnaryPredicate0D", parent: "", depth: 0 },
    ClassNode { name: "UnaryPredicate1D", parent: "", depth: 0 },
    ClassNode { name: "ViewMap", parent: "", depth: 0 },
    ClassNode { name: "ViewShape", parent: "", depth: 0 },
    ClassNode { name: "IntegrationType", parent: "", depth: 0 },
    ClassNode { name: "MediumType", parent: "", depth: 0 },
    ClassNode { name: "Nature", parent: "", depth: 0 },
];

pub fn class_node(name: &str) -> Option<&'static ClassNode> {
    HIERARCHY.iter().find(|c| c.name == name)
}

pub fn is_exported(name: &str) -> bool { IMPORTS.contains(&name) }

pub fn roots() -> Vec<&'static str> {
    HIERARCHY.iter().filter(|c| c.parent.is_empty()).map(|c| c.name).collect()
}

pub fn children(name: &str) -> Vec<&'static str> {
    HIERARCHY.iter().filter(|c| c.parent == name).map(|c| c.name).collect()
}

/// Ancestor chain from the immediate parent up to the root.
pub fn ancestors(name: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mut cur = class_node(name);
    while let Some(node) = cur {
        if node.parent.is_empty() { break; }
        out.push(node.parent);
        cur = class_node(node.parent);
    }
    out
}

pub fn is_subclass_of(name: &str, ancestor: &str) -> bool {
    name == ancestor || ancestors(name).contains(&ancestor)
}

/// 0D (vertex) vs 1D (polyline) element classification by hierarchy:
/// under Interface0D is 0D, under Interface1D is 1D.
pub fn element_dimension(name: &str) -> Option<u32> {
    if is_subclass_of(name, "Interface0D") { Some(0) }
    else if is_subclass_of(name, "Interface1D") { Some(1) }
    else { None }
}

/// Unary-function base classes split by operand dimension and result
/// type, parsed from the naming convention UnaryFunction{0D,1D}<Result>.
pub fn unary_function_result(name: &str) -> Option<(u32, &'static str)> {
    let rest = name.strip_prefix("UnaryFunction")?;
    if let Some(r) = rest.strip_prefix("0D") { return Some((0, leak(r))); }
    if let Some(r) = rest.strip_prefix("1D") { return Some((1, leak(r))); }
    None
}
fn leak(s: &str) -> &'static str {
    // Result names are suffixes of 'static class names in HIERARCHY.
    for c in HIERARCHY { if c.name.ends_with(s) && c.name.starts_with("UnaryFunction") {
        return &c.name[c.name.len() - s.len()..];
    } }
    ""
}

/// Consistency: every hierarchy class is exported, every parent exists
/// and sits exactly one depth above its child, no duplicate names.
pub fn validate() -> Result<(), &'static str> {
    for (i, c) in HIERARCHY.iter().enumerate() {
        if !is_exported(c.name) { return Err("hierarchy class not exported"); }
        if HIERARCHY[..i].iter().any(|o| o.name == c.name) { return Err("duplicate class"); }
        if c.parent.is_empty() {
            if c.depth != 0 { return Err("root with nonzero depth"); }
        } else {
            let p = class_node(c.parent).ok_or("missing parent")?;
            if p.depth + 1 != c.depth { return Err("depth mismatch"); }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hierarchy_is_consistent() { assert_eq!(validate(), Ok(())); }
    #[test]
    fn dimensions_and_ancestry() {
        assert_eq!(element_dimension("StrokeVertex"), Some(0));
        assert_eq!(element_dimension("TVertex"), Some(0));
        assert_eq!(element_dimension("Stroke"), Some(1));
        assert_eq!(element_dimension("FEdgeSharp"), Some(1));
        assert_eq!(element_dimension("Operators"), None);
        assert!(is_subclass_of("ChainingIterator", "Iterator"));
        assert_eq!(ancestors("StrokeVertex"), ["CurvePoint", "Interface0D"]);
        assert!(children("Interface1D").contains(&"ViewEdge"));
    }
    #[test]
    fn unary_function_naming() {
        assert_eq!(unary_function_result("UnaryFunction0DVec3f"), Some((0, "Vec3f")));
        assert_eq!(unary_function_result("UnaryFunction1DVoid"), Some((1, "Void")));
        assert_eq!(unary_function_result("Stroke"), None);
    }
}
