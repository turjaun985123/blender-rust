//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_node_declaration.hh`.
//!
//! Declaration builder API modelled over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_node_declaration.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 826;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: UI drawing callbacks, RNA socket-name pointers and make-available closures modelled as data, not executed";

/// Socket data types a declaration can produce.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum SocketType{Float,Int,Bool,Vector,Color,String,Menu,Geometry,
 Rotation,Matrix,IntVector,Bundle,Closure,Object,Material,Collection,
 Image,Texture,Font,Extend}
impl SocketType{
 pub fn socket_idname(self)->&'static str{match self{
  Self::Float=>"NodeSocketFloat",Self::Int=>"NodeSocketInt",
  Self::Bool=>"NodeSocketBool",Self::Vector=>"NodeSocketVector",
  Self::Color=>"NodeSocketColor",Self::String=>"NodeSocketString",
  Self::Menu=>"NodeSocketMenu",Self::Geometry=>"NodeSocketGeometry",
  Self::Rotation=>"NodeSocketRotation",Self::Matrix=>"NodeSocketMatrix",
  Self::IntVector=>"NodeSocketIntVector",Self::Bundle=>"NodeSocketBundle",
  Self::Closure=>"NodeSocketClosure",Self::Object=>"NodeSocketObject",
  Self::Material=>"NodeSocketMaterial",Self::Collection=>"NodeSocketCollection",
  Self::Image=>"NodeSocketImage",Self::Texture=>"NodeSocketTexture",
  Self::Font=>"NodeSocketFont",Self::Extend=>"NodeSocketExtend"}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum Direction{Input,Output}
