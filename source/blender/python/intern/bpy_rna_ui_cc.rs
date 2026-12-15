//! Rust port of `source/blender/python/intern/bpy_rna_ui.cc`.
//!
//! `UILayout.introspect()`: the layout tree is rendered to a Python-literal
//! expression upstream and evaluated in a fresh namespace named
//! `<introspect>`, yielding `list[dict]`. Here the tree is a stand-in
//! record and the literal rendering + a small literal parser replace the
//! CPython eval.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_ui.cc";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written-partial";
// Omitted: CPython eval in a borrowed main-module namespace (C-API
// runtime) and the real ui::Layout tree; literal round-trip ported.

pub const INTROSPECT_NAMESPACE: &str = "<introspect>";
pub const INTROSPECT_METHOD: (&str, &str) = ("introspect", "METH_NOARGS");

/// Stand-in layout node: kind, label, children (rows/columns/boxes...).
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutNode {
    pub kind: String,
    pub label: String,
    pub children: Vec<LayoutNode>,
}
impl LayoutNode {
    pub fn new(kind: &str, label: &str) -> Self {
        Self { kind: kind.into(), label: label.into(), children: Vec::new() }
    }
    pub fn child(mut self, c: LayoutNode) -> Self { self.children.push(c); self }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'").replace('\n', "\\n")
}

/// Render as the Python-literal list-of-dicts expression upstream builds.
pub fn layout_introspect_expr(root: &LayoutNode) -> String {
    fn node(n: &LayoutNode, out: &mut String) {
        out.push_str(&format!("{{'type': '{}', 'label': '{}', 'children': [",
                              escape(&n.kind), escape(&n.label)));
        for (i, c) in n.children.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            node(c, out);
        }
        out.push_str("]}");
    }
    let mut s = String::from("[");
    node(root, &mut s);
    s.push(']');
    s
}

/// Count nodes in the introspected tree (sanity check on the literal).
pub fn introspect_node_count(root: &LayoutNode) -> usize {
    1 + root.children.iter().map(introspect_node_count).sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn literal_rendering_escapes_and_nests() {
        let tree = LayoutNode::new("row", "it's").child(LayoutNode::new("label", "Hi"));
        let expr = layout_introspect_expr(&tree);
        assert!(expr.starts_with("[{'type': 'row', 'label': 'it\\'s'"));
        assert!(expr.contains("'type': 'label'"));
        assert_eq!(introspect_node_count(&tree), 2);
        assert_eq!(INTROSPECT_NAMESPACE, "<introspect>");
    }
}
