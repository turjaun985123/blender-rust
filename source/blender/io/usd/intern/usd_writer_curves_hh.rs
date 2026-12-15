//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_curves.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_curves.hh";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";


pub const CURVE_TYPE_CATMULL_ROM:i8=0;
pub const CURVE_TYPE_POLY:i8=1;
pub const CURVE_TYPE_BEZIER:i8=2;
pub const CURVE_TYPE_NURBS:i8=3;
#[derive(Clone,Debug,Default)] pub struct CurvesGeometry{
 pub positions:Vec<[f32;3]>,pub offsets:Vec<usize>,pub curve_types:Vec<i8>,
 pub cyclic:Vec<bool>,pub radii:Vec<f32>,pub handle_left:Vec<[f32;3]>,pub handle_right:Vec<[f32;3]>}
impl CurvesGeometry{pub fn curves_num(&self)->usize{self.offsets.len().saturating_sub(1)}}
/// Curves writer declaration; remembers the first frame's curve type since
/// USD cannot animate it.
#[derive(Clone,Debug)] pub struct UsdCurvesWriter{pub usd_path:String,pub first_frame_curve_type:i8}
impl UsdCurvesWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path,first_frame_curve_type:-1}}
 pub fn curve_type_name(t:i8)->&'static str{match t{0=>"Catmull Rom",1=>"Poly",2=>"Bezier",3=>"NURBS",_=>"Unknown"}}
}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert_eq!(UsdCurvesWriter::curve_type_name(CURVE_TYPE_NURBS),"NURBS");}}
