//! Rust equivalent of upstream Blender file `source/blender/io/otio/exporter/otio_export_resolve.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/exporter/otio_export_resolve.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct Scene{pub name:String,pub width:i32,pub height:i32}
#[derive(Clone,Debug,Default)] pub struct Strip{pub name:String,pub channel:i32,pub locked:bool}
pub type LinkGroups=std::collections::BTreeMap<String,i64>;
pub const RESOLVE_METADATA_KEY:&str="Resolve_OTIO";
#[cfg(test)] mod tests{use super::*;#[test] fn key(){assert_eq!(RESOLVE_METADATA_KEY,"Resolve_OTIO");}}
