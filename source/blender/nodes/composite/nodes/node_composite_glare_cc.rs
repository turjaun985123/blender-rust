//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_glare.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_glare.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2847;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: FFT convolution, ghost/streak/sun-beam kernels approximated; highlights extraction and bloom/fog/star stand-ins";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeGlare";
/// UI name of the node.
pub const UI_NAME: &str = "Glare";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Add lens flares, fog and glows around bright parts of the image";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_FILTER";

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
 SocketDecl{name:"Glare",identifier:"Glare",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Highlights",identifier:"Highlights",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Quality",identifier:"Quality",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Threshold",identifier:"Highlights Threshold",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Smoothness",identifier:"Highlights Smoothness",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Clamp",identifier:"Clamp Highlights",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Maximum",identifier:"Maximum Highlights",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Strength",identifier:"Strength",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Saturation",identifier:"Saturation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Tint",identifier:"Tint",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Size",identifier:"Size",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Streaks",identifier:"Streaks",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Streaks Angle",identifier:"Streaks Angle",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Iterations",identifier:"Iterations",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Fade",identifier:"Fade",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Color Modulation",identifier:"Color Modulation",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Diagonal",identifier:"Diagonal Star",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Sun Position",identifier:"Sun Position",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Jitter",identifier:"Jitter",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Kernel Data Type",identifier:"Kernel Data Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Kernel",identifier:"Float Kernel",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Kernel",identifier:"Color Kernel",kind:SocketKind::Color,direction:Direction::Input},
];
/// RNA property / storage names exposed in the node layout.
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
 pub fn get_extend(&self,x:i32,y:i32)->f32{
  if self.width==0||self.height==0{return 0.0;}
  let cx=x.clamp(0,self.width as i32-1);let cy=y.clamp(0,self.height as i32-1);
  self.data[cy as usize*self.width+cx as usize]}
}
pub fn clamp01(v:f32)->f32{v.clamp(0.0,1.0)}
pub fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn lerp_color(a:Color,b:Color,t:f32)->Color{
 [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t),lerp(a[3],b[3],t)]}
