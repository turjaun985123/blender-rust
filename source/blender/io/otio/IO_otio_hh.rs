//! Rust equivalent of upstream Blender file `source/blender/io/otio/IO_otio.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/IO_otio.hh";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct OtioExportParams{pub filepath:String,pub use_resolve_metadata:bool,pub reports:Vec<String>}
#[derive(Clone,Debug,Default)] pub struct OtioImportParams{pub filepath:String,pub reports:Vec<String>}
#[derive(Clone,Debug,Default)] pub struct Scene{pub name:String,pub frame_start:i32,pub frame_end:i32,pub fps:f64}
#[derive(Clone,Debug,Default)] pub struct Context{pub scene:Option<Scene>}
pub trait OtioIo{
 fn otio_export(&mut self,params:&OtioExportParams)->Result<(),String>;
 fn otio_import(&mut self,params:&OtioImportParams)->Result<Scene,String>;}
#[cfg(test)] mod tests{use super::*;#[test] fn defaults(){assert!(!OtioExportParams::default().use_resolve_metadata);}}
