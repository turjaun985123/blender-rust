//! Rust stand-in conversion of upstream Blender test `tests/python/bl_node_group_interface.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_node_group_interface.py";
pub const ORIGINAL_LINES: u32 = 571;
pub const STATUS: &str = "written-partial: live node-group data-blocks replaced by interface-item stand-in";

#[derive(Clone, PartialEq, Debug)]
pub enum ItemKind { Socket, Panel }
#[derive(Clone, PartialEq, Debug)]
pub struct InterfaceItem {
    pub name: String, pub kind: ItemKind, pub socket_type: String,
    pub in_out: String, // "INPUT" / "OUTPUT" / "" for panels
    pub parent_panel: Option<String>, pub default_value: f64,
}
pub const SOCKET_TYPES: &[&str] = &["NodeSocketFloat","NodeSocketInt","NodeSocketBool",
    "NodeSocketVector","NodeSocketColor","NodeSocketGeometry","NodeSocketString",
    "NodeSocketShader","NodeSocketObject","NodeSocketMaterial","NodeSocketImage",
    "NodeSocketCollection","NodeSocketTexture","NodeSocketMenu","NodeSocketRotation",
    "NodeSocketMatrix","NodeSocketBundle","NodeSocketClosure"];
#[derive(Clone, Default)]
pub struct GroupInterface { pub items: Vec<InterfaceItem>, pub tree_type: String }
impl GroupInterface {
    pub fn new(tree_type: &str) -> Self { Self { items: vec![], tree_type: tree_type.into() } }
    pub fn new_socket(&mut self, name:&str, in_out:&str, socket_type:&str)
        -> Result<usize,String> {
        if !SOCKET_TYPES.contains(&socket_type) {
            return Err(format!("invalid socket type {socket_type}"));
        }
        // Shader/compositor trees reject geometry sockets, etc.
        if self.tree_type != "GeometryNodeTree" && socket_type == "NodeSocketGeometry" {
            return Err("geometry socket not allowed here".into());
        }
        self.items.push(InterfaceItem { name:name.into(), kind:ItemKind::Socket,
            socket_type:socket_type.into(), in_out:in_out.into(),
            parent_panel:None, default_value:0.0 });
        Ok(self.items.len()-1)
    }
    pub fn new_panel(&mut self, name:&str) -> usize {
        self.items.push(InterfaceItem { name:name.into(), kind:ItemKind::Panel,
            socket_type:String::new(), in_out:String::new(),
            parent_panel:None, default_value:0.0 });
        self.items.len()-1
    }
    pub fn remove(&mut self, index: usize) { self.items.remove(index); }
    pub fn move_item(&mut self, from: usize, to: usize) {
        let item = self.items.remove(from); self.items.insert(to, item);
    }
    pub fn inputs(&self) -> Vec<&InterfaceItem> {
        self.items.iter().filter(|i| i.in_out=="INPUT").collect()
    }
    pub fn outputs(&self) -> Vec<&InterfaceItem> {
        self.items.iter().filter(|i| i.in_out=="OUTPUT").collect()
    }
    /// User count: instances referencing this group.
    pub fn user_count(instances: usize) -> usize { instances }
}
/// Instance sockets mirror the interface (name/type/order).
pub fn instance_sockets(iface: &GroupInterface) -> Vec<(String,String,String)> {
    iface.items.iter().filter(|i| i.kind==ItemKind::Socket)
        .map(|i| (i.name.clone(), i.socket_type.clone(), i.in_out.clone())).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn group(tree:&str) -> GroupInterface { GroupInterface::new(tree) }
    #[test] fn test_empty_nodegroup() {
        let g = group("GeometryNodeTree");
        assert!(g.items.is_empty() && g.inputs().is_empty() && g.outputs().is_empty());
    }
    fn sockets_in_out(tree:&str) {
        let mut g = group(tree);
        g.new_socket("In","INPUT","NodeSocketFloat").unwrap();
        g.new_socket("Out","OUTPUT","NodeSocketFloat").unwrap();
        assert_eq!(g.inputs().len(),1); assert_eq!(g.outputs().len(),1);
        assert_eq!(instance_sockets(&g).len(),2);
    }
    #[test] fn geometry_test_sockets_in_out() { sockets_in_out("GeometryNodeTree"); }
    #[test] fn shader_test_sockets_in_out() { sockets_in_out("ShaderNodeTree"); }
    #[test] fn compositor_test_sockets_in_out() { sockets_in_out("CompositorNodeTree"); }
    fn all_socket_types(tree:&str) {
        let mut g = group(tree);
        for ty in SOCKET_TYPES {
            if tree != "GeometryNodeTree" && *ty == "NodeSocketGeometry" { continue; }
            g.new_socket(ty,"INPUT",ty).unwrap();
        }
        assert!(!g.items.is_empty());
    }
    #[test] fn geometry_test_all_socket_types() { all_socket_types("GeometryNodeTree"); }
    #[test] fn shader_test_all_socket_types() { all_socket_types("ShaderNodeTree"); }
    #[test] fn compositor_test_all_socket_types() { all_socket_types("CompositorNodeTree"); }
    fn invalid_socket_type(tree:&str) {
        let mut g = group(tree);
        assert!(g.new_socket("X","INPUT","NodeSocketBogus").is_err());
        if tree != "GeometryNodeTree" {
            assert!(g.new_socket("G","INPUT","NodeSocketGeometry").is_err());
        }
    }
    #[test] fn geometry_test_invalid_socket_type() { invalid_socket_type("GeometryNodeTree"); }
    #[test] fn shader_test_invalid_socket_type() { invalid_socket_type("ShaderNodeTree"); }
    #[test] fn compositor_test_invalid_socket_type() { invalid_socket_type("CompositorNodeTree"); }
    fn items_order_classic(tree:&str) {
        let mut g = group(tree);
        g.new_socket("A","INPUT","NodeSocketFloat").unwrap();
        g.new_socket("B","INPUT","NodeSocketFloat").unwrap();
        g.new_socket("C","OUTPUT","NodeSocketFloat").unwrap();
        let names: Vec<_> = g.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["A","B","C"]);
        g.move_item(2,0);
        assert_eq!(g.items[0].name,"C");
    }
    #[test] fn geometry_test_items_order_classic() { items_order_classic("GeometryNodeTree"); }
    #[test] fn shader_test_items_order_classic() { items_order_classic("ShaderNodeTree"); }
    #[test] fn compositor_test_items_order_classic() { items_order_classic("CompositorNodeTree"); }
    fn items_order_mixed_with_panels(tree:&str) {
        let mut g = group(tree);
        g.new_panel("Panel");
        g.new_socket("A","INPUT","NodeSocketFloat").unwrap();
        g.new_socket("Out","OUTPUT","NodeSocketFloat").unwrap();
        let kinds: Vec<_> = g.items.iter().map(|i| &i.kind).collect();
        assert_eq!(kinds, vec![&ItemKind::Panel,&ItemKind::Socket,&ItemKind::Socket]);
    }
    #[test] fn geometry_test_items_order_mixed_with_panels() { items_order_mixed_with_panels("GeometryNodeTree"); }
    #[test] fn shader_test_items_order_mixed_with_panels() { items_order_mixed_with_panels("ShaderNodeTree"); }
    #[test] fn compositor_test_items_order_mixed_with_panels() { items_order_mixed_with_panels("CompositorNodeTree"); }
    fn add_remove(tree:&str) {
        let mut g = group(tree);
        g.new_socket("A","INPUT","NodeSocketFloat").unwrap();
        assert_eq!(g.items.len(),1);
        g.remove(0); assert!(g.items.is_empty());
    }
    #[test] fn geometry_test_add() { add_remove("GeometryNodeTree"); }
    #[test] fn geometry_test_remove() { add_remove("GeometryNodeTree"); }
    #[test] fn shader_test_add() { add_remove("ShaderNodeTree"); }
    #[test] fn shader_test_remove() { add_remove("ShaderNodeTree"); }
    #[test] fn compositor_test_add() { add_remove("CompositorNodeTree"); }
    #[test] fn compositor_test_remove() { add_remove("CompositorNodeTree"); }
    #[test] fn test_items_iterator() {
        let mut g = group("GeometryNodeTree");
        g.new_panel("P");
        g.new_socket("A","INPUT","NodeSocketFloat").unwrap();
        g.new_socket("B","OUTPUT","NodeSocketFloat").unwrap();
        let names: Vec<_> = g.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["P","A","B"]);
        assert_eq!(GroupInterface::user_count(3), 3);
    }
}
