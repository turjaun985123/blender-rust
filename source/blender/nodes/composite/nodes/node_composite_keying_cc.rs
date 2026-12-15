//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_keying.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_keying.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 853;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU shader path and cached blur/dilate passes approximated on CPU; exact upstream edge-search weighting omitted";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeKeying";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Keying";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Perform both chroma keying (to remove the backdrop) and despill (to correct color cast from the backdrop)";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_MATTE";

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
 SocketDecl{name:"Matte",identifier:"Matte",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Edges",identifier:"Edges",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Key Color",identifier:"Key Color",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Blur Size",identifier:"Preprocess Blur Size",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Balance",identifier:"Key Balance",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Black Level",identifier:"Black Level",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"White Level",identifier:"White Level",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Size",identifier:"Edge Search Size",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Tolerance",identifier:"Edge Tolerance",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Garbage Matte",identifier:"Garbage Matte",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Core Matte",identifier:"Core Matte",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Blur Size",identifier:"Postprocess Blur Size",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Dilate Size",identifier:"Postprocess Dilate Size",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Feather Size",identifier:"Postprocess Feather Size",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Feather Falloff",identifier:"Feather Falloff",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Strength",identifier:"Despill Strength",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Balance",identifier:"Despill Balance",kind:SocketKind::Float,direction:Direction::Input},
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
pub enum FeatherFalloff{Smooth,Sphere,Root,Sharp,Linear,InverseSquare}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct KeyingSettings{
 pub key_color:Color,pub preprocess_blur_size:i32,pub balance:f32,
 pub black_level:f32,pub white_level:f32,pub edge_search_size:i32,
 pub edge_tolerance:f32,pub garbage_matte:f32,pub core_matte:f32,
 pub postprocess_blur_size:i32,pub postprocess_dilate_size:i32,
 pub postprocess_feather_size:i32,pub feather_falloff:FeatherFalloff,
 pub despill_strength:f32,pub despill_balance:f32}
impl Default for KeyingSettings{fn default()->Self{Self{
 key_color:[0.0,1.0,0.0,1.0],preprocess_blur_size:0,balance:0.5,
 black_level:0.0,white_level:1.0,edge_search_size:3,edge_tolerance:0.1,
 garbage_matte:0.0,core_matte:0.0,postprocess_blur_size:0,
 postprocess_dilate_size:0,postprocess_feather_size:0,
 feather_falloff:FeatherFalloff::Smooth,despill_strength:1.0,
 despill_balance:0.5}}}
impl KeyingSettings{
 pub fn clamped(mut self)->Self{
  self.balance=clamp01(self.balance);self.black_level=clamp01(self.black_level);
  self.white_level=clamp01(self.white_level);
  self.edge_tolerance=clamp01(self.edge_tolerance);
  self.garbage_matte=clamp01(self.garbage_matte);
  self.core_matte=clamp01(self.core_matte);
  self.despill_strength=self.despill_strength.max(0.0);
  self.despill_balance=clamp01(self.despill_balance);
  self.preprocess_blur_size=self.preprocess_blur_size.max(0);
  self.edge_search_size=self.edge_search_size.max(0);
  self.postprocess_blur_size=self.postprocess_blur_size.max(0);
  self.postprocess_dilate_size=self.postprocess_dilate_size.max(0);
  self.postprocess_feather_size=self.postprocess_feather_size.max(0);self}}
/// Index of the dominant channel of the key color and the other two.
pub fn key_channel_indices(key:Color)->(usize,[usize;2]){
 let mut idx=0;if key[1]>key[idx]{idx=1;}if key[2]>key[idx]{idx=2;}
 let others=match idx{0=>[1,2],1=>[0,2],_=>[0,1]};(idx,others)}
/// Core key: how far the pixel's key channel exceeds the balanced
/// average of the other channels, relative to the key color itself.
pub fn compute_matte(color:Color,s:&KeyingSettings)->f32{
 let (k,others)=key_channel_indices(s.key_color);
 let balance=clamp01(s.balance);
 let weighted=(color[others[0]]*(1.0-balance)+color[others[1]]*balance)
  .max(color[others[0]].min(color[others[1]]));
 let key_excess=(s.key_color[k]-weighted_key(s,balance)).max(1e-5);
 let excess=color[k]-weighted;
 clamp01(1.0-excess/key_excess)}
fn weighted_key(s:&KeyingSettings,balance:f32)->f32{
 let (_,others)=key_channel_indices(s.key_color);
 s.key_color[others[0]]*(1.0-balance)+s.key_color[others[1]]*balance}
/// Tweak: remap matte between black/white levels, then apply
/// garbage (cap) and core (floor) mattes.
pub fn tweak_matte(matte:f32,s:&KeyingSettings)->f32{
 let range=(s.white_level-s.black_level).max(1e-5);
 let mut m=clamp01((matte-s.black_level)/range);
 m=m.min(1.0-clamp01(s.garbage_matte));
 m=m.max(clamp01(s.core_matte));m}
/// Despill: pull the key channel down toward the weighted average of
/// the others, scaled by strength and by how key-like the pixel is.
pub fn despill(color:Color,matte:f32,s:&KeyingSettings)->Color{
 let (k,others)=key_channel_indices(s.key_color);
 let balance=clamp01(s.despill_balance);
 let avg=color[others[0]]*(1.0-balance)+color[others[1]]*balance;
 let factor=clamp01(s.despill_strength)*(1.0-clamp01(matte));
 let mut out=color;
 out[k]-=(color[k]-avg).max(0.0)*factor;
 out[k]=out[k].max(0.0);out}
pub fn box_blur_scalar(values:&[f32],w:usize,h:usize,radius:i32)->Vec<f32>{
 if radius<=0||w==0||h==0{return values.to_vec();}
 let r=radius as usize;let mut out=vec![0.0;values.len()];
 for y in 0..h{for x in 0..w{let mut acc=0.0;let mut n=0.0;
  for dy in y.saturating_sub(r)..=(y+r).min(h-1){
   for dx in x.saturating_sub(r)..=(x+r).min(w-1){
    acc+=values[dy*w+dx];n+=1.0;}}
  out[y*w+x]=acc/n;}}
 out}
pub fn dilate_scalar(values:&[f32],w:usize,h:usize,size:i32)->Vec<f32>{
 if size==0||w==0||h==0{return values.to_vec();}
 // Positive size dilates (max), negative erodes (min).
 let r=size.unsigned_abs() as usize;let mut out=vec![0.0;values.len()];
 for y in 0..h{for x in 0..w{
  let mut best=if size>0{f32::NEG_INFINITY}else{f32::INFINITY};
  for dy in y.saturating_sub(r)..=(y+r).min(h-1){
   for dx in x.saturating_sub(r)..=(x+r).min(w-1){
    let v=values[dy*w+dx];
    best=if size>0{best.max(v)}else{best.min(v)};}}
  out[y*w+x]=best;}}
 out}
pub fn falloff_curve(t:f32,mode:FeatherFalloff)->f32{let t=clamp01(t);
 match mode{FeatherFalloff::Smooth=>t*t*(3.0-2.0*t),
  FeatherFalloff::Sphere=>(1.0-(1.0-t)*(1.0-t)).sqrt(),
  FeatherFalloff::Root=>t.sqrt(),FeatherFalloff::Sharp=>t*t,
  FeatherFalloff::Linear=>t,
  FeatherFalloff::InverseSquare=>{let d=1.0-t;1.0-d*d}}}
/// Edge matte: pixels near the matte boundary within search size.
pub fn compute_edges(matte:&[f32],w:usize,h:usize,s:&KeyingSettings)->Vec<f32>{
 let r=s.edge_search_size.max(0) as usize;
 let mut out=vec![0.0;matte.len()];
 for y in 0..h{for x in 0..w{
  let center=matte[y*w+x];let mut edge=0.0f32;
  for dy in y.saturating_sub(r)..=(y+r).min(h.saturating_sub(1)){
   for dx in x.saturating_sub(r)..=(x+r).min(w.saturating_sub(1)){
    let diff=(matte[dy*w+dx]-center).abs();
    if diff>s.edge_tolerance{edge=edge.max(diff);}}}
  out[y*w+x]=clamp01(edge);}}
 out}
#[derive(Clone,Debug,PartialEq)]
pub struct KeyingOutput{pub image:Image,pub matte:Vec<f32>,pub edges:Vec<f32>}
pub fn execute(image:&Image,settings:&KeyingSettings,pixel_size:f32)->KeyingOutput{
 let s=settings.clamped();
 let scale=|v:i32|((v as f32*pixel_size) as i32).max(0);
 let source=if s.preprocess_blur_size>0{
   // Blur color channels for a cleaner key (alpha preserved).
   let mut blurred=image.clone();
   for ch in 0..3{let plane:Vec<f32>=image.pixels.iter().map(|p|p[ch]).collect();
    let b=box_blur_scalar(&plane,image.width,image.height,scale(s.preprocess_blur_size));
    for (i,v) in b.iter().enumerate(){blurred.pixels[i][ch]=*v;}}
   blurred}else{image.clone()};
 let mut matte:Vec<f32>=source.pixels.iter()
  .map(|c|tweak_matte(compute_matte(*c,&s),&s)).collect();
 if s.postprocess_dilate_size!=0{
  matte=dilate_scalar(&matte,image.width,image.height,
   if s.postprocess_dilate_size>0{scale(s.postprocess_dilate_size)}
   else{-scale(-s.postprocess_dilate_size)});}
 if s.postprocess_blur_size>0{
  matte=box_blur_scalar(&matte,image.width,image.height,scale(s.postprocess_blur_size));}
 if s.postprocess_feather_size>0{
  let feathered=box_blur_scalar(&matte,image.width,image.height,
   scale(s.postprocess_feather_size));
  matte=feathered.iter().map(|v|falloff_curve(*v,s.feather_falloff)).collect();}
 let edges=compute_edges(&matte,image.width,image.height,&s);
 let mut out=image.clone();
 for (i,p) in out.pixels.iter_mut().enumerate(){
  let m=matte[i];
  let despilled=despill(image.pixels[i],m,&s);
  *p=[despilled[0]*m,despilled[1]*m,despilled[2]*m,image.pixels[i][3]*m];}
 KeyingOutput{image:out,matte,edges}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn green_screen_keys_out(){
  let img=Image{width:2,height:1,pixels:vec![[0.0,1.0,0.0,1.0],[1.0,0.0,0.0,1.0]]};
  let out=execute(&img,&KeyingSettings::default(),1.0);
  assert!(out.matte[0]<0.01);assert!(out.matte[1]>0.99);
  assert_eq!(key_channel_indices([0.0,1.0,0.0,1.0]).0,1);}
 #[test]fn tweak_and_falloff(){let s=KeyingSettings{black_level:0.25,
   white_level:0.75,garbage_matte:0.1,core_matte:0.05,..Default::default()};
  assert!((tweak_matte(0.5,&s)-0.5).abs()<1e-6);
  assert_eq!(tweak_matte(1.0,&s),0.9);
  assert_eq!(falloff_curve(0.5,FeatherFalloff::Linear),0.5);}}
