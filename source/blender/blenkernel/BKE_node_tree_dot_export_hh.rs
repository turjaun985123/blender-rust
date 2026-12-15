//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_tree_dot_export.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Options for exporting a node tree as Graphviz DOT text.
//! Omissions: actual DOT graph construction (dot_export types) not ported;
//! only the options/callback surface and a minimal DOT emitter are here.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_tree_dot_export.hh";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;

/// Callbacks customising labels/colours during DOT export.
pub struct BNodeTreeToDotOptions {
    pub socket_name: Option<Box<dyn Fn(i32, bool) -> String>>,
    pub socket_font_color: Option<Box<dyn Fn(i32, bool) -> String>>,
    pub add_edge_attributes: Option<Box<dyn Fn(i32, i32, &mut HashMap<String, String>)>>,
    pub rankdir: String,
}
impl Default for BNodeTreeToDotOptions {
    fn default() -> Self { Self { socket_name: None, socket_font_color: None, add_edge_attributes: None, rankdir: "LR".into() } }
}
impl BNodeTreeToDotOptions {
    pub fn socket_label(&self, socket: i32, is_output: bool) -> String {
        match &self.socket_name { Some(f) => f(socket, is_output), None => format!("socket{socket}") }
    }
    pub fn socket_color(&self, socket: i32, is_output: bool) -> String {
        match &self.socket_font_color { Some(f) => f(socket, is_output), None => "black".into() }
    }
}
/// Minimal DOT document for `(from_node, to_node)` edges.
pub fn node_tree_to_dot(name: &str, nodes: &[(i32, String)], edges: &[(i32, i32)], opts: &BNodeTreeToDotOptions) -> String {
    let mut s = format!("digraph {name} {{\n  rankdir={};\n", opts.rankdir);
    for (id, label) in nodes { s += &format!("  n{id} [label=\"{}\"];\n", label.replace('"', "\\\"")); }
    for (a, b) in edges {
        let mut attrs = HashMap::new();
        if let Some(f) = &opts.add_edge_attributes { f(*a, *b, &mut attrs); }
        if attrs.is_empty() { s += &format!("  n{a} -> n{b};\n"); }
        else {
            let joined: Vec<String> = attrs.iter().map(|(k, v)| format!("{k}=\"{v}\"")).collect();
            s += &format!("  n{a} -> n{b} [{}];\n", joined.join(", "));
        }
    }
    s + "}\n"
}
#[cfg(test)]
mod tests { use super::*; #[test] fn dot_emits() {
    let d = node_tree_to_dot("T", &[(1, "A".into())], &[(1, 1)], &BNodeTreeToDotOptions::default());
    assert!(d.contains("n1 -> n1"));
} }
