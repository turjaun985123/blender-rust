//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_plane_track_deform.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_plane_track_deform.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 481;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: movie-clip plane-track data-block and motion-blur subframe sampling omitted; corners supplied by caller";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodePlaneTrackDeform";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Plane Track Deform";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Replace flat planes in footage by another image, detected by plane tracks from motion tracking";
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
 SocketDecl{name:"Plane",identifier:"Plane",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Motion Blur",identifier:"Motion Blur",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Samples",identifier:"Motion Blur Samples",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Shutter",identifier:"Motion Blur Shutter",kind:SocketKind::Float,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["clip", "tracking_object", "plane_track"];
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

/// Plane track corners in normalized image coordinates, order:
/// bottom-left, bottom-right, top-right, top-left.
pub type Corners=[[f32;2];4];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PlaneTrackSettings{pub motion_blur:bool,pub samples:i32,
 pub shutter:f32}
impl Default for PlaneTrackSettings{fn default()->Self{Self{
 motion_blur:false,samples:16,shutter:0.5}}}
impl PlaneTrackSettings{pub fn clamped(mut self)->Self{
 self.samples=self.samples.clamp(1,64);
 self.shutter=self.shutter.clamp(0.0,1.0);self}}
/// Solve the 3x3 homography mapping unit square corners
/// (0,0),(1,0),(1,1),(0,1) to `corners` (Gaussian elimination).
pub fn homography_from_corners(corners:Corners)->Option<[[f32;3];3]>{
 let src=[[0.0f32,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]];
 // 8 equations, unknowns h0..h7 with h8=1.
 let mut a=[[0.0f64;9];8];
 for i in 0..4{
  let (x,y)=(src[i][0] as f64,src[i][1] as f64);
  let (u,v)=(corners[i][0] as f64,corners[i][1] as f64);
  a[2*i]=[x,y,1.0,0.0,0.0,0.0,-u*x,-u*y,u];
  a[2*i+1]=[0.0,0.0,0.0,x,y,1.0,-v*x,-v*y,v];}
 for col in 0..8{
  let mut pivot=col;
  for row in col+1..8{if a[row][col].abs()>a[pivot][col].abs(){pivot=row;}}
  if a[pivot][col].abs()<1e-12{return None;}
  a.swap(col,pivot);
  let div=a[col][col];
  for j in col..9{a[col][j]/=div;}
  for row in 0..8{if row!=col{let factor=a[row][col];
   for j in col..9{a[row][j]-=factor*a[col][j];}}}}
 let h:Vec<f32>=(0..8).map(|i|a[i][8] as f32).collect();
 Some([[h[0],h[1],h[2]],[h[3],h[4],h[5]],[h[6],h[7],1.0]])}
pub fn apply_homography(h:[[f32;3];3],x:f32,y:f32)->[f32;2]{
 let w=h[2][0]*x+h[2][1]*y+h[2][2];
 if w.abs()<1e-12{return [x,y];}
 [(h[0][0]*x+h[0][1]*y+h[0][2])/w,(h[1][0]*x+h[1][1]*y+h[1][2])/w]}
pub fn invert3(m:[[f32;3];3])->Option<[[f32;3];3]>{
 let det=m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
  -m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
  +m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
 if det.abs()<1e-12{return None;}
 let inv=1.0/det;
 Some([
  [(m[1][1]*m[2][2]-m[1][2]*m[2][1])*inv,
   (m[0][2]*m[2][1]-m[0][1]*m[2][2])*inv,
   (m[0][1]*m[1][2]-m[0][2]*m[1][1])*inv],
  [(m[1][2]*m[2][0]-m[1][0]*m[2][2])*inv,
   (m[0][0]*m[2][2]-m[0][2]*m[2][0])*inv,
   (m[0][2]*m[1][0]-m[0][0]*m[1][2])*inv],
  [(m[1][0]*m[2][1]-m[1][1]*m[2][0])*inv,
   (m[0][1]*m[2][0]-m[0][0]*m[2][1])*inv,
   (m[0][0]*m[1][1]-m[0][1]*m[1][0])*inv]])}
/// Point-in-quad test for the Plane output mask.
pub fn point_in_corners(p:[f32;2],corners:Corners)->bool{
 let mut sign=0.0f32;
 for i in 0..4{
  let a=corners[i];let b=corners[(i+1)%4];
  let cross=(b[0]-a[0])*(p[1]-a[1])-(b[1]-a[1])*(p[0]-a[0]);
  if cross!=0.0{
   if sign==0.0{sign=cross;}
   else if (cross<0.0)!=(sign<0.0){return false;}}}
 true}
#[derive(Clone,Debug,PartialEq)]
pub struct PlaneTrackOutput{pub image:Image,pub plane:Vec<f32>}
/// Warp the input image onto the tracked plane; Plane output is 1
/// inside the quad, 0 outside. Without corners, image passes
/// through and plane is empty.
pub fn execute(image:&Image,corners:Option<Corners>)->PlaneTrackOutput{
 let Some(corners)=corners else{
  return PlaneTrackOutput{image:image.clone(),plane:vec![]}};
 let Some(h)=homography_from_corners(corners) else{
  return PlaneTrackOutput{image:image.clone(),
   plane:vec![0.0;image.pixels.len()]}};
 let Some(inv)=invert3(h) else{
  return PlaneTrackOutput{image:image.clone(),
   plane:vec![0.0;image.pixels.len()]}};
 let (w,hh)=(image.width,image.height);
 let mut plane=vec![0.0f32;w*hh];
 let out=warp(image,w,hh,|x,y|{
  let u=(x+0.5)/w.max(1) as f32;let v=(y+0.5)/hh.max(1) as f32;
  let src=apply_homography(inv,u,v);
  (src[0]*w as f32-0.5,src[1]*hh as f32-0.5)},
  Interpolation::Bilinear,Extension::Clip,Extension::Clip);
 for y in 0..hh{for x in 0..w{
  let p=[(x as f32+0.5)/w.max(1) as f32,(y as f32+0.5)/hh.max(1) as f32];
  plane[y*w+x]=if point_in_corners(p,corners){1.0}else{0.0};}}
 PlaneTrackOutput{image:out,plane}}
/// Motion blur: average warps over subframe corner sets.
pub fn execute_motion_blur(image:&Image,corner_sets:&[Corners],
 settings:&PlaneTrackSettings)->PlaneTrackOutput{
 let s=settings.clamped();
 if !s.motion_blur||corner_sets.is_empty(){
  return execute(image,corner_sets.first().copied());}
 let take=(s.samples as usize).min(corner_sets.len()).max(1);
 let mut acc=execute(image,Some(corner_sets[0]));
 for corners in &corner_sets[1..take]{
  let frame=execute(image,Some(*corners));
  for (a,b) in acc.image.pixels.iter_mut().zip(frame.image.pixels.iter()){
   for i in 0..4{a[i]+=b[i];}}
  for (a,b) in acc.plane.iter_mut().zip(frame.plane.iter()){*a+=*b;}}
 let n=take as f32;
 for p in acc.image.pixels.iter_mut(){for i in 0..4{p[i]/=n;}}
 for v in acc.plane.iter_mut(){*v/=n;}
 acc}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn identity_corners(){
  let corners=[[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]];
  let h=homography_from_corners(corners).unwrap();
  assert_eq!(apply_homography(h,0.25,0.75),[0.25,0.75]);
  let img=Image::new(2,2,[1.0,0.0,0.0,1.0]);
  let out=execute(&img,Some(corners));
  assert_eq!(out.plane,vec![1.0;4]);
  assert!(point_in_corners([0.5,0.5],corners));
  assert!(!point_in_corners([1.5,0.5],corners));}}
