//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_import_nurbs.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_import_nurbs.cc";
pub const ORIGINAL_LINES: u32 = 364;
pub const STATUS: &str = "written-partial: CurvesGeometry creation omitted; degree validation and knot-mode detection implemented";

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

pub fn is_valid(element:&NurbsElement)->bool{element.curv_indices.len()>=2&&element.degree>=1}
pub fn repeating_cyclic_point_num(order:i32,knots:&[f32])->i32{
 let mult=multiplicity_sequence(knots);
 if mult.is_empty(){0}else{(order-mult[0]).max(0)}}
pub fn detect_knot_mode(degree:i32,knots:&[f32],point_count:usize,close_loops:bool)->(KnotMode,bool){
 let mult=multiplicity_sequence(knots);
 let clamped=detect_clamped_endpoint(degree,&mult);
 // Cyclic: uniform knots wrapping around, endpoints not clamped.
 if close_loops&&!clamped&&detect_uniform(knots)&&point_count>degree as usize{
  return (KnotMode::Cyclic,true);}
 if clamped{
  // Bezier-clamped: interior multiplicities equal degree.
  let interior=&mult[1..mult.len().saturating_sub(1)];
  if degree>1&&!interior.is_empty()&&interior.iter().all(|&m|m==degree){
   return (KnotMode::EndpointBezier,false);}
  return (KnotMode::Endpoint,false);}
 if detect_uniform(knots){(KnotMode::Normal,false)}else{(KnotMode::Custom,false)}}
pub fn create_curve(name:&str,element:&NurbsElement,vertices:&[Vec3],close_loops:bool)->Option<CurveData>{
 if !is_valid(element){return None;}
 let degree=valid_degree(element);
 let points:Vec<Vec3>=element.curv_indices.iter().filter_map(|&i|vertices.get(i as usize).copied()).collect();
 if points.len()<2{return None;}
 let (mode,cyclic)=detect_knot_mode(degree,&element.parm,points.len(),close_loops);
 Some(CurveData{name:name.into(),points,order:degree+1,cyclic,knot_mode:mode,knots:element.parm.clone()})}
#[cfg(test)]mod tests{use super::*;
#[test]fn endpoint_mode(){let (mode,cyclic)=detect_knot_mode(3,&[0.,0.,0.,0.,1.,2.,3.,3.,3.,3.],6,true);
 assert_eq!(mode,KnotMode::Endpoint);assert!(!cyclic);}
#[test]fn cyclic_mode(){let (mode,cyclic)=detect_knot_mode(3,&[0.,1.,2.,3.,4.,5.,6.,7.],5,true);
 assert_eq!(mode,KnotMode::Cyclic);assert!(cyclic);}
#[test]fn create(){let el=NurbsElement{group:String::new(),degree:2,range:[0.,1.],curv_indices:vec![0,1,2],parm:vec![0.,0.,0.,1.,1.,1.]};
 let c=create_curve("c",&el,&[[0.;3],[1.,0.,0.],[2.,0.,0.]],true).unwrap();assert_eq!(c.order,3);}
}
