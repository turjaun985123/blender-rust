//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Pow23GridDensityProvider.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Pow23GridDensityProvider.h";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";

pub type Proscenium=[f64;4];
#[derive(Clone,Copy,Debug,Default)]
pub struct GridDensity{pub cells_x:u32,pub cells_y:u32,pub cell_size:f32,pub cell_origin:[f32;2]}
#[derive(Clone,Copy,Debug)]
pub struct Pow23GridDensityProvider{pub density:GridDensity,pub num_faces:u32}
#[derive(Clone,Copy,Debug)]
pub struct Pow23GridDensityProviderFactory{pub num_faces:u32}
impl Pow23GridDensityProviderFactory{pub fn new(num_faces:u32)->Self{Self{num_faces}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn factory(){assert_eq!(Pow23GridDensityProviderFactory::new(27).num_faces,27);}}
