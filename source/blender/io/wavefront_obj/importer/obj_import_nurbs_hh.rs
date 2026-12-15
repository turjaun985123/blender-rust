//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_import_nurbs.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_import_nurbs.hh";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written-partial: CurvesGeometry replaced by local curve model";

pub type Vec3=[f32;3];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct NurbsElement{pub group:String,pub degree:i32,pub range:[f32;2],pub curv_indices:Vec<i32>,pub parm:Vec<f32>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum KnotMode{Normal,Endpoint,Bezier,EndpointBezier,Cyclic,Custom}
#[derive(Clone,Debug,PartialEq)]
pub struct CurveData{pub name:String,pub points:Vec<Vec3>,pub order:i32,pub cyclic:bool,pub knot_mode:KnotMode,pub knots:Vec<f32>}
pub fn multiplicity_sequence(knots:&[f32])->Vec<i32>{let mut out:Vec<i32>=Vec::new();let mut prev:Option<f32>=None;
 for &k in knots{if prev.map(|p|(p-k).abs()<1e-6).unwrap_or(false){*out.last_mut().unwrap()+=1;}else{out.push(1);prev=Some(k);}}out}
pub fn valid_degree(element:&NurbsElement)->i32{
 let max_degree=(element.curv_indices.len()as i32-1).max(1);
 element.degree.clamp(1,max_degree)}
pub fn detect_clamped_endpoint(degree:i32,multiplicity:&[i32])->bool{
 if multiplicity.len()<2{return false;}
 let order=degree+1;
 let begin=multiplicity[0]==order||(multiplicity[0]==1&&multiplicity[1]==degree);
 let end=multiplicity[multiplicity.len()-1]==order
  ||(multiplicity[multiplicity.len()-1]==1&&multiplicity[multiplicity.len()-2]==degree);
 begin&&end}
pub fn almost_equal_relative(a:f32,b:f32,eps:f32)->bool{(a-b).abs()<=eps*a.abs().max(b.abs()).max(1.0)}
pub fn detect_uniform(knots:&[f32])->bool{
 if knots.len()<3{return true;}
 let step=knots[1]-knots[0];
 knots.windows(2).all(|w|almost_equal_relative(w[1]-w[0],step,1e-4))}

#[cfg(test)]mod tests{use super::*;#[test]fn clamped(){assert!(detect_clamped_endpoint(3,&[4,1,1,4]));}}
