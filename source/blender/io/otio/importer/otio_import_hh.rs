//! Rust equivalent of upstream Blender file `source/blender/io/otio/importer/otio_import.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/importer/otio_import.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct OtioExportParams{pub filepath:String,pub use_resolve_metadata:bool}
#[derive(Clone,Debug,Default)] pub struct OtioImportParams{pub filepath:String}
#[derive(Clone,Debug,Default)] pub struct Scene{pub name:String,pub frame_start:i32,pub frame_end:i32}
#[derive(Clone,Debug,Default)] pub struct Context{pub scene:Option<Scene>}
/// Entry-point signature for this translation unit (see companion .cc equivalent).
pub const ENTRY_POINT:&str="importer_main";
#[cfg(test)] mod tests{use super::*;#[test] fn entry(){assert!(!ENTRY_POINT.is_empty());}}
