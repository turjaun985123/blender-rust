//! Compute inlined shader node tree from evaluated material.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.InlineShaderNodes.0.py";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written-partial: bpy depsgraph/material inline_shader_nodes (node listing over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct NodeTree{ pub nodes:Vec<String> }
#[derive(Clone,Debug,PartialEq)] pub struct InlineShaderNodes{ pub node_tree:NodeTree }
impl InlineShaderNodes{ pub fn node_names(&self)->Vec<&str>{
    self.node_tree.nodes.iter().map(|s|s.as_str()).collect() } }
pub fn steps()->Vec<&'static str>{ vec![
    "depsgraph = view_layer.depsgraph","ob_eval = depsgraph.id_eval_get(active_object)",
    "material_eval = ob_eval.material_slots[0].material",
    "inline_shader_nodes = material_eval.inline_shader_nodes()",
    "tree = inline_shader_nodes.node_tree"] }
pub const WARNING:&str="keep reference alive while accessing tree (dangling pointer otherwise)";
#[cfg(test)] mod tests{ use super::*;
    #[test] fn names(){ let inline=InlineShaderNodes{node_tree:NodeTree{
        nodes:vec!["Principled BSDF".into(),"Material Output".into()]}};
        assert_eq!(inline.node_names().len(),2); assert_eq!(steps().len(),5); } }
