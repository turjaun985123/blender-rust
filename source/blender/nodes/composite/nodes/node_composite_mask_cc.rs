//! Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_mask.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_mask.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 221;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: mask data-block spline rasterization and motion-blur subframe evaluation omitted; raster supplied by caller";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeMask";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Mask";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Input mask from a mask data-block, created in the image editor";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_INPUT";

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
 SocketDecl{name:"Mask",identifier:"Mask",kind:SocketKind::Float,direction:Direction::Output},
 SocketDecl{name:"Size Source",identifier:"Size Source",kind:SocketKind::Menu,direction:Direction::Input},
 SocketDecl{name:"Size X",identifier:"Size X",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Size Y",identifier:"Size Y",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Feather",identifier:"Feather",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Motion Blur",identifier:"Motion Blur",kind:SocketKind::Bool,direction:Direction::Input},
 SocketDecl{name:"Samples",identifier:"Motion Blur Samples",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Shutter",identifier:"Motion Blur Shutter",kind:SocketKind::Float,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["mask"];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SizeSource{Scene,Fixed,FixedScene}
pub const SIZE_SOURCE_ITEMS:&[(SizeSource,&str,&str)]=&[
 (SizeSource::Scene,"SCENE","Scene Size"),
 (SizeSource::Fixed,"FIXED","Fixed"),
 (SizeSource::FixedScene,"FIXED_SCENE","Fixed/Scene")];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MaskSettings{pub size_source:SizeSource,pub size_x:i32,
 pub size_y:i32,pub feather:bool,pub motion_blur:bool,
 pub samples:i32,pub shutter:f32}
impl Default for MaskSettings{fn default()->Self{Self{
 size_source:SizeSource::Scene,size_x:256,size_y:256,feather:true,
 motion_blur:false,samples:16,shutter:0.5}}}
impl MaskSettings{pub fn clamped(mut self)->Self{
 self.size_x=self.size_x.max(1);self.size_y=self.size_y.max(1);
 self.samples=self.samples.clamp(1,64);
 self.shutter=self.shutter.clamp(0.0,1.0);self}
 /// Output domain size for the chosen size source.
 pub fn domain_size(&self,scene_size:[i32;2])->[i32;2]{
  match self.size_source{
   SizeSource::Scene=>scene_size,
   SizeSource::Fixed=>[self.size_x.max(1),self.size_y.max(1)],
   SizeSource::FixedScene=>[self.size_x.max(1),scene_size[1].max(1)]}}}
#[derive(Clone,Debug,PartialEq)]
pub struct MaskRaster{pub width:usize,pub height:usize,pub values:Vec<f32>}
/// Node label: mask data-block name, else "Mask".
pub fn node_label(mask_name:Option<&str>)->String{
 mask_name.unwrap_or("Mask").to_string()}
/// Feather approximation: box blur radius 1 when feather enabled.
pub fn apply_feather(mask:&MaskRaster)->MaskRaster{
 let mut out=mask.clone();
 for y in 0..mask.height as i32{for x in 0..mask.width as i32{
  let mut acc=0.0;let mut n=0.0;
  for dy in -1..=1{for dx in -1..=1{
   let (nx,ny)=(x+dx,y+dy);
   if nx<0||ny<0||nx>=mask.width as i32||ny>=mask.height as i32{continue;}
   acc+=mask.values[ny as usize*mask.width+nx as usize];n+=1.0;}}
  out.values[y as usize*mask.width+x as usize]=acc/n;}}
 out}
/// Resample (nearest) a supplied raster into the domain size, then
/// feather if enabled. Motion blur averages `samples` rasters when
/// provided via execute_motion_blur.
pub fn execute(raster:Option<&MaskRaster>,settings:&MaskSettings,
 scene_size:[i32;2])->MaskRaster{
 let s=settings.clamped();
 let size=s.domain_size(scene_size);
 let (w,h)=(size[0].max(0) as usize,size[1].max(0) as usize);
 let mut out=MaskRaster{width:w,height:h,values:vec![0.0;w*h]};
 let Some(raster)=raster else{return out};
 if raster.width==0||raster.height==0{return out;}
 for y in 0..h{for x in 0..w{
  let sx=x*raster.width/w.max(1);let sy=y*raster.height/h.max(1);
  out.values[y*w+x]=raster.values[sy*raster.width+sx].clamp(0.0,1.0);}}
 if s.feather{apply_feather(&out)}else{out}}
pub fn execute_motion_blur(frames:&[MaskRaster],settings:&MaskSettings,
 scene_size:[i32;2])->MaskRaster{
 let s=settings.clamped();
 if !s.motion_blur||frames.is_empty(){
  return execute(frames.first(),settings,scene_size);}
 let take=(s.samples as usize).min(frames.len()).max(1);
 let mut acc=execute(Some(&frames[0]),&MaskSettings{feather:false,..s},scene_size);
 for frame in &frames[1..take]{
  let r=execute(Some(frame),&MaskSettings{feather:false,..s},scene_size);
  for (a,b) in acc.values.iter_mut().zip(r.values.iter()){*a+=*b;}}
 for v in acc.values.iter_mut(){*v/=take as f32;}
 if s.feather{apply_feather(&acc)}else{acc}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn domain_and_label(){
  let s=MaskSettings::default();
  assert_eq!(s.domain_size([1920,1080]),[1920,1080]);
  let fixed=MaskSettings{size_source:SizeSource::Fixed,..s};
  assert_eq!(fixed.domain_size([1920,1080]),[256,256]);
  assert_eq!(node_label(None),"Mask");
  assert_eq!(node_label(Some("Roto")),"Roto");}
 #[test]fn raster_resample(){
  let r=MaskRaster{width:1,height:1,values:vec![1.0]};
  let s=MaskSettings{size_source:SizeSource::Fixed,size_x:2,size_y:2,
   feather:false,..Default::default()};
  assert_eq!(execute(Some(&r),&s,[10,10]).values,vec![1.0;4]);
  assert_eq!(execute(None,&s,[10,10]).values,vec![0.0;4]);}}
