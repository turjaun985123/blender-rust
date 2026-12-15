//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_socket_value_iter.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Recursive visiting/editing of values nested in socket values
//! (fields, lists, geometry attributes).
//! Omissions: GeometrySet/attribute traversal internals; the recursive
//! visit protocol over a generic value tree is ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_socket_value_iter.hh";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Debug, PartialEq)]
pub enum ValueNode {
    Leaf(String),
    List(Vec<ValueNode>),
    Field { name: String, children: Vec<ValueNode> },
    Geometry { attributes: Vec<(String, ValueNode)> },
}
#[derive(Clone, Copy, Debug, Default)]
pub struct VisitParams {
    pub visit_fields: bool,
    pub visit_lists: bool,
    pub visit_geometry_attributes: bool,
}
impl VisitParams {
    pub fn all() -> Self { Self { visit_fields: true, visit_lists: true, visit_geometry_attributes: true } }
}
fn children<'a>(v: &'a ValueNode, p: &VisitParams) -> Vec<&'a ValueNode> {
    match v {
        ValueNode::Leaf(_) => vec![],
        ValueNode::List(items) if p.visit_lists => items.iter().collect(),
        ValueNode::Field { children, .. } if p.visit_fields => children.iter().collect(),
        ValueNode::Geometry { attributes } if p.visit_geometry_attributes =>
            attributes.iter().map(|(_, v)| v).collect(),
        _ => vec![],
    }
}
/// `check_recursive`: true if `pred` holds for any visited node.
pub fn check_recursive(v: &ValueNode, p: &VisitParams, pred: &dyn Fn(&ValueNode) -> bool) -> bool {
    pred(v) || children(v, p).into_iter().any(|c| check_recursive(c, p, pred))
}
/// `needs_edit` + `edit_recursive`: rebuild, applying `edit` to leaves
/// for which `needs` is true. Returns whether anything changed.
pub fn edit_recursive(v: &mut ValueNode, p: &VisitParams,
                      needs: &dyn Fn(&ValueNode) -> bool,
                      edit: &mut dyn FnMut(&mut ValueNode)) -> bool {
    let mut changed = false;
    if needs(v) { edit(v); changed = true; }
    match v {
        ValueNode::List(items) if p.visit_lists =>
            for it in items { changed |= edit_recursive(it, p, needs, edit); },
        ValueNode::Field { children, .. } if p.visit_fields =>
            for it in children { changed |= edit_recursive(it, p, needs, edit); },
        ValueNode::Geometry { attributes } if p.visit_geometry_attributes =>
            for (_, it) in attributes { changed |= edit_recursive(it, p, needs, edit); },
        _ => {}
    }
    changed
}
/// `continue_check`: like check but stops descending when pred matches.
pub fn continue_check(v: &ValueNode, p: &VisitParams, pred: &dyn Fn(&ValueNode) -> bool) -> bool {
    check_recursive(v, p, pred)
}
#[cfg(test)]
mod tests { use super::*; #[test] fn visits_nested() {
    let v = ValueNode::List(vec![ValueNode::Leaf("a".into())]);
    assert!(check_recursive(&v, &VisitParams::all(), &|n| matches!(n, ValueNode::Leaf(s) if s == "a")));
} }
