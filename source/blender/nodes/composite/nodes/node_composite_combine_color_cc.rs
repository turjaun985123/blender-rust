//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_combine_color.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_combine_color.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 271;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeCombineColor";
/// UI name of the node.
pub const UI_NAME: &str = "Combine Color";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Combine an image from its composite color channels";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "COMBINE_COLOR";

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
 SocketDecl{name:"Red",identifier:"Red",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Green",identifier:"Green",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Blue",identifier:"Blue",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Alpha",identifier:"Alpha",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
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

/// Color mode menu; socket names change with the mode while the
/// identifiers stay stable. The static declaration shows RGB names.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Mode{Rgb,Hsv,Hsl,Yuv,Ycbcr}
impl Mode{
 pub fn menu_items()->&'static[&'static str]{&["RGB","HSV","HSL","YUV","YCbCr"]}
 pub fn from_menu_index(i:i32)->Self{match i{
  1=>Self::Hsv,2=>Self::Hsl,3=>Self::Yuv,4=>Self::Ycbcr,_=>Self::Rgb}}
 pub fn channel_names(self)->[&'static str;3]{match self{
  Self::Rgb=>["Red","Green","Blue"],Self::Hsv=>["Hue","Saturation","Value"],
  Self::Hsl=>["Hue","Saturation","Lightness"],Self::Yuv=>["Y","U","V"],
  Self::Ycbcr=>["Y","Cb","Cr"]}}
}
pub fn hsl_to_rgb(h:f32,s:f32,l:f32,alpha:f32)->Color{
 let c=(1.0-(2.0*l-1.0).abs())*s;
 let hp=h.rem_euclid(1.0)*6.0;
 let x=c*(1.0-(hp%2.0-1.0).abs());
 let rgb=match hp as i32%6{0=>[c,x,0.0],1=>[x,c,0.0],2=>[0.0,c,x],
  3=>[0.0,x,c],4=>[x,0.0,c],_=>[c,0.0,x]};
 let m=l-c*0.5;[rgb[0]+m,rgb[1]+m,rgb[2]+m,alpha]}
/// Combine three channel values plus alpha into a color.
pub fn combine_pixel(ch:[f32;3],alpha:f32,mode:Mode)->Color{match mode{
 Mode::Rgb=>[ch[0],ch[1],ch[2],alpha],
 Mode::Hsv=>hsv_to_rgb(ch,alpha),
 Mode::Hsl=>hsl_to_rgb(ch[0],ch[1],ch[2],alpha),
 Mode::Yuv=>{let y=ch[0];[y+ch[2]/0.877,y-0.395*ch[1]-0.581*ch[2],y+ch[1]/0.492,alpha]}
 Mode::Ycbcr=>{let y=ch[0];let cb=ch[1]-0.5;let cr=ch[2]-0.5;
  [y+1.402*cr,y-0.344*cb-0.714*cr,y+1.772*cb,alpha]}}}
pub fn execute(channels:[&Mask;3],alpha:&Mask,mode:Mode)->Image{
 let w=channels.iter().map(|m|m.width).max().unwrap_or(0).max(alpha.width);
 let h=channels.iter().map(|m|m.height).max().unwrap_or(0).max(alpha.height);
 let sample=|m:&Mask,x:i32,y:i32,fallback:f32|->f32{
  if m.width==0{fallback}else{m.get(x,y)}};
 let mut out=Image::new(w,h,[0.0;4]);
 for y in 0..h as i32{for x in 0..w as i32{
  let ch=[sample(channels[0],x,y,0.0),sample(channels[1],x,y,0.0),
          sample(channels[2],x,y,0.0)];
  out.set(x as usize,y as usize,combine_pixel(ch,sample(alpha,x,y,1.0),mode));}}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn rgb_passthrough(){
  assert_eq!(combine_pixel([0.1,0.2,0.3],1.0,Mode::Rgb),[0.1,0.2,0.3,1.0]);}
 #[test]fn hsv_green(){
  let c=combine_pixel([1.0/3.0,1.0,1.0],1.0,Mode::Hsv);
  assert!(c[1]>0.99&&c[0]<0.01);}
 #[test]fn ycbcr_grey(){
  let c=combine_pixel([0.5,0.5,0.5],1.0,Mode::Ycbcr);
  assert!((c[0]-0.5).abs()<1e-6&&(c[2]-0.5).abs()<1e-6);}
 #[test]fn mode_names(){assert_eq!(Mode::Hsv.channel_names()[0],"Hue");}
}
