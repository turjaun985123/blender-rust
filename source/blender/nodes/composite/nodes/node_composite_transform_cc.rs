//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_transform.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_transform.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 190;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: anisotropic/bicubic sampling approximated by bilinear";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeTransform";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Transform";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Scale, translate and rotate an image";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_DISTORT";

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
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"X",identifier:"X",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Y",identifier:"Y",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Angle",identifier:"Angle",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Scale",identifier:"Scale",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Interpolation",identifier:"Interpolation",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Extension X",identifier:"Extension X",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Extension Y",identifier:"Extension Y",kind:SocketKind::Menu,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Interpolation{Nearest,Bilinear,Bicubic,Anisotropic}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Extension{Clip,Repeat,Extend}
fn wrap_coord(v:i32,size:i32,mode:Extension)->Option<i32>{
 if size<=0{return None;}
 match mode{Extension::Clip=>if v<0||v>=size{None}else{Some(v)},
  Extension::Repeat=>Some(v.rem_euclid(size)),
  Extension::Extend=>Some(v.clamp(0,size-1))}}
pub fn sample(img:&Image,x:f32,y:f32,interp:Interpolation,ext_x:Extension,ext_y:Extension)->Color{
 if img.is_empty(){return [0.0,0.0,0.0,0.0];}
 // Coordinates are pixel-center based: integer values hit pixel centers.
 match interp{
  Interpolation::Nearest=>{
   let ix=wrap_coord(x.round() as i32,img.width as i32,ext_x);
   let iy=wrap_coord(y.round() as i32,img.height as i32,ext_y);
   match (ix,iy){(Some(a),Some(b))=>img.get(a,b),_=>[0.0,0.0,0.0,0.0]}}
  _=>{ // Bilinear; bicubic/anisotropic fall back to bilinear weights here.
   let x0=x.floor() as i32;let y0=y.floor() as i32;
   let fx=x-x0 as f32;let fy=y-y0 as f32;
   let fetch=|dx:i32,dy:i32|->Color{
    match (wrap_coord(x0+dx,img.width as i32,ext_x),wrap_coord(y0+dy,img.height as i32,ext_y)){
     (Some(a),Some(b))=>img.get(a,b),_=>[0.0,0.0,0.0,0.0]}};
   let top=lerp_color(fetch(0,0),fetch(1,0),fx);
   let bottom=lerp_color(fetch(0,1),fetch(1,1),fx);
   lerp_color(top,bottom,fy)}}}
/// Inverse-map every output texel through `map` (output xy -> source xy).
pub fn warp<F:Fn(f32,f32)->(f32,f32)>(img:&Image,out_w:usize,out_h:usize,map:F,
 interp:Interpolation,ext_x:Extension,ext_y:Extension)->Image{
 let mut out=Image::new(out_w,out_h,[0.0,0.0,0.0,0.0]);
 for y in 0..out_h{for x in 0..out_w{
  let (sx,sy)=map(x as f32,y as f32);
  out.set(x,y,sample(img,sx,sy,interp,ext_x,ext_y));}}
 out}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TransformSettings{pub x:f32,pub y:f32,pub angle:f32,
 pub scale:f32,pub interpolation:Interpolation,
 pub extension_x:Extension,pub extension_y:Extension}
impl Default for TransformSettings{fn default()->Self{Self{x:0.0,y:0.0,
 angle:0.0,scale:1.0,interpolation:Interpolation::Bilinear,
 extension_x:Extension::Clip,extension_y:Extension::Clip}}}
pub const CMP_SCALE_MAX:f32=64.0;
impl TransformSettings{pub fn clamped(mut self)->Self{
 self.x=self.x.clamp(-10000.0,10000.0);
 self.y=self.y.clamp(-10000.0,10000.0);
 self.angle=self.angle.clamp(-10000.0,10000.0);
 self.scale=self.scale.clamp(0.0001,CMP_SCALE_MAX);self}}
/// Translate (pixels) + rotate about center + uniform scale,
/// inverse-mapped per output texel.
pub fn execute(image:&Image,settings:&TransformSettings)->Image{
 let s=settings.clamped();
 let (sin_a,cos_a)=(s.angle.sin(),s.angle.cos());
 let cx=(image.width as f32-1.0)*0.5;
 let cy=(image.height as f32-1.0)*0.5;
 warp(image,image.width,image.height,|x,y|{
  let dx=(x-cx-s.x)/s.scale;
  let dy=(y-cy-s.y)/s.scale;
  (cx+dx*cos_a+dy*sin_a,cy-dx*sin_a+dy*cos_a)},
  s.interpolation,s.extension_x,s.extension_y)}
/// Forward transform of a point (for placement checks).
pub fn transform_point(p:[f32;2],center:[f32;2],
 s:&TransformSettings)->[f32;2]{
 let s=s.clamped();
 let (sin_a,cos_a)=(s.angle.sin(),s.angle.cos());
 let dx=(p[0]-center[0])*s.scale;
 let dy=(p[1]-center[1])*s.scale;
 [center[0]+dx*cos_a-dy*sin_a+s.x,
  center[1]+dx*sin_a+dy*cos_a+s.y]}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn transform(){
  let img=Image::new(3,3,[0.5,0.5,0.5,1.0]);
  assert_eq!(execute(&img,&TransformSettings::default()).get(1,1),
   [0.5,0.5,0.5,1.0]);
  let s=TransformSettings{x:10.0,scale:2.0,..Default::default()};
  assert_eq!(transform_point([1.0,1.0],[1.0,1.0],&s),[11.0,1.0]);}}
