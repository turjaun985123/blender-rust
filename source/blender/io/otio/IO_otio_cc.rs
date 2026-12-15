//! Rust equivalent of upstream Blender file `source/blender/io/otio/IO_otio.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/IO_otio.cc";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: dispatch to exporter/importer mains represented by trait stand-in";

#[derive(Clone,Debug,Default)] pub struct OtioExportParams{pub filepath:String,pub use_resolve_metadata:bool}
#[derive(Clone,Debug,Default)] pub struct OtioImportParams{pub filepath:String}
#[derive(Clone,Debug,Default)] pub struct Scene{pub name:String}
pub trait OtioBackend{
 fn exporter_main(&mut self,params:&OtioExportParams)->Result<(),String>;
 fn importer_main(&mut self,params:&OtioImportParams)->Result<Scene,String>;}
pub fn otio_export<B:OtioBackend>(backend:&mut B,params:&OtioExportParams)->Result<(),String>{backend.exporter_main(params)}
pub fn otio_import<B:OtioBackend>(backend:&mut B,params:&OtioImportParams)->Result<Scene,String>{backend.importer_main(params)}
#[cfg(test)] mod tests{use super::*;
 struct Fake;impl OtioBackend for Fake{
  fn exporter_main(&mut self,_:&OtioExportParams)->Result<(),String>{Ok(())}
  fn importer_main(&mut self,_:&OtioImportParams)->Result<Scene,String>{Ok(Scene{name:"S".into()})}}
 #[test] fn dispatch(){assert!(otio_export(&mut Fake,&OtioExportParams::default()).is_ok());
  assert_eq!(otio_import(&mut Fake,&OtioImportParams::default()).unwrap().name,"S");}}
