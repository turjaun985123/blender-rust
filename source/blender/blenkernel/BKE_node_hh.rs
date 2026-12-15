//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA bNodeTree/bNode/bNodeSocket storage, RNA extensions, declaration/inference and exec callbacks; type registries, socket/link graph and naming modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1487;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
use std::collections::HashMap;
pub const MAX_SOCKET: i32=512;
pub const NODE_CLASS_INPUT:i32=0; pub const NODE_CLASS_OUTPUT:i32=1;
pub const NODE_CLASS_OP_COLOR:i32=3; pub const NODE_CLASS_OP_VECTOR:i32=4;
pub const NODE_CLASS_OP_FILTER:i32=5; pub const NODE_CLASS_GROUP:i32=6;
pub const NODE_CLASS_CONVERTER:i32=8; pub const NODE_CLASS_MATTE:i32=9;
pub const NODE_CLASS_DISTORT:i32=10; pub const NODE_CLASS_PATTERN:i32=12;
pub const NODE_CLASS_TEXTURE:i32=13; pub const NODE_CLASS_SCRIPT:i32=32;
pub const NODE_CLASS_INTERFACE:i32=33; pub const NODE_CLASS_SHADER:i32=40;
pub const NODE_CLASS_GEOMETRY:i32=41; pub const NODE_CLASS_ATTRIBUTE:i32=42;
pub const NODE_CLASS_LAYOUT:i32=100;
pub const NODE_UNDEFINED:i32=-2; pub const NODE_CUSTOM:i32=-1;
pub const NODE_GROUP:i32=2; pub const NODE_FRAME:i32=5; pub const NODE_REROUTE:i32=6;
pub const NODE_GROUP_INPUT:i32=7; pub const NODE_GROUP_OUTPUT:i32=8;
pub const NODE_CUSTOM_GROUP:i32=9;
pub const NODE_LEGACY_TYPE_GENERATION_START:i32=5000;
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum NodeColorTag { None, Attribute, Color, Converter, Distort, Filter,
    Geometry, Input, Matte, Output, Script, Shader, Texture, Vector, Pattern,
    Interface, Group }
pub struct NodeWidth;
impl NodeWidth { pub const DEFAULT:f32=140.0; pub const DEFAULT_MAX:f32=700.0;
    pub const DEFAULT_MIN:f32=100.0; pub const GROUP_MIN:f32=60.0; }
#[derive(Clone,Debug,PartialEq)]
pub struct NodeSocketTemplate { pub type_:i32, pub name:String, pub val:[f32;4],
    pub min:f32, pub max:f32, pub subtype:i32, pub identifier:String }
#[derive(Clone,Debug,PartialEq)]
pub struct NodeSocketType { pub idname:String, pub label:String, pub subtype_label:String,
    pub subtype:i32, pub use_link_limits_of_type:bool,
    pub input_link_limit:i32, pub output_link_limit:i32 }
#[derive(Clone,Debug,PartialEq)]
pub struct NodeType { pub idname:String, pub type_legacy:i32, pub ui_name:String,
    pub ui_description:String, pub ui_icon:i32, pub default_width:f32,
    pub min_width:f32, pub max_width:f32, pub nclass:i16,
    pub inputs:Vec<NodeSocketTemplate>, pub outputs:Vec<NodeSocketTemplate>,
    pub color_tag:NodeColorTag }
impl NodeType { pub fn is_type(&self,idname:&str)->bool{ self.idname==idname } }
#[derive(Clone,Debug,PartialEq)]
pub struct NodeTreeType { pub type_:i32, pub idname:String, pub group_idname:String,
    pub ui_name:String, pub ui_description:String, pub ui_icon:i32,
    pub no_group_interface:bool }
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct NodeZoneType { pub input_idname:String, pub output_idname:String,
    pub input_type:i32, pub output_type:i32, pub theme_id:i32 }
impl NodeZoneType {
    pub fn get_corresponding_output_id(&self,input_idname:&str)->Option<&str>{
        if self.input_idname==input_idname{ Some(&self.output_idname) } else { None } }
    pub fn get_corresponding_input_id(&self,output_idname:&str)->Option<&str>{
        if self.output_idname==output_idname{ Some(&self.input_idname) } else { None } }
}
/// Registries for node/socket/tree/zone types (`node_register_*`).
#[derive(Clone,Debug,Default)]
pub struct NodeRegistry { pub node_types:HashMap<String,NodeType>,
    pub socket_types:HashMap<String,NodeSocketType>,
    pub tree_types:HashMap<String,NodeTreeType>,
    pub aliases:HashMap<String,String>, pub zone_types:Vec<NodeZoneType> }