/// How a compositor input is realized before execution.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CompositorInputRealizationMode{None,OnDemand,Always}
/// Structure type of a socket value.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StructureType{Single,Field,Grid,List,Dynamic}
/// Reference/data propagation between inputs and outputs.
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Propagation{None,All,Partial(Vec<(usize,usize)>) }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct RelationsInNode{
 pub reference_lifetimes:Vec<(usize,usize)>,
 pub data_propagation:Vec<(usize,usize)>,
 pub reference_propagation:Vec<(usize,usize)>,
 pub use_relations:Vec<(usize,usize)>,
 pub available_relations:Vec<(usize,usize)>,
}
/// Common flags every socket declaration carries.
#[derive(Clone,Debug,PartialEq)]
pub struct SocketDeclaration{
 pub name:String,pub identifier:String,pub socket_type:SocketType,
 pub direction:Direction,pub description:String,pub short_label:Option<String>,
 pub optional_label:bool,pub hide_value:bool,pub compact:bool,
 pub is_multi_input:bool,pub no_mute_links:bool,pub is_available:bool,
 pub is_attribute_name:bool,pub is_default_link_socket:bool,
 pub align_with_previous_socket:bool,pub is_panel_toggle:bool,
 pub is_layer_name:bool,pub is_volume_grid_name:bool,
 pub is_anonymous_attribute_output:bool,pub index:i32,
 pub structure_type:Option<StructureType>,
 pub compositor_realization_mode:CompositorInputRealizationMode,
 pub compositor_domain_priority:i32,
 pub panel:Option<String>,
}
impl SocketDeclaration{
 pub fn new(name:&str,socket_type:SocketType,direction:Direction)->Self{Self{
  name:name.to_string(),identifier:name.to_string(),socket_type,direction,
  description:String::new(),short_label:None,optional_label:false,
  hide_value:false,compact:false,is_multi_input:false,no_mute_links:false,
  is_available:true,is_attribute_name:false,is_default_link_socket:false,
  align_with_previous_socket:false,is_panel_toggle:false,is_layer_name:false,
  is_volume_grid_name:false,is_anonymous_attribute_output:false,index:-1,
  structure_type:None,
  compositor_realization_mode:CompositorInputRealizationMode::OnDemand,
  compositor_domain_priority:-1,panel:None}}
 pub fn is_input(&self)->bool{self.direction==Direction::Input}
 pub fn matches(&self,socket_idname:&str,identifier:&str)->bool{
  self.socket_type.socket_idname()==socket_idname&&self.identifier==identifier}
 pub fn can_connect(&self,other_type:SocketType)->bool{
  self.socket_type==other_type||other_type==SocketType::Extend}
}
/// Builder wrapping one declaration; fluent methods mirror the
/// original API.
#[derive(Clone,Debug)]
pub struct SocketDeclarationBuilder{pub declaration:SocketDeclaration}
impl SocketDeclarationBuilder{
 pub fn new(name:&str,socket_type:SocketType,direction:Direction)->Self{
  Self{declaration:SocketDeclaration::new(name,socket_type,direction)}}
 pub fn identifier(&mut self,v:&str)->&mut Self{self.declaration.identifier=v.to_string();self}
 pub fn description(&mut self,v:&str)->&mut Self{self.declaration.description=v.to_string();self}
 pub fn short_label(&mut self,v:&str)->&mut Self{self.declaration.short_label=Some(v.to_string());self}
 pub fn optional_label(&mut self,v:bool)->&mut Self{self.declaration.optional_label=v;self}
 pub fn hide_value(&mut self,v:bool)->&mut Self{self.declaration.hide_value=v;self}
 pub fn compact(&mut self,v:bool)->&mut Self{self.declaration.compact=v;self}
 pub fn multi_input(&mut self,v:bool)->&mut Self{self.declaration.is_multi_input=v;self}
 pub fn no_muted_links(&mut self,v:bool)->&mut Self{self.declaration.no_mute_links=v;self}
 pub fn available(&mut self,v:bool)->&mut Self{self.declaration.is_available=v;self}
 pub fn is_attribute_name(&mut self,v:bool)->&mut Self{self.declaration.is_attribute_name=v;self}
 pub fn is_default_link_socket(&mut self,v:bool)->&mut Self{self.declaration.is_default_link_socket=v;self}
 pub fn align_with_previous(&mut self,v:bool)->&mut Self{self.declaration.align_with_previous_socket=v;self}
 pub fn panel_toggle(&mut self,v:bool)->&mut Self{self.declaration.is_panel_toggle=v;self}
 pub fn structure_type(&mut self,v:StructureType)->&mut Self{self.declaration.structure_type=Some(v);self}
 pub fn is_layer_name(&mut self,v:bool)->&mut Self{self.declaration.is_layer_name=v;self}
 pub fn is_volume_grid_name(&mut self,v:bool)->&mut Self{self.declaration.is_volume_grid_name=v;self}
 pub fn anonymous_attribute_output(&mut self)->&mut Self{self.declaration.is_anonymous_attribute_output=true;self}
 pub fn compositor_domain_priority(&mut self,v:i32)->&mut Self{self.declaration.compositor_domain_priority=v;self}
 pub fn compositor_realization_mode(&mut self,v:CompositorInputRealizationMode)->&mut Self{
  self.declaration.compositor_realization_mode=v;self}
 pub fn index(&self)->i32{self.declaration.index}
 pub fn is_input(&self)->bool{self.declaration.is_input()}
}
#[derive(Clone,Debug,PartialEq)]
pub struct PanelDeclaration{pub name:String,pub identifier:String,
 pub default_closed:bool,pub description:String}
#[derive(Clone,Debug,PartialEq)]
pub enum ItemDeclaration{
 Socket(SocketDeclaration),Panel(PanelDeclaration),Separator,Layout(String)}
