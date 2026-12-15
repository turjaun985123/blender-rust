// Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_bokeh_image.cc`.
//
// Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
// conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_bokeh_image.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 136;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeBokehImage";
/// UI name of the node.
pub const UI_NAME: &str = "Bokeh Image";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Generate image with bokeh shape for use with the Bokeh Blur filter node";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_INPUT";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "BOKEHIMAGE";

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
 SocketDecl{name:"Flaps",identifier:"Flaps",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Angle",identifier:"Angle",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Roundness",identifier:"Roundness",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Catadioptric Size",identifier:"Catadioptric Size",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Color Shift",identifier:"Color Shift",kind:SocketKind::Float,direction:Direction::Input},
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

/// Upstream defaults/ranges: Flaps 5 in [3,24], Angle 0, Roundness 0,
/// Catadioptric Size 0, Color Shift 0 in [-1,1] (positive shifts toward
/// blue, negative toward red); domain is 512x512. Output is a square
/// bokeh kernel image.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Params{pub flaps:i32,pub angle:f32,pub roundness:f32,
 pub catadioptric_size:f32,pub color_shift:f32,pub image_size:usize}
impl Default for Params{fn default()->Self{Self{flaps:5,angle:0.0,roundness:0.0,
 catadioptric_size:0.0,color_shift:0.0,image_size:512}}}
impl Params{pub fn sanitized(self)->Self{Self{
 flaps:self.flaps.clamp(3,24),angle:self.angle,
 roundness:clamp01(self.roundness),
 catadioptric_size:clamp01(self.catadioptric_size),
 color_shift:self.color_shift.clamp(-1.0,1.0),
 image_size:self.image_size.clamp(1,4096)}}}
/// Radius of the aperture boundary at angle `theta` (unit disc = 1):
/// blends the polygon (flaps) radius with the circle by roundness.
/// Upstream orients the polygon so the second vertex lies on the
/// positive y axis (rotation offset pi/2 - exterior_angle), putting
/// flat-edge midpoints at pi/2 - sector/2 + k*sector; for 6 flaps a
/// flat midpoint lies on the +x axis, so the radius at theta=0 is the
/// apothem cos(pi/6), not the circumradius.
pub fn aperture_radius(theta:f32,flaps:i32,roundness:f32)->f32{
 let n=flaps.max(3) as f32;
 let sector=std::f32::consts::TAU/n;
 let flat_midpoint=std::f32::consts::FRAC_PI_2-sector*0.5;
 let local=(theta-flat_midpoint+sector*0.5).rem_euclid(sector)-sector*0.5;
 let polygon=(sector*0.5).cos()/local.cos().max(1e-6);
 lerp(polygon,1.0,clamp01(roundness))}
pub fn execute(params:Params)->Image{
 let p=params.sanitized();
 let size=p.image_size;
 let mut out=Image::new(size,size,[0.0;4]);
 let half=size as f32*0.5;
 for y in 0..size{for x in 0..size{
  let u=(x as f32+0.5-half)/half;let v=(y as f32+0.5-half)/half;
  let r=(u*u+v*v).sqrt();
  // Upstream vertex angles decrease with Angle, so sample at theta+angle.
  let theta=v.atan2(u)+p.angle;
  let boundary=aperture_radius(theta,p.flaps,p.roundness);
  let inner=p.catadioptric_size*boundary;
  let value=if r<=boundary&&r>=inner{1.0}else{0.0};
  // Positive Color Shift moves toward blue (red shrinks), negative to red.
  let shift=-p.color_shift*0.1*r;
  out.set(x,y,[clamp01(value+shift),value,clamp01(value-shift),value]);}}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn round_aperture_is_disc(){
  assert!((aperture_radius(0.3,6,1.0)-1.0).abs()<1e-6);}
 #[test]fn polygon_radius_below_circle_at_flat(){
  let r=aperture_radius(0.0,6,0.0);
  assert!(r<1.0&&r>0.8);}
 #[test]fn center_filled_corner_empty(){
  let img=execute(Params{image_size:32,..Params::default()});
  assert_eq!(img.get(16,16)[3],1.0);assert_eq!(img.get(0,0)[3],0.0);}
 #[test]fn catadioptric_hollows_center(){
  let img=execute(Params{image_size:32,catadioptric_size:0.5,..Params::default()});
  assert_eq!(img.get(16,16)[3],0.0);}
}
