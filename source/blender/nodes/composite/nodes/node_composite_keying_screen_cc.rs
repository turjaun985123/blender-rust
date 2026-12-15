//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_keying_screen.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_keying_screen.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 208;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: movie-clip tracking data-block access omitted; screen plate generated from supplied markers";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeKeyingScreen";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Keying Screen";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Create plates for use as a color reference for keying nodes";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_MATTE";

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
 SocketDecl{name:"Smoothness",identifier:"Smoothness",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Screen",identifier:"Screen",kind:SocketKind::Color,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["clip"];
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

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TrackingMarker{pub position:[f32;2],pub color:Color,pub enabled:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct ClipStandIn{pub width:usize,pub height:usize,pub markers:Vec<TrackingMarker>}
/// Screen color at a pixel: inverse-distance weighted blend of marker
/// colors; smoothness widens the falloff (0 = nearest marker wins).
pub fn screen_color_at(x:f32,y:f32,clip:&ClipStandIn,smoothness:f32)->Color{
 let markers:Vec<&TrackingMarker>=clip.markers.iter().filter(|m|m.enabled).collect();
 if markers.is_empty(){return [0.0,1.0,0.0,1.0];}
 let power=2.0+clamp01(smoothness)*6.0;
 let mut acc=[0.0f32;4];let mut total=0.0f32;
 for m in &markers{
  let dx=x-m.position[0];let dy=y-m.position[1];
  let dist2=dx*dx+dy*dy;
  if dist2<1e-8{return m.color;}
  let w=1.0/dist2.powf(power*0.5);
  for i in 0..4{acc[i]+=m.color[i]*w;}
  total+=w;}
 [acc[0]/total,acc[1]/total,acc[2]/total,1.0]}
pub fn execute(clip:Option<&ClipStandIn>,smoothness:f32)->Image{
 let Some(clip)=clip else{return Image::new(0,0,[0.0,0.0,0.0,0.0])};
 let mut out=Image::new(clip.width,clip.height,[0.0,1.0,0.0,1.0]);
 if clip.width==0||clip.height==0{return out;}
 for y in 0..clip.height{for x in 0..clip.width{
  let u=(x as f32+0.5)/clip.width as f32;
  let v=(y as f32+0.5)/clip.height as f32;
  out.set(x,y,screen_color_at(u,v,clip,smoothness));}}
 out}
/// Average marker color (used as the reference key color).
pub fn average_screen_color(clip:&ClipStandIn)->Color{
 let enabled:Vec<&TrackingMarker>=clip.markers.iter().filter(|m|m.enabled).collect();
 if enabled.is_empty(){return [0.0,1.0,0.0,1.0];}
 let mut acc=[0.0f32;4];
 for m in &enabled{for i in 0..4{acc[i]+=m.color[i];}}
 let n=enabled.len() as f32;
 [acc[0]/n,acc[1]/n,acc[2]/n,1.0]}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn plate(){let clip=ClipStandIn{width:2,height:1,markers:vec![
   TrackingMarker{position:[0.25,0.5],color:[0.0,1.0,0.0,1.0],enabled:true},
   TrackingMarker{position:[0.75,0.5],color:[0.0,0.0,1.0,1.0],enabled:true}]};
  let img=execute(Some(&clip),0.0);
  assert!(img.get(0,0)[1]>0.9);assert!(img.get(1,0)[2]>0.9);
  assert_eq!(average_screen_color(&clip),[0.0,0.5,0.5,1.0]);
  assert!(execute(None,0.0).is_empty());}}
