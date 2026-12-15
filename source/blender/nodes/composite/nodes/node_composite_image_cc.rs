//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_image.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_image.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 401;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: image/movie file loading, color management and multi-layer EXR pass decoding omitted; declaration/pass logic over stand-ins";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeImage";
/// UI name of the node.
pub const UI_NAME: &str = "Image";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Input image or movie file";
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
];
/// RNA property / storage names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["image","layer","pass","frame_current","frame_duration","frame_start","frame_offset","use_cyclic","use_auto_refresh"];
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PassKind{Float,Vector2,Color,Vector3,Vector4}
/// One declared pass output of a (multi-layer) image.
#[derive(Clone,Debug,PartialEq)]
pub struct PassDecl{pub name:String,pub kind:PassKind,pub available:bool}
impl PassDecl{
 pub fn socket_kind(&self)->SocketKind{match self.kind{
  PassKind::Float=>SocketKind::Float,
  PassKind::Color|PassKind::Vector4=>SocketKind::Color,
  PassKind::Vector2|PassKind::Vector3=>SocketKind::Vector}}
 pub fn dimensions(&self)->usize{match self.kind{
  PassKind::Float=>1,PassKind::Vector2=>2,PassKind::Vector3=>3,
  PassKind::Color|PassKind::Vector4=>4}}
}
/// Image user (frame range) stand-in.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ImageUser{pub frame_current:i32,pub frame_duration:i32,
 pub frame_start:i32,pub frame_offset:i32,pub use_cyclic:bool,
 pub use_auto_refresh:bool}
impl Default for ImageUser{fn default()->Self{Self{frame_current:1,
 frame_duration:1,frame_start:1,frame_offset:0,use_cyclic:false,
 use_auto_refresh:false}}}
impl ImageUser{
 /// Source frame for a scene frame, honoring offset/cyclic clamping.
 pub fn source_frame(&self,scene_frame:i32)->i32{
  let duration=self.frame_duration.max(1);
  let mut f=scene_frame-self.frame_start+self.frame_offset;
  if self.use_cyclic{f=f.rem_euclid(duration);}
  else{f=f.clamp(0,duration-1);}
  f+1}
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ImageNodeStorage{pub image_name:Option<String>,
 pub layer_name:String,pub pass_name:String,pub user:ImageUser}
impl ImageNodeStorage{
 /// declare_default: no image loaded -> Image + Alpha only.
 pub fn declare_default(&self)->Vec<PassDecl>{vec![
  PassDecl{name:"Image".to_string(),kind:PassKind::Color,available:true},
  PassDecl{name:"Alpha".to_string(),kind:PassKind::Float,available:true}]}
 /// declare_single_layer / declare_existing: Image + Alpha plus the
 /// layer's passes; declare_pass maps channel counts to socket kinds.
 pub fn declare(&self,passes:&[PassDecl])->Vec<PassDecl>{
  if self.image_name.is_none(){return self.declare_default();}
  let mut out=self.declare_default();
  for p in passes{
   if p.name!="Image"&&p.name!="Alpha"{out.push(p.clone());}}
  out}
 pub fn declare_pass(name:&str,channels:usize)->PassDecl{
  let kind=match channels{1=>PassKind::Float,2=>PassKind::Vector2,
   3=>PassKind::Vector3,_=>PassKind::Color};
  PassDecl{name:name.to_string(),kind,available:true}}
}
pub struct ImageOutput{pub image:Image,pub alpha:Mask}
/// prepare_image + execute over a stand-in decoded image: Alpha is the
/// image alpha channel; missing image yields transparent black.
pub fn execute(decoded:Option<&Image>)->ImageOutput{
 match decoded{
  None=>ImageOutput{image:Image::new(0,0,[0.0;4]),alpha:Mask::new(0,0,0.0)},
  Some(img)=>{
   let mut alpha=Mask::new(img.width,img.height,0.0);
   for (i,p) in img.pixels.iter().enumerate(){alpha.data[i]=p[3];}
   ImageOutput{image:img.clone(),alpha}}}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn declare_and_frames(){
  let s=ImageNodeStorage::default();
  assert_eq!(s.declare(&[]).len(),2);
  let s2=ImageNodeStorage{image_name:Some("render.exr".to_string()),
   ..Default::default()};
  let passes=vec![ImageNodeStorage::declare_pass("Depth",1),
   ImageNodeStorage::declare_pass("Normal",3)];
  assert_eq!(s2.declare(&passes).len(),4);
  assert_eq!(passes[1].dimensions(),3);
  let user=ImageUser{frame_duration:10,frame_start:1,use_cyclic:true,
   ..Default::default()};
  assert_eq!(user.source_frame(11),1);
  let img=Image::new(2,1,[0.0,0.0,0.0,0.5]);
  assert_eq!(execute(Some(&img)).alpha.get(0,0),0.5);
  assert!(execute(None).image.is_empty());}}
