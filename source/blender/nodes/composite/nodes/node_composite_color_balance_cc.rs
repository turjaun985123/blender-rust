//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_color_balance.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_color_balance.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 549;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeColorBalance";
/// UI name of the node.
pub const UI_NAME: &str = "Color Balance";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Adjust color and values";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_COLOR";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "COLORBALANCE";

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
 SocketDecl{name:"Factor",identifier:"Fac",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Lift",identifier:"Base Lift",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Lift",identifier:"Color Lift",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Gamma",identifier:"Base Gamma",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gamma",identifier:"Color Gamma",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Gain",identifier:"Base Gain",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gain",identifier:"Color Gain",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Offset",identifier:"Base Offset",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Offset",identifier:"Color Offset",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Power",identifier:"Base Power",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Power",identifier:"Color Power",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Slope",identifier:"Base Slope",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Slope",identifier:"Color Slope",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Temperature",identifier:"Input Temperature",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Tint",identifier:"Input Tint",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Temperature",identifier:"Output Temperature",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Tint",identifier:"Output Tint",kind:SocketKind::Float,direction:Direction::Input},
];
/// Panels declared by the node, in declaration order.
pub const PANELS:&[&str]=&["Input","Output"];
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

/// Correction type menu.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CorrectionType{LiftGammaGain,OffsetPowerSlope,WhiteBalance}
impl CorrectionType{
 pub fn menu_items()->&'static[&'static str]{
  &["Lift/Gamma/Gain","Offset/Power/Slope","White Balance"]}
 pub fn from_menu_index(i:i32)->Self{match i{
  1=>Self::OffsetPowerSlope,2=>Self::WhiteBalance,_=>Self::LiftGammaGain}}
}
/// Defaults: Factor 1; Lift 0, Gamma 1, Gain 1; Offset 0, Power 1,
/// Slope 1; Temperature and Tint 0 for white balance.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Params{pub factor:f32,pub correction:CorrectionType,
 pub lift:Color,pub gamma:Color,pub gain:Color,
 pub offset:Color,pub power:Color,pub slope:Color,
 pub temperature:f32,pub tint:f32}
impl Default for Params{fn default()->Self{Self{factor:1.0,
 correction:CorrectionType::LiftGammaGain,
 lift:[0.0,0.0,0.0,1.0],gamma:[1.0;4],gain:[1.0;4],
 offset:[0.0,0.0,0.0,1.0],power:[1.0;4],slope:[1.0;4],
 temperature:0.0,tint:0.0}}}
/// Approximate white-balance gains from temperature/tint offsets.
pub fn white_balance_gains(temperature:f32,tint:f32)->[f32;3]{
 let t=temperature.clamp(-1.0,1.0);let g=tint.clamp(-1.0,1.0);
 [1.0+0.3*t,1.0-0.15*g,1.0-0.3*t]}
pub fn balance_pixel(c:Color,p:&Params)->Color{
 let mut out=[0.0;4];out[3]=c[3];
 let wb=white_balance_gains(p.temperature,p.tint);
 for i in 0..3{
  let v=c[i];
  let corrected=match p.correction{
   CorrectionType::LiftGammaGain=>{
    let lifted=v+p.lift[i]*(1.0-v);
    let gained=lifted*p.gain[i];
    if gained<=0.0{gained}else{gained.powf(1.0/p.gamma[i].max(1e-6))}}
   CorrectionType::OffsetPowerSlope=>{
    let v2=v*p.slope[i]+p.offset[i];
    if v2<=0.0{v2}else{v2.powf(p.power[i])}}
   CorrectionType::WhiteBalance=>v*wb[i]};
  out[i]=lerp(v,corrected,clamp01(p.factor));}
 out}
pub fn execute(image:&Image,params:Params)->Image{
 image.map_pixels(|c|balance_pixel(c,&params))}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn defaults_identity(){
  assert_eq!(balance_pixel([0.2,0.5,0.8,1.0],&Params::default()),[0.2,0.5,0.8,1.0]);}
 #[test]fn factor_zero_identity(){
  let p=Params{factor:0.0,gain:[2.0;4],..Params::default()};
  assert_eq!(balance_pixel([0.2,0.5,0.8,1.0],&p),[0.2,0.5,0.8,1.0]);}
 #[test]fn gain_scales(){
  let p=Params{gain:[2.0,1.0,1.0,1.0],..Params::default()};
  assert!((balance_pixel([0.25,0.5,0.5,1.0],&p)[0]-0.5).abs()<1e-6);}
 #[test]fn warm_temperature_boosts_red(){
  let g=white_balance_gains(1.0,0.0);assert!(g[0]>1.0&&g[2]<1.0);}
 #[test]fn offset_power_slope(){
  let p=Params{correction:CorrectionType::OffsetPowerSlope,
   slope:[2.0;4],..Params::default()};
  assert!((balance_pixel([0.25,0.0,0.0,1.0],&p)[0]-0.5).abs()<1e-6);}
}