impl NodeRegistry {
    pub fn register_type(&mut self,t:NodeType){ self.node_types.insert(t.idname.clone(),t); }
    pub fn unregister_type(&mut self,idname:&str)->bool{ self.node_types.remove(idname).is_some() }
    pub fn type_find(&self,idname:&str)->Option<&NodeType>{
        self.node_types.get(idname).or_else(||
            self.aliases.get(idname).and_then(|a|self.node_types.get(a))) }
    pub fn register_alias(&mut self,idname:&str,alias:&str){
        self.aliases.insert(alias.to_string(),idname.to_string()); }
    pub fn type_find_alias(&self,alias:&str)->Option<&str>{
        self.aliases.get(alias).map(|s|s.as_str()) }
    pub fn types_get(&self)->Vec<&NodeType>{ self.node_types.values().collect() }
    pub fn register_socket_type(&mut self,t:NodeSocketType){
        self.socket_types.insert(t.idname.clone(),t); }
    pub fn unregister_socket_type(&mut self,idname:&str)->bool{
        self.socket_types.remove(idname).is_some() }
    pub fn socket_type_find(&self,idname:&str)->Option<&NodeSocketType>{
        self.socket_types.get(idname) }
    pub fn socket_types_get(&self)->Vec<&NodeSocketType>{ self.socket_types.values().collect() }
    pub fn tree_type_add(&mut self,t:NodeTreeType){ self.tree_types.insert(t.idname.clone(),t); }
    pub fn tree_type_find(&self,idname:&str)->Option<&NodeTreeType>{ self.tree_types.get(idname) }
    pub fn tree_type_find_builtin(&self,tree_type:i32)->Option<&NodeTreeType>{
        self.tree_types.values().find(|t|t.type_==tree_type) }
    pub fn register_zone_type(&mut self,t:NodeZoneType){ self.zone_types.push(t); }
    pub fn all_zone_input_node_types(&self)->Vec<&str>{
        self.zone_types.iter().map(|z|z.input_idname.as_str()).collect() }
    pub fn all_zone_output_node_types(&self)->Vec<&str>{
        self.zone_types.iter().map(|z|z.output_idname.as_str()).collect() }
}
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct NodeId(pub u64);
#[derive(Clone,Debug,PartialEq)]
pub struct NodeSocket { pub identifier:String, pub name:String, pub type_idname:String,
    pub is_output:bool, pub link_limit:i32 }
#[derive(Clone,Debug,PartialEq)]
pub struct Node { pub id:NodeId, pub name:String, pub label:String, pub type_idname:String,
    pub inputs:Vec<NodeSocket>, pub outputs:Vec<NodeSocket>,
    pub parent:Option<NodeId>, pub selected:bool, pub active:bool,
    pub location:[f32;2], pub width:f32 }
