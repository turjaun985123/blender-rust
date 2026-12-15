//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_kuwahara.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_kuwahara.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 878;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU anisotropic tensor/sector shader approximated on CPU; exact upstream weighting omitted";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeKuwahara";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Kuwahara";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Apply smoothing filter that preserves edges, for stylized and painterly effects";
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
 SocketDecl{name:"Size",identifier:"Size",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Type",identifier:"Type",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Uniformity",identifier:"Uniformity",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Sharpness",identifier:"Sharpness",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Eccentricity",identifier:"Eccentricity",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"High Precision",identifier:"High Precision",kind:SocketKind::Bool,direction:Direction::Input},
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
pub enum KuwaharaType{Classic,Anisotropic}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct KuwaharaSettings{pub size:f32,pub kind:KuwaharaType,
 pub uniformity:i32,pub sharpness:f32,pub eccentricity:f32,
 pub high_precision:bool}
impl Default for KuwaharaSettings{fn default()->Self{Self{size:6.0,
 kind:KuwaharaType::Anisotropic,uniformity:4,sharpness:1.0,
 eccentricity:1.0,high_precision:false}}}
impl KuwaharaSettings{pub fn clamped(mut self)->Self{
 self.size=self.size.max(0.0);self.uniformity=self.uniformity.max(0);
 self.sharpness=clamp01(self.sharpness);
 self.eccentricity=self.eccentricity.clamp(0.0,2.0);self}}
pub fn radius_pixels(size:f32,pixel_size:f32)->i32{
 ((size*pixel_size) as i32).max(0)}
struct Stats{mean:Color,variance:f32,count:f32}
fn quadrant_stats(img:&Image,cx:i32,cy:i32,r:i32,qx:i32,qy:i32)->Stats{
 let mut acc=[0.0f64;4];let mut acc2=[0.0f64;3];let mut n=0.0f64;
 for dy in 0..=r{for dx in 0..=r{
  let x=cx+dx*qx;let y=cy+dy*qy;
  if x<0||y<0||x>=img.width as i32||y>=img.height as i32{continue;}
  let c=img.get(x,y);
  for i in 0..4{acc[i]+=c[i] as f64;}
  for i in 0..3{acc2[i]+=(c[i] as f64)*(c[i] as f64);}
  n+=1.0;}}
 if n==0.0{return Stats{mean:[0.0;4],variance:f32::MAX,count:0.0};}
 let mean=[(acc[0]/n)as f32,(acc[1]/n)as f32,(acc[2]/n)as f32,(acc[3]/n)as f32];
 let mut var=0.0f64;
 for i in 0..3{var+=(acc2[i]/n)-(acc[i]/n)*(acc[i]/n);}
 Stats{mean,variance:var.max(0.0) as f32,count:n as f32}}
/// Classic Kuwahara: output the mean of the quadrant (of four) with
/// the smallest color variance around the texel.
pub fn classic_pixel(img:&Image,x:i32,y:i32,radius:i32)->Color{
 if radius<=0{return img.get(x,y);}
 let mut best:Option<Stats>=None;
 for (qx,qy) in [(1,1),(-1,1),(1,-1),(-1,-1)]{
  let s=quadrant_stats(img,x,y,radius,qx,qy);
  if s.count==0.0{continue;}
  if best.as_ref().map_or(true,|b|s.variance<b.variance){best=Some(s);}}
 best.map(|s|s.mean).unwrap_or_else(||img.get(x,y))}
/// Structure tensor orientation at a texel (for anisotropic mode):
/// returns (angle, coherence 0..1) from luminance gradients.
pub fn structure_tensor(img:&Image,x:i32,y:i32)->(f32,f32){
 let gx=luminance(img.get_extend(x+1,y))-luminance(img.get_extend(x-1,y));
 let gy=luminance(img.get_extend(x,y+1))-luminance(img.get_extend(x,y-1));
 let angle=0.5*(2.0*gx*gy).atan2(gx*gx-gy*gy);
 let coherence=((gx*gx-gy*gy).powi(2)+(2.0*gx*gy).powi(2)).sqrt()
  /(gx*gx+gy*gy+1e-6);
 (angle,clamp01(coherence))}
