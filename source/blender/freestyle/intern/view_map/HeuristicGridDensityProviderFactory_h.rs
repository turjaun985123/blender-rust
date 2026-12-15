//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/HeuristicGridDensityProviderFactory.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/HeuristicGridDensityProviderFactory.h";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug)]
pub struct HeuristicGridDensityProviderFactory{pub size_factor:f64,pub num_faces:u32}
impl HeuristicGridDensityProviderFactory{
 pub fn new(size_factor:f64,num_faces:u32)->Self{Self{size_factor,num_faces}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn stores_params(){let f=HeuristicGridDensityProviderFactory::new(2.0,100);assert_eq!(f.num_faces,100);}}
