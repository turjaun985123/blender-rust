//! Rust conversion of upstream Blender file `intern/cycles/util/types_image.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_image.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 236;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const IMAGE_MISSING_RGBA:[f32;4]=[1.0,0.0,1.0,1.0];
pub const IMAGE_MISSING_RGB:[f32;3]=[1.0,0.0,1.0];
pub const KERNEL_IMAGE_NONE:u32=i32::MAX as u32;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum InterpolationType{None=255,Linear=0,Closest=1,Cubic=2,Smart=3,NumTypes=4}
pub const INTERPOLATION_NUM_TYPES:i32=4;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageDataType{Float4=0,Byte4=1,Half4=2,Float=3,Byte=4,Half=5,Ushort4=6,Ushort=7,
 NanovdbFloat=8,NanovdbFloat3=9,NanovdbFloat4=10,NanovdbFpn=11,NanovdbFp16=12,NanovdbEmpty=13,NumTypes=14}
pub fn is_nanovdb_type(ty:i32)->bool{
 ty>=ImageDataType::NanovdbFloat as i32&&ty<=ImageDataType::NanovdbEmpty as i32}
pub fn image_data_type_channels(ty:ImageDataType)->i32{match ty{
 ImageDataType::Float4|ImageDataType::Byte4|ImageDataType::Half4
 |ImageDataType::Ushort4|ImageDataType::NanovdbFloat4=>4,
 ImageDataType::NanovdbFloat3=>3,
 ImageDataType::Float|ImageDataType::Byte|ImageDataType::Half|ImageDataType::Ushort
 |ImageDataType::NanovdbFloat|ImageDataType::NanovdbFpn|ImageDataType::NanovdbFp16=>1,
 ImageDataType::NanovdbEmpty=>0,ImageDataType::NumTypes=>4}}
pub fn image_dimension_at_mip_level(size:i32,miplevel:i32)->i32{1.max(size>>miplevel)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageAlphaType{Unassociated=0,Associated=1,ChannelPacked=2,Ignore=3,Auto=4,NumTypes=5}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageFormatType{Plain=0,Equiangular=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ExtensionType{Repeat=0,Extend=1,Clip=2,Mirror=3,NumTypes=4}
#[derive(Clone,Copy,Debug,Default)] pub struct KernelImageInfo{
 pub data:u64,pub data_type:u8,pub interpolation:u8,pub extension:u8,pub pad:u8,
 pub width:u32,pub height:u32,pub inv_width:f32,pub inv_height:f32}
#[derive(Clone,Copy,Debug,Default)] pub struct KernelImageUdim{pub tile:i32,pub image_texture_id:i32}
pub const KERNEL_TILE_LOAD_NONE:u32=0xFFFF_FFFF;
pub const KERNEL_TILE_LOAD_FAILED:u32=KERNEL_TILE_LOAD_NONE-1;
pub const KERNEL_TILE_LOAD_IN_PROGRESS:u32=KERNEL_TILE_LOAD_NONE-2;
pub const KERNEL_TILE_ACCESS_NONE:u32=0;
pub const KERNEL_TILE_ACCESS_REQUESTED:u32=1<<0;
pub const KERNEL_TILE_ACCESS_USED:u32=1<<1;
#[derive(Clone,Copy,Debug)] pub struct KernelImageTexture{
 pub image_info_id:u32,pub tile_descriptor_offset:u32,pub tile_size_shift:i32,
 pub tile_levels:i32,pub tile_num:i32,pub width:i32,pub height:i32,
 pub interpolation:u8,pub extension:u8,pub use_transform_3d:u8,pub channels:u8,
 pub transform_3d:[[f32;4];3],pub average_color:[f32;4]}
impl Default for KernelImageTexture{fn default()->Self{Self{
 image_info_id:KERNEL_IMAGE_NONE,tile_descriptor_offset:KERNEL_TILE_LOAD_NONE,
 tile_size_shift:0,tile_levels:0,tile_num:0,width:0,height:0,
 interpolation:InterpolationType::None as u8,extension:ExtensionType::Repeat as u8,
 use_transform_3d:0,channels:0,transform_3d:[[0.0;4];3],average_color:[0.0;4]}}}
pub const KERNEL_IMAGE_TEX_PADDING:i32=2;
pub type KernelTileDescriptor=u32;
pub fn kernel_tile_descriptor_encode(image_info_id:u32,offset:u32)->KernelTileDescriptor{
 image_info_id|(offset<<24)}
pub fn kernel_tile_descriptor_image_info_id(tile:KernelTileDescriptor)->u32{tile&0xffffff}
pub fn kernel_tile_descriptor_offset(tile:KernelTileDescriptor)->u32{tile>>24}
pub fn kernel_tile_descriptor_loaded(tile:KernelTileDescriptor)->bool{tile<KERNEL_TILE_LOAD_IN_PROGRESS}
pub type KernelImageLoadRequestedCpu=Box<dyn FnMut(usize,i32,i32,i32,&mut KernelTileDescriptor)>;
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 assert_eq!(image_data_type_channels(ImageDataType::NanovdbFloat3),3);
 assert!(is_nanovdb_type(10));assert!(!is_nanovdb_type(3));
 let d=kernel_tile_descriptor_encode(5,2);
 assert_eq!(kernel_tile_descriptor_image_info_id(d),5);
 assert_eq!(kernel_tile_descriptor_offset(d),2);}}
