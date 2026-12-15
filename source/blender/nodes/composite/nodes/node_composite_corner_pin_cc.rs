//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_corner_pin.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_corner_pin.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 473;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeCornerPin";
/// UI name of the node.
pub const UI_NAME: &str = "Corner Pin";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Plane warp transformation using explicit corner values";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_DISTORT";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "CORNERPIN";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Font,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage or a mode, are represented by their
/// static declaration entries).
pub const SOCKETS:&[SocketDecl]=&[
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Plane",identifier:"Plane",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Upper Left",identifier:"Upper Left",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Upper Right",identifier:"Upper Right",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Lower Left",identifier:"Lower Left",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Lower Right",identifier:"Lower Right",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Interpolation",identifier:"Interpolation",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Extension X",identifier:"Extension X",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Extension Y",identifier:"Extension Y",kind:SocketKind::Menu,direction:Direction::Input},
];
/// Panels declared by the node, in declaration order.
pub const PANELS:&[&str]=&["Sampling"];
/// RNA property names defined by the node itself.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(identifier:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.identifier==identifier&&s.direction==direction)}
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
  if self.is_empty(){return [0.0;4];}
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
 pub fn map<F:Fn(f32)->f32>(&self,f:F)->Mask{
  Mask{width:self.width,height:self.height,data:self.data.iter().map(|v|f(*v)).collect()}}
}
pub fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn lerp_color(a:Color,b:Color,t:f32)->Color{
 [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t),lerp(a[3],b[3],t)]}
pub fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}
pub fn premultiply(c:Color)->Color{[c[0]*c[3],c[1]*c[3],c[2]*c[3],c[3]]}
pub fn unpremultiply(c:Color)->Color{
 if c[3]<=0.0{[0.0,0.0,0.0,c[3]]}else{[c[0]/c[3],c[1]/c[3],c[2]/c[3],c[3]]}}
/// RGB -> HSV, hue in [0,1).
pub fn rgb_to_hsv(c:Color)->[f32;3]{
 let mx=c[0].max(c[1]).max(c[2]);let mn=c[0].min(c[1]).min(c[2]);let d=mx-mn;
 let h=if d<=0.0{0.0}else if mx==c[0]{((c[1]-c[2])/d).rem_euclid(6.0)/6.0}
  else if mx==c[1]{((c[2]-c[0])/d+2.0)/6.0}else{((c[0]-c[1])/d+4.0)/6.0};
 let s=if mx<=0.0{0.0}else{d/mx};[h,s,mx]}
pub fn hsv_to_rgb(hsv:[f32;3],alpha:f32)->Color{
 let h=hsv[0].rem_euclid(1.0)*6.0;let s=hsv[1];let v=hsv[2];
 let i=h.floor();let f=h-i;let p=v*(1.0-s);let q=v*(1.0-s*f);let t=v*(1.0-s*(1.0-f));
 let rgb=match i as i32%6{0=>[v,t,p],1=>[q,v,p],2=>[p,v,t],3=>[p,q,v],4=>[t,p,v],_=>[v,p,q]};
 [rgb[0],rgb[1],rgb[2],alpha]}

/// Interpolation menu.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Interpolation{Nearest,Bilinear,Bicubic}
impl Interpolation{
 pub fn menu_items()->&'static[&'static str]{&["Nearest","Bilinear","Bicubic"]}
 pub fn from_menu_index(i:i32)->Self{match i{
  0=>Self::Nearest,2=>Self::Bicubic,_=>Self::Bilinear}}
}
/// Extension menu (per axis).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Extension{Clip,Extend,Repeat}
impl Extension{
 pub fn menu_items()->&'static[&'static str]{&["Clip","Extend","Repeat"]}
 pub fn from_menu_index(i:i32)->Self{match i{
  1=>Self::Extend,2=>Self::Repeat,_=>Self::Clip}}
}
/// Corner positions in normalized image space. Defaults form the
/// unit square; Interpolation Bilinear, Extension Clip.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Params{pub upper_left:[f32;2],pub upper_right:[f32;2],
 pub lower_left:[f32;2],pub lower_right:[f32;2],
 pub interpolation:Interpolation,pub extension_x:Extension,pub extension_y:Extension}
impl Default for Params{fn default()->Self{Self{
 upper_left:[0.0,1.0],upper_right:[1.0,1.0],
 lower_left:[0.0,0.0],lower_right:[1.0,0.0],
 interpolation:Interpolation::Bilinear,
 extension_x:Extension::Clip,extension_y:Extension::Clip}}}