/// Accumulates a node's declaration in declaration order.
#[derive(Clone,Debug,Default)]
pub struct NodeDeclarationBuilder{
 pub items:Vec<ItemDeclaration>,
 pub relations:RelationsInNode,
 pub propagate_all_input_references:bool,
 pub propagate_all_input_data:bool,
 current_panel:Option<String>,
}
impl NodeDeclarationBuilder{
 pub fn new()->Self{Self::default()}
 pub fn add_input(&mut self,name:&str,socket_type:SocketType)->&mut SocketDeclaration{
  self.push_socket(name,socket_type,Direction::Input)}
 pub fn add_output(&mut self,name:&str,socket_type:SocketType)->&mut SocketDeclaration{
  self.push_socket(name,socket_type,Direction::Output)}
 fn push_socket(&mut self,name:&str,socket_type:SocketType,direction:Direction)
  ->&mut SocketDeclaration{
  let mut decl=SocketDeclaration::new(name,socket_type,direction);
  decl.panel=self.current_panel.clone();
  decl.index=self.sockets().filter(|s|s.direction==direction).count() as i32;
  self.items.push(ItemDeclaration::Socket(decl));
  match self.items.last_mut(){Some(ItemDeclaration::Socket(s))=>s,_=>unreachable!()}}
 pub fn add_panel(&mut self,name:&str)->&mut PanelDeclaration{
  self.current_panel=Some(name.to_string());
  self.items.push(ItemDeclaration::Panel(PanelDeclaration{
   name:name.to_string(),identifier:name.to_string(),
   default_closed:false,description:String::new()}));
  match self.items.last_mut(){Some(ItemDeclaration::Panel(p))=>p,_=>unreachable!()}}
 pub fn add_separator(&mut self){self.items.push(ItemDeclaration::Separator);}
 pub fn add_layout(&mut self,label:&str){
  self.items.push(ItemDeclaration::Layout(label.to_string()));}
 pub fn sockets(&self)->impl Iterator<Item=&SocketDeclaration>{
  self.items.iter().filter_map(|i|match i{
   ItemDeclaration::Socket(s)=>Some(s),_=>None})}
 pub fn inputs(&self)->impl Iterator<Item=&SocketDeclaration>{
  self.sockets().filter(|s|s.is_input())}
 pub fn outputs(&self)->impl Iterator<Item=&SocketDeclaration>{
  self.sockets().filter(|s|!s.is_input())}
 pub fn panels(&self)->impl Iterator<Item=&PanelDeclaration>{
  self.items.iter().filter_map(|i|match i{
   ItemDeclaration::Panel(p)=>Some(p),_=>None})}
 pub fn build(self)->NodeDeclaration{NodeDeclaration{
  items:self.items,relations:self.relations}}
}
#[derive(Clone,Debug)]
pub struct NodeDeclaration{pub items:Vec<ItemDeclaration>,pub relations:RelationsInNode}
impl NodeDeclaration{
 pub fn inputs(&self)->Vec<&SocketDeclaration>{
  self.items.iter().filter_map(|i|match i{
   ItemDeclaration::Socket(s) if s.is_input()=>Some(s),_=>None}).collect()}
 pub fn outputs(&self)->Vec<&SocketDeclaration>{
  self.items.iter().filter_map(|i|match i{
   ItemDeclaration::Socket(s) if !s.is_input()=>Some(s),_=>None}).collect()}
 pub fn input_by_identifier(&self,identifier:&str)->Option<&SocketDeclaration>{
  self.inputs().into_iter().find(|s|s.identifier==identifier)}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn builder_assigns_indices_and_panels(){
  let mut b=NodeDeclarationBuilder::new();
  b.add_input("Image",SocketType::Color);
  b.add_panel("Sampling");
  b.add_input("Factor",SocketType::Float);
  b.add_output("Image",SocketType::Color);
  let decl=b.build();
  assert_eq!(decl.inputs().len(),2);
  assert_eq!(decl.inputs()[1].index,1);
  assert_eq!(decl.inputs()[1].panel.as_deref(),Some("Sampling"));
  assert_eq!(decl.outputs()[0].index,0);}
 #[test]fn matching_and_connect(){
  let s=SocketDeclaration::new("Value",SocketType::Float,Direction::Input);
  assert!(s.matches("NodeSocketFloat","Value"));
  assert!(!s.matches("NodeSocketInt","Value"));
  assert!(s.can_connect(SocketType::Float));
  assert!(!s.can_connect(SocketType::Geometry));}
 #[test]fn builder_flags(){
  let mut b=SocketDeclarationBuilder::new("X",SocketType::Float,Direction::Input);
  b.hide_value(true).multi_input(true).identifier("x_in");
  assert!(b.declaration.hide_value&&b.declaration.is_multi_input);
  assert_eq!(b.declaration.identifier,"x_in");}
}
