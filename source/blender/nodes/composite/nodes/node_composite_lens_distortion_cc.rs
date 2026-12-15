//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_lens_distortion.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_lens_distortion.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 557;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU jitter/integration sampling approximated on CPU";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeLensdist";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Lens Distortion";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Simulate distortion and dispersion from camera lenses";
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
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Distortion",identifier:"Distortion",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Dispersion",identifier:"Dispersion",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Jitter",identifier:"Jitter",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Fit",identifier:"Fit",kind:SocketKind::Bool,direction:Direction::Input},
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LensType{Radial,Horizontal}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LensSettings{pub kind:LensType,pub distortion:f32,
 pub dispersion:f32,pub jitter:bool,pub fit:bool}
impl Default for LensSettings{fn default()->Self{Self{kind:LensType::Radial,
 distortion:0.0,dispersion:0.0,jitter:false,fit:false}}}
pub const MINIMUM_DISTORTION:f32=-0.999;
impl LensSettings{pub fn clamped(mut self)->Self{
 self.distortion=self.distortion.clamp(MINIMUM_DISTORTION,1.0);
 self.dispersion=clamp01(self.dispersion);self}}
/// Radial distortion scale for a normalized distance squared:
/// 1/(1+sqrt(max(0,1-distortion*d2))) form used upstream, with
/// per-channel distortion offset by dispersion.
pub fn distortion_scale(distortion:f32,distance_squared:f32)->f32{
 1.0/(1.0+(1.0-distortion*distance_squared).max(0.0).sqrt())}
pub fn channel_distortions(s:&LensSettings)->[f32;3]{
 [s.distortion+s.dispersion,s.distortion,s.distortion-s.dispersion]}
/// Scale that fits the distorted image back inside the frame.
pub fn compute_distortion_scale(s:&LensSettings,aspect:f32)->f32{
 if !s.fit{return 1.0;}
 let d=s.distortion;
 let corner_d2=1.0+aspect*aspect;
 let scale=distortion_scale(d,corner_d2*0.25);
 if scale>0.0{1.0/scale}else{1.0}}
pub fn integration_steps(distortion:f32,dispersion:f32)->usize{
 // Heuristic: more steps for stronger distortion/dispersion.
 let strength=distortion.abs()+dispersion.abs();
 (1.0+strength*16.0).ceil().clamp(1.0,64.0) as usize}
fn jitter_offset(x:usize,y:usize,step:usize)->(f32,f32){
 // Deterministic hash jitter in -0.5..0.5.
 let mut h=(x as u32).wrapping_mul(374761393)
  ^(y as u32).wrapping_mul(668265263)
  ^(step as u32).wrapping_mul(2246822519);
 h=(h^(h>>13)).wrapping_mul(1274126177);h^=h>>16;
 let a=(h&0xffff) as f32/65535.0-0.5;
 let b=((h>>16)&0xffff) as f32/65535.0-0.5;(a,b)}
/// Map an output texel to source coordinates for one channel.
pub fn radial_map(x:f32,y:f32,w:usize,h:usize,distortion:f32,fit_scale:f32)
 ->(f32,f32){
 let center=[w as f32*0.5,h as f32*0.5];
 let larger=w.max(h) as f32;
 let rel=[(x+0.5-center[0])/larger,(y+0.5-center[1])/larger];
 let d2=(rel[0]*rel[0]+rel[1]*rel[1])*4.0;
 let scale=distortion_scale(distortion,d2)*2.0*fit_scale;
 [center[0]+rel[0]*larger*scale-0.5,center[1]+rel[1]*larger*scale-0.5]}
pub fn execute(image:&Image,settings:&LensSettings)->Image{
 let s=settings.clamped();
 if image.is_empty(){return image.clone();}
 let aspect=image.width as f32/image.height.max(1) as f32;
 let fit_scale=compute_distortion_scale(&s,aspect);
 let mut out=Image::new(image.width,image.height,[0.0,0.0,0.0,0.0]);
 match s.kind{
  LensType::Horizontal=>{
   // Horizontal-only distortion: shift x by a sine-like barrel term.
   for y in 0..image.height{for x in 0..image.width{
    let u=(x as f32+0.5)/image.width as f32*2.0-1.0;
    let shift=s.distortion*u*u*u*image.width as f32*0.25;
    let c=sample(image,x as f32+shift,y as f32,
     Interpolation::Bilinear,Extension::Clip,Extension::Clip);
    out.set(x,y,c);}}}
  LensType::Radial=>{
   let distortions=channel_distortions(&s);
   let steps=if s.jitter{integration_steps(s.distortion,s.dispersion)}else{1};
   for y in 0..image.height{for x in 0..image.width{
    let mut acc=[0.0f32;4];
    for step in 0..steps{
     let (jx,jy)=if s.jitter{jitter_offset(x,y,step)}else{(0.0,0.0)};
     for ch in 0..3{
      let (sx,sy)=radial_map(x as f32+jx,y as f32+jy,
       image.width,image.height,distortions[ch],fit_scale);
      let c=sample(image,sx,sy,Interpolation::Bilinear,
       Extension::Clip,Extension::Clip);
      acc[ch]+=c[ch];}
     let (sx,sy)=radial_map(x as f32+jx,y as f32+jy,
      image.width,image.height,s.distortion,fit_scale);
     acc[3]+=sample(image,sx,sy,Interpolation::Bilinear,
      Extension::Clip,Extension::Clip)[3];}
    let n=steps as f32;
    out.set(x,y,[acc[0]/n,acc[1]/n,acc[2]/n,acc[3]/n]);}}}}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn identity_when_zero(){
  let img=Image::new(4,4,[0.3,0.6,0.9,1.0]);
  let out=execute(&img,&LensSettings::default());
  assert!((out.get(1,1)[0]-0.3).abs()<0.05);}
 #[test]fn scale_and_steps(){
  assert!((distortion_scale(0.0,1.0)-0.5).abs()<1e-6);
  assert!(integration_steps(0.9,0.5)>integration_steps(0.0,0.0));
  assert_eq!(channel_distortions(&LensSettings{distortion:0.2,
   dispersion:0.1,..Default::default()}),[0.30000001192092896,0.2,0.1]);}}
