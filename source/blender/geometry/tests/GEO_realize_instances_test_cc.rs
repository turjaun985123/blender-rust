//! Rust conversion of upstream Blender file `source/blender/geometry/tests/GEO_realize_instances_test.cc` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/tests/GEO_realize_instances_test.cc";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default,PartialEq)]
pub struct CurvesGeometry{pub offsets:Vec<i32>,pub cyclic:Vec<bool>,pub test_index:Vec<i32>,
 pub positions:Vec<[f32;3]>}
impl CurvesGeometry{
 pub fn new(offsets:&[i32],cyclic:&[bool])->Self{
  assert!(!offsets.is_empty()&&cyclic.len()==offsets.len()-1);
  let points=*offsets.last().unwrap() as usize;
  Self{offsets:offsets.to_vec(),cyclic:cyclic.to_vec(),
   test_index:(0..points as i32).collect(),positions:vec![[0.0;3];points]}}
 pub fn points_num(&self)->usize{self.test_index.len()}
 pub fn curves_num(&self)->usize{self.cyclic.len()}
 pub fn points_by_curve(&self,curve:usize)->std::ops::Range<usize>{
  self.offsets[curve] as usize..self.offsets[curve+1] as usize}}

use std::collections::HashMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AttrDomain{Point,Curve,Instance}
#[derive(Clone,Debug,Default)]
pub struct Instances{pub reference_handles:Vec<i32>,pub transforms:Vec<[f32;16]>,
 pub attributes:HashMap<String,(AttrDomain,Vec<f32>)>,pub references:Vec<CurvesGeometry>}
impl Instances{
 pub fn new(count:usize)->Self{Self{reference_handles:vec![0;count],
  transforms:vec![[0.0;16];count],attributes:HashMap::new(),references:Vec::new()}}
 pub fn add_reference(&mut self,curves:CurvesGeometry)->i32{
  self.references.push(curves);self.references.len() as i32-1}}
#[derive(Clone,Copy,Debug,Default)]
pub struct RealizeInstancesOptions{pub realize_instance_attributes:bool}
/// Attributes that are built-in and domain-restricted on curves; an instance
/// attribute with one of these names must not be written to realized curves.
pub const BUILTIN_CURVES_ATTRIBUTES:&[&str]=&["curve_type","cyclic","position","radius","tilt"];
pub fn create_test_curves(offsets:&[i32])->CurvesGeometry{
 CurvesGeometry::new(offsets,&vec![false;offsets.len()-1])}
/// Realize curve instances into one curves geometry, remapping point
/// indices and (optionally) instance attributes, skipping attributes that
/// collide with built-in curves attributes.
pub fn realize_instances(instances:&Instances,options:RealizeInstancesOptions)
 ->(CurvesGeometry,HashMap<String,Vec<f32>>){
 let mut dst=CurvesGeometry{offsets:vec![0],cyclic:Vec::new(),test_index:Vec::new(),positions:Vec::new()};
 let mut realized_attrs:HashMap<String,Vec<f32>>=HashMap::new();
 for (instance_i,&handle) in instances.reference_handles.iter().enumerate(){
  let src=&instances.references[handle as usize];
  for curve in 0..src.curves_num(){
   for p in src.points_by_curve(curve){
    dst.test_index.push(src.test_index[p]);dst.positions.push(src.positions[p]);}
   dst.offsets.push(dst.test_index.len() as i32);dst.cyclic.push(src.cyclic[curve]);}
  if options.realize_instance_attributes{
   for(name,(_domain,values))in &instances.attributes{
    if BUILTIN_CURVES_ATTRIBUTES.contains(&name.as_str()){continue;}
    let entry=realized_attrs.entry(name.clone()).or_default();
    for _ in 0..src.points_num(){entry.push(values[instance_i]);}}}}
 (dst,realized_attrs)}
#[cfg(test)]mod tests{use super::*;
#[test]fn instance_attribute_to_builtin_curves_attribute(){
 let curves=create_test_curves(&[0,3]);
 let mut instances=Instances::new(2);
 let handle=instances.add_reference(curves);
 instances.reference_handles.fill(handle);
 instances.attributes.insert("curve_type".into(),(AttrDomain::Instance,vec![0.0,0.0]));
 let options=RealizeInstancesOptions{realize_instance_attributes:true};
 let (realized,attrs)=realize_instances(&instances,options);
 assert_eq!(realized.points_num(),6);
 assert_eq!(realized.curves_num(),2);
 assert!(!attrs.contains_key("curve_type"));}}