impl Node {
    pub fn label_or_name(&self)->&str{ if self.label.is_empty(){ &self.name } else { &self.label } }
    pub fn socket(&self,identifier:&str)->Option<&NodeSocket>{
        self.inputs.iter().chain(&self.outputs).find(|s|s.identifier==identifier) }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct NodeLink { pub from_node:NodeId, pub from_socket:String,
    pub to_node:NodeId, pub to_socket:String, pub muted:bool }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct NodeTree { pub name:String, pub idname:String,
    pub nodes:Vec<Node>, pub links:Vec<NodeLink> }
impl NodeTree {
    pub fn node(&self,id:NodeId)->Option<&Node>{ self.nodes.iter().find(|n|n.id==id) }
    pub fn unique_name(&self,desired:&str)->String{
        if !self.nodes.iter().any(|n|n.name==desired){ return desired.to_string(); }
        for n in 1..1000{ let c=format!("{desired}.{n:03}");
            if !self.nodes.iter().any(|x|x.name==c){ return c; } }
        desired.to_string() }
    pub fn unique_id(&self)->NodeId{
        NodeId(self.nodes.iter().map(|n|n.id.0).max().unwrap_or(0)+1) }
    pub fn add_node(&mut self,mut node:Node)->NodeId{
        node.id=self.unique_id(); node.name=self.unique_name(&node.name.clone());
        let id=node.id; self.nodes.push(node); id }
    pub fn remove_node(&mut self,id:NodeId)->bool{ let n=self.nodes.len();
        self.nodes.retain(|x|x.id!=id);
        self.links.retain(|l|l.from_node!=id&&l.to_node!=id);
        self.nodes.len()!=n }
    pub fn add_link(&mut self,link:NodeLink)->bool{
        // Respect the destination socket link limit when set.
        let limit=self.node(link.to_node)
            .and_then(|n|n.socket(&link.to_socket)).map(|s|s.link_limit).unwrap_or(0);
        if limit>0 && self.count_socket_links(link.to_node,&link.to_socket)>=limit as usize{
            return false; }
        self.links.push(link); true }
    pub fn remove_link(&mut self,index:usize)->bool{
        if index>=self.links.len(){ return false; } self.links.remove(index); true }
    pub fn remove_socket_links(&mut self,node:NodeId,socket:&str)->usize{
        let n=self.links.len();
        self.links.retain(|l|!(l.from_node==node&&l.from_socket==socket)
            &&!(l.to_node==node&&l.to_socket==socket));
        n-self.links.len() }
    pub fn count_socket_links(&self,node:NodeId,socket:&str)->usize{
        self.links.iter().filter(|l|(l.from_node==node&&l.from_socket==socket)
            ||(l.to_node==node&&l.to_socket==socket)).count() }
    pub fn is_parent_and_child(&self,parent:NodeId,child:NodeId)->bool{
        self.node(child).is_some_and(|n|n.parent==Some(parent)) }
    pub fn attach_node(&mut self,node:NodeId,parent:NodeId)->bool{
        if let Some(n)=self.nodes.iter_mut().find(|n|n.id==node){
            n.parent=Some(parent); true } else { false } }
    pub fn detach_node(&mut self,node:NodeId)->bool{
        if let Some(n)=self.nodes.iter_mut().find(|n|n.id==node){
            n.parent=None; true } else { false } }
    pub fn set_active(&mut self,id:NodeId){ for n in &mut self.nodes{ n.active=n.id==id; } }
    pub fn clear_active(&mut self){ for n in &mut self.nodes{ n.active=false; } }
    pub fn set_selected(&mut self,id:NodeId,selected:bool){
        if let Some(n)=self.nodes.iter_mut().find(|n|n.id==id){ n.selected=selected; } }
    pub fn is_connected_to_output(&self,id:NodeId,output_type:&str)->bool{
        // Reachability through links to a node of the output type.
        let mut seen=std::collections::HashSet::new(); let mut stack=vec![id];
        while let Some(cur)=stack.pop(){ if !seen.insert(cur){ continue; }
            if self.node(cur).is_some_and(|n|n.type_idname==output_type){ return true; }
            for l in &self.links{ if l.from_node==cur{ stack.push(l.to_node); } } }
        false }
    pub fn set_output(&mut self,output_type:&str){
        let id=self.nodes.iter().find(|n|n.type_idname==output_type).map(|n|n.id);
        if let Some(id)=id{ self.set_active(id); } }
}
pub fn socket_link_limit(socket:&NodeSocket)->i32{ socket.link_limit }
pub fn link_is_hidden(link:&NodeLink)->bool{ link.muted }
#[cfg(test)] mod tests { use super::*;
    fn node(name:&str,type_idname:&str)->Node{ Node{ id:NodeId(0),name:name.into(),
        label:String::new(),type_idname:type_idname.into(),inputs:vec![],outputs:vec![],
        parent:None,selected:false,active:false,location:[0.0;2],width:NodeWidth::DEFAULT } }
    #[test] fn tree_graph(){ let mut t=NodeTree::default();
        let a=t.add_node(node("Value","ShaderNodeValue"));
        let out=t.add_node(node("Output","ShaderNodeOutputMaterial"));
        assert!(t.add_link(NodeLink{ from_node:a,from_socket:"Value".into(),
            to_node:out,to_socket:"Surface".into(),muted:false }));
        assert!(t.is_connected_to_output(a,"ShaderNodeOutputMaterial"));
        assert_eq!(t.unique_name("Value"),"Value.001");
        assert!(t.remove_node(a)); assert!(t.links.is_empty()); } }
