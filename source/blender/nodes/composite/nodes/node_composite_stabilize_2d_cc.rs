//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_stabilize_2d.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_stabilize_2d.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 215;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: movie-clip stabilization track data omitted; transform supplied by caller";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeStabilize";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Stabilize 2D";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Stabilize footage using 2D stabilization motion tracking settings";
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
 SocketDecl{name:"Frame",identifier:"Frame",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Invert",identifier:"Invert",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Interpolation",identifier:"Interpolation",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Extension X",identifier:"Extension X",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Extension Y",identifier:"Extension Y",kind:SocketKind::Menu,direction:Direction::Input},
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
pub struct StabilizationTransform{pub translation:[f32;2],
 pub rotation:f32,pub scale:f32}
impl Default for StabilizationTransform{fn default()->Self{Self{
 translation:[0.0,0.0],rotation:0.0,scale:1.0}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct StabilizeSettings{pub frame:i32,pub invert:bool,
 pub interpolation:Interpolation,pub extension_x:Extension,
 pub extension_y:Extension}
impl Default for StabilizeSettings{fn default()->Self{Self{frame:1,
 invert:false,interpolation:Interpolation::Bilinear,
 extension_x:Extension::Clip,extension_y:Extension::Clip}}}
/// Apply (or invert) the stabilization transform for `frame`:
/// inverse-map texels by rotate/scale about center + translation.
pub fn execute(image:&Image,transform:StabilizationTransform,
 s:&StabilizeSettings)->Image{
 let (mut translation,mut rotation,mut scale)=
  (transform.translation,transform.rotation,transform.scale);
 if s.invert{
  translation=[-translation[0],-translation[1]];
  rotation=-rotation;
  scale=if scale!=0.0{1.0/scale}else{1.0};}
 let (sin_a,cos_a)=(rotation.sin(),rotation.cos());
 let cx=(image.width as f32-1.0)*0.5;
 let cy=(image.height as f32-1.0)*0.5;
 let inv_scale=if scale!=0.0{1.0/scale}else{1.0};
 warp(image,image.width,image.height,|x,y|{
  let dx=(x-cx)*inv_scale;let dy=(y-cy)*inv_scale;
  (cx+dx*cos_a+dy*sin_a-translation[0],
   cy-dx*sin_a+dy*cos_a-translation[1])},
  s.interpolation,s.extension_x,s.extension_y)}
/// Interpolate transforms between keyframes (frame -> transform).
pub fn transform_at_frame(keyframes:&[(i32,StabilizationTransform)],
 frame:i32)->StabilizationTransform{
 if keyframes.is_empty(){return StabilizationTransform::default();}
 if frame<=keyframes[0].0{return keyframes[0].1;}
 if frame>=keyframes[keyframes.len()-1].0{
  return keyframes[keyframes.len()-1].1;}
 for w in keyframes.windows(2){
  if frame>=w[0].0&&frame<=w[1].0{
   let span=(w[1].0-w[0].0).max(1) as f32;
   let t=(frame-w[0].0) as f32/span;
   return StabilizationTransform{
    translation:[lerp(w[0].1.translation[0],w[1].1.translation[0],t),
                 lerp(w[0].1.translation[1],w[1].1.translation[1],t)],
    rotation:lerp(w[0].1.rotation,w[1].1.rotation,t),
    scale:lerp(w[0].1.scale,w[1].1.scale,t)};}}
 StabilizationTransform::default()}
/// Init: node takes the scene clip.
pub fn node_init_api(scene_clip_present:bool)->bool{scene_clip_present}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn stabilize(){
  let img=Image::new(3,3,[0.5,0.5,0.5,1.0]);
  let out=execute(&img,StabilizationTransform::default(),
   &StabilizeSettings::default());
  assert_eq!(out.get(1,1),[0.5,0.5,0.5,1.0]);
  let keys=[(1,StabilizationTransform::default()),
   (11,StabilizationTransform{translation:[10.0,0.0],rotation:0.0,scale:1.0})];
  assert_eq!(transform_at_frame(&keys,6).translation,[5.0,0.0]);
  assert_eq!(transform_at_frame(&keys,99).translation,[10.0,0.0]);}}
