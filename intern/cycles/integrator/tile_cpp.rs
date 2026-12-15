//! Rust port of upstream Blender file `intern/cycles/integrator/tile.cpp` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/tile.cpp";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written";

use std::fmt;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct TileSize { pub width:i32, pub height:i32, pub num_samples:i32 }
impl TileSize { pub fn new(width:i32,height:i32,num_samples:i32)->Self{
    Self{width,height,num_samples} } }
impl fmt::Display for TileSize { fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{
    write!(f,"size: ({}, {}), num_samples: {}",self.width,self.height,self.num_samples) } }
fn is_power_of_two(x:u32)->bool{ x!=0 && (x&(x-1))==0 }
fn prev_power_of_two(x:u32)->u32{ 1<<(31-x.leading_zeros()) }
fn next_power_of_two(x:u32)->u32{ if x<=1{1}else{1<<(32-(x-1).leading_zeros())} }
pub fn round_down_to_power_of_two(x:u32)->u32{
    if is_power_of_two(x){x}else{prev_power_of_two(x)} }
pub fn round_up_to_power_of_two(x:u32)->u32{
    if is_power_of_two(x){x}else{next_power_of_two(x)} }

/// Pick a tile keeping path-tracing threads spatially local while filling the
/// device: prefer small tiles with more samples, powers of two where possible.
pub fn tile_calculate_best_size(accel_rt:bool,image_size:(i32,i32),num_samples:i32,
        max_num_path_states:i32,scrambling_distance:f32)->TileSize{
    if max_num_path_states==1 { return TileSize::new(1,1,1); }
    let num_pixels=image_size.0 as i64*image_size.1 as i64;
    let num_pixel_samples=num_pixels*num_samples as i64;
    if max_num_path_states as i64>=num_pixel_samples {
        return TileSize::new(image_size.0,image_size.1,num_samples); }
    let mut tile=TileSize::default();
    let per_sample=max_num_path_states/num_samples.max(1);
    if scrambling_distance<0.9 && accel_rt {
        // Large tiles suit short scrambling distance on accelerated RT.
        tile.width=image_size.0.min(max_num_path_states);
        tile.height=image_size.1.min((max_num_path_states/tile.width.max(1)).max(1));
    } else if per_sample!=0 {
        let side=round_down_to_power_of_two(
            (per_sample as f64).sqrt().round() as u32) as i32;
        tile.width=side; tile.height=side;
    } else { tile.width=1; tile.height=1; }
    if num_samples==1 { tile.num_samples=1; }
    else {
        // Uniform division of the sample range beats one huge chunk + remainder.
        tile.num_samples=(round_up_to_power_of_two(
            ((num_samples/2) as f64).sqrt().round() as u32) as i32).min(num_samples);
        let area=tile.width*tile.height;
        tile.num_samples=tile.num_samples.min(max_num_path_states/area.max(1));
    }
    debug_assert!(tile.width>=1 && tile.height>=1 && tile.num_samples>=1);
    debug_assert!(tile.width*tile.height*tile.num_samples<=max_num_path_states);
    tile }
#[cfg(test)] mod tests { use super::*;
  #[test] fn single_state(){ assert_eq!(tile_calculate_best_size(false,(64,64),8,1,1.0),
    TileSize::new(1,1,1)); }
  #[test] fn fits_entirely(){ assert_eq!(tile_calculate_best_size(false,(4,4),2,1024,1.0),
    TileSize::new(4,4,2)); }
  #[test] fn bounded_by_states(){ let t=tile_calculate_best_size(false,(512,512),64,8192,1.0);
    assert!(t.width*t.height*t.num_samples<=8192); assert!(t.num_samples>=1); }
  #[test] fn pow2_helpers(){ assert_eq!(round_down_to_power_of_two(13),8);
    assert_eq!(round_up_to_power_of_two(13),16); assert_eq!(round_up_to_power_of_two(16),16); } }
