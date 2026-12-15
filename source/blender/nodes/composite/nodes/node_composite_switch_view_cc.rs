//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_switch_view.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_switch_view.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: scene render-view list supplied by caller; dynamic input declaration modeled as data";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeSwitchView";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Switch View";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Combine the views (left and right) into a single stereo 3D output";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";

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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["scene"];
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
  if self.is_empty(){return [0.0,0.0,0.0,0.0];}
  if x<0||y<0||x>=self.width as i32||y>=self.height as i32{return [0.0,0.0,0.0,0.0];}
  self.pixels[y as usize*self.width+x as usize]}
 pub fn get_extend(&self,x:i32,y:i32)->Color{
  if self.is_empty(){return [0.0,0.0,0.0,0.0];}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.pixels[cy as usize*self.width+cx as usize]}
 pub fn set(&mut self,x:usize,y:usize,c:Color){if x<self.width&&y<self.height{self.pixels[y*self.width+x]=c;}}
 pub fn map_pixels<F:Fn(Color)->Color>(&self,f:F)->Image{
  Image{width:self.width,height:self.height,pixels:self.pixels.iter().map(|p|f(*p)).collect()}}
}
pub fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn lerp_color(a:Color,b:Color,t:f32)->Color{
 [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t),lerp(a[3],b[3],t)]}
pub fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}

#[derive(Clone,Debug,PartialEq)]
pub struct RenderView{pub name:String,pub enabled:bool}
/// Dynamic inputs: one Color input per enabled scene render view,
/// default black. Static SOCKETS holds only the Image output.
pub fn declare_inputs(views:&[RenderView])->Vec<String>{
 views.iter().filter(|v|v.enabled).map(|v|v.name.clone()).collect()}
/// Select the input matching the current view name; fall back to
/// the first input when there is no match.
pub fn execute<'a>(inputs:&'a [(String,Image)],view_name:&str)
 ->Option<&'a Image>{
 if let Some((_,img))=inputs.iter().find(|(n,_)|n==view_name){
  return Some(img);}
 inputs.first().map(|(_,img)|img)}
pub fn node_init_api(scene_present:bool)->bool{scene_present}
pub fn uses_asynchronous_execution()->bool{false}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn views(){
  let views=vec![RenderView{name:"left".into(),enabled:true},
   RenderView{name:"right".into(),enabled:true},
   RenderView{name:"off".into(),enabled:false}];
  assert_eq!(declare_inputs(&views),vec!["left","right"]);
  let inputs=vec![("left".to_string(),Image::new(1,1,[1.0,0.0,0.0,1.0])),
   ("right".to_string(),Image::new(1,1,[0.0,0.0,1.0,1.0]))];
  assert_eq!(execute(&inputs,"right").unwrap().get(0,0),[0.0,0.0,1.0,1.0]);
  assert_eq!(execute(&inputs,"missing").unwrap().get(0,0),[1.0,0.0,0.0,1.0]);
  assert!(execute(&[],"left").is_none());}}
