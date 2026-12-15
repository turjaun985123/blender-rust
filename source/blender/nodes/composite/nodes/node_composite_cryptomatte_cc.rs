//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_cryptomatte.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_cryptomatte.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1083;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: EXR metadata/layer discovery, manifest parsing and pick operator UI omitted; hash/matte math over stand-in passes";

/// Registered node type idname.
pub const IDNAME: &str = "CompositorNodeCryptomatteV2";
/// UI name of the node.
pub const UI_NAME: &str = "Cryptomatte";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Generate matte for individual objects and materials using Cryptomatte render passes";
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
 SocketDecl{name:"Pick",identifier:"Pick",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Crypto 00",identifier:"Crypto 00",kind:SocketKind::Color,direction:Direction::Input},
];
/// RNA property / storage names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["layer_name","matte_id","entries","inputs_num"];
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

/// Legacy node registered alongside the V2 node in the same file.
pub const LEGACY_IDNAME:&str="CompositorNodeCryptomatte";
pub const LEGACY_DESCRIPTION:&str="Deprecated. Use Cryptomatte Node instead";
/// One selected matte entry: a hashed id plus its display name.
#[derive(Clone,Debug,PartialEq)]
pub struct MatteEntry{pub name:String,pub hash:f32}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct CryptomatteStorage{pub layer_name:String,pub entries:Vec<MatteEntry>,
 pub inputs_num:i32}
impl CryptomatteStorage{
 pub fn add(&mut self,name:&str){ // cryptomatte_add
  if !self.entries.iter().any(|e|e.name==name){
   self.entries.push(MatteEntry{name:name.to_string(),hash:hash_name(name)});}}
 pub fn remove(&mut self,name:&str){self.entries.retain(|e|e.name!=name);} // cryptomatte_remove
 pub fn copy_from(&mut self,other:&Self){*self=other.clone();} // node_copy_cryptomatte
 pub fn free(&mut self){self.entries.clear();} // node_free_cryptomatte
 pub fn extra_info(&self)->String{format!("{} entries",self.entries.len())}
}
/// Cryptomatte name hash: MurmurHash3 x86_32 (seed 0) mapped to a float
/// whose exponent bits are sanitized, as in the Cryptomatte spec.
pub fn hash_name(name:&str)->f32{
 let bytes=name.as_bytes();let mut h:u32=0;
 let c1:u32=0xcc9e2d51;let c2:u32=0x1b873593;
 let mut chunks=bytes.chunks_exact(4);
 for ch in &mut chunks{
  let mut k=u32::from_le_bytes([ch[0],ch[1],ch[2],ch[3]]);
  k=k.wrapping_mul(c1);k=k.rotate_left(15);k=k.wrapping_mul(c2);
  h^=k;h=h.rotate_left(13);h=h.wrapping_mul(5).wrapping_add(0xe6546b64);}
 let rem=chunks.remainder();let mut k:u32=0;
 for (i,b) in rem.iter().enumerate(){k|=(*b as u32)<<(8*i);}
 if !rem.is_empty(){k=k.wrapping_mul(c1);k=k.rotate_left(15);k=k.wrapping_mul(c2);h^=k;}
 h^=bytes.len() as u32;
 h^=h>>16;h=h.wrapping_mul(0x85ebca6b);h^=h>>13;h=h.wrapping_mul(0xc2b2ae35);h^=h>>16;
 // Keep exponent in a finite, non-denormal range (spec sanitization).
 let bits=(h&0x007f_ffff)|0x3f80_0000;
 f32::from_bits(bits)
}
/// A crypto pass pixel packs (id0, coverage0, id1, coverage1).
pub fn matte_pixel(passes:&[Color],selected:&[f32])->f32{
 let mut coverage=0.0;
 for p in passes{
  if selected.iter().any(|s|s.to_bits()==p[0].to_bits()){coverage+=p[1];}
  if selected.iter().any(|s|s.to_bits()==p[2].to_bits()){coverage+=p[3];}}
 clamp01(coverage)
}
/// Pick output: first selected id present, tinted by its coverage.
pub fn pick_pixel(passes:&[Color],selected:&[f32])->Color{
 for p in passes{for (id,cov) in [(p[0],p[1]),(p[2],p[3])]{
  if selected.iter().any(|s|s.to_bits()==id.to_bits()){
   return [id.fract().abs(),cov,0.5,1.0];}}}
 [0.0,0.0,0.0,1.0]
}
pub struct CryptoOutput{pub image:Image,pub matte:Mask,pub pick:Image}
pub fn execute(image:&Image,passes:&[Image],storage:&CryptomatteStorage)->CryptoOutput{
 let selected:Vec<f32>=storage.entries.iter().map(|e|e.hash).collect();
 let mut matte=Mask::new(image.width,image.height,0.0);
 let mut pick=Image::new(image.width,image.height,[0.0,0.0,0.0,1.0]);
 for y in 0..image.height as i32{for x in 0..image.width as i32{
  let px:Vec<Color>=passes.iter().map(|p|p.get(x,y)).collect();
  matte.data[y as usize*image.width+x as usize]=matte_pixel(&px,&selected);
  pick.set(x as usize,y as usize,pick_pixel(&px,&selected));}}
 CryptoOutput{image:image.clone(),matte,pick}
}
/// Legacy operation: single Image input carrying the crypto pass itself.
pub fn execute_legacy(pass:&Image,storage:&CryptomatteStorage)->CryptoOutput{
 execute(pass,std::slice::from_ref(pass),storage)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn hash_and_matte(){
  assert_eq!(hash_name("Cube"),hash_name("Cube"));
  assert_ne!(hash_name("Cube"),hash_name("Sphere"));
  assert!(hash_name("Cube").is_finite());
  let mut s=CryptomatteStorage::default();s.add("Cube");s.add("Cube");
  assert_eq!(s.entries.len(),1);
  let id=s.entries[0].hash;
  assert_eq!(matte_pixel(&[[id,0.75,123.0,0.25]],&[id]),0.75);
  s.remove("Cube");assert!(s.entries.is_empty());}}
