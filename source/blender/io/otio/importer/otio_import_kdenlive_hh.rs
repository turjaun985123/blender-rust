//! Rust equivalent of upstream Blender file `source/blender/io/otio/importer/otio_import_kdenlive.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/importer/otio_import_kdenlive.hh";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct GeneratorReference{pub generator_kind:String,pub parameters:Vec<(String,String)>}
pub const KDENLIVE_SOLID_COLOR:&str="kdenlive:SolidColor";
#[cfg(test)] mod tests{use super::*;#[test] fn kind(){assert!(KDENLIVE_SOLID_COLOR.starts_with("kdenlive:"));}}