/// Solve the homography mapping the unit square corners to the quad.
/// Returns row-major 3x3 with h[8]=1, or None for a degenerate quad.
pub fn homography(p:&Params)->Option<[f32;9]>{
 let dst=[p.lower_left,p.lower_right,p.upper_right,p.upper_left];
 let src=[[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]];
 let mut a=[[0.0f32;9];8];
 for i in 0..4{
  let (x,y)=(src[i][0],src[i][1]);let (u,v)=(dst[i][0],dst[i][1]);
  a[2*i]=[x,y,1.0,0.0,0.0,0.0,-u*x,-u*y,u];
  a[2*i+1]=[0.0,0.0,0.0,x,y,1.0,-v*x,-v*y,v];}
 for col in 0..8{
  let pivot=(col..8).max_by(|&r1,&r2|a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap())?;
  if a[pivot][col].abs()<1e-9{return None;}
  a.swap(col,pivot);
  let d=a[col][col];
  for j in col..9{a[col][j]/=d;}
  for r in 0..8{if r!=col{let f=a[r][col];
   for j in col..9{a[r][j]-=f*a[col][j];}}}}
 Some([a[0][8],a[1][8],a[2][8],a[3][8],a[4][8],a[5][8],a[6][8],a[7][8],1.0])}
pub fn apply_homography(h:&[f32;9],x:f32,y:f32)->[f32;2]{
 let w=h[6]*x+h[7]*y+h[8];
 [(h[0]*x+h[1]*y+h[2])/w,(h[3]*x+h[4]*y+h[5])/w]}
fn invert_homography(h:&[f32;9])->Option<[f32;9]>{
 let det=h[0]*(h[4]*h[8]-h[5]*h[7])-h[1]*(h[3]*h[8]-h[5]*h[6])
        +h[2]*(h[3]*h[7]-h[4]*h[6]);
 if det.abs()<1e-12{return None;}
 let inv=1.0/det;
 Some([(h[4]*h[8]-h[5]*h[7])*inv,(h[2]*h[7]-h[1]*h[8])*inv,(h[1]*h[5]-h[2]*h[4])*inv,
       (h[5]*h[6]-h[3]*h[8])*inv,(h[0]*h[8]-h[2]*h[6])*inv,(h[2]*h[3]-h[0]*h[5])*inv,
       (h[3]*h[7]-h[4]*h[6])*inv,(h[1]*h[6]-h[0]*h[7])*inv,(h[0]*h[4]-h[1]*h[3])*inv])}
fn extend_coord(t:f32,ext:Extension)->Option<f32>{match ext{
 Extension::Clip=>if (0.0..=1.0).contains(&t){Some(t)}else{None},
 Extension::Extend=>Some(t.clamp(0.0,1.0)),
 Extension::Repeat=>Some(t.rem_euclid(1.0))}}
/// Warp the image into the corner quad; also returns the plane mask.
pub fn execute(image:&Image,params:Params)->(Image,Mask){
 let mut out=Image::new(image.width,image.height,[0.0;4]);
 let mut plane=Mask::new(image.width,image.height,0.0);
 let Some(h)=homography(&params) else{return (out,plane)};
 let Some(inv)=invert_homography(&h) else{return (out,plane)};
 for y in 0..image.height{for x in 0..image.width{
  let u=(x as f32+0.5)/image.width as f32;
  let v=1.0-(y as f32+0.5)/image.height as f32;
  let src=apply_homography(&inv,u,v);
  let inside=(0.0..=1.0).contains(&src[0])&&(0.0..=1.0).contains(&src[1]);
  plane.data[y*image.width+x]=if inside{1.0}else{0.0};
  let (Some(su),Some(sv))=(extend_coord(src[0],params.extension_x),
                           extend_coord(src[1],params.extension_y)) else{continue};
  let px=su*image.width as f32-0.5;
  let py=(1.0-sv)*image.height as f32-0.5;
  let c=match params.interpolation{
   Interpolation::Nearest=>image.get_extend(px.round() as i32,py.round() as i32),
   _=>image.sample_bilinear(px,py)};
  out.set(x,y,c);}}
 (out,plane)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn identity_quad(){
  let img=Image::new(8,8,[0.3,0.6,0.9,1.0]);
  let (out,plane)=execute(&img,Params::default());
  assert_eq!(out.get(4,4),[0.3,0.6,0.9,1.0]);
  assert_eq!(plane.get(4,4),1.0);}
 #[test]fn homography_maps_corners(){
  let p=Params{upper_left:[0.25,0.75],..Params::default()};
  let h=homography(&p).unwrap();
  let c=apply_homography(&h,0.0,1.0);
  assert!((c[0]-0.25).abs()<1e-5&&(c[1]-0.75).abs()<1e-5);}
 #[test]fn shrunk_quad_masks_outside(){
  let img=Image::new(10,10,[1.0;4]);
  let p=Params{upper_left:[0.25,0.75],upper_right:[0.75,0.75],
   lower_left:[0.25,0.25],lower_right:[0.75,0.25],..Params::default()};
  let (out,plane)=execute(&img,p);
  assert_eq!(plane.get(0,0),0.0);assert_eq!(out.get(0,0),[0.0;4]);
  assert_eq!(plane.get(5,5),1.0);}
}
