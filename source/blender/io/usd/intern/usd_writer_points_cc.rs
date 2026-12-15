//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_points.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_points.cc";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written-partial: pxr UsdGeomPoints authoring and Blender attribute system omitted; pure point/width/id/velocity/primvar assembly implemented";

use std::collections::BTreeMap;
pub type Vec3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Domain{Point,Corner,Face,Edge,Curve,Instance}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PointCloud{pub positions:Vec<Vec3>,pub radius:Vec<f32>,pub ids:Vec<i64>,pub velocities:Vec<Vec3>}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PointsPrim{pub points:Vec<Vec3>,pub widths:Vec<f32>,pub ids:Vec<i64>,pub velocities:Vec<Vec3>,pub primvars:BTreeMap<String,(String,Vec<f32>)>}
/// USD interpolation token for a Blender attribute domain, if representable
/// on a points prim (only per-point data maps directly).
pub fn convert_domain_to_usd(domain:Domain)->Option<&'static str>{match domain{Domain::Point=>Some("vertex"),Domain::Instance=>Some("instance"),_=>None}}
pub fn write_ids(cloud:&PointCloud,out:&mut PointsPrim){if cloud.ids.len()==cloud.positions.len(){out.ids=cloud.ids.clone();}}
pub fn write_velocities(cloud:&PointCloud,out:&mut PointsPrim){if cloud.velocities.len()==cloud.positions.len(){out.velocities=cloud.velocities.clone();}}
pub fn write_generic_data(out:&mut PointsPrim,name:&str,domain:Domain,values:Vec<f32>)->bool{
 match convert_domain_to_usd(domain){Some(interp)=>{out.primvars.insert(name.to_string(),(interp.to_string(),values));true}None=>false}}
/// Widths are diameters: twice the point radius, defaulting when absent.
pub fn widths_from_radius(radius:&[f32],count:usize)->Vec<f32>{(0..count).map(|i|radius.get(i).copied().unwrap_or(0.01)*2.0).collect()}
pub fn do_write(cloud:&PointCloud,custom:&[(String,Domain,Vec<f32>)])->PointsPrim{
 let mut out=PointsPrim{points:cloud.positions.clone(),widths:widths_from_radius(&cloud.radius,cloud.positions.len()),..Default::default()};
 write_ids(cloud,&mut out);write_velocities(cloud,&mut out);
 for(name,domain,values)in custom{if name!="position"&&name!="radius"&&name!="id"&&name!="velocity"{write_generic_data(&mut out,name,*domain,values.clone());}}
 out
}
#[cfg(test)]mod tests{use super::*;
#[test]fn widths_double_radius(){assert_eq!(widths_from_radius(&[0.5],2),vec![1.0,0.02]);}
#[test]fn domains(){assert_eq!(convert_domain_to_usd(Domain::Point),Some("vertex"));assert_eq!(convert_domain_to_usd(Domain::Face),None);}
#[test]fn write_skips_builtins(){let c=PointCloud{positions:vec![[0.,0.,0.]],ids:vec![3],..Default::default()};let out=do_write(&c,&[("position".into(),Domain::Point,vec![0.]),("heat".into(),Domain::Point,vec![1.])]);assert_eq!(out.ids,vec![3]);assert!(out.primvars.contains_key("heat"));assert!(!out.primvars.contains_key("position"));}
}
