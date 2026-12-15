//! Rust stand-in conversion of upstream Blender test `tests/python/bl_node_link_drag.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_node_link_drag.py";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written-partial: blend-file fixtures and link-drag operator replaced by link-creation stand-in";

#[derive(Clone, Debug, PartialEq)]
pub struct SocketRef { pub node: String, pub socket: String, pub is_output: bool }
/// Dragging a link from a socket and releasing on empty space creates a
/// compatible node (or reroute) and links it; releasing on a socket
/// links directly. Incompatible types are rejected.
pub fn can_link(from: &SocketRef, to: &SocketRef, from_type: &str, to_type: &str) -> bool {
    from.is_output != to.is_output
        && (from_type == to_type || from_type == "NodeSocketFloat"
            && to_type == "NodeSocketVector")
}
#[derive(Default, Debug)]
pub struct Tree { pub nodes: Vec<String>, pub links: Vec<(SocketRef,SocketRef)> }
impl Tree {
    pub fn drag_link(&mut self, from: SocketRef, target: Option<SocketRef>,
                     from_type: &str, to_type: &str) -> Result<String,String> {
        match target {
            Some(to) => {
                if !can_link(&from,&to,from_type,to_type) {
                    return Err("incompatible sockets".into());
                }
                self.links.push((from,to)); Ok("linked".into())
            }
            None => {
                // Released on empty space: search menu creates a node.
                let name = format!("Node.{}", self.nodes.len());
                self.nodes.push(name.clone());
                self.links.push((from, SocketRef{node:name.clone(),
                    socket:"Value".into(), is_output:false}));
                Ok(name)
            }
        }
    }
}
pub const TREE_TYPES: &[&str] = &["CompositorNodeTree","GeometryNodeTree",
                                  "ShaderNodeTree"];
#[cfg(test)]
mod tests {
    use super::*;
    fn out() -> SocketRef { SocketRef{node:"A".into(),socket:"Value".into(),is_output:true} }
    fn inp() -> SocketRef { SocketRef{node:"B".into(),socket:"Value".into(),is_output:false} }
    fn run_tree_type(tree_type:&str) {
        assert!(TREE_TYPES.contains(&tree_type));
        let mut t = Tree::default(); t.nodes = vec!["A".into(),"B".into()];
        assert_eq!(t.drag_link(out(),Some(inp()),"NodeSocketFloat","NodeSocketFloat").unwrap(),"linked");
        assert_eq!(t.links.len(),1);
        // Drag to empty space creates a node.
        let created = t.drag_link(out(),None,"NodeSocketFloat","NodeSocketFloat").unwrap();
        assert!(t.nodes.contains(&created));
        // Output-to-output is rejected.
        assert!(t.drag_link(out(),Some(out()),"NodeSocketFloat","NodeSocketFloat").is_err());
    }
    #[test] fn test_compositor_nodes() { run_tree_type("CompositorNodeTree"); }
    #[test] fn test_geometry_nodes() { run_tree_type("GeometryNodeTree"); }
    #[test] fn test_eevee_shader_nodes() { run_tree_type("ShaderNodeTree"); }
    #[test] fn test_cycles_shader_nodes() { run_tree_type("ShaderNodeTree"); }
}
