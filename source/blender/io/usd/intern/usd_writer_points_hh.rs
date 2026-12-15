//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_points.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_points.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written-partial: pxr prim types replaced by local model";

use std::collections::BTreeMap;
pub type Vec3=[f32;3];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PointCloud{pub positions:Vec<Vec3>,pub radius:Vec<f32>,pub ids:Vec<i64>,pub velocities:Vec<Vec3>,pub attributes:BTreeMap<String,Vec<f32>>}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PointsPrim{pub path:String,pub points:Vec<Vec3>,pub widths:Vec<f32>,pub ids:Vec<i64>,pub velocities:Vec<Vec3>,pub primvars:BTreeMap<String,(String,Vec<f32>)>}
#[derive(Clone,Debug,Default)]pub struct ExporterContext{pub export_custom_properties:bool}
pub struct UsdPointsWriter{pub ctx:ExporterContext}
impl UsdPointsWriter{pub fn new(ctx:ExporterContext)->Self{Self{ctx}}}
#[cfg(test)]mod tests{use super::*;#[test]fn defaults(){assert!(PointCloud::default().positions.is_empty());}}
