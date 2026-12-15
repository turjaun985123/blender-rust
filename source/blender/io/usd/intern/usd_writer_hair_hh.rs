//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_hair.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_hair.hh";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";


pub const PART_HAIR_BSPLINE:i32=1<<10;
#[derive(Clone,Debug,Default)] pub struct ParticleSystem{pub flag:i32,pub strands:Vec<Vec<[f32;3]>>,pub color:[f32;3],pub material_slot:i32}
/// Hair writer declaration: particle strands become basis curves; always
/// considered animated.
#[derive(Clone,Debug,Default)] pub struct UsdHairWriter{pub usd_path:String}
impl UsdHairWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path}}
 pub fn check_is_animated()->bool{true}
 pub fn basis_and_wrap(flag:i32)->(&'static str,&'static str,Option<&'static str>){
  if flag&PART_HAIR_BSPLINE!=0{("bspline","cubic",None)}
  else{("catmullRom","cubic",Some("pinned"))}}
}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert_eq!(UsdHairWriter::basis_and_wrap(0).0,"catmullRom");
 assert_eq!(UsdHairWriter::basis_and_wrap(PART_HAIR_BSPLINE).0,"bspline");}}
