//! Internal 3D texture-paint data: scratch/stroke tiles, image data.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/image_paint_intern.hh";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written";

use std::collections::HashMap;
pub type Vec3=[f32;3];pub type Vec4=[f32;4];pub type Uchar4=[u8;4];
pub const SCRATCH_TILE_BITS:i32=6;
pub const SCRATCH_TILE_SIZE:i32=1<<SCRATCH_TILE_BITS; // 64
pub const SCRATCH_TILE_AREA:i32=SCRATCH_TILE_SIZE*SCRATCH_TILE_SIZE; // 4096
// static_assert upstream: SCRATCH_TILE_BITS == ED_IMAGE_UNDO_TILE_BITS.
pub const ED_IMAGE_UNDO_TILE_BITS:i32=6;
const _:() = assert!(SCRATCH_TILE_BITS==ED_IMAGE_UNDO_TILE_BITS);
#[derive(Clone,Debug,Default)]
pub struct TileColorspaceProcessor{pub buffer_to_linear:u64,pub linear_to_buffer:u64,
 pub is_noop:bool,pub is_srgb_byte:bool}
impl TileColorspaceProcessor{pub fn new()->Self{Self{buffer_to_linear:0,linear_to_buffer:0,is_noop:true,is_srgb_byte:false}}}
#[derive(Clone,Debug,PartialEq)]
pub enum BufferType{None,Float(Vec<Vec4>),Byte(Vec<Uchar4>)}
#[derive(Clone,Debug,PartialEq)]
pub enum MaskBufferType{None,Float(Vec<Vec4>),Byte(Vec<Uchar4>)}
/// Per-image-tile buffers; `allocated` nonzero once allocated (atomic upstream).
#[derive(Clone,Debug)]
pub struct ScratchTiles{pub allocated:Vec<u32>}
impl ScratchTiles{pub fn new(tiles_num:i64)->Self{Self{allocated:vec![0;tiles_num.max(0)as usize]}}
 pub fn mark_allocated(&mut self,i:usize){self.allocated[i]=1;}
 pub fn is_allocated(&self,i:usize)->bool{self.allocated[i]!=0}}
/// Smear scratch: modified flags + 64x64 color/factor/position tiles.
#[derive(Clone,Debug)]
pub struct SmearScratchTiles{pub base:ScratchTiles,pub modified:Vec<bool>,
 pub colors:Vec<Vec<Vec4>>,pub factors:Vec<Vec<f32>>,pub positions:Vec<Vec<Vec3>>}
impl SmearScratchTiles{pub fn new(tiles_num:i64)->Self{let n=tiles_num.max(0)as usize;
 Self{base:ScratchTiles::new(tiles_num),modified:vec![false;n],
  colors:vec![Vec::new();n],factors:vec![Vec::new();n],positions:vec![Vec::new();n]}}}
/// Pre-stroke pixels + stroke color/delta tiles (see paint_blend_stroke_pixels).
#[derive(Clone,Debug)]
pub struct StrokeTiles{pub base:ScratchTiles,pub orig_pixels:Vec<Vec<Vec4>>,pub colors:Vec<Vec<Vec4>>}
impl StrokeTiles{pub fn new(tiles_num:i64)->Self{let n=tiles_num.max(0)as usize;
 Self{base:ScratchTiles::new(tiles_num),orig_pixels:vec![Vec::new();n],colors:vec![Vec::new();n]}}}
pub type TileNumber=i32;
#[derive(Clone,Debug,Default)]
pub struct ImageUser{pub tile:TileNumber}
#[derive(Clone,Debug)]
pub enum CanvasImageUser{Owned(ImageUser),Borrowed(ImageUser)}
impl Default for CanvasImageUser{fn default()->Self{Self::Owned(ImageUser::default())}}
#[derive(Default)]
pub struct ImageData{pub image:Option<u64>,pub image_user:CanvasImageUser,
 pub is_data_colorspace:bool,pub image_buffers:HashMap<TileNumber,Option<u64>>,
 pub data_buffers:HashMap<TileNumber,BufferType>,
 pub mask_buffers:HashMap<TileNumber,MaskBufferType>,
 pub processors:HashMap<TileNumber,TileColorspaceProcessor>,
 pub undo_tile_pushed:HashMap<TileNumber,Vec<u32>>,
 pub stroke_tiles:HashMap<TileNumber,StrokeTiles>,
 pub seam_tile_modified:HashMap<TileNumber,Vec<bool>>,
 pub scratch_tiles:HashMap<TileNumber,SmearScratchTiles>}
impl ImageData{
 pub fn image_user_get(&self)->&ImageUser{match&self.image_user{
  CanvasImageUser::Owned(u)|CanvasImageUser::Borrowed(u)=>u}}
 /// init_active_image: None when no canvas image; init_mask_image:
 /// None without stencil, else data colorspace.
 pub fn init_active_image(canvas:Option<(u64,CanvasImageUser)>)->Option<Self>{
  canvas.map(|(image,user)|Self{image:Some(image),image_user:user,..Default::default()})}
 pub fn init_mask_image(stencil:Option<u64>)->Option<Self>{
  stencil.map(|image|Self{image:Some(image),is_data_colorspace:true,..Default::default()})}
}
/// Scratch tiles covering a w x h buffer.
pub fn scratch_tiles_for(w:i32,h:i32)->(i64,i64){
 (((w+SCRATCH_TILE_SIZE-1)>>SCRATCH_TILE_BITS)as i64,
  ((h+SCRATCH_TILE_SIZE-1)>>SCRATCH_TILE_BITS)as i64)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn constants(){assert_eq!((SCRATCH_TILE_SIZE,SCRATCH_TILE_AREA),(64,4096));
  assert_eq!(scratch_tiles_for(64,65),(1,2));assert_eq!(scratch_tiles_for(0,0),(0,0));}
 #[test]fn init_paths(){assert!(ImageData::init_active_image(None).is_none());
  assert!(ImageData::init_mask_image(None).is_none());
  let m=ImageData::init_mask_image(Some(7)).unwrap();assert!(m.is_data_colorspace);}
 #[test]fn tiles_sized(){let s=SmearScratchTiles::new(3);assert_eq!(s.modified.len(),3);
  let mut t=ScratchTiles::new(2);t.mark_allocated(1);assert!(t.is_allocated(1));}}
