//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_points.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_points.cc";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written-partial: pxr UsdGeomPoints attribute sampling, BKE pointcloud/cache-modifier creation, generic primvar type conversion";


use std::collections::HashMap;
#[derive(Clone,Debug,Default)] pub struct PointCloud{pub positions:Vec<[f32;3]>,pub radius:Vec<f32>,pub single_radius:Option<f32>,pub ids:Vec<i32>,pub velocities:Vec<[f32;3]>,pub attrs:HashMap<String,Vec<f32>>}
#[derive(Clone,Debug,Default)] pub struct PointsPrim{pub valid:bool,pub points:Vec<[f32;3]>,pub widths:Vec<f32>,pub widths_interpolation:String,pub ids:Vec<i64>,pub velocities:Vec<[f32;3]>,pub primvars:Vec<(String,bool,Vec<f32>)>,pub time_varying:[bool;3],pub primvar_time_varying:Vec<bool>}
#[derive(Clone,Debug)] pub struct UsdPointsReader{pub prim:PointsPrim,pub name:String,pub object_kind:Option<String>,pub cache_modifier:bool}
impl UsdPointsReader{
 pub fn new(prim:PointsPrim,name:String)->Self{Self{prim,name,object_kind:None,cache_modifier:false}}
 pub fn create_object(&mut self)->PointCloud{self.object_kind=Some("POINTCLOUD".into());PointCloud::default()}
 /// Fill positions (reallocating on count change), radii from widths/2
 /// (single value for constant interpolation), ids, velocities, primvars.
 pub fn read_geometry(&self,existing:Option<PointCloud>)->PointCloud{
  let mut pc=match existing{Some(p) if p.positions.len()==self.prim.points.len()=>p,_=>PointCloud::default()};
  pc.positions=self.prim.points.clone();
  if !self.prim.widths.is_empty(){
   if self.prim.widths_interpolation=="constant"{pc.single_radius=Some(self.prim.widths[0]/2.0);}
   else{pc.radius=(0..pc.positions.len()).map(|i|self.prim.widths.get(i).copied().unwrap_or(0.0)/2.0).collect();}
  }
  self.read_ids(&mut pc);self.read_velocities(&mut pc);self.read_custom_data(&mut pc);pc}
 pub fn read_ids(&self,pc:&mut PointCloud){if !self.prim.ids.is_empty(){pc.ids=self.prim.ids.iter().take(pc.positions.len()).map(|v|*v as i32).collect();}}
 pub fn read_velocities(&self,pc:&mut PointCloud){if !self.prim.velocities.is_empty(){pc.velocities=self.prim.velocities.clone();}}
 pub fn read_custom_data(&self,pc:&mut PointCloud){
  for (name,is_array,vals) in &self.prim.primvars{
   if !is_array{continue;}
   // Upstream aborts the whole loop on an unconvertible type; empty vals
   // models that failure here.
   if vals.is_empty(){return;}
   pc.attrs.insert(name.clone(),vals.clone());
  }}
 pub fn is_animated(&self)->bool{self.prim.valid&&(self.prim.time_varying.iter().any(|f|*f)||self.prim.primvar_time_varying.iter().any(|f|*f))}
 pub fn read_object_data(&mut self)->PointCloud{let pc=self.read_geometry(None);if self.is_animated(){self.cache_modifier=true;}pc}
}
#[cfg(test)] mod tests{use super::*;#[test] fn widths_ids(){let p=PointsPrim{valid:true,points:vec![[0.0;3],[1.0;3]],widths:vec![2.0,4.0],ids:vec![5,6],..Default::default()};let r=UsdPointsReader::new(p,"P".into());let pc=r.read_geometry(None);assert_eq!(pc.radius,vec![1.0,2.0]);assert_eq!(pc.ids,vec![5,6]);}
#[test] fn constant_width(){let p=PointsPrim{valid:true,points:vec![[0.0;3]],widths:vec![3.0],widths_interpolation:"constant".into(),..Default::default()};assert_eq!(UsdPointsReader::new(p,"P".into()).read_geometry(None).single_radius,Some(1.5));}}
