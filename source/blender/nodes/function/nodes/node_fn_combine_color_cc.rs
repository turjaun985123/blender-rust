//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_combine_color.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_combine_color.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 164;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeCombineColor";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Combine Color";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Combine four channels into a single color, based on a particular color model";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage, are represented by their static
/// declaration entries).
pub const SOCKETS:&[SocketDecl]=&[
 SocketDecl{name:"Red",identifier:"Red",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Green",identifier:"Green",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Blue",identifier:"Blue",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Alpha",identifier:"Alpha",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Color",identifier:"Color",kind:SocketKind::Color,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["mode"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

pub type Color=[f32;4];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ColorMode{Rgb,Hsv,Hsl}
pub fn hsv_to_rgb(h:f32,s:f32,v:f32)->[f32;3]{
 let h=h.rem_euclid(1.0)*6.0;let c=v*s;
 let x=c*(1.0-(h%2.0-1.0).abs());let m=v-c;
 let (r,g,b)=match h as i32{0=>(c,x,0.0),1=>(x,c,0.0),2=>(0.0,c,x),
  3=>(0.0,x,c),4=>(x,0.0,c),_=>(c,0.0,x)};
 [r+m,g+m,b+m]}
pub fn rgb_to_hsv(r:f32,g:f32,b:f32)->[f32;3]{
 let max=r.max(g).max(b);let min=r.min(g).min(b);let d=max-min;
 let h=if d<1e-12{0.0}
  else if max==r{((g-b)/d).rem_euclid(6.0)}
  else if max==g{(b-r)/d+2.0}else{(r-g)/d+4.0};
 let s=if max<1e-12{0.0}else{d/max};
 [h/6.0,s,max]}
pub fn hsl_to_rgb(h:f32,s:f32,l:f32)->[f32;3]{
 let c=(1.0-(2.0*l-1.0).abs())*s;
 let hp=h.rem_euclid(1.0)*6.0;
 let x=c*(1.0-(hp%2.0-1.0).abs());let m=l-c/2.0;
 let (r,g,b)=match hp as i32{0=>(c,x,0.0),1=>(x,c,0.0),2=>(0.0,c,x),
  3=>(0.0,x,c),4=>(x,0.0,c),_=>(c,0.0,x)};
 [r+m,g+m,b+m]}
pub fn rgb_to_hsl(r:f32,g:f32,b:f32)->[f32;3]{
 let max=r.max(g).max(b);let min=r.min(g).min(b);let d=max-min;
 let l=(max+min)/2.0;
 let h=if d<1e-12{0.0}
  else if max==r{((g-b)/d).rem_euclid(6.0)}
  else if max==g{(b-r)/d+2.0}else{(r-g)/d+4.0};
 let s=if d<1e-12{0.0}else{d/(1.0-(2.0*l-1.0).abs()).max(1e-12)};
 [h/6.0,s.clamp(0.0,1.0),l]}

/// Channel labels depend on mode: RGB=(R,G,B), HSV=(H,S,V), HSL=(H,S,L).
pub fn channel_labels(mode:ColorMode)->[&'static str;4]{match mode{
 ColorMode::Rgb=>["Red","Green","Blue","Alpha"],
 ColorMode::Hsv=>["Hue","Saturation","Value","Alpha"],
 ColorMode::Hsl=>["Hue","Saturation","Lightness","Alpha"]}}
pub fn execute(mode:ColorMode,a:f32,b:f32,c:f32,alpha:f32)->Color{
 let rgb=match mode{ColorMode::Rgb=>[a,b,c],
  ColorMode::Hsv=>hsv_to_rgb(a,b,c),ColorMode::Hsl=>hsl_to_rgb(a,b,c)};
 [rgb[0],rgb[1],rgb[2],alpha]}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn combine(){
  assert_eq!(execute(ColorMode::Rgb,0.1,0.2,0.3,1.0),[0.1,0.2,0.3,1.0]);
  let red=execute(ColorMode::Hsv,0.0,1.0,1.0,1.0);
  assert!((red[0]-1.0).abs()<1e-6&&red[1].abs()<1e-6);
  let grey=execute(ColorMode::Hsl,0.0,0.0,0.5,1.0);
  assert!((grey[0]-0.5).abs()<1e-6);}
}
