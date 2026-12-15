//! Rust equivalent of upstream `intern/cycles/util/image_metadata.cpp` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/image_metadata.cpp";
pub const ORIGINAL_LINES: u32 = 767;
pub const STATUS: &str = "written-partial: OpenImageIO file probing/pixel decoding and OCIO colorspace conversion omitted; metadata logic, tile detection and pixel conforming implemented";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageDataType{Float4=0,Byte4=1,Half4=2,Float=3,Byte=4,Half=5,Ushort4=6,Ushort=7,
 NanovdbFloat=8,NanovdbFloat3=9,NanovdbFloat4=10,NanovdbFpn=11,NanovdbFp16=12,NanovdbEmpty=13,
 NumTypes=14}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageAlphaType{Unassociated=0,Associated=1,ChannelPacked=2,Ignore=3,Auto=4,NumTypes=5}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Transform{pub m:[[f32;4];4]}
impl Default for Transform{fn default()->Self{Self{m:[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
 [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]}}}
pub const U_COLORSPACE_DATA:&str="data";
pub const U_COLORSPACE_SCENE_LINEAR:&str="scene_linear";
pub const U_COLORSPACE_SCENE_LINEAR_SRGB:&str="scene_linear_srgb";
#[derive(Clone,Debug,PartialEq)]
pub struct ImageMetaData{pub channels:i32,pub width:i64,pub height:i64,pub data_type:ImageDataType,
 pub colorspace_file_hint:String,pub colorspace_file_format:String,
 pub has_tiles_and_mipmaps:bool,pub tile_size:u32,pub average_color:Float4,
 pub tile_need_conform:bool,pub is_tx_file:bool,pub nanovdb_byte_size:i64,
 pub use_transform_3d:bool,pub transform_3d:Transform,pub colorspace:String,
 pub is_compressible_as_srgb:bool,pub is_unassociated_alpha:bool,
 pub ignore_alpha:bool,pub is_channel_packed:bool}
impl Default for ImageMetaData{fn default()->Self{Self{channels:0,width:0,height:0,
 data_type:ImageDataType::NumTypes,colorspace_file_hint:String::new(),
 colorspace_file_format:String::new(),has_tiles_and_mipmaps:false,tile_size:0,
 average_color:Float4::default(),tile_need_conform:true,is_tx_file:false,
 nanovdb_byte_size:0,use_transform_3d:false,transform_3d:Transform::default(),
 colorspace:U_COLORSPACE_SCENE_LINEAR.to_string(),is_compressible_as_srgb:false,
 is_unassociated_alpha:false,ignore_alpha:false,is_channel_packed:false}}}

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct Half(pub u16);
pub fn half_to_float(h:Half)->f32{let bits=h.0 as u32;let sign=(bits>>15)&1;
 let exp=(bits>>10)&0x1f;let frac=bits&0x3ff;
 let v=if exp==0{(frac as f32)*(2f32.powi(-24))}
  else if exp==31{if frac==0{f32::INFINITY}else{f32::NAN}}
  else{(1.0+frac as f32/1024.0)*2f32.powi(exp as i32-15)};
 if sign==1{-v}else{v}}
pub fn float_to_half(v:f32)->Half{if v.is_nan(){return Half(0x7e00);}
 let bits=v.to_bits();let sign=((bits>>16)&0x8000) as u16;
 let exp=((bits>>23)&0xff) as i32;let frac=bits&0x7f_ffff;
 if exp==255{return Half(sign|0x7c00);}
 let e=exp-127+15;
 if e>=31{return Half(sign|0x7c00);}
 if e<=0{if e<-10{return Half(sign);}
  let m=frac|0x80_0000;let shift=(14-e) as u32;
  let mut half=(m>>shift) as u16;
  if (m>>(shift-1))&1==1&&(m&((1<<(shift-1))-1)!=0||half&1==1){half+=1;}
  return Half(sign|half);}
 let mut half=sign|((e as u16)<<10)|((frac>>13) as u16);
 if frac&0x1000!=0&&(frac&0xfff!=0||half&1==1){half+=1;}
 Half(half)}
pub const HALF_MAX:f32=65504.0;

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum TypeDesc{Unknown,UInt8,UInt16,Half,Float}
pub const KERNEL_IMAGE_TEX_PADDING:u32=2;
fn is_nanovdb(t:ImageDataType)->bool{(t as i32)>=(ImageDataType::NanovdbFloat as i32)
 &&(t as i32)<=(ImageDataType::NanovdbEmpty as i32)}
fn srgb_to_linear(v:f32)->f32{if v<=0.04045{v/12.92}else{((v+0.055)/1.055).powf(2.4)}}
impl ImageMetaData{
 pub fn equals(&self,o:&Self)->bool{self.channels==o.channels&&self.width==o.width
  &&self.height==o.height&&self.use_transform_3d==o.use_transform_3d
  &&(!self.use_transform_3d||self.transform_3d==o.transform_3d)
  &&self.data_type==o.data_type&&self.colorspace==o.colorspace
  &&self.is_compressible_as_srgb==o.is_compressible_as_srgb}
 pub fn is_float(&self)->bool{matches!(self.data_type,ImageDataType::Float|ImageDataType::Float4
  |ImageDataType::Half|ImageDataType::Half4)}
 pub fn is_half(&self)->bool{matches!(self.data_type,ImageDataType::Half|ImageDataType::Half4)}
 pub fn is_rgba(&self)->bool{matches!(self.data_type,ImageDataType::Byte4|ImageDataType::Ushort4
  |ImageDataType::Half4|ImageDataType::Float4)}
 pub fn typedesc(&self)->TypeDesc{use ImageDataType::*;
  match self.data_type{Byte4|Byte=>TypeDesc::UInt8,Ushort|Ushort4=>TypeDesc::UInt16,
   Half4|Half=>TypeDesc::Half,Float4|Float=>TypeDesc::Float,_=>TypeDesc::Unknown}}
 pub fn pixel_memory_size(&self)->usize{use ImageDataType::*;
  match self.data_type{Byte=>1,Byte4=>4,Ushort|Half|NanovdbFp16=>2,Ushort4|Half4=>8,
   Float|NanovdbFloat=>4,NanovdbFloat3=>12,Float4|NanovdbFloat4=>16,_=>0}}
 pub fn memory_size(&self)->usize{if is_nanovdb(self.data_type){
   self.nanovdb_byte_size.max(0) as usize}
  else{(self.width*self.height) as usize*self.pixel_memory_size()}}
 pub fn finalize(&mut self,alpha:ImageAlphaType){
  // Known-colorspace detection reduced to the names this module handles.
  if self.colorspace==U_COLORSPACE_SCENE_LINEAR_SRGB{self.is_compressible_as_srgb=true;}
  else if self.colorspace!=U_COLORSPACE_SCENE_LINEAR&&self.colorspace!=U_COLORSPACE_DATA{
   self.data_type=match self.data_type{ImageDataType::Byte|ImageDataType::Ushort=>ImageDataType::Half,
    ImageDataType::Byte4|ImageDataType::Ushort4=>ImageDataType::Half4,t=>t};}
  if !self.tile_need_conform{self.colorspace=if self.colorspace==U_COLORSPACE_DATA{
   U_COLORSPACE_DATA.into()}else if self.is_compressible_as_srgb{
   U_COLORSPACE_SCENE_LINEAR_SRGB.into()}else{U_COLORSPACE_SCENE_LINEAR.into()};}
  self.ignore_alpha=alpha==ImageAlphaType::Ignore;
  self.is_channel_packed=alpha==ImageAlphaType::ChannelPacked;
  if self.colorspace==U_COLORSPACE_DATA||matches!(alpha,ImageAlphaType::Associated
   |ImageAlphaType::Ignore|ImageAlphaType::ChannelPacked){self.is_unassociated_alpha=false;}
  else if alpha==ImageAlphaType::Unassociated{self.is_unassociated_alpha=true;}
  let a=self.average_color;
  if (a.x!=0.0||a.y!=0.0||a.z!=0.0||a.w!=0.0)&&self.colorspace==U_COLORSPACE_SCENE_LINEAR_SRGB{
   self.average_color=Float4{x:srgb_to_linear(a.x),y:srgb_to_linear(a.y),
    z:srgb_to_linear(a.z),w:a.w};}}
 pub fn make_float(&mut self){use ImageDataType::*;
  self.data_type=match self.data_type{Byte|Ushort|Half=>Float,
   Byte4|Ushort4|Half4=>Float4,t=>t};}
 pub fn detect_tiles(&mut self,spec:&ImageSpec,software:&str,mip_levels:u32,min_tile_size:u32){
  self.is_tx_file=self.width==1&&self.height==1;
  if spec.tile_width==0{return;}
  let version:Option<i32>=software.strip_prefix("Blender maketx v")
   .and_then(|s|s.trim().parse().ok());
  if let Some(v)=version{if v<0||v>0{return;}}
  self.tile_need_conform=version.is_none()||!(self.channels==1||self.channels==4);
  let mut load_tile=spec.tile_width;
  if min_tile_size>0{let m=if min_tile_size.is_power_of_two(){min_tile_size}
   else{min_tile_size.next_power_of_two()};load_tile=load_tile.max(m);}
  let(mut has_tiles,mut small)=(false,false);
  if !spec.tile_width.is_power_of_two()||spec.tile_width!=spec.tile_height
   ||spec.tile_depth!=1||spec.tile_width<KERNEL_IMAGE_TEX_PADDING*4{}
  else if self.width<load_tile as i64&&self.height<load_tile as i64{has_tiles=true;small=true;}
  else{self.tile_size=load_tile;has_tiles=true;}
  self.has_tiles_and_mipmaps=has_tiles&&self.tile_size!=0;
  if self.has_tiles_and_mipmaps{let mut level=0u32;
   loop{if level>=mip_levels{self.has_tiles_and_mipmaps=false;break;}
    if (self.width>>level)<=self.tile_size as i64
     &&(self.height>>level)<=self.tile_size as i64{break;}level+=1;}}
  if has_tiles&&(small||self.has_tiles_and_mipmaps){self.is_tx_file=true;}}
 pub fn conform_pixels_f32(&self,pixels:&mut[f32]){
  self.conform_generic::<f32>(pixels,self.width,self.height,self.channels as i64,
   self.width*self.channels as i64,self.width*if self.is_rgba(){4}else{1});}
 fn conform_generic<T:Pixel>(&self,p:&mut[T],w:i64,h:i64,xs:i64,in_ys:i64,out_ys:i64){
  let ch=self.channels;
  if self.is_rgba(){let one=T::from_float(1.0);
   if ch==1||ch==2||ch==3{for j in (0..h).rev(){for i in (0..w).rev(){
     let inp=(j*in_ys+i*xs) as usize;let out=(j*out_ys+i*4) as usize;
     let g=p[inp];let a=if ch==2{p[inp+1]}else{one};
     let (r,gg,b)=if ch==3{(p[inp],p[inp+1],p[inp+2])}else{(g,g,g)};
     p[out]=r;p[out+1]=gg;p[out+2]=b;p[out+3]=a;}}}
   if self.is_unassociated_alpha&&ch!=3{for j in 0..h{for i in 0..w{
     let o=(j*out_ys+i*4) as usize;let a=p[o+3];
     for k in 0..3{p[o+k]=T::multiply(p[o+k],a);}}}}
   if self.ignore_alpha{for j in 0..h{for i in 0..w{
     p[(j*out_ys+i*4+3) as usize]=one;}}}}
  // Non-finite cleanup for floating storage.
  if T::IS_FLOAT{if self.is_rgba(){for j in 0..h{for i in 0..w{
     let o=(j*out_ys+i*4) as usize;
     if (0..4).any(|k|!p[o+k].finite()){for k in 0..4{p[o+k]=T::zero();}}}}}
   else{for j in 0..h{for i in 0..w{let o=(j*out_ys+i) as usize;
     if !p[o].finite(){p[o]=T::zero();}}}}}}}
#[derive(Clone,Copy,Debug,Default)]
pub struct ImageSpec{pub width:i32,pub height:i32,pub depth:i32,pub nchannels:i32,
 pub tile_width:u32,pub tile_height:u32,pub tile_depth:u32,pub alpha_channel:i32}
pub fn load_metadata_color(text:&str,nchannels:i32)->Option<Float4>{
 if text.is_empty(){return None;}
 let vals:Vec<f32>=text.split(',').filter_map(|s|s.trim().parse().ok()).collect();
 if vals.len()!=nchannels as usize{return None;}
 match nchannels{1=>Some(Float4{x:vals[0],y:vals[0],z:vals[0],w:1.0}),
  2=>Some(Float4{x:vals[0],y:vals[0],z:vals[0],w:vals[1]}),
  3=>Some(Float4{x:vals[0],y:vals[1],z:vals[2],w:1.0}),
  4=>Some(Float4{x:vals[0],y:vals[1],z:vals[2],w:vals[3]}),_=>None}}
pub trait Pixel:Copy{const IS_FLOAT:bool;fn from_float(v:f32)->Self;
 fn multiply(a:Self,b:Self)->Self;fn finite(self)->bool;fn zero()->Self;}
impl Pixel for f32{const IS_FLOAT:bool=true;fn from_float(v:f32)->Self{v}
 fn multiply(a:Self,b:Self)->Self{a*b}fn finite(self)->bool{self.is_finite()}
 fn zero()->Self{0.0}}
impl Pixel for u8{const IS_FLOAT:bool=false;
 fn from_float(v:f32)->Self{if v<0.0{0}else if v>1.0-0.5/255.0{255}else{(255.0*v+0.5) as u8}}
 fn multiply(a:Self,b:Self)->Self{((a as u32*b as u32)/255) as u8}
 fn finite(self)->bool{true}fn zero()->Self{0}}
impl Pixel for Half{const IS_FLOAT:bool=true;fn from_float(v:f32)->Self{float_to_half(v)}
 fn multiply(a:Self,b:Self)->Self{float_to_half(half_to_float(a)*half_to_float(b))}
 fn finite(self)->bool{(self.0>>10)&0x1f!=31}fn zero()->Self{Half(0)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn sizes_and_finalize(){let mut m=ImageMetaData::default();
  m.width=4;m.height=2;m.data_type=ImageDataType::Float4;
  assert_eq!(m.memory_size(),128);assert!(m.is_rgba());
  m.colorspace=U_COLORSPACE_SCENE_LINEAR_SRGB.into();
  m.finalize(ImageAlphaType::Unassociated);
  assert!(m.is_compressible_as_srgb&&m.is_unassociated_alpha);}
 #[test] fn conform_rgb_to_rgba(){let mut m=ImageMetaData::default();
  m.width=1;m.height=1;m.channels=3;m.data_type=ImageDataType::Float4;
  let mut p=vec![0.1,0.2,0.3,0.0];m.conform_pixels_f32(&mut p);
  assert_eq!(p,vec![0.1,0.2,0.3,1.0]);}}
