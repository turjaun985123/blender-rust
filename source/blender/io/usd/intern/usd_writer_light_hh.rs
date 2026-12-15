//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_light.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_light.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";


pub const LA_LOCAL:i32=0; pub const LA_SUN:i32=1; pub const LA_SPOT:i32=2; pub const LA_AREA:i32=4;
pub const LA_AREA_SQUARE:i32=0; pub const LA_AREA_RECT:i32=1;
pub const LA_AREA_DISK:i32=4; pub const LA_AREA_ELLIPSE:i32=5;
pub const LA_USE_TEMPERATURE:i32=1<<24; pub const LA_UNNORMALIZED:i32=1<<25;
#[derive(Clone,Debug,Default)] pub struct Light{pub type_:i32,pub area_shape:i32,pub energy:f32}
/// Light writer declaration; every light type is supported.
#[derive(Clone,Debug,Default)] pub struct UsdLightWriter{pub usd_path:String}
impl UsdLightWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path}}
 pub fn is_supported()->bool{true}
 pub fn prim_type(light:&Light)->&'static str{
  match light.type_{
   LA_AREA=>match light.area_shape{LA_AREA_DISK|LA_AREA_ELLIPSE=>"DiskLight",_=>"RectLight"},
   LA_SUN=>"DistantLight",_=>"SphereLight"}}
}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert_eq!(UsdLightWriter::prim_type(&Light{type_:LA_SUN,..Default::default()}),"DistantLight");}}
