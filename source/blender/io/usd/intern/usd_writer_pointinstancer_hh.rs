//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_pointinstancer.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_pointinstancer.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: USD stage/pxr types replaced by local prim model";

use std::collections::BTreeMap;
pub type Vec3=[f32;3]; pub type Quat=[f32;4]; // w,x,y,z
#[derive(Clone,Debug,Default,PartialEq)]
pub struct InstanceRef{pub object_name:String,pub prototype_index:usize,pub position:Vec3,pub orientation:Quat,pub scale:Vec3,pub id:i64}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Prototype{pub name:String,pub path:String,pub is_collection:bool,pub children:Vec<String>}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PointInstancerPrim{pub path:String,pub positions:Vec<Vec3>,pub orientations:Vec<Quat>,pub scales:Vec<Vec3>,pub proto_indices:Vec<i32>,pub ids:Vec<i64>,pub invisible_ids:Vec<i64>,pub prototypes:Vec<Prototype>,pub primvars:BTreeMap<String,Vec<f32>>}
#[derive(Clone,Debug,Default)]
pub struct ExporterContext{pub stage_path:String,pub use_instancing:bool,pub export_custom_properties:bool}
#[derive(Clone,Debug,Default)]
pub struct HierarchyContext{pub prim_path:String,pub object_name:String,pub instances:Vec<InstanceRef>,pub prototypes:Vec<Prototype>}
pub struct UsdPointInstancerWriter{pub ctx:ExporterContext}
impl UsdPointInstancerWriter{
 pub fn new(ctx:ExporterContext)->Self{Self{ctx}}
 pub fn do_write(&self,c:&HierarchyContext)->PointInstancerPrim{build_instancer(c)}
}
pub fn build_instancer(c:&HierarchyContext)->PointInstancerPrim{
 let mut p=PointInstancerPrim{path:c.prim_path.clone(),prototypes:c.prototypes.clone(),..Default::default()};
 for i in &c.instances{p.positions.push(i.position);p.orientations.push(i.orientation);p.scales.push(i.scale);p.proto_indices.push(i.prototype_index as i32);p.ids.push(i.id);}
 p
}
#[cfg(test)]mod tests{use super::*;#[test]fn builds(){let c=HierarchyContext{prim_path:"/I".into(),instances:vec![InstanceRef{position:[1.,2.,3.],id:7,..Default::default()}],..Default::default()};let p=build_instancer(&c);assert_eq!(p.positions,vec![[1.,2.,3.]]);assert_eq!(p.ids,vec![7]);}}