// Anisotropic sector weights: eight sectors around the texel, each
// weighted by inverse variance^sharpness; ellipse stretched along
// the structure direction by eccentricity. CPU approximation of
// the upstream sector/polynomial weighting.
pub fn anisotropic_pixel(img:&Image,x:i32,y:i32,s:&KuwaharaSettings,
 pixel_size:f32)->Color{
 let radius=(s.size*pixel_size).max(0.0);
 if radius<0.5{return img.get(x,y);}
 let (angle,coherence)=structure_tensor(img,x,y);
 let stretch=1.0/(s.eccentricity.max(0.01));
 let (sin_a,cos_a)=(angle.sin(),angle.cos());
 let sectors=8usize;
 let mut sector_acc=vec![[0.0f64;4];sectors];
 let mut sector_acc2=vec![[0.0f64;3];sectors];
 let mut sector_n=vec![0.0f64;sectors];
 let r=radius.ceil() as i32;
 for dy in -r..=r{for dx in -r..=r{
  // Rotate into structure frame and apply elliptical metric.
  let u=dx as f32*cos_a+dy as f32*sin_a;
  let v=-dx as f32*sin_a+dy as f32*cos_a;
  let metric=((u*stretch).powi(2)+v*v).sqrt();
  if metric>radius{continue;}
  let px=x+dx;let py=y+dy;
  if px<0||py<0||px>=img.width as i32||py>=img.height as i32{continue;}
  let sector=if dx==0&&dy==0{0}else{
   let a=(dy as f32).atan2(dx as f32);
   (((a+std::f32::consts::PI)/(2.0*std::f32::consts::PI))*sectors as f32)
    as usize%sectors};
  let c=img.get(px,py);
  for i in 0..4{sector_acc[sector][i]+=c[i] as f64;}
  for i in 0..3{sector_acc2[sector][i]+=(c[i] as f64)*(c[i] as f64);}
  sector_n[sector]+=1.0;}}
 let sharpness=if s.high_precision{s.sharpness*2.0}else{s.sharpness};
 let mut out=[0.0f64;4];let mut total=0.0f64;
 for sector in 0..sectors{
  let n=sector_n[sector];if n==0.0{continue;}
  let mut var=0.0f64;
  for i in 0..3{var+=(sector_acc2[sector][i]/n)
   -(sector_acc[sector][i]/n).powi(2);}
  let std_dev=(var.max(0.0)/3.0).sqrt() as f32;
  let weight=1.0/(std_dev.max(0.02).powf(sharpness*4.0)) as f64;
  let uniformity_boost=1.0+(s.uniformity as f64)*coherence as f64*0.01;
  let weight=weight*uniformity_boost;
  for i in 0..4{out[i]+=(sector_acc[sector][i]/n)*weight;}
  total+=weight;}
 if total<=0.0{return img.get(x,y);}
 [(out[0]/total)as f32,(out[1]/total)as f32,
  (out[2]/total)as f32,(out[3]/total)as f32]}
pub fn execute(image:&Image,settings:&KuwaharaSettings,pixel_size:f32)->Image{
 let s=settings.clamped();
 let mut out=image.clone();
 let radius=radius_pixels(s.size,pixel_size);
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let c=match s.kind{
   KuwaharaType::Classic=>classic_pixel(image,x,y,radius),
   KuwaharaType::Anisotropic=>anisotropic_pixel(image,x,y,&s,pixel_size)};
  out.set(x as usize,y as usize,c);}}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn flat_image_unchanged(){
  let img=Image::new(5,5,[0.2,0.4,0.6,1.0]);
  for kind in [KuwaharaType::Classic,KuwaharaType::Anisotropic]{
   let s=KuwaharaSettings{size:2.0,kind,..Default::default()};
   let out=execute(&img,&s,1.0);
   assert!((out.get(2,2)[1]-0.4).abs()<1e-5);}}
 #[test]fn classic_picks_uniform_side(){
  let mut img=Image::new(5,5,[0.0,0.0,0.0,1.0]);
  for y in 0..5{for x in 3..5{img.set(x,y,[1.0,1.0,1.0,1.0]);}}
  let c=classic_pixel(&img,2,2,2);
  assert!(c[0]<0.01||c[0]>0.99);}}
