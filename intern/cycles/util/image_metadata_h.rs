//! Rust equivalent of upstream `intern/cycles/util/image_metadata.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/image_metadata.h";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";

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

impl ImageMetaData{pub fn new()->Self{Self::default()}
 pub fn is_float(&self)->bool{matches!(self.data_type,ImageDataType::Float|ImageDataType::Float4
  |ImageDataType::Half|ImageDataType::Half4)}
 pub fn is_half(&self)->bool{matches!(self.data_type,ImageDataType::Half|ImageDataType::Half4)}
 pub fn is_rgba(&self)->bool{matches!(self.data_type,ImageDataType::Byte4|ImageDataType::Ushort4
  |ImageDataType::Half4|ImageDataType::Float4)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let m=ImageMetaData::new();assert_eq!(m.data_type,ImageDataType::NumTypes);
  assert_eq!(m.colorspace,U_COLORSPACE_SCENE_LINEAR);assert!(m.tile_need_conform);}}
