//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_map_uv.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_map_uv.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 383;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: anisotropic/bicubic sampling approximated by bilinear";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeMapUV";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Map UV";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Map a texture using UV coordinates, to apply a texture to objects in compositing";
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
 SocketDecl{name:"UV",identifier:"UV",kind:SocketKind::Vector,direction:Direction::Input},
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

/// UV field: per-texel [u,v] in 0..1 (third component ignored).
#[derive(Clone,Debug,PartialEq)]
pub struct UvField{pub width:usize,pub height:usize,pub values:Vec<[f32;3]>}
impl UvField{pub fn constant(width:usize,height:usize,uv:[f32;3])->Self{
 Self{width,height,values:vec![uv;width*height]}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MapUvSettings{pub interpolation:Interpolation,
 pub extension_x:Extension,pub extension_y:Extension}
impl Default for MapUvSettings{fn default()->Self{Self{
 interpolation:Interpolation::Bilinear,extension_x:Extension::Clip,
 extension_y:Extension::Clip}}}
/// Output size follows the UV domain; each texel samples the image
/// at (u*(w-1), v*(h-1)) in pixel-center coordinates.
pub fn execute(image:&Image,uv:&UvField,s:&MapUvSettings)->Image{
 let mut out=Image::new(uv.width,uv.height,[0.0,0.0,0.0,0.0]);
 if image.is_empty(){return out;}
 for y in 0..uv.height{for x in 0..uv.width{
  let value=uv.values.get(y*uv.width+x).copied().unwrap_or([0.0,0.0,0.0]);
  let sx=value[0]*(image.width-1) as f32;
  let sy=value[1]*(image.height-1) as f32;
  out.set(x,y,sample(image,sx,sy,s.interpolation,s.extension_x,s.extension_y));}}
 out}
/// Identity UV field for a domain (normalized coordinates).
pub fn identity_uv(width:usize,height:usize)->UvField{
 let mut values=Vec::with_capacity(width*height);
 for y in 0..height{for x in 0..width{
  values.push([if width>1{x as f32/(width-1) as f32}else{0.0},
               if height>1{y as f32/(height-1) as f32}else{0.0},0.0]);}}
 UvField{width,height,values}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn identity_round_trip(){
  let mut img=Image::new(2,2,[0.0,0.0,0.0,1.0]);
  img.set(1,1,[1.0,0.0,0.0,1.0]);
  let out=execute(&img,&identity_uv(2,2),&MapUvSettings::default());
  assert_eq!(out.get(1,1),[1.0,0.0,0.0,1.0]);
  assert_eq!(out.get(0,0),[0.0,0.0,0.0,1.0]);}
 #[test]fn repeat_extension(){
  let img=Image::new(1,1,[0.5,0.5,0.5,1.0]);
  let s=MapUvSettings{extension_x:Extension::Repeat,
   extension_y:Extension::Repeat,..Default::default()};
  let out=execute(&img,&UvField::constant(1,1,[2.0,2.0,0.0]),&s);
  assert_eq!(out.get(0,0)[0],0.5);}}
