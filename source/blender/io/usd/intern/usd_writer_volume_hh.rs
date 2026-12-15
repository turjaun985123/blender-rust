//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_volume.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_volume.hh";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written-partial: Volume DNA/pxr types replaced by local model";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ModifierType{Nodes,VolumeDisplace,MeshToVolume,Other}
#[derive(Clone,Debug,Default)]
pub struct Volume{pub name:String,pub filepath:String,pub is_sequence:bool,pub grids:Vec<String>,pub bounds_min:[f32;3],pub bounds_max:[f32;3]}
pub struct UsdVolumeWriter{pub usd_filepath:String,pub relative_paths:bool}
#[cfg(test)]mod tests{use super::*;#[test]fn empty(){assert!(Volume::default().grids.is_empty());}}
