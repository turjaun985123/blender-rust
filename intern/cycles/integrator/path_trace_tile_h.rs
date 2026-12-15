//! Rust port of upstream Blender file `intern/cycles/integrator/path_trace_tile.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/path_trace_tile.h";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: OutputDriver::Tile and PathTrace are stand-ins";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct TileGeometry { pub offset:(i32,i32), pub size:(i32,i32),
    pub full_size:(i32,i32) }
/// OutputDriver tile backed by the path tracer's big-tile render buffers.
pub struct PathTraceTile { pub geometry:TileGeometry, pub layer:String, pub view:String,
    pub copied_from_device:bool }
impl PathTraceTile {
    pub fn new(offset:(i32,i32),size:(i32,i32),full_size:(i32,i32),
            layer:&str,view:&str)->Self{
        Self{geometry:TileGeometry{offset,size,full_size},layer:layer.to_string(),
            view:view.to_string(),copied_from_device:false} }
    pub fn pixel_count(&self)->i64{ self.geometry.size.0 as i64
        *self.geometry.size.1 as i64 }
}
pub trait OutputTile {
    fn get_pass_pixels(&mut self,pass_name:&str,num_channels:i32,pixels:&mut [f32])->bool;
    fn set_pass_pixels(&mut self,pass_name:&str,num_channels:i32,pixels:&[f32])->bool;
}
#[cfg(test)] mod tests { use super::*;
  #[test] fn geometry(){ let t=PathTraceTile::new((4,8),(16,16),(64,64),"ViewLayer","");
    assert_eq!(t.pixel_count(),256); assert!(!t.copied_from_device); } }
