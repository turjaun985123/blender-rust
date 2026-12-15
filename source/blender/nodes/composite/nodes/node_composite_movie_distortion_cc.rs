//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_movie_distortion.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_movie_distortion.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 159;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: cached distortion grid from clip calibration omitted; grid supplied by caller";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeMovieDistortion";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Movie Distortion";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Remove lens distortion from footage, using motion tracking camera lens settings";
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
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DistortionType{Undistort,Distort}
/// Distortion grid: per-texel source offset in pixels.
#[derive(Clone,Debug,PartialEq)]
pub struct DistortionGrid{pub width:usize,pub height:usize,
 pub offsets:Vec<[f32;2]>}
impl DistortionGrid{pub fn identity(width:usize,height:usize)->Self{
 Self{width,height,offsets:vec![[0.0,0.0];width*height]}}
 pub fn offset_at(&self,x:usize,y:usize)->[f32;2]{
  if self.width==0||self.height==0{return [0.0,0.0];}
  let sx=x*self.width/1.max(1);let _=sx;
  self.offsets.get(y*self.width+x).copied().unwrap_or([0.0,0.0])}}
/// Undistort samples at texel+offset; Distort inverts the sign
/// (approximation of the inverse grid upstream).
pub fn execute(image:&Image,kind:DistortionType,
 grid:Option<&DistortionGrid>)->Image{
 let Some(grid)=grid else{return image.clone()};
 let sign=match kind{DistortionType::Undistort=>1.0,DistortionType::Distort=>-1.0};
 warp(image,image.width,image.height,|x,y|{
  let gx=(x as usize).min(grid.width.saturating_sub(1));
  let gy=(y as usize).min(grid.height.saturating_sub(1));
  let o=grid.offset_at(gx,gy);
  (x+sign*o[0],y+sign*o[1])},
  Interpolation::Bilinear,Extension::Clip,Extension::Clip)}
/// Brown-Conrady radial offset helper to build a grid from camera
/// calibration coefficients (k1,k2,k3,p1,p2).
pub fn brown_conrady_offset(u:f32,v:f32,k:[f32;3],p:[f32;2])->[f32;2]{
 let r2=u*u+v*v;let r4=r2*r2;let r6=r4*r2;
 let radial=1.0+k[0]*r2+k[1]*r4+k[2]*r6;
 let du=u*radial+2.0*p[0]*u*v+p[1]*(r2+2.0*u*u)-u;
 let dv=v*radial+p[0]*(r2+2.0*v*v)+2.0*p[1]*u*v-v;
 [du,dv]}
pub fn grid_from_calibration(width:usize,height:usize,k:[f32;3],p:[f32;2])
 ->DistortionGrid{
 let mut offsets=Vec::with_capacity(width*height);
 for y in 0..height{for x in 0..width{
  let u=if width>1{(x as f32/(width-1) as f32)*2.0-1.0}else{0.0};
  let v=if height>1{(y as f32/(height-1) as f32)*2.0-1.0}else{0.0};
  let o=brown_conrady_offset(u,v,k,p);
  offsets.push([o[0]*width as f32*0.5,o[1]*height as f32*0.5]);}}
 DistortionGrid{width,height,offsets}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn identity_grid(){
  let img=Image::new(3,3,[0.2,0.4,0.6,1.0]);
  let grid=DistortionGrid::identity(3,3);
  assert_eq!(execute(&img,DistortionType::Undistort,Some(&grid)).get(1,1),
   [0.2,0.4,0.6,1.0]);
  assert_eq!(execute(&img,DistortionType::Distort,None).get(0,0),
   [0.2,0.4,0.6,1.0]);
  assert_eq!(brown_conrady_offset(0.0,0.0,[0.1,0.0,0.0],[0.0,0.0]),[0.0,0.0]);}}
