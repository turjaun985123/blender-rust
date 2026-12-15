//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_blur.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_blur.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 499;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: recursive/fast-gaussian GPU passes approximated by separable CPU kernels with the same type semantics";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeBlur";
/// UI name of the node.
pub const UI_NAME: &str = "Blur";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Blur an image, using several blur modes";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_FILTER";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "BLUR";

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
 SocketDecl{name:"Size",identifier:"Size",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Extend Bounds",identifier:"Extend Bounds",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Separable",identifier:"Separable",kind:SocketKind::Bool,direction:Direction::Input},
];
/// Panels declared by the node, in declaration order.
pub const PANELS:&[&str]=&[];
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

/// Blur type menu.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BlurType{FastGaussian,Gaussian,Bokeh,VariableSize,VariableBokeh,Bilateral}
impl BlurType{
 pub fn menu_items()->&'static[&'static str]{
  &["Fast Gaussian","Gaussian","Bokeh","Variable Size","Variable Bokeh","Bilateral"]}
 pub fn from_menu_index(i:i32)->Self{match i{
  1=>Self::Gaussian,2=>Self::Bokeh,3=>Self::VariableSize,
  4=>Self::VariableBokeh,5=>Self::Bilateral,_=>Self::FastGaussian}}
}
/// Defaults: Size (0,0), Type Fast Gaussian, Extend Bounds false,
/// Separable true. Size is in pixels per axis.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Params{pub size:[f32;2],pub blur_type:BlurType,
 pub extend_bounds:bool,pub separable:bool}
impl Default for Params{fn default()->Self{Self{size:[0.0,0.0],
 blur_type:BlurType::FastGaussian,extend_bounds:false,separable:true}}}
fn gaussian_weights(radius:i32,sigma:f32)->Vec<f32>{
 let mut w:Vec<f32>=(-radius..=radius)
  .map(|i|(-(i as f32).powi(2)/(2.0*sigma*sigma)).exp()).collect();
 let sum:f32=w.iter().sum();for v in &mut w{*v/=sum;}w}
fn box_weights(radius:i32)->Vec<f32>{
 vec![1.0/(2*radius+1) as f32;(2*radius+1) as usize]}
fn pass(image:&Image,weights:&[f32],horizontal:bool,extend:bool)->Image{
 let radius=(weights.len()/2) as i32;
 let mut out=Image::new(image.width,image.height,[0.0;4]);
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let mut acc=[0.0;4];
  for (i,w) in weights.iter().enumerate(){
   let d=i as i32-radius;
   let c=if horizontal{
     if extend{image.get_extend(x+d,y)}else{image.get(x+d,y)}}
    else if extend{image.get_extend(x,y+d)}else{image.get(x,y+d)};
   for k in 0..4{acc[k]+=c[k]*w;}}
  out.set(x as usize,y as usize,acc);}}
 out}
/// Radius derived from the size: size is the blur extent, so the
/// kernel radius is half the size (rounded).
pub fn kernel_radius(size:f32)->i32{(size.abs()*0.5).round() as i32}
pub fn execute(image:&Image,params:Params)->Image{
 if image.is_empty(){return image.clone();}
 let rx=kernel_radius(params.size[0]);let ry=kernel_radius(params.size[1]);
 if rx<=0&&ry<=0{return image.clone();}
 let weights=|r:i32|->Vec<f32>{match params.blur_type{
   BlurType::Bokeh|BlurType::VariableBokeh=>box_weights(r),
   BlurType::FastGaussian=>box_weights(r),
   _=>gaussian_weights(r,(r as f32/2.0).max(0.5))}};
 let repeats=if params.blur_type==BlurType::FastGaussian{3}else{1};
 let mut current=image.clone();
 for _ in 0..repeats{
  if rx>0{current=pass(&current,&weights(rx),true,params.extend_bounds);}
  if ry>0{current=pass(&current,&weights(ry),false,params.extend_bounds);}}
 current}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn zero_size_identity(){
  let img=Image::new(3,3,[0.3,0.3,0.3,1.0]);
  assert_eq!(execute(&img,Params::default()),img);}
 #[test]fn impulse_spreads_and_conserves(){
  let mut img=Image::new(9,1,[0.0,0.0,0.0,1.0]);img.set(4,0,[1.0,1.0,1.0,1.0]);
  let p=Params{size:[4.0,0.0],blur_type:BlurType::Gaussian,..Params::default()};
  let out=execute(&img,p);
  assert!(out.get(4,0)[0]<1.0);assert!(out.get(3,0)[0]>0.0);
  let total:f32=out.pixels.iter().map(|c|c[0]).sum();
  assert!((total-1.0).abs()<0.05);}
 #[test]fn radius_from_size(){assert_eq!(kernel_radius(10.0),5);assert_eq!(kernel_radius(0.0),0);}
}
