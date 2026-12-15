//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_render_layers.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_render_layers.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 370;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: scene/render-pass data-block access omitted; passes supplied by caller, dynamic socket declaration modeled as data";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeRLayers";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Render Layers";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Input render passes from a scene render";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_INPUT";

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
 SocketDecl{name:"Alpha",identifier:"Alpha",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Alpha",identifier:"Alpha",kind:SocketKind::Float,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["scene", "layer"];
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
pub struct RenderPass{pub name:String,pub kind:SocketKind,
 pub image:Option<Image>,pub values:Option<Vec<f32>>}
#[derive(Clone,Debug,PartialEq)]
pub struct ViewLayer{pub name:String,pub passes:Vec<RenderPass>,
 pub use_pass_combined:bool,pub use_pass_z:bool,pub use_pass_normal:bool,
 pub use_pass_diffuse_color:bool,pub use_pass_emit:bool}
impl Default for ViewLayer{fn default()->Self{Self{name:"ViewLayer".into(),
 passes:vec![],use_pass_combined:true,use_pass_z:false,
 use_pass_normal:false,use_pass_diffuse_color:false,use_pass_emit:false}}}
/// Static declaration when no scene/layer is linked.
pub fn declare_default()->Vec<(&'static str,SocketKind)>{
 vec![("Image",SocketKind::Color),("Alpha",SocketKind::Float)]}
/// Dynamic declaration from an existing view layer: Image + Alpha
/// plus one output per enabled pass.
pub fn declare_existing(layer:&ViewLayer)->Vec<(String,SocketKind)>{
 let mut out=vec![("Image".to_string(),SocketKind::Color),
                  ("Alpha".to_string(),SocketKind::Float)];
 for pass in &layer.passes{
  if pass.name!="Image"&&pass.name!="Alpha"{
   out.push((pass.name.clone(),pass.kind));}}
 out}
/// Extra info row when the selected layer no longer exists.
pub fn node_extra_info(layer_exists:bool)->Option<&'static str>{
 if layer_exists{None}else{Some("Layer not found")}}
#[derive(Clone,Debug,PartialEq)]
pub struct RenderLayersOutput{pub image:Image,pub alpha:Vec<f32>,
 pub passes:Vec<RenderPass>}
/// Execute: combined pass becomes Image, its alpha channel the Alpha
/// output; other passes pass through. Missing scene/layer yields
/// empty defaults. `layer_index` mirrors node custom1.
pub fn execute(scene:Option<&[ViewLayer]>,layer_index:usize)
 ->RenderLayersOutput{
 let empty=RenderLayersOutput{image:Image::new(0,0,[0.0;4]),
  alpha:vec![],passes:vec![]};
 let Some(layers)=scene else{return empty};
 let Some(layer)=layers.get(layer_index) else{return empty};
 let combined=layer.passes.iter().find(|p|p.name=="Image")
  .and_then(|p|p.image.clone())
  .unwrap_or_else(||Image::new(0,0,[0.0;4]));
 let alpha=combined.pixels.iter().map(|p|p[3]).collect();
 RenderLayersOutput{image:combined,alpha,passes:layer.passes.clone()}}
/// Old linked outputs that no longer exist are kept as placeholders
/// upstream so links are not lost; model that check here.
pub fn is_stale_output(name:&str,layer:&ViewLayer)->bool{
 !declare_existing(layer).iter().any(|(n,_)|n==name)}
pub fn node_init(scene_present:bool)->(bool,bool){(scene_present,true)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn layers(){
  assert_eq!(declare_default().len(),2);
  let layer=ViewLayer{passes:vec![
   RenderPass{name:"Image".into(),kind:SocketKind::Color,
    image:Some(Image::new(1,1,[1.0,0.0,0.0,0.5])),values:None},
   RenderPass{name:"Depth".into(),kind:SocketKind::Float,
    image:None,values:Some(vec![3.0])}],..Default::default()};
  assert_eq!(declare_existing(&layer).len(),3);
  let out=execute(Some(&[layer.clone()]),0);
  assert_eq!(out.alpha,vec![0.5]);
  assert!(execute(None,0).image.is_empty());
  assert!(is_stale_output("Normal",&layer));
  assert_eq!(node_extra_info(false),Some("Layer not found"));}}
