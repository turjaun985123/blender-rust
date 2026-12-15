//! Rust port of upstream Blender file `intern/cycles/integrator/work_tile_scheduler.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/work_tile_scheduler.h";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written-partial: BufferParams/KernelWorkTile are stand-ins; scheduling logic in cpp port";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct TileSize { pub width:i32, pub height:i32, pub num_samples:i32 }
#[derive(Clone,Copy,Debug,Default)]
pub struct BufferParams { pub full_x:i32, pub full_y:i32, pub width:i32, pub height:i32,
    pub offset:i32, pub stride:i32 }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct KernelWorkTile { pub x:i32, pub y:i32, pub w:i32, pub h:i32,
    pub start_sample:i32, pub num_samples:i32, pub sample_offset:i32,
    pub offset:i32, pub stride:i32 }
impl KernelWorkTile { pub fn work_size(&self)->i32{ self.w*self.h*self.num_samples } }
/// Feeds work tiles to devices running in parallel over one big tile.
#[derive(Debug,Default)]
pub struct WorkTileScheduler { pub accelerated_rt:bool, pub max_num_path_states:i32,
    pub image_full_offset_px:(i32,i32), pub image_size_px:(i32,i32),
    pub offset:i32, pub stride:i32, pub scrambling_distance:f32,
    pub sample_start:i32, pub samples_num:i32, pub sample_offset:i32,
    pub tile_size:TileSize, pub num_tiles_x:i32, pub num_tiles_y:i32,
    pub total_tiles_num:i32, pub num_tiles_per_sample_range:i32,
    pub next_work_index:i32, pub total_work_size:i32 }
impl WorkTileScheduler {
    pub fn new()->Self{ Self::default() }
    pub fn set_accelerated_rt(&mut self,v:bool){ self.accelerated_rt=v; }
    pub fn set_max_num_path_states(&mut self,v:i32){ self.max_num_path_states=v; }
    pub fn remaining(&self)->i32{ (self.total_work_size-self.next_work_index).max(0) }
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn defaults(){ let mut s=WorkTileScheduler::new();
    s.set_max_num_path_states(1024); assert_eq!(s.remaining(),0); } }
