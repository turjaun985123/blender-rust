//! Rust port of upstream Blender file `intern/cycles/integrator/tile.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/tile.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written-partial: declaration only, heuristic in tile_cpp port";

use std::fmt;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct TileSize { pub width:i32, pub height:i32, pub num_samples:i32 }
impl TileSize { pub fn new(width:i32,height:i32,num_samples:i32)->Self{
        Self{width,height,num_samples} }
    pub fn path_states(&self)->i64{ self.width as i64*self.height as i64
        *self.num_samples as i64 } }
impl fmt::Display for TileSize { fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{
    write!(f,"size: ({}, {}), num_samples: {}",self.width,self.height,self.num_samples) } }
/// Best tile for an image given the number of concurrent path states; the
/// heuristic itself lives in the tile.cpp port.
pub trait TileSizeCalculator { fn tile_calculate_best_size(&self,accel_rt:bool,
    image_size:(i32,i32),num_samples:i32,max_num_path_states:i32,
    scrambling_distance:f32)->TileSize; }
#[cfg(test)] mod tests { use super::*;
  #[test] fn display_and_states(){ let t=TileSize::new(8,8,4);
    assert_eq!(t.path_states(),256); assert!(t.to_string().contains("num_samples: 4")); } }
