// Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_color_correction.cc`.
//
// Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
// conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_color_correction.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 420;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeColorCorrection";
/// UI name of the node.
pub const UI_NAME: &str = "Color Correction";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Adjust the color of an image, separately in several tonal ranges (highlights, midtones and ";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_COLOR";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "COLORCORRECTION";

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
 SocketDecl{name:"Mask",identifier:"Mask",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Saturation",identifier:"Master Saturation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Contrast",identifier:"Master Contrast",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gamma",identifier:"Master Gamma",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gain",identifier:"Master Gain",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Offset",identifier:"Master Offset",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Saturation",identifier:"Highlights Saturation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Contrast",identifier:"Highlights Contrast",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gamma",identifier:"Highlights Gamma",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gain",identifier:"Highlights Gain",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Offset",identifier:"Highlights Offset",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Saturation",identifier:"Midtones Saturation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Contrast",identifier:"Midtones Contrast",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gamma",identifier:"Midtones Gamma",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gain",identifier:"Midtones Gain",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Offset",identifier:"Midtones Offset",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Saturation",identifier:"Shadows Saturation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Contrast",identifier:"Shadows Contrast",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gamma",identifier:"Shadows Gamma",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Gain",identifier:"Shadows Gain",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Offset",identifier:"Shadows Offset",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Midtones Start",identifier:"Midtones Start",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Midtones End",identifier:"Midtones End",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Red",identifier:"Apply On Red",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Green",identifier:"Apply On Green",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Blue",identifier:"Apply On Blue",kind:SocketKind::Bool,direction:Direction::Input},
];
/// Panels declared by the node, in declaration order.
pub const PANELS:&[&str]=&["Master","Highlights","Midtones","Shadows","Tonal Range","Channels"];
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

/// One tonal range's adjustments. Defaults are neutral:
/// Saturation 1, Contrast 1, Gamma 1, Gain 1, Offset 0.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RangeParams{pub saturation:f32,pub contrast:f32,pub gamma:f32,
 pub gain:f32,pub offset:f32}
impl Default for RangeParams{fn default()->Self{Self{saturation:1.0,
 contrast:1.0,gamma:1.0,gain:1.0,offset:0.0}}}
/// Defaults: Mask 1, Midtones Start 0.2, Midtones End 0.7, channel
/// toggles all true. Ranges: Master, Shadows, Midtones, Highlights.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Params{pub mask:f32,pub master:RangeParams,pub shadows:RangeParams,
 pub midtones:RangeParams,pub highlights:RangeParams,
 pub midtones_start:f32,pub midtones_end:f32,pub channels:[bool;3]}
impl Default for Params{fn default()->Self{Self{mask:1.0,
 master:RangeParams::default(),shadows:RangeParams::default(),
 midtones:RangeParams::default(),highlights:RangeParams::default(),
 midtones_start:0.2,midtones_end:0.7,channels:[true;3]}}}
/// Tonal weights (shadows, midtones, highlights) for a level, following
/// upstream: a 0.10 margin around Midtones Start/End linearly cross-fades
/// between adjacent ranges; outside the margins exactly one range is 1.
pub fn tonal_weights(level:f32,start:f32,end:f32)->[f32;3]{
 let margin=0.10f32;let margin_divider=0.5/margin;
 let (mut shadows,mut midtones,mut highlights)=(0.0f32,0.0f32,0.0f32);
 if level<start-margin{shadows=1.0;}
 else if level<start+margin{
  midtones=((level-start)*margin_divider)+0.5;shadows=1.0-midtones;}
 else if level<end-margin{midtones=1.0;}
 else if level<end+margin{
  highlights=((level-end)*margin_divider)+0.5;midtones=1.0-highlights;}
 else{highlights=1.0;}
 [shadows,midtones,highlights]}
pub fn correct_pixel(c:Color,p:&Params)->Color{
 // Upstream combines the ranges first: each parameter is the tonal-
 // weighted sum of Shadows/Midtones/Highlights, scaled by Master
 // (Offset instead adds Master), then applied once in the order
 // saturation, contrast, gain/offset, negative clamp, gamma, mask.
 let level=(c[0]+c[1]+c[2])/3.0;
 let w=tonal_weights(level,p.midtones_start,p.midtones_end);
 let combine=|get:fn(&RangeParams)->f32|
  w[0]*get(&p.shadows)+w[1]*get(&p.midtones)+w[2]*get(&p.highlights);
 let saturation=combine(|r|r.saturation)*p.master.saturation;
 let contrast=combine(|r|r.contrast)*p.master.contrast;
 let gamma=combine(|r|r.gamma)*p.master.gamma;
 let gain=combine(|r|r.gain)*p.master.gain;
 let offset=combine(|r|r.offset)+p.master.offset;
 // Neutral combined parameters are mathematically the identity
 // (including the negative clamp and pow(c,1)); return the input
 // exactly instead of accumulating 1-ulp lerp rounding.
 if saturation==1.0&&contrast==1.0&&gamma==1.0&&gain==1.0&&offset==0.0{
  return c;}
 let luma=luminance(c);
 let mut corrected=[0.0;3];
 for i in 0..3{
  let mut v=luma+saturation*(c[i]-luma);
  v=0.5+(v-0.5)*contrast;
  v=v*gain+offset;
  // Don't allow colors to go negative (or more negative than before).
  v=c[i].min(0.0).max(v);
  // Upstream fallback_pow: negative base (or 0 with non-positive
  // exponent) keeps the pre-gamma value.
  let inverse_gamma=1.0/gamma;
  v=if v<0.0||(v==0.0&&inverse_gamma<=0.0){v}else{v.powf(inverse_gamma)};
  corrected[i]=v;}
 let mask=p.mask.min(1.0);
 let mut out=c;
 for i in 0..3{
  if p.channels[i]{out[i]=lerp(c[i],corrected[i],mask);}}
 out}
pub fn execute(image:&Image,params:Params)->Image{
 image.map_pixels(|c|correct_pixel(c,&params))}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn defaults_identity(){
  assert_eq!(correct_pixel([0.2,0.5,0.8,1.0],&Params::default()),[0.2,0.5,0.8,1.0]);}
 #[test]fn weights_sum_to_one(){
  for lum in [0.0,0.25,0.5,0.75,1.0]{
   let w=tonal_weights(lum,0.2,0.7);
   assert!((w.iter().sum::<f32>()-1.0).abs()<1e-5);}}
 #[test]fn shadow_gain_lifts_dark_only(){
  let p=Params{shadows:RangeParams{gain:2.0,..RangeParams::default()},
   ..Params::default()};
  assert!(correct_pixel([0.1,0.1,0.1,1.0],&p)[0]>0.1);
  assert!((correct_pixel([0.95,0.95,0.95,1.0],&p)[0]-0.95).abs()<0.05);}
 #[test]fn mask_zero_identity(){
  let p=Params{mask:0.0,master:RangeParams{gain:3.0,..RangeParams::default()},
   ..Params::default()};
  assert_eq!(correct_pixel([0.2,0.2,0.2,1.0],&p),[0.2,0.2,0.2,1.0]);}
}
