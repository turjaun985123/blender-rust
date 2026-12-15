//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_scale.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_scale.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 416;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: anisotropic/bicubic sampling approximated by bilinear; scene render-size context supplied by caller";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeScale";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Scale";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Change the size of the image";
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
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"X",identifier:"X",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Y",identifier:"Y",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Frame Type",identifier:"Frame Type",kind:SocketKind::Menu,direction:Direction::Input},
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ScaleType{Relative,Absolute,SceneSize,RenderSize}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FrameType{Stretch,Fit,Crop}
pub const SCALE_TYPE_ITEMS:&[(ScaleType,&str,&str)]=&[
 (ScaleType::Relative,"RELATIVE","Relative"),
 (ScaleType::Absolute,"ABSOLUTE","Absolute"),
 (ScaleType::SceneSize,"SCENE_SIZE","Scene Size"),
 (ScaleType::RenderSize,"RENDER_SIZE","Render Size")];
pub const FRAME_TYPE_ITEMS:&[(FrameType,&str,&str)]=&[
 (FrameType::Stretch,"STRETCH","Stretch"),
 (FrameType::Fit,"FIT","Fit"),(FrameType::Crop,"CROP","Crop")];
pub const CMP_SCALE_MAX:f32=64.0;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ScaleSettings{pub kind:ScaleType,pub x:f32,pub y:f32,
 pub frame_type:FrameType,pub interpolation:Interpolation,
 pub extension_x:Extension,pub extension_y:Extension}
impl Default for ScaleSettings{fn default()->Self{Self{
 kind:ScaleType::Relative,x:1.0,y:1.0,frame_type:FrameType::Stretch,
 interpolation:Interpolation::Bilinear,extension_x:Extension::Clip,
 extension_y:Extension::Clip}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SceneSize{pub width:usize,pub height:usize,
 pub resolution_percentage:f32}
/// Output domain size for the scale mode.
pub fn output_size(image:&Image,s:&ScaleSettings,scene:SceneSize)
 ->(usize,usize){
 match s.kind{
  ScaleType::Relative=>{
   let sx=s.x.clamp(0.0001,CMP_SCALE_MAX);
   let sy=s.y.clamp(0.0001,CMP_SCALE_MAX);
   (((image.width as f32*sx).round() as usize).max(1),
    ((image.height as f32*sy).round() as usize).max(1))}
  ScaleType::Absolute=>{
   // X/Y are absolute pixel dimensions in this mode.
   ((s.x.round() as usize).max(1),(s.y.round() as usize).max(1))}
  ScaleType::SceneSize=>{
   let pct=scene.resolution_percentage/100.0;
   (((scene.width as f32*pct).round() as usize).max(1),
    ((scene.height as f32*pct).round() as usize).max(1))}
  ScaleType::RenderSize=>(scene.width.max(1),scene.height.max(1))}}
/// Per-axis scale factors, honoring Fit (min) / Crop (max) for
/// render-size mode; Stretch uses independent factors.
pub fn scale_factors(image:&Image,s:&ScaleSettings,scene:SceneSize)
 ->[f32;2]{
 let (ow,oh)=output_size(image,s,scene);
 if image.width==0||image.height==0{return [1.0,1.0];}
 let fx=ow as f32/image.width as f32;
 let fy=oh as f32/image.height as f32;
 if s.kind==ScaleType::RenderSize{
  match s.frame_type{
   FrameType::Stretch=>[fx,fy],
   FrameType::Fit=>{let m=fx.min(fy);[m,m]}
   FrameType::Crop=>{let m=fx.max(fy);[m,m]}}}
 else{[fx,fy]}}
pub fn execute(image:&Image,s:&ScaleSettings,scene:SceneSize)->Image{
 if image.is_empty(){return image.clone();}
 let (ow,oh)=output_size(image,s,scene);
 let factors=scale_factors(image,s,scene);
 // Center-aligned inverse map: (coord-center)/scale + center.
 let oc=[(ow as f32-1.0)*0.5,(oh as f32-1.0)*0.5];
 let ic=[(image.width as f32-1.0)*0.5,(image.height as f32-1.0)*0.5];
 warp(image,ow,oh,|x,y|{
  (ic[0]+(x-oc[0])/factors[0].max(0.0001),
   ic[1]+(y-oc[1])/factors[1].max(0.0001))},
  s.interpolation,s.extension_x,s.extension_y)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn scale_modes(){
  let img=Image::new(100,50,[0.5,0.5,0.5,1.0]);
  let scene=SceneSize{width:1920,height:1080,resolution_percentage:50.0};
  let rel=ScaleSettings{x:2.0,y:0.5,..Default::default()};
  assert_eq!(output_size(&img,&rel,scene),(200,25));
  let abs=ScaleSettings{kind:ScaleType::Absolute,x:640.0,y:480.0,
   ..Default::default()};
  assert_eq!(output_size(&img,&abs,scene),(640,480));
  let scene_size=ScaleSettings{kind:ScaleType::SceneSize,
   ..Default::default()};
  assert_eq!(output_size(&img,&scene_size,scene),(960,540));
  let fit=ScaleSettings{kind:ScaleType::RenderSize,
   frame_type:FrameType::Fit,..Default::default()};
  let f=scale_factors(&img,&fit,scene);
  assert_eq!(f[0],f[1]);
  let out=execute(&img,&rel,scene);
  assert_eq!((out.width,out.height),(200,25));}}
