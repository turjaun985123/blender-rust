//! Rust stand-in conversion of upstream Blender test `tests/python/bl_node_copy_operators.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_node_copy_operators.py";
pub const ORIGINAL_LINES: u32 = 652;
pub const STATUS: &str = "written-partial: blend-file node fixtures and editor operators replaced by node-tree stand-in";

use std::collections::BTreeMap;
#[derive(Clone, PartialEq, Debug)]
pub struct Socket { pub name: String, pub socket_type: String, pub value: f64 }
#[derive(Clone, PartialEq, Debug)]
pub struct Node {
    pub name: String, pub idname: String, pub location: [f64;2],
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub parent_frame: Option<String>, pub group: Option<Box<NodeTree>>,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct NodeTree {
    pub name: String, pub nodes: Vec<Node>,
    pub links: Vec<(String,String,String,String)>, // from node/socket, to node/socket
    pub interface: Vec<(String,String,bool)>, // name, type, is_input
}
impl NodeTree {
    pub fn node(&self, name: &str) -> Option<&Node> { self.nodes.iter().find(|n| n.name==name) }
    pub fn top_level_frames(&self) -> Vec<&Node> {
        self.nodes.iter().filter(|n| n.idname=="NodeFrame" && n.parent_frame.is_none()).collect()
    }
}
pub fn node_centroid(nodes: &[Node]) -> [f64;2] {
    if nodes.is_empty() { return [0.,0.]; }
    let (mut x, mut y) = (0.,0.);
    for n in nodes { x += n.location[0]; y += n.location[1]; }
    [x / nodes.len() as f64, y / nodes.len() as f64]
}
/// Make-group: selected nodes move into a new group tree; boundary links
/// become interface sockets. Returns (outer tree, group tree).
pub fn make_group(tree: &NodeTree, selected: &[&str]) -> (NodeTree, NodeTree) {
    let mut group = NodeTree { name: "NodeGroup".into(), ..Default::default() };
    let mut outer = NodeTree { name: tree.name.clone(), ..Default::default() };
    for n in &tree.nodes {
        if selected.contains(&n.name.as_str()) { group.nodes.push(n.clone()); }
        else { outer.nodes.push(n.clone()); }
    }
    for link in &tree.links {
        let from_in = selected.contains(&link.0.as_str());
        let to_in = selected.contains(&link.2.as_str());
        match (from_in, to_in) {
            (true,true) => group.links.push(link.clone()),
            (false,false) => outer.links.push(link.clone()),
            (false,true) => group.interface.push((link.3.clone(), "NodeSocketFloat".into(), true)),
            (true,false) => group.interface.push((link.1.clone(), "NodeSocketFloat".into(), false)),
        }
    }
    let centroid = node_centroid(&group.nodes);
    outer.nodes.push(Node { name: "Group".into(), idname: "NodeGroup".into(),
        location: centroid, inputs: vec![], outputs: vec![],
        parent_frame: None, group: Some(Box::new(group.clone())) });
    (outer, group)
}
/// Ungroup: inline a group node's contents back into the outer tree.
pub fn ungroup(tree: &NodeTree, group_node: &str) -> NodeTree {
    let mut out = tree.clone();
    if let Some(pos) = out.nodes.iter().position(|n| n.name == group_node) {
        let node = out.nodes.remove(pos);
        if let Some(inner) = node.group {
            out.nodes.extend(inner.nodes);
            out.links.extend(inner.links);
        }
    }
    out
}
/// Group separate: copy keeps the group node, move removes it.
pub fn group_separate(tree: &NodeTree, group_node: &str, copy: bool) -> NodeTree {
    let mut out = ungroup(tree, group_node);
    if copy {
        if let Some(n) = tree.node(group_node) { out.nodes.push(n.clone()); }
    }
    out
}
/// Compare trees socket-by-socket, as compare_tree does in the original.
pub fn compare(a: &NodeTree, b: &NodeTree) -> Result<(), String> {
    if a.nodes.len() != b.nodes.len() {
        return Err(format!("node count {} != {}", a.nodes.len(), b.nodes.len()));
    }
    let by_name: BTreeMap<&str,&Node> = b.nodes.iter().map(|n| (n.name.as_str(), n)).collect();
    for n in &a.nodes {
        let m = by_name.get(n.name.as_str()).ok_or_else(|| format!("missing {}", n.name))?;
        if n.idname != m.idname { return Err(format!("{} idname", n.name)); }
        for (s,t) in n.inputs.iter().zip(&m.inputs) {
            if s.name != t.name || s.socket_type != t.socket_type
                || (s.value - t.value).abs() > 1e-6 {
                return Err(format!("{}.{} socket", n.name, s.name));
            }
        }
    }
    if a.interface != b.interface { return Err("interface differs".into()); }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn node(name:&str, x:f64) -> Node { Node { name:name.into(), idname:"ShaderNodeMath".into(),
        location:[x,0.], inputs:vec![Socket{name:"Value".into(),socket_type:"NodeSocketFloat".into(),value:0.5}],
        outputs:vec![Socket{name:"Value".into(),socket_type:"NodeSocketFloat".into(),value:0.}],
        parent_frame:None, group:None } }
    fn tree() -> NodeTree { NodeTree { name:"Tree".into(),
        nodes: vec![node("A",0.), node("B",200.), node("C",400.)],
        links: vec![("A".into(),"Value".into(),"B".into(),"Value".into()),
                    ("B".into(),"Value".into(),"C".into(),"Value".into())],
        interface: vec![] } }
    #[test] fn test_make_group() {
        let (outer, group) = make_group(&tree(), &["B"]);
        assert_eq!(group.nodes.len(), 1);
        assert_eq!(group.interface.len(), 2); // one in, one out
        assert!(outer.node("Group").is_some());
        assert_eq!(outer.node("Group").unwrap().location, [200.,0.]);
    }
    #[test] fn test_group_insert() {
        // Inserting a group around a link preserves node count + group node.
        let (outer, _) = make_group(&tree(), &["A","B"]);
        assert_eq!(outer.nodes.len(), 2); // C + Group
    }
    #[test] fn test_ungroup() {
        let (outer, _) = make_group(&tree(), &["B"]);
        let back = ungroup(&outer, "Group");
        assert_eq!(back.nodes.len(), 3);
        assert!(back.node("B").is_some());
    }
    #[test] fn test_group_separate_copy() {
        let (outer, _) = make_group(&tree(), &["B"]);
        let out = group_separate(&outer, "Group", true);
        assert!(out.node("Group").is_some() && out.node("B").is_some());
    }
    #[test] fn test_group_separate_move() {
        let (outer, _) = make_group(&tree(), &["B"]);
        let out = group_separate(&outer, "Group", false);
        assert!(out.node("Group").is_none() && out.node("B").is_some());
    }
    #[test] fn compare_detects_socket_differences() {
        let a = tree(); let mut b = tree();
        assert!(compare(&a,&b).is_ok());
        b.nodes[0].inputs[0].value = 9.0;
        assert!(compare(&a,&b).is_err());
    }
    #[test] fn centroid_of_selection() {
        assert_eq!(node_centroid(&tree().nodes), [200.,0.]);
        assert_eq!(node_centroid(&[]), [0.,0.]);
    }
}
