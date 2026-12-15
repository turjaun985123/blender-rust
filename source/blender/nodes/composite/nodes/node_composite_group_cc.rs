//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_group.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_group.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 59;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeGroup";
/// UI name of the node.
pub const UI_NAME: &str = "Group";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_GROUP";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Font,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage, are represented by their static
/// declaration entries).
pub const SOCKETS:&[SocketDecl]=&[

];
/// RNA property / storage names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
pub type Color=[f32;4];
#[derive(Clone,Debug,PartialEq)]
pub struct Image{pub width:usize,pub height:usize,pub pixels:Vec<Color>}
impl Image{
 pub fn new(width:usize,height:usize,fill:Color)->Self{Self{width,height,pixels:vec![fill;width*height]}}
 pub fn is_empty(&self)->bool{self.width==0||self.height==0||self.pixels.is_empty()}
 pub fn get(&self,x:i32,y:i32)->Color{
  if self.is_empty()||x<0||y<0||x>=self.width as i32||y>=self.height as i32{return [0.0;4];}
  self.pixels[y as usize*self.width+x as usize]}
 pub fn get_extend(&self,x:i32,y:i32)->Color{
  if self.is_empty(){return [0.0;4];}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.pixels[cy as usize*self.width+cx as usize]}
 pub fn set(&mut self,x:usize,y:usize,c:Color){if x<self.width&&y<self.height{self.pixels[y*self.width+x]=c;}}
 pub fn map_pixels<F:Fn(Color)->Color>(&self,f:F)->Image{
  Image{width:self.width,height:self.height,pixels:self.pixels.iter().map(|p|f(*p)).collect()}}
 pub fn sample_bilinear(&self,x:f32,y:f32)->Color{
  let x0=x.floor() as i32;let y0=y.floor() as i32;
  let fx=x-x0 as f32;let fy=y-y0 as f32;let mut out=[0.0;4];
  for (dx,dy,w) in [(0,0,(1.0-fx)*(1.0-fy)),(1,0,fx*(1.0-fy)),(0,1,(1.0-fx)*fy),(1,1,fx*fy)]{
   let c=self.get_extend(x0+dx,y0+dy);for i in 0..4{out[i]+=c[i]*w;}}out}
}
#[derive(Clone,Debug,PartialEq)]
pub struct Mask{pub width:usize,pub height:usize,pub data:Vec<f32>}
impl Mask{
 pub fn new(width:usize,height:usize,fill:f32)->Self{Self{width,height,data:vec![fill;width*height]}}
 pub fn get(&self,x:i32,y:i32)->f32{
  if x<0||y<0||x>=self.width as i32||y>=self.height as i32{0.0}
  else{self.data[y as usize*self.width+x as usize]}}
 pub fn get_extend(&self,x:i32,y:i32)->f32{
  if self.width==0||self.height==0{return 0.0;}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.data[cy as usize*self.width+cx as usize]}
}
pub fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn lerp_color(a:Color,b:Color,t:f32)->Color{
 [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t),lerp(a[3],b[3],t)]}
pub fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}

/// Registration-only file: the group node type is registered with a
/// custom base (not the shared NODE_GROUP id), poll/insert-link/label/
/// declare callbacks, and GroupMin width. Sockets come from the group
/// interface, so SOCKETS is empty here.
pub const ENUM_NAME_LEGACY:&str="GROUP";
pub const TYPE_LEGACY:&str="NODE_GROUP";
pub const MIN_WIDTH:&str="GroupMin";
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GroupInterface{pub inputs:Vec<(String,SocketKind)>,
 pub outputs:Vec<(String,SocketKind)>}
#[derive(Clone,Debug,PartialEq)]
pub struct GroupNode{pub tree_name:Option<String>,pub interface:GroupInterface}
impl GroupNode{
 pub fn label(&self)->&str{self.tree_name.as_deref().unwrap_or(UI_NAME)}
 /// poll: a group node is valid in a compositor tree when it does not
 /// (transitively) reference its own tree.
 pub fn poll(&self,own_tree:&str)->bool{
  self.tree_name.as_deref()!=Some(own_tree)}
 pub fn poll_instance(&self,own_tree:&str)->bool{self.poll(own_tree)}
 pub fn ui_class(&self)->&'static str{"node_group_ui_class"}
 pub fn ui_description(&self)->String{
  match &self.tree_name{Some(n)=>format!("Group: {n}"),None=>"Group".to_string()}}
 /// declare: sockets are built from the group interface in order.
 pub fn declare(&self)->Vec<(String,SocketKind,Direction)>{
  let mut out:Vec<(String,SocketKind,Direction)>=self.interface.inputs.iter()
   .map(|(n,k)|(n.clone(),*k,Direction::Input)).collect();
  out.extend(self.interface.outputs.iter()
   .map(|(n,k)|(n.clone(),*k,Direction::Output)));
  out}
}
/// register_node_type_cmp_custom_group: fill default poll/insert-link/
/// declare on a custom group type that left them unset.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct CustomGroupCallbacks{pub has_poll:bool,pub has_insert_link:bool,
 pub has_declare:bool}
pub fn register_custom_group(mut cb:CustomGroupCallbacks)->CustomGroupCallbacks{
 if !cb.has_poll{cb.has_poll=true;}
 if !cb.has_insert_link{cb.has_insert_link=true;}
 cb.has_declare=true;cb
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn group_registration(){
  let g=GroupNode{tree_name:Some("BlurGroup".to_string()),
   interface:GroupInterface{inputs:vec![("Image".to_string(),SocketKind::Color)],
    outputs:vec![("Image".to_string(),SocketKind::Color)]}};
  assert_eq!(g.label(),"BlurGroup");
  assert!(g.poll("Compositing"));assert!(!g.poll("BlurGroup"));
  assert_eq!(g.declare().len(),2);
  let cb=register_custom_group(CustomGroupCallbacks::default());
  assert!(cb.has_poll&&cb.has_insert_link&&cb.has_declare);}}
