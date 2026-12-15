//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_camera.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_camera.hh";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";


pub const CAM_PERSP:i32=0; pub const CAM_ORTHO:i32=1; pub const CAM_PANO:i32=2;
#[derive(Clone,Debug,Default)] pub struct Camera{pub type_:i32,pub lens:f32,pub sensor_x:f32,pub sensor_y:f32,pub sensor_fit:i32,pub shiftx:f32,pub shifty:f32,pub clip_start:f32,pub clip_end:f32}
/// Camera writer declaration; only perspective cameras are supported.
#[derive(Clone,Debug,Default)] pub struct UsdCameraWriter{pub usd_path:String}
impl UsdCameraWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path}}
 pub fn is_supported(camera:&Camera)->bool{camera.type_==CAM_PERSP}
}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert!(UsdCameraWriter::is_supported(&Camera{type_:CAM_PERSP,..Default::default()}));
 assert!(!UsdCameraWriter::is_supported(&Camera{type_:CAM_ORTHO,..Default::default()}));}}