pub fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GlareType{Bloom,Ghosts,Streaks,FogGlow,SimpleStar,SunBeams,Kernel}
pub const TYPE_ITEMS:&[(GlareType,&str,&str)]=&[
 (GlareType::Bloom,"BLOOM","Bloom"),(GlareType::Ghosts,"GHOSTS","Ghosts"),
 (GlareType::Streaks,"STREAKS","Streaks"),(GlareType::FogGlow,"FOG_GLOW","Fog Glow"),
 (GlareType::SimpleStar,"SIMPLE_STAR","Simple Star"),
 (GlareType::SunBeams,"SUN_BEAMS","Sun Beams"),(GlareType::Kernel,"KERNEL","Kernel")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GlareQuality{High,Medium,Low}
pub const QUALITY_ITEMS:&[(GlareQuality,&str,&str)]=&[
 (GlareQuality::High,"HIGH","High"),(GlareQuality::Medium,"MEDIUM","Medium"),
 (GlareQuality::Low,"LOW","Low")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum KernelDataType{Float,Color}
/// Defaults: Type=Streaks, Quality=Medium, Threshold=1, Smoothness=0.1,
/// Clamp=false, Maximum=10, Strength=1, Saturation=1, Tint=white,
/// Streaks=4, Fade=0.9, Color Modulation=0.25, Diagonal=true,
/// Sun Position=(0.5,0.5), Kernel Data Type=Float.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct GlareParams{pub kind:GlareType,pub quality:GlareQuality,
 pub threshold:f32,pub smoothness:f32,pub clamp:bool,pub maximum:f32,
 pub strength:f32,pub saturation:f32,pub tint:Color,pub size:f32,
 pub streaks:i32,pub streaks_angle:f32,pub iterations:i32,pub fade:f32,
 pub color_modulation:f32,pub diagonal:bool,pub sun_position:[f32;2],
 pub jitter:f32,pub kernel_data_type:KernelDataType}
impl Default for GlareParams{fn default()->Self{Self{
 kind:GlareType::Streaks,quality:GlareQuality::Medium,threshold:1.0,
 smoothness:0.1,clamp:false,maximum:10.0,strength:1.0,saturation:1.0,
 tint:[1.0;4],size:1.0,streaks:4,streaks_angle:0.0,iterations:3,fade:0.9,
 color_modulation:0.25,diagonal:true,sun_position:[0.5,0.5],jitter:0.0,
 kernel_data_type:KernelDataType::Float}}}
impl GlareQuality{pub fn downsample(self)->usize{match self{
 GlareQuality::High=>1,GlareQuality::Medium=>2,GlareQuality::Low=>4}}}
/// Highlights: pixels brighter than threshold, soft-kneed by smoothness,
/// optionally clamped to maximum brightness.
pub fn extract_highlights(image:&Image,params:&GlareParams)->Image{
 image.map_pixels(|c|{
  let lum=luminance(c);
  let knee=(params.smoothness.max(0.0)*params.threshold.max(0.0)).max(1e-6);
  let t=clamp01((lum-params.threshold+knee)/(2.0*knee));
  let mut out=[c[0]*t,c[1]*t,c[2]*t,c[3]];
  if params.clamp{
   let m=out[0].max(out[1]).max(out[2]);
   if m>params.maximum&&m>0.0{
    let s=params.maximum/m;out[0]*=s;out[1]*=s;out[2]*=s;}}
  out})
}
pub fn box_blur(image:&Image,r:i32)->Image{
 let mut out=Image::new(image.width,image.height,[0.0;4]);
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let mut acc=[0.0;4];let mut n=0.0;
  for dy in -r..=r{for dx in -r..=r{let c=image.get_extend(x+dx,y+dy);
   for i in 0..4{acc[i]+=c[i];}n+=1.0;}}
  for i in 0..4{acc[i]/=n;}out.set(x as usize,y as usize,acc);}}
 out
}
/// Directional streak accumulation from highlights along `angle`.
pub fn streaks(highlights:&Image,count:i32,angle:f32,fade:f32,length:i32)->Image{
 let mut out=Image::new(highlights.width,highlights.height,[0.0;4]);
 for s in 0..count.max(1){
  let a=angle+std::f32::consts::TAU*s as f32/count.max(1) as f32;
  let (dx,dy)=(a.cos(),a.sin());
  for y in 0..highlights.height as i32{for x in 0..highlights.width as i32{
   let mut acc=[0.0;4];let mut w=1.0;let mut wsum=0.0;
   for step in 0..=length{
    let c=highlights.get_extend(x+(dx*step as f32).round() as i32,
     y+(dy*step as f32).round() as i32);
    for i in 0..3{acc[i]+=c[i]*w;}wsum+=w;w*=fade.clamp(0.0,1.0);}
   let cur=out.get(x,y);
   out.set(x as usize,y as usize,
    [cur[0]+acc[0]/wsum.max(1.0),cur[1]+acc[1]/wsum.max(1.0),
     cur[2]+acc[2]/wsum.max(1.0),1.0]);}}}
 out
}
fn finish_glare(raw:&Image,params:&GlareParams)->Image{
 raw.map_pixels(|c|{
  let lum=luminance(c);let sat=params.saturation.clamp(0.0,1.0);
  let mut out=[0.0;4];
  for i in 0..3{
   out[i]=lerp(lum,c[i],sat)*params.tint[i]*params.strength.clamp(0.0,1.0);}
  out[3]=c[3];out})
}
pub struct GlareOutput{pub image:Image,pub glare:Image,pub highlights:Image}
pub fn execute(image:&Image,params:GlareParams)->GlareOutput{
 let highlights=extract_highlights(image,&params);
 let radius=((params.size.max(0.0)*4.0) as i32).max(1);
 let raw=match params.kind{
  GlareType::Bloom|GlareType::FogGlow|GlareType::Kernel=>{
   let mut acc=highlights.clone();
   for i in 0..params.iterations.max(1){
    acc=box_blur(&acc,radius*(i+1));}
   acc}
  GlareType::Streaks=>streaks(&highlights,params.streaks,
   params.streaks_angle,params.fade,radius*4),
  GlareType::SimpleStar=>{
   let base=if params.diagonal{std::f32::consts::FRAC_PI_4}else{0.0};
   streaks(&highlights,4,base,params.fade,radius*4)}
  GlareType::Ghosts=>{
   // Mirrored, dimmed highlights about the image center.
   let mut out=Image::new(image.width,image.height,[0.0;4]);
   for y in 0..image.height{for x in 0..image.width{
    let c=highlights.get(image.width as i32-1-x as i32,
     image.height as i32-1-y as i32);
    out.set(x,y,[c[0]*0.5,c[1]*0.5,c[2]*0.5,1.0]);}}
   box_blur(&out,radius)}
  GlareType::SunBeams=>streaks(&highlights,8,0.0,0.95,radius*6)};
 let glare=finish_glare(&raw,&params);
 let mut combined=image.clone();
 for i in 0..combined.pixels.len(){
  for k in 0..3{combined.pixels[i][k]+=glare.pixels[i][k];}}
 GlareOutput{image:combined,glare,highlights}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn highlights_threshold(){
  let img=Image::new(3,3,[2.0,2.0,2.0,1.0]);
  let p=GlareParams{kind:GlareType::Bloom,..Default::default()};
  let out=execute(&img,p);
  assert!(out.highlights.get(1,1)[0]>0.0);
  assert!(out.image.get(1,1)[0]>=2.0);
  let dark=Image::new(3,3,[0.1,0.1,0.1,1.0]);
  assert_eq!(extract_highlights(&dark,&p).get(1,1)[0],0.0);}}
