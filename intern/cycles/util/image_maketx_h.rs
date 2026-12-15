//! Rust equivalent of upstream `intern/cycles/util/image_maketx.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/image_maketx.h";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageDataType{Float4=0,Byte4=1,Half4=2,Float=3,Byte=4,Half=5,Ushort4=6,Ushort=7,
 NanovdbFloat=8,NanovdbFloat3=9,NanovdbFloat4=10,NanovdbFpn=11,NanovdbFp16=12,NanovdbEmpty=13,
 NumTypes=14}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageAlphaType{Unassociated=0,Associated=1,ChannelPacked=2,Ignore=3,Auto=4,NumTypes=5}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageFormatType{Plain=0,Equiangular=1}
pub const U_COLORSPACE_DATA:&str="data";
pub const U_COLORSPACE_SCENE_LINEAR:&str="scene_linear";
pub const U_COLORSPACE_SCENE_LINEAR_SRGB:&str="scene_linear_srgb";
pub fn colorspace_is_data(cs:&str)->bool{cs==U_COLORSPACE_DATA}

pub const TX_FILE_FORMAT_VERSION:i32=0;
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ImageMetaData{pub channels:i32,pub width:i64,pub height:i64,
 pub colorspace:String,pub is_compressible_as_srgb:bool,pub is_tx_file:bool}
pub type CancelFn<'a>=Option<&'a dyn Fn()->bool>;
pub fn make_tx_get_file_colorspace(m:&ImageMetaData)->&'static str{
 if colorspace_is_data(&m.colorspace){U_COLORSPACE_DATA}
 else if m.is_compressible_as_srgb{U_COLORSPACE_SCENE_LINEAR_SRGB}
 else{U_COLORSPACE_SCENE_LINEAR}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn colorspace_choice(){let mut m=ImageMetaData::default();
  assert_eq!(make_tx_get_file_colorspace(&m),U_COLORSPACE_SCENE_LINEAR);
  m.is_compressible_as_srgb=true;
  assert_eq!(make_tx_get_file_colorspace(&m),U_COLORSPACE_SCENE_LINEAR_SRGB);
  assert_eq!(TX_FILE_FORMAT_VERSION,0);}}
