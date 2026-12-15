// Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_anti_aliasing.cc`.
//
// Node definition (socket/property tables) plus execution logic over local stand-in types; no upstream code copied. Self-contained: this file does not depend on sibling
// conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_anti_aliasing.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 111;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU SMAA edge-detection/blend-weight passes approximated by a CPU edge-aware smoothing pass";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeAntiAliasing";
/// UI name of the node.
pub const UI_NAME: &str = "Anti-Aliasing";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Smooth away jagged edges";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_FILTER";
/// Legacy enum name from the original registration.
pub const ENUM_NAME_LEGACY: &str = "ANTIALIASING";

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
 SocketDecl{name:"Threshold",identifier:"Threshold",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Contrast Limit",identifier:"Contrast Limit",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Corner Rounding",identifier:"Corner Rounding",kind:SocketKind::Float,direction:Direction::Input},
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

/// Upstream defaults/ranges: Threshold 0.2 in [0,1], Contrast Limit 2.0
/// with minimum 0, Corner Rounding 0.25 in [0,1].
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Params{pub threshold:f32,pub contrast_limit:f32,pub corner_rounding:f32}
impl Default for Params{fn default()->Self{Self{threshold:0.2,contrast_limit:2.0,corner_rounding:0.25}}}
impl Params{pub fn sanitized(self)->Self{Self{
 threshold:self.threshold.clamp(0.0,1.0),
 contrast_limit:self.contrast_limit.max(0.0),
 corner_rounding:self.corner_rounding.clamp(0.0,1.0)}}}
fn color_distance(a:Color,b:Color)->f32{
 ((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)+(a[3]-b[3]).powi(2)).sqrt()}
/// Edge-aware smoothing standing in for the SMAA passes. Upstream encodes
/// the threshold in [0,1] while SMAA expects [0,0.5], hence the halving.
/// The contrast limit is SMAA local contrast adaptation, not an absolute
/// cap: an edge is discarded only when a *neighbouring* edge has more
/// than `contrast_limit` times its contrast (eliminating spurious
/// crossing edges); a strong isolated edge is still smoothed. Corner
/// rounding widens the blend at corners.
pub fn execute(image:&Image,params:Params)->Image{
 let p=params.sanitized();
 let threshold=p.threshold/2.0;
 let mut out=image.clone();
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let c=image.get(x,y);
  let neighbours:[(Color,f32);4]=[(1,0),(-1,0),(0,1),(0,-1)]
   .map(|(dx,dy)|{let n=image.get_extend(x+dx,y+dy);(n,color_distance(c,n))});
  let mut acc=c;let mut weight=1.0f32;let mut edges=0;
  for (i,(n,d)) in neighbours.iter().enumerate(){
   if *d<=threshold{continue;}
   let max_neighbour_contrast=neighbours.iter().enumerate()
    .filter(|(j,_)|*j!=i).map(|(_,(_,od))|*od).fold(0.0f32,f32::max);
   if max_neighbour_contrast>d*p.contrast_limit{continue;}
   edges+=1;let w=0.5*(1.0-threshold/d.max(1e-6));
   for ch in 0..4{acc[ch]+=n[ch]*w;}weight+=w;}
  if edges>=2{
   let w=p.corner_rounding*0.5;
   let diag=image.get_extend(x+1,y+1);
   for i in 0..4{acc[i]+=diag[i]*w;}weight+=w;}
  let mut px=[0.0;4];for i in 0..4{px[i]=acc[i]/weight;}
  out.set(x as usize,y as usize,px);}}
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn flat_image_unchanged(){
  let img=Image::new(4,4,[0.5,0.5,0.5,1.0]);
  assert_eq!(execute(&img,Params::default()),img);}
 #[test]fn soft_edge_is_smoothed(){
  let mut img=Image::new(3,1,[0.0,0.0,0.0,1.0]);
  img.set(2,0,[0.4,0.4,0.4,1.0]);
  let out=execute(&img,Params::default());
  assert!(out.get(1,0)[0]>0.0&&out.get(1,0)[0]<0.4);}
 #[test]fn params_clamped(){
  // Upstream ranges: Threshold/Corner Rounding clamp to [0,1];
  // Contrast Limit only floors at 0.
  let p=Params{threshold:5.0,contrast_limit:-1.0,corner_rounding:200.0}.sanitized();
  assert_eq!((p.threshold,p.contrast_limit,p.corner_rounding),(1.0,0.0,1.0));}
}
